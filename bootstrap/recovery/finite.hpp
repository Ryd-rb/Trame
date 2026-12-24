#pragma once
#include "files.hpp"

namespace recovery {
struct UInstruction { uint8_t op=0,a=0,b=0,c=0; uint16_t immediate() const { return static_cast<uint16_t>(b+256u*c); } };
struct UProgram { std::vector<UInstruction> code; };
inline void validate_um16(const UProgram& p) {
    if (p.code.empty() || p.code.size()>64) reject(0,0,"UM16 requires 1..64 instructions");
    for (size_t pc=0;pc<p.code.size();++pc) {
        auto i=p.code[pc]; bool ordinary=i.op>=1 && i.op<=13;
        if (!(ordinary || i.op==16 || i.op==17 || i.op==18)) reject(0,pc,"unknown UM16 opcode");
        if (i.a>15 || ((i.op!=1 && i.op!=16 && i.op!=17) && i.b>15) ||
            ((i.op>=3 && i.op<=13) || i.op==18) && i.c>15) reject(0,pc,"UM16 register or shift outside0..15");
        if (i.op==2 && i.c) reject(0,pc,"UM16 mov reserved byte is nonzero");
        if (i.op==17 && i.a) reject(0,pc,"UM16 jump reserved byte is nonzero");
        if ((i.op==16 || i.op==17) && (i.immediate()<=pc || i.immediate()>=p.code.size())) reject(0,pc,"UM16 direct target is not forward inside program");
        if ((ordinary || i.op==16) && pc+1==p.code.size()) reject(0,pc,"UM16 fallthrough beyond program");
    }
}
inline UProgram um16_source(const std::string& bytes) {
    if (bytes.size()>4194304) unsupported(0,bytes.size(),"UM16 source exceeds transport bound");
    std::vector<std::string> lines; size_t cursor=0;
    while (cursor<bytes.size()) {
        size_t start=cursor;
        while (cursor<bytes.size() && bytes[cursor]!='\r' && bytes[cursor]!='\n') ++cursor;
        lines.push_back(bytes.substr(start,cursor-start));
        if (cursor<bytes.size() && bytes[cursor]=='\r') {
            ++cursor; if (cursor==bytes.size() || bytes[cursor]!='\n') reject(0,cursor,"bare CR in UM16 source");
        }
        if (cursor<bytes.size()) ++cursor;
    }
    if (lines.empty() || lines[0]!="!u1") reject(0,0,"incorrect UM16 source header");
    UProgram p;
    static constexpr const char* names[]={"const","mov","addw","subw","ule","eq","and","xor","or","shr","shl","mulw","ult","br0","jmp","ret"};
    static constexpr uint8_t ops[]={1,2,3,4,5,6,7,8,9,10,11,12,13,16,17,18};
    for (size_t row=1;row<lines.size();++row) {
        const auto& line=lines[row]; std::vector<std::string> fields; size_t at=0;
        while (at<line.size()) {
            while (at<line.size() && (line[at]==' ' || line[at]=='\t')) ++at;
            if (at==line.size()) break;
            size_t begin=at; while (at<line.size() && line[at]!=' ' && line[at]!='\t') ++at;
            fields.push_back(line.substr(begin,at-begin));
        }
        if (fields.empty()) reject(0,row,"empty UM16 instruction row");
        UInstruction i;
        for (size_t j=0;j<16;++j) if (fields[0]==names[j]) i.op=ops[j];
        if (!i.op) reject(0,row,"unknown UM16 mnemonic");
        size_t operands=i.op==17?1:i.op==1 || i.op==2 || i.op==16?2:3;
        if (fields.size()!=operands+1) reject(0,row,"incorrect UM16 source arity");
        std::vector<uint64_t> values;
        for (size_t j=1;j<fields.size();++j) {
            const auto& text=fields[j]; uint64_t value=0;
            if (text.empty() || (text.size()>1 && text[0]=='0')) reject(0,row,"noncanonical UM16 decimal");
            for (unsigned char c:text) {
                if (c<'0' || c>'9' || value>(65535-(c-'0'))/10) reject(0,row,"UM16 decimal outside range");
                value=value*10+c-'0';
            }
            values.push_back(value);
        }
        if (i.op==17 || i.op==1 || i.op==16) {
            size_t index=i.op==17?0:1; uint64_t v=values[index]; i.b=static_cast<uint8_t>(v); i.c=static_cast<uint8_t>(v>>8);
            if (i.op!=17) { if (values[0]>15) reject(0,row,"UM16 register outside range"); i.a=static_cast<uint8_t>(values[0]); }
        } else {
            for (auto v:values) if (v>15) reject(0,row,"UM16 register or shift outside range");
            i.a=static_cast<uint8_t>(values[0]); i.b=static_cast<uint8_t>(values[1]); if (values.size()==3) i.c=static_cast<uint8_t>(values[2]);
        }
        p.code.push_back(i);
    }
    validate_um16(p); return p;
}
inline UProgram um16_binary(const std::vector<uint8_t>& bytes) {
    if (bytes.size()<8 || bytes[0]!='U' || bytes[1]!='M' || bytes[2]!='1' || bytes[3]!='6' || bytes[4]!=1 || bytes[5]) reject(0,0,"incorrect UM16 binary header");
    size_t count=bytes[6]+256u*bytes[7];
    if (count<1 || count>64 || bytes.size()!=8+4*count) reject(0,6,"incorrect complete UM16 binary length");
    UProgram p;
    for (size_t i=0;i<count;++i) p.code.push_back({bytes[8+4*i],bytes[9+4*i],bytes[10+4*i],bytes[11+4*i]});
    validate_um16(p); return p;
}
struct UState {
    std::array<uint16_t,16> registers{};
    uint64_t pc=0,ticks=0;
    bool ended=false;
    std::array<uint16_t,3> outputs{};
};
inline void um16_step(const UProgram& p,UState& s) {
    if (s.ended || s.pc>=p.code.size() || s.ticks>=64) reject(0,s.pc,"invalid UM16 execution state");
    auto i=p.code[static_cast<size_t>(s.pc)]; uint16_t a=s.registers[i.a],b=s.registers[i.b&15],c=s.registers[i.c&15],v=0; uint64_t next=s.pc+1;
    switch (i.op) {
        case 1:v=i.immediate();break; case 2:v=b;break; case 3:v=static_cast<uint16_t>(uint32_t(b)+c);break;
        case 4:v=static_cast<uint16_t>(uint32_t(b)-c);break; case 5:v=b<=c;break; case 6:v=b==c;break;
        case 7:v=b&c;break; case 8:v=b^c;break; case 9:v=b|c;break; case 10:v=static_cast<uint16_t>(b>>i.c);break;
        case 11:v=static_cast<uint16_t>(uint32_t(b)<<i.c);break; case 12:v=static_cast<uint16_t>(uint32_t(b)*c);break; case 13:v=b<c;break;
        case 16:if (!a) next=i.immediate();break; case 17:next=i.immediate();break;
        case 18:s.ended=true;s.outputs={a,b,c};break; default:reject(0,s.pc,"unknown UM16 operation");
    }
    if (i.op<=13) s.registers[i.a]=v;
    ++s.ticks; s.pc=next;
}
inline void um16_coverage(const UProgram& p) {
    std::vector<uint8_t> hit(p.code.size(),0),arms(p.code.size(),0);
    for (uint32_t input=0;input<65536;++input) {
        UState state; state.registers[0]=static_cast<uint16_t>(input);
        while (!state.ended) {
            size_t pc=static_cast<size_t>(state.pc); hit[pc]=1;
            if (p.code[pc].op==16) arms[pc]|=state.registers[p.code[pc].a]?1:2;
            um16_step(p,state);
        }
    }
    for (size_t pc=0;pc<p.code.size();++pc)
        if (!hit[pc] || (p.code[pc].op==16 && arms[pc]!=3)) reject(0,pc,"UM16 source has globally unexercised instruction or branch outcome");
}
inline void verify_um16(const fs::path& source,const fs::path& binary) {
    auto p=um16_source(as_text(read_file(source,4194304))); auto q=um16_binary(read_file(binary,264));
    if (p.code.size()!=q.code.size()) throw Error("divergence",0,6,"UM16 source/binary count mismatch");
    for (size_t pc=0;pc<p.code.size();++pc) {
        auto a=p.code[pc],b=q.code[pc];
        if (a.op!=b.op || a.a!=b.a || a.b!=b.b || a.c!=b.c) throw Error("divergence",0,pc,"UM16 original source and binary differ, including cold code");
    }
    um16_coverage(p);
}
struct WasmReader {
    const std::vector<uint8_t>& bytes;
    size_t position,end;
    uint8_t byte() { if (position==end) reject(0,position,"truncated W1 binary"); return bytes[position++]; }
    uint32_t unsigned_leb() {
        uint64_t value=0; unsigned count=0; uint8_t b;
        do { if (count==5) reject(0,position,"W1 u32 LEB too long"); b=byte(); value|=uint64_t(b&127)<<(7*count++); } while (b&128);
        if (value>UINT32_MAX || (count>1 && !(b&127))) reject(0,position,"noncanonical or overflowing W1 u32 LEB");
        return static_cast<uint32_t>(value);
    }
    uint32_t signed_leb() {
        size_t begin=position; uint64_t bits=0; unsigned count=0; uint8_t b;
        do { if (count==5) reject(0,position,"W1 i32 LEB too long"); b=byte(); bits|=uint64_t(b&127)<<(7*count++); } while (b&128);
        if (b&64) bits|=UINT64_MAX<<(7*count);
        int64_t value=bits&UINT64_C(0x8000000000000000)?-1-static_cast<int64_t>(~bits):static_cast<int64_t>(bits);
        if (value<INT32_MIN || value>INT32_MAX) reject(0,begin,"W1 signed integer outside i32");
        int64_t remainder=value;
        for (size_t cursor=begin;;++cursor) {
            unsigned low=static_cast<unsigned>((remainder%128+128)%128);
            int64_t next=(remainder-static_cast<int64_t>(low))/128;
            bool done=(next==0 && !(low&64)) || (next==-1 && (low&64));
            uint8_t expected=static_cast<uint8_t>(low|(done?0:128));
            if (cursor>=position || bytes[cursor]!=expected) reject(0,begin,"noncanonical W1 signed LEB");
            if (done) { if (cursor+1!=position) reject(0,begin,"redundant signed LEB bytes"); break; }
            remainder=next;
        }
        return static_cast<uint32_t>(value);
    }
    void expect(uint8_t wanted) { if (byte()!=wanted) reject(0,position-1,"W1 binary field differs from profile"); }
    void finish() const { if (position!=end) reject(0,position,"unconsumed W1 section or body bytes"); }
    WasmReader section(uint8_t id) {
        expect(id); uint32_t length=unsigned_leb();
        if (length>end-position) reject(0,position,"W1 section extends beyond module");
        WasmReader child{bytes,position,position+length}; position+=length; return child;
    }
};
struct WInstruction { uint8_t op; uint32_t immediate; size_t target=0; int owner=-1; size_t byte=0; };
inline std::vector<WInstruction> decode_w1(const std::vector<uint8_t>& bytes,const UProgram& source) {
    if (bytes.size()>4194304) unsupported(0,bytes.size(),"W1 module outside bound");
    WasmReader r{bytes,0,bytes.size()};
    for (uint8_t b:std::array<uint8_t,8>{0x00,0x61,0x73,0x6d,0x01,0x00,0x00,0x00}) r.expect(b);
    auto type=r.section(1); type.expect(1); type.expect(0x60); type.expect(1); type.expect(0x7f); type.expect(4);
    for (unsigned i=0;i<4;++i) type.expect(0x7f); type.finish();
    auto functions=r.section(3); functions.expect(1); functions.expect(0); functions.finish();
    auto exports=r.section(7); exports.expect(1); exports.expect(3); exports.expect('r'); exports.expect('u'); exports.expect('n'); exports.expect(0); exports.expect(0); exports.finish();
    auto code=r.section(10); code.expect(1); uint32_t body_size=code.unsigned_leb();
    if (body_size!=code.end-code.position) reject(0,code.position,"W1 function body size is not exact");
    uint32_t groups=code.unsigned_leb(),locals=0;
    if (!groups || groups>16) reject(0,code.position,"W1 local group count outside baseline");
    for (uint32_t j=0;j<groups;++j) { uint32_t count=code.unsigned_leb(); if (!count || count>16-locals) reject(0,code.position,"W1 must have exactly16 i32 locals"); locals+=count; code.expect(0x7f); }
    if (locals!=16) reject(0,code.position,"W1 requires16 zeroed i32 locals");
    std::vector<WInstruction> result; std::vector<size_t> blocks;
    while (code.position<code.end) {
        if (result.size()==4096) unsupported(0,code.position,"W1 instruction bound exceeded");
        size_t at=code.position; uint8_t op=code.byte(); WInstruction i{op,0,0,-1,at};
        if (op==2) { code.expect(0x40); blocks.push_back(result.size()); }
        else if (op==0x20 || op==0x21) { i.immediate=code.unsigned_leb(); if (i.immediate>16) reject(0,at,"W1 local index outside mapping"); }
        else if (op==0x41) i.immediate=code.signed_leb();
        else if (op==0x0c || op==0x0d) {
            i.immediate=code.unsigned_leb();
            if (i.immediate>=blocks.size()) reject(0,at,"W1 branch does not target an empty forward block");
            i.target=blocks[blocks.size()-1-i.immediate];
        } else if (op==0x0b) {
            if (blocks.empty()) { if (code.position!=code.end) reject(0,at,"extra W1 instructions after function end"); }
            else { size_t open=blocks.back(); blocks.pop_back(); result[open].target=result.size(); }
        } else if (!(op==0x0f || op==0x45 || op==0x46 || op==0x49 || op==0x4d || (op>=0x6a && op<=0x6c) || (op>=0x71 && op<=0x74) || op==0x76))
            reject(0,at,"opcode outside W1 closed subset");
        result.push_back(i);
    }
    if (!blocks.empty() || result.empty() || result.back().op!=0x0b) reject(0,code.position,"unclosed W1 control structure");
    code.finish(); r.finish();
    size_t opening=source.code.size()-1;
    for (size_t j=0;j<result.size();++j) {
        if (j<opening ? result[j].op!=2 : result[j].op==2) reject(0,result[j].byte,"W1 mapping must use exactly N-1 initial nested blocks");
    }
    int owner=0; bool segment=false; std::vector<size_t> starts(source.code.size(),0); starts[0]=opening;
    for (size_t j=opening;j+1<result.size();++j) {
        if (result[j].op==0x0b) {
            if (!segment || owner+1>=static_cast<int>(source.code.size())) reject(0,result[j].byte,"W1 block/source row partition mismatch");
            starts[static_cast<size_t>(++owner)]=j+1; segment=false;
        } else { result[j].owner=owner; segment=true; }
    }
    if (!segment || static_cast<size_t>(owner+1)!=source.code.size()) reject(0,0,"W1 must cover all original source rows");
    std::vector<unsigned> counters(source.code.size(),0),transfers(source.code.size(),0);
    for (size_t j=opening;j+1<result.size();++j) {
        auto& i=result[j]; if (i.owner<0) continue; size_t pc=static_cast<size_t>(i.owner); auto original=source.code[pc];
        if (i.op==0x21 && i.immediate==16) ++counters[pc];
        if (i.op==0x74 || i.op==0x76) if (!j || result[j-1].op!=0x41 || result[j-1].immediate>15) reject(0,i.byte,"W1 shift lacks immediate0..15 count");
        if (i.op==0x0c || i.op==0x0d) {
            size_t destination=result[i.target].target+1; i.target=destination; ++transfers[pc];
            if (destination>=result.size() || result[destination].owner<=i.owner ||
                original.op!=(i.op==0x0c?17:16) || result[destination].owner!=original.immediate()) reject(0,i.byte,"W1 edge differs from original source");
        } else if (i.op==0x0f) { ++transfers[pc]; if (original.op!=18) reject(0,i.byte,"W1 early return does not match source"); }
        if ((i.op==0x0c || i.op==0x0d || i.op==0x0f) && j+1<result.size()-1 && result[j+1].op!=0x0b) reject(0,i.byte,"W1 transfer must end its source row");
    }
    for (size_t pc=0;pc<source.code.size();++pc)
        if (counters[pc]!=1 || transfers[pc]!=(source.code[pc].op>=16?1u:0u)) reject(0,pc,"W1 source row counter or transfer inventory differs");
    return result;
}
inline void replay_w1(const UProgram& source,const std::vector<WInstruction>& code) {
    um16_coverage(source);
    for (uint32_t input=0;input<65536;++input) {
        UState original; original.registers[0]=static_cast<uint16_t>(input);
        std::array<uint32_t,17> locals{}; locals[0]=input; std::vector<uint32_t> stack; stack.reserve(32);
        size_t pc=source.code.size()-1,steps=0; int current=-1; bool ended=false;
        auto pop=[&]() { if (stack.empty()) reject(input,pc,"W1 stack underflow"); uint32_t v=stack.back(); stack.pop_back(); return v; };
        auto boundary=[&]() {
            for (size_t reg=0;reg<16;++reg) if (locals[reg]!=original.registers[reg]) throw Error("divergence",input,pc,"W1 source-cut register differs");
            if (locals[16]!=original.ticks) throw Error("divergence",input,pc,"W1 logical counter differs at source cut");
        };
        while (!ended) {
            if (pc>=code.size() || ++steps>code.size()+1) reject(input,pc,"W1 execution exceeds acyclic bound");
            const auto& i=code[pc];
            if (i.owner>=0 && current!=i.owner) {
                if (current>=0) boundary();
                if (original.ended || original.pc!=static_cast<uint64_t>(i.owner) || !stack.empty()) throw Error("divergence",input,i.byte,"W1 reconstructed source path or stack differs");
                current=i.owner; um16_step(source,original);
            }
            if (i.op==0x20) stack.push_back(locals[i.immediate]);
            else if (i.op==0x21) locals[i.immediate]=pop();
            else if (i.op==0x41) stack.push_back(i.immediate);
            else if (i.op==0x45) { uint32_t a=pop(); stack.push_back(!a); }
            else if (i.op==0x0c) { if (!stack.empty()) reject(input,i.byte,"W1 nonempty branch stack"); pc=i.target; continue; }
            else if (i.op==0x0d) { uint32_t test=pop(); if (!stack.empty()) reject(input,i.byte,"W1 nonempty conditional edge stack"); if (test) { pc=i.target; continue; } }
            else if (i.op==0x0f) {
                boundary();
                if (!original.ended || stack.size()!=4 || stack[0]!=original.outputs[0] || stack[1]!=original.outputs[1] || stack[2]!=original.outputs[2] || stack[3]!=original.ticks)
                    throw Error("divergence",input,i.byte,"W1 terminal tuple/time differs from source");
                ended=true; continue;
            } else if (i.op==0x0b) { if (!stack.empty() || pc+1==code.size()) reject(input,i.byte,"W1 function must terminate through explicit source return"); }
            else if (i.op!=2) {
                uint32_t b=pop(),a=pop(),value=0;
                switch (i.op) {
                    case 0x46:value=a==b;break;case 0x49:value=a<b;break;case 0x4d:value=a<=b;break;
                    case 0x6a:value=a+b;break;case 0x6b:value=a-b;break;case 0x6c:value=a*b;break;
                    case 0x71:value=a&b;break;case 0x72:value=a|b;break;case 0x73:value=a^b;break;
                    case 0x74:value=a<<(b&31);break;case 0x76:value=a>>(b&31);break;default:reject(input,i.byte,"unmodeled W1 operation");
                }
                stack.push_back(value);
            }
            if (stack.size()>256) unsupported(input,i.byte,"W1 stack bound exceeded"); ++pc;
        }
    }
}
inline void verify_w1(const fs::path& source,const fs::path& wasm) {
    auto p=um16_source(as_text(read_file(source,4194304))); auto bytes=read_file(wasm,4194304);
    auto module=decode_w1(bytes,p); replay_w1(p,module);
}
} // namespace recovery
