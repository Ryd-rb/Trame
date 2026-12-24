#pragma once
#include "model.hpp"
#include "byte_input.hpp"
#include <array>
#include <fstream>
#include <iostream>
#include <memory>
#include <functional>
#include <cstring>

namespace recovery {
inline void append64(std::vector<uint8_t>& out, uint64_t v) {
    for (unsigned i = 0; i < 8; ++i) out.push_back(static_cast<uint8_t>(v >> (8 * i)));
}
inline uint64_t read64(const uint8_t* in) {
    uint64_t n = 0;
    for (unsigned i = 0; i < 8; ++i) n |= uint64_t(in[i]) << (8 * i);
    return n;
}
class EventSink {
    std::ostream* output;
    std::unique_ptr<ByteInput> owned_expected;
    ByteInput* expected;
    uint64_t position = 0, records = 0;
    int comparison_byte(uint64_t at) {
        auto span=expected->span();
        if(span.state==ByteInput::State::Failure)throw Error("io",records,at,"cannot read event comparison");
        if(span.state==ByteInput::State::End)return std::char_traits<char>::eof();
        int value=span.data[0];expected->consume(1);return value;
    }
public:
    EventSink(std::ostream* out = nullptr, std::istream* comparison = nullptr,ByteInput* buffered=nullptr) : output(out), expected(buffered) {
        if(comparison && buffered)throw std::logic_error("event comparison has two input owners");
        if(comparison){owned_expected=std::make_unique<ByteInput>(*comparison);expected=owned_expected.get();}
    }
    void record(const std::vector<uint8_t>& bytes, uint64_t word) {
        if(bytes.size()>UINT64_MAX-position || records==UINT64_MAX)unsupported(records,position,"event transport position exceeds u64");
        if (output) {
            try { output->write(reinterpret_cast<const char*>(bytes.data()), static_cast<std::streamsize>(bytes.size())); }
            catch (...) { throw Error("io",records,position,"cannot write event stream"); }
            if (!*output) throw Error("io", records, position, "cannot write event stream");
        }
        if(expected)for(size_t i=0;i<bytes.size();){
            auto span=expected->span();
            if(span.state==ByteInput::State::Failure)throw Error("io",records,position+i,"cannot read event comparison");
            size_t count=std::min(span.count,bytes.size()-i),matched=0;
            if(count && std::memcmp(span.data,bytes.data()+i,count)==0){expected->consume(count);i+=count;continue;}
            while(matched<count && span.data[matched]==bytes[i+matched])++matched;
            bool ended=span.state==ByteInput::State::End;
            int supplied=ended?std::char_traits<char>::eof():span.data[matched];
            if(!ended)expected->consume(matched+1);
            throw Error("divergence",records,position+i+matched,
                "event stream first differs at word "+std::to_string(word)+
                ", expected-source byte "+std::to_string(bytes[i+matched])+
                ", supplied byte "+(ended?std::string("EOF"):std::to_string(supplied)));
        }
        position += bytes.size(); ++records;
    }
    void finish() {
        if (expected && comparison_byte(position) != std::char_traits<char>::eof())
            throw Error("divergence", records, position, "extra event-stream suffix");
    }
};
struct Fault { uint8_t code; std::string reason; };
[[noreturn]] inline void fault(uint8_t code,std::string reason={}) { throw Fault{code,std::move(reason)}; }
struct Region {
    uint64_t alignment = 1;
    bool readable = true, writable = true;
    uint64_t read_limit=0,write_limit=0;
    std::vector<uint8_t> bytes, initialized;
    Region(uint64_t size, uint64_t align, bool write) : alignment(align), writable(write), read_limit(size),write_limit(write?size:0),bytes(static_cast<size_t>(size)), initialized(static_cast<size_t>(size), 0) {}
};
struct Execution {
    uint8_t fault = 0;
    uint64_t completed = 0, fault_word = UINT64_MAX;
    std::string reason;
    std::vector<Wide> results;
    std::vector<Type> result_types;
};
struct Limits {
    uint64_t fuel = UINT64_C(100000000000);
    size_t frames = 256, registers = 65536, transfer = 256;
};
class Interpreter {
    const Program& program;
    Limits limits;
    EventSink& sink;
    std::vector<uint8_t> event;
    struct Frame { size_t function, block = 0, pc = 0, active = 0; std::vector<Wide> registers; };
    std::vector<Frame> frames;
    std::array<Wide,256> transfer{};
    uint64_t completed = 0, current_word = UINT64_MAX;
    size_t live_registers = 0;
    Wide get(const Operand& o, const Frame& frame) const {
        if (o.local == UINT64_MAX) return o.value;
        if (o.local >= frame.registers.size()) fault(4);
        return frame.registers[static_cast<size_t>(o.local)];
    }
    size_t evaluate(const std::vector<Operand>& operands, const Frame& frame) {
        if (operands.size() > limits.transfer || operands.size() > transfer.size()) fault(3);
        for (size_t i = 0; i < operands.size(); ++i) transfer[i] = get(operands[i], frame);
        return operands.size();
    }
    void enter(size_t fn, size_t count) {
        if (frames.size() >= limits.frames) fault(3);
        if (fn >= program.functions.size()) fault(1);
        const auto& f = program.functions[fn];
        if (f.inputs.size() != count) fault(4);
        if (f.blocks.empty()) fault(1);
        Frame frame; frame.function = fn;
        const auto& b = f.blocks[0];
        if (b.parameters.size() > limits.registers - live_registers) fault(3);
        frame.registers.resize(b.registers); frame.active = b.parameters.size(); live_registers += frame.active;
        for (size_t i = 0; i < count; ++i) frame.registers[i] = transfer[i];
        frames.push_back(std::move(frame));
    }
    void jump(Frame& frame, const Edge& edge) {
        const auto& b = program.functions[frame.function].blocks.at(static_cast<size_t>(edge.block));
        size_t count = evaluate(edge.arguments, frame);
        size_t others = live_registers - frame.active;
        if (b.parameters.size() > limits.registers - others) fault(3);
        frame.registers.resize(b.registers); frame.active = b.parameters.size(); live_registers = others + frame.active;
        for (size_t i = 0; i < count; ++i) frame.registers[i] = transfer[i];
        frame.block = static_cast<size_t>(edge.block); frame.pc = 0;
    }
    void observation(uint8_t kind, const Instruction& i) {
        event.clear(); append64(event, (uint64_t(kind) << 56) | i.word);
    }
    void commit(const Instruction& i) {
        if(completed_values){std::vector<Wide> values;if(i.opcode==3)values.assign(transfer.begin(),transfer.begin()+i.arguments.size());else if(i.opcode>=8 && i.opcode<=32)for(size_t j=0;j<i.results.size();++j)values.push_back(frames.back().registers[static_cast<size_t>(i.destination)+j]);completed_values(i.word,values);}
        if(completed_record)completed_record(event);
        ++completed; sink.record(event, i.word);
    }
    Region& region(Wide pointer) {
        if (pointer.hi >= regions.size()) fault(5);
        return regions[static_cast<size_t>(pointer.hi)];
    }
    void interval(Wide pointer, unsigned width, bool write) {
        Region& r = region(pointer);
        if (pointer.lo > r.bytes.size() || width > r.bytes.size() - pointer.lo) fault(8,"bounds");
        if (r.alignment < width || pointer.lo % width) fault(7);
        if (write ? !r.writable : !r.readable) fault(8);
        uint64_t grant=write?r.write_limit:r.read_limit;
        if(pointer.lo>grant || width>grant-pointer.lo)fault(8,"grant");
        if (!write) for (unsigned j = 0; j < width; ++j)
            if (!r.initialized[static_cast<size_t>(pointer.lo + j)]) fault(9);
    }
    Wide memory(const Instruction& i, Wide pointer, Wide value, bool write) {
        Type type{static_cast<uint8_t>(i.qualifier)}; unsigned width = type.bytes();
        interval(pointer, width, write); Region& r = region(pointer);
        if (write && type.code == 1 && (value.hi || value.lo > 1)) fault(12);
        Wide out;
        if (!write) {
            for (unsigned j = 0; j < width; ++j) {
                uint64_t byte = r.bytes[static_cast<size_t>(pointer.lo + j)];
                if (j < 8) out.lo |= byte << (8 * j); else out.hi |= byte << (8 * (j - 8));
            }
            if (type.code == 1 && out.lo > 1) fault(12);
        } else {
            out = trim(value, type.width());
            for (unsigned j = 0; j < width; ++j) {
                r.bytes[static_cast<size_t>(pointer.lo + j)] = static_cast<uint8_t>((j < 8 ? out.lo >> (8 * j) : out.hi >> (8 * (j - 8))));
                r.initialized[static_cast<size_t>(pointer.lo + j)] = 1;
            }
        }
        observation(write ? 4 : 3, i);
        append64(event, pointer.hi); append64(event, pointer.lo); append64(event, width);
        append64(event, out.lo); append64(event, out.hi);
        return out;
    }
    static Wide arithmetic(uint8_t op, Wide a, Wide b, Type t) {
        const unsigned width = t.width();
        a = trim(a, width); b = trim(b, width);
        bool sa = sign(a, t), sb = sign(b, t);
        if (op == 8 || op == 9 || op == 13 || op == 14) {
            Wide r = trim(op == 8 || op == 13 ? plus(a,b) : minus(a,b), width);
            if (op == 8 || op == 9) {
                if (t.signed_integer()) {
                    bool sr = sign(r,t);
                    if (op == 8 ? sa == sb && sr != sa : sa != sb && sr != sa) fault(10);
                } else if (op == 8 ? less(r,a) : less(a,b)) fault(10);
            }
            return r;
        }
        if (op == 10 || op == 15) {
            if (op == 10) {
                Wide ma = magnitude(a,t), mb = magnitude(b,t);
                Wide maximum = t.signed_integer() ? left(Wide(1), width-1) : mask(width);
                if (t.signed_integer() && sa == sb) maximum = minus(maximum, Wide(1));
                if (!zero(mb) && less(divide(maximum,mb).quotient,ma)) fault(10);
            }
            return trim(product(a,b), width);
        }
        if (op == 11 || op == 12) {
            if (zero(b)) fault(10,"division-by-zero");
            auto d = divide(magnitude(a,t), magnitude(b,t));
            if (t.signed_integer() && !(sa != sb) && bit(d.quotient,width-1)) fault(10);
            Wide r = op == 11 ? d.quotient : d.remainder;
            if (op == 11 ? sa != sb : sa) r = negative(r);
            return trim(r,width);
        }
        if (op >= 16 && op <= 18) {
            if (b.hi || b.lo >= width) fault(11);
            unsigned count = static_cast<unsigned>(b.lo);
            if (op == 16) return trim(left(a,count),width);
            if (op == 17) return right(a,count);
            Wide r = right(a,count);
            if (sa && count) r = either(r,exclusive(mask(width),right(mask(width),count)));
            return trim(r,width);
        }
        if (op == 19) return both(a,b);
        if (op == 20) return trim(inverse(a),width);
        if (op == 21) return exclusive(a,b);
        if (op == 22) return either(a,b);
        if (op == 23) return Wide(signed_less(a,b,t));
        if (op == 24) return Wide(a == b);
        if (op == 25) return Wide(!signed_less(b,a,t));
        fault(4);
    }
    static Wide convert(Wide a, Type from, Type to) {
        bool neg = sign(a,from); Wide mag = magnitude(a,from);
        if (neg && !to.signed_integer()) fault(10,"cast");
        Wide maximum = to.signed_integer() ? left(Wide(1),to.width()-1) : mask(to.width());
        if (to.signed_integer() && !neg) maximum = minus(maximum,Wide(1));
        if (less(maximum,mag)) fault(10,"cast");
        return trim(neg ? negative(mag) : mag,to.width());
    }
public:
    std::function<void(uint64_t,const std::vector<Wide>&)> completed_values;
    std::function<void(const std::vector<uint8_t>&)> completed_record;
    static Wide scalar_arithmetic(uint8_t opcode,Wide a,Wide b,Type t){return arithmetic(opcode,a,b,t);}
    static Wide scalar_cast(Wide a,Type from,Type to){return convert(a,from,to);}
    std::vector<Region> regions;
    Interpreter(const Program& p, EventSink& events, Limits bounds = {}) : program(p), limits(bounds), sink(events) { frames.reserve(limits.frames); event.reserve(64); }
    Execution run(uint64_t entry, const std::vector<Wide>& arguments) {
        Execution result;
        try {
            if (entry >= program.functions.size() || arguments.size() > limits.transfer || arguments.size() > transfer.size()) fault(4);
            for (size_t i = 0; i < arguments.size(); ++i) transfer[i] = arguments[i];
            enter(static_cast<size_t>(entry), arguments.size());
            while (!frames.empty()) {
                Frame& frame = frames.back(); const auto& f = program.functions[frame.function];
                const auto& b = f.blocks[frame.block];
                if (frame.pc >= b.instructions.size()) fault(1);
                const auto& i = b.instructions[frame.pc]; current_word = i.word;
                if (completed == limits.fuel) fault(2);
                observation(0,i);
                if (i.opcode == 3) {
                    size_t count = evaluate(i.arguments,frame);
                    if (count > limits.registers-(live_registers-frame.active)) fault(3);
                    // Finish the return before installing its continuation.
                    commit(i); live_registers -= frame.active; frames.pop_back();
                    if (frames.empty()) {
                        result.result_types = f.outputs; result.results.assign(transfer.begin(), transfer.begin()+count);
                        break;
                    }
                    Frame& caller = frames.back(); const auto& call = program.functions[caller.function].blocks[caller.block].instructions[caller.pc-1];
                    if (call.results.size() != count) fault(4);
                    for (size_t j = 0; j < count; ++j) caller.registers[static_cast<size_t>(call.destination)+j] = transfer[j];
                    caller.active += count; live_registers += count;
                    continue;
                }
                if (i.opcode == 4 || i.opcode == 5) {
                    size_t arm = 0;
                    if (i.opcode == 5) {
                        Wide condition = get(i.arguments[0],frame);
                        if (condition.hi || condition.lo > 1) fault(12);
                        arm = condition.lo ? 0 : 1; observation(condition.lo ? 1 : 2,i);
                    }
                    jump(frame,i.edges[arm]); commit(i); continue;
                }
                size_t count = evaluate(i.arguments,frame);
                if (i.opcode == 33) {
                    // Validate capacity before counting the call as completed.
                    if (frames.size() >= limits.frames) fault(3);
                    const auto& callee = program.functions.at(static_cast<size_t>(i.qualifier));
                    if (callee.blocks[0].parameters.size() > limits.registers-live_registers) fault(3);
                    ++frame.pc; commit(i); enter(static_cast<size_t>(i.qualifier),count); continue;
                }
                if (i.results.size() > limits.registers-live_registers) fault(3);
                Wide a = count ? transfer[0] : Wide(), value;
                Wide c = count > 1 ? transfer[1] : Wide();
                if (i.opcode == 24 && i.arguments[0].type.code == 2) value = Wide(a == c);
                else if (i.opcode <= 25) value = arithmetic(i.opcode,a,c,i.arguments[0].type);
                else if (i.opcode == 26) {
                    if (a.hi || a.lo > 1) fault(12);
                    value = transfer[a.lo ? 1 : 2];
                } else if (i.opcode == 27) {
                    Region& r = region(a); bool neg = bit(c,127); Wide m = neg ? negative(c) : c;
                    if (a.lo > r.bytes.size() || m.hi || (neg ? m.lo > a.lo : m.lo > r.bytes.size()-a.lo)) fault(6);
                    value = {neg ? a.lo-m.lo : a.lo+m.lo,a.hi};
                } else if (i.opcode == 28) {
                    Region& r = region(a); if (a.lo > r.bytes.size()) fault(6); value = Wide(a.lo);
                } else if (i.opcode == 29) value = convert(a,i.arguments[0].type,Type{static_cast<uint8_t>(i.qualifier)});
                else if (i.opcode == 30) value = trim(a,Type{static_cast<uint8_t>(i.qualifier)}.width());
                else if (i.opcode == 31 || i.opcode == 32) value = memory(i,a,c,i.opcode == 32);
                else fault(4);
                if (!i.results.empty()) frame.registers[static_cast<size_t>(i.destination)] = value;
                frame.active += i.results.size(); live_registers += i.results.size();
                ++frame.pc; commit(i);
            }
        } catch (const Fault& f) { result.fault = f.code; result.fault_word = current_word;result.reason=f.reason; }
        result.completed = completed;
        event.clear(); append64(event,(UINT64_C(255)<<56)|result.fault); append64(event,completed);
        append64(event,result.fault_word); append64(event,result.results.size());
        for (size_t i = 0; i < result.results.size(); ++i) {
            append64(event,result.result_types[i].code); append64(event,result.results[i].lo); append64(event,result.results[i].hi);
        }
        sink.record(event,result.fault_word); sink.finish(); return result;
    }
};
} // namespace recovery
