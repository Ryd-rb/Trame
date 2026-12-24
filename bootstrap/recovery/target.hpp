#pragma once
#include "driver.hpp"
#include <iterator>

namespace recovery {
struct TargetMapRow { uint64_t word,part,begin,end,opcode,start,limit,false_arm; };
struct TargetPlacement {unsigned mode=0;std::map<uint64_t,std::pair<uint64_t,bool>> branches;};
// Independently reconstruct the contract's instruction grammar. Relocations are resolved
// from original-source labels; supplied sites and map addresses never decide placement.
class TargetBody {
    const Program& p;
    size_t redirected_service=SIZE_MAX;
    const TargetPlacement* placement=nullptr;
    std::vector<uint8_t> bytes;
    std::vector<TargetMapRow> rows;
    std::map<uint64_t,uint64_t> blocks;
    struct Patch { size_t displacement; uint64_t target; bool block; };
    std::vector<Patch> patches;
    uint64_t here() const { return 0x5000+bytes.size(); }
    void room(size_t count)const{if(bytes.size()>67108864-0x5000 || count>67108864-0x5000-bytes.size())unsupported(0,here(),"independent native reconstruction exceeds final image capacity");}
    void b(std::initializer_list<uint8_t> values) { room(values.size());bytes.insert(bytes.end(),values); }
    void u32(uint64_t n) {
        if (n > UINT32_MAX) throw Error("unsupported",0,n,"target immediate outside u32");
        room(4);
        for (unsigned j=0;j<4;++j) bytes.push_back(static_cast<uint8_t>(n>>(8*j)));
    }
    void u64(uint64_t n) { room(8);append64(bytes,n); }
    void relative(uint64_t target,bool block=false) { patches.push_back({bytes.size(),target,block}); u32(0); }
    void jump(uint64_t target,bool block=false) { b({0xe9}); relative(target,block); }
    void conditional(uint8_t condition,uint64_t target) { b({0x0f,condition}); relative(target); }
    void fail(uint8_t condition,uint8_t code) { conditional(condition,0x3000+16*code); }
    size_t branch(uint8_t condition) { size_t fix=patches.size(); conditional(condition,0); return fix; }
    size_t branch() { size_t fix=patches.size(); jump(0); return fix; }
    void bind(size_t fix) { patches.at(fix).target=here(); }
    void guard(size_t end) {
        if (!end) return;
        b({0x4d,0x8d,0x9e}); u32(end*16); b({0x4d,0x3b,0x5f,0x08}); fail(0x87,3);
    }
    void load(const Operand& o,unsigned pair) {
        static constexpr uint8_t low_reg[3]={0,1,1},high_reg[3]={2,0,2};
        if (pair>2) throw std::logic_error("target operand pair");
        if (o.local!=UINT64_MAX) {
            b({static_cast<uint8_t>(pair==2?0x4d:0x49),0x8b,static_cast<uint8_t>(0x86+8*low_reg[pair])}); u32(o.local*16);
            b({static_cast<uint8_t>(pair==0?0x49:0x4d),0x8b,static_cast<uint8_t>(0x86+8*high_reg[pair])}); u32(o.local*16+8);
        } else {
            static constexpr uint8_t low_code[3]={0xb8,0xb9,0xb9},high_code[3]={0xba,0xb8,0xba};
            b({static_cast<uint8_t>(pair==2?0x49:0x48),low_code[pair]}); u64(o.value.lo);
            b({static_cast<uint8_t>(pair==0?0x48:0x49),high_code[pair]}); u64(o.value.hi);
        }
    }
    void store(size_t ordinal,bool staging) {
        b({0x49,0x89,static_cast<uint8_t>(staging?0x85:0x86)}); u32(ordinal*16);
        b({0x49,0x89,static_cast<uint8_t>(staging?0x95:0x96)}); u32(ordinal*16+8);
    }
    void stage(const std::vector<Operand>& operands) {
        for (size_t j=0;j<operands.size();++j) { load(operands[j],0); store(j,true); }
    }
    void copy(size_t count) {
        if (!count) return;
        b({0x4c,0x89,0xee,0x4c,0x89,0xf7,0xb9}); u32(count*2); b({0xf3,0x48,0xa5});
    }
    void commit(uint8_t kind) {
        b({0x48,0xff,0xcb,0x41,0x80,0x3f,0x00,0x74,0x0a,0xb9}); u32(kind); b({0xe8}); relative(0x4000);
    }
    void extend(Type t,unsigned pair) {
        if (!t.signed_integer() || t.width()==128) return;
        unsigned width=t.width();
        if (!pair) {
            if (width==8) b({0x48,0x0f,0xbe,0xc0});
            else if (width==16) b({0x48,0x0f,0xbf,0xc0});
            else if (width==32) b({0x48,0x98});
            b({0x48,0x99});
        } else {
            if (width==8) b({0x48,0x0f,0xbe,0xc9});
            else if (width==16) b({0x48,0x0f,0xbf,0xc9});
            else if (width==32) b({0x48,0x63,0xc9});
            b({0x49,0x89,0xc8,0x49,0xc1,0xf8,0x3f});
        }
    }
    void trim_to(Type t) {
        if (t.width()==128) return;
        if (t.code==1) b({0x83,0xe0,0x01});
        else if (t.width()==8) b({0x0f,0xb6,0xc0});
        else if (t.width()==16) b({0x0f,0xb7,0xc0});
        else if (t.width()==32) b({0x89,0xc0});
        b({0x31,0xd2});
    }
    void checked_width(Type t) {
        if (t.width()==128) return;
        b({0x49,0x89,0xc1,0x49,0x89,0xd2}); trim_to(t); extend(t,0);
        b({0x4c,0x39,0xc8}); fail(0x85,10); b({0x4c,0x39,0xd2}); fail(0x85,10);
        if (t.signed_integer()) trim_to(t);
    }
    void set(uint8_t condition) { b({0x0f,condition,0xc0,0x0f,0xb6,0xc0,0x31,0xd2}); }
    void negate(unsigned pair) {
        if (!pair) b({0x48,0xf7,0xd8,0x48,0x83,0xd2,0x00,0x48,0xf7,0xda});
        else b({0x48,0xf7,0xd9,0x49,0x83,0xd0,0x00,0x49,0xf7,0xd8});
    }
    void magnitudes(bool remainder) {
        b({0x49,0x89,0xd3,0x4d,0x31,0xc3});
        if (remainder) b({0x48,0x89,0xd6});
        b({0x48,0x85,0xd2,0x79,0x0a}); negate(0);
        b({0x4d,0x85,0xc0,0x79,0x0a}); negate(1);
    }
    void restore_sign() {
        b({0x4d,0x85,0xdb}); size_t positive=branch(0x89); negate(0);
        b({0x48,0x89,0xc1,0x48,0x09,0xd1}); size_t zero_result=branch(0x84);
        b({0x48,0x85,0xd2}); fail(0x89,10); size_t done=branch();
        bind(positive); b({0x48,0x85,0xd2}); fail(0x88,10);
        bind(zero_result); bind(done);
    }
    void multiply(bool checked) {
        b({0x49,0x89,0xc1,0x49,0x89,0xd2});
        if (checked) { b({0x4d,0x85,0xd2,0x74,0x09,0x4d,0x85,0xc0}); fail(0x85,10); }
        b({0x48,0xf7,0xe1,0x48,0x89,0xc6,0x48,0x89,0xd7,0x4c,0x89,0xd0,0x48,0xf7,0xe1});
        if (checked) { b({0x48,0x85,0xd2}); fail(0x85,10); }
        b({0x48,0x01,0xc7}); if (checked) fail(0x82,10);
        b({0x4c,0x89,0xc8,0x49,0xf7,0xe0});
        if (checked) { b({0x48,0x85,0xd2}); fail(0x85,10); }
        b({0x48,0x01,0xc7}); if (checked) fail(0x82,10);
        b({0x48,0x89,0xf0,0x48,0x89,0xfa});
    }
    void division() {
        b({0x49,0x89,0xc9,0x4d,0x09,0xc1}); fail(0x84,10);
        b({0x45,0x31,0xc9,0x45,0x31,0xd2,0xbf,0x80,0x00,0x00,0x00});
        uint64_t loop=here(); b({0x48,0xd1,0xe0,0x48,0xd1,0xd2,0x49,0xd1,0xd1,0x49,0xd1,0xd2});
        size_t carry=branch(0x82); b({0x4d,0x39,0xc2}); size_t low=branch(0x82),high=branch(0x87);
        b({0x49,0x39,0xc9}); size_t low_word=branch(0x82);
        bind(carry); bind(high); b({0x49,0x29,0xc9,0x4d,0x19,0xc2,0x0c,0x01});
        bind(low); bind(low_word); b({0xff,0xcf}); conditional(0x85,loop);
    }
    void shift(const Instruction& i,Type t) {
        b({0x80,0xf9,static_cast<uint8_t>(t.width())}); fail(0x83,11);
        if (i.opcode==18) extend(t,0);
        if (t.width()<128) {
            b({0x48,0xd3,static_cast<uint8_t>(i.opcode==16?0xe0:i.opcode==17?0xe8:0xf8)}); trim_to(t); return;
        }
        b({0xf6,0xc1,0x40}); size_t large=branch(0x85);
        if (i.opcode==16) b({0x48,0x0f,0xa5,0xc2,0x48,0xd3,0xe0});
        else b({0x48,0x0f,0xad,0xd0,0x48,0xd3,static_cast<uint8_t>(i.opcode==17?0xea:0xfa)});
        size_t done=branch(); bind(large);
        if (i.opcode==16) b({0x48,0x89,0xc2,0x31,0xc0,0x48,0xd3,0xe2});
        else if (i.opcode==17) b({0x48,0x89,0xd0,0x31,0xd2,0x48,0xd3,0xe8});
        else b({0x48,0x89,0xd0,0x48,0xc1,0xfa,0x3f,0x48,0xd3,0xf8});
        bind(done);
    }
    void object() {
        b({0x49,0x3b,0x57,0x10}); fail(0x83,5);
        b({0x49,0x89,0xd3,0x49,0xc1,0xe3,0x05,0x4f,0x8d,0x9c,0x1f,0x00,0x04,0x00,0x00});
    }
    void access(const Instruction& i) {
        Type t{static_cast<uint8_t>(i.qualifier)}; unsigned n=t.bytes(); bool write=i.opcode==32;
        object(); b({0x49,0x89,0xc1,0x49,0x83,0xc1,static_cast<uint8_t>(n)}); fail(0x82,8);
        b({0x4d,0x3b,0x4b,0x08}); fail(0x87,8);
        b({0x49,0x83,0x7b,0x18,static_cast<uint8_t>(n)}); fail(0x82,7);
        b({0xa8,static_cast<uint8_t>(n-1)}); fail(0x85,7);
        b({0x4d,0x8b,0x4b,0x10,0x4d,0x85,0xc9}); size_t observed=SIZE_MAX;
        if (write) fail(0x84,8); else observed=branch(0x84);
        b({0x4d,0x8d,0x0c,0x01,0x49,0xba}); u64(UINT64_C(0x0101010101010101));
        if (n==1) b({0x45,static_cast<uint8_t>(write?0x88:0x38),0x11});
        else if (n==2) b({0x66,0x45,static_cast<uint8_t>(write?0x89:0x39),0x11});
        else b({static_cast<uint8_t>(n==4?0x45:0x4d),static_cast<uint8_t>(write?0x89:0x39),0x11});
        if (!write) fail(0x85,9);
        if (n==16) { b({0x4d,static_cast<uint8_t>(write?0x89:0x39),0x51,0x08}); if (!write) fail(0x85,9); }
        if (!write) bind(observed);
        b({0x49,0x89,0x57,0x40,0x49,0x89,0x47,0x48,0x49,0xc7,0x47,0x50}); u32(n); b({0x49,0x03,0x03});
        if (write) {
            if (n==1) b({0x88,0x08}); else if (n==2) b({0x66,0x89,0x08});
            else if (n==4) b({0x89,0x08}); else b({0x48,0x89,0x08});
            if (n==16) b({0x4c,0x89,0x40,0x08});
            b({0x49,0x89,0x4f,0x58,0x4d,0x89,0x47,0x60});
        } else {
            if (n==1) b({0x0f,0xb6,0x00}); else if (n==2) b({0x0f,0xb7,0x00});
            else if (n==4) b({0x8b,0x00}); else if (n==8) b({0x48,0x8b,0x00});
            else b({0x48,0x8b,0x50,0x08,0x48,0x8b,0x00});
            if (n!=16) b({0x31,0xd2});
            if (t.code==1) { b({0x3c,0x01}); fail(0x87,12); }
            b({0x49,0x89,0x47,0x58,0x49,0x89,0x57,0x60});
        }
    }
    void scalar(const Instruction& i) {
        Type t=i.arguments.empty()?Type{}:i.arguments[0].type;
        if (i.opcode==8 || i.opcode==9 || i.opcode==13 || i.opcode==14) {
            bool checked=i.opcode==8 || i.opcode==9;
            if (checked) { extend(t,0); extend(t,1); }
            if (i.opcode==8 || i.opcode==13) b({0x48,0x01,0xc8,0x4c,0x11,0xc2});
            else b({0x48,0x29,0xc8,0x4c,0x19,0xc2});
            if (checked) { fail(t.signed_integer()?0x80:0x82,10); checked_width(t); }
            else trim_to(t);
        } else if (i.opcode==10 || i.opcode==15) {
            bool checked=i.opcode==10;
            if (t.width()==128) {
                if (checked && t.signed_integer()) magnitudes(false);
                multiply(checked); if (checked && t.signed_integer()) restore_sign();
            } else if (!checked) { b({0x48,0x0f,0xaf,0xc1}); trim_to(t); }
            else { extend(t,0); extend(t,1); b({0x48,0xf7,static_cast<uint8_t>(t.signed_integer()?0xe9:0xe1)}); checked_width(t); }
        } else if (i.opcode==11 || i.opcode==12) {
            bool rem=i.opcode==12;
            if (t.width()==128) {
                if (t.signed_integer()) magnitudes(rem); division();
                if (t.signed_integer()) restore_sign();
                if (rem) {
                    b({0x4c,0x89,0xc8,0x4c,0x89,0xd2});
                    if (t.signed_integer()) { b({0x48,0x85,0xf6,0x79,0x0a}); negate(0); }
                }
            } else {
                b({0x48,0x85,0xc9}); fail(0x84,10);
                if (t.signed_integer()) {
                    extend(t,0); extend(t,1);
                    if (t.width()==64) {
                        b({0x48,0x83,0xf9,0xff}); size_t safe=branch(0x85);
                        b({0x49,0xb9}); u64(UINT64_C(1)<<63); b({0x4c,0x39,0xc8}); fail(0x84,10); bind(safe);
                    }
                    b({0x48,0xf7,0xf9,0x48,0x89,0xd6,0x48,0x99}); checked_width(t);
                    if (rem) { b({0x48,0x89,0xf0}); trim_to(t); }
                } else { b({0x48,0xf7,0xf1}); if (rem) b({0x48,0x89,0xd0}); b({0x31,0xd2}); }
            }
        } else if (i.opcode>=16 && i.opcode<=18) shift(i,t);
        else if (i.opcode==19) b({0x48,0x21,0xc8,0x4c,0x21,0xc2});
        else if (i.opcode==20) { b({0x48,0xf7,0xd0,0x48,0xf7,0xd2}); trim_to(t); }
        else if (i.opcode==21) b({0x48,0x31,0xc8,0x4c,0x31,0xc2});
        else if (i.opcode==22) b({0x48,0x09,0xc8,0x4c,0x09,0xc2});
        else if (i.opcode==23 || i.opcode==25) {
            extend(t,0); extend(t,1);
            if (i.opcode==23) { b({0x48,0x29,0xc8,0x4c,0x19,0xc2}); set(t.signed_integer()?0x9c:0x92); }
            else { b({0x48,0x29,0xc1,0x49,0x19,0xd0}); set(t.signed_integer()?0x9d:0x93); }
        } else if (i.opcode==24) { b({0x48,0x31,0xc8,0x4c,0x31,0xc2,0x48,0x09,0xd0}); set(0x94); }
        else if (i.opcode==26) b({0x48,0x85,0xc0,0x49,0x0f,0x44,0xc9,0x4d,0x0f,0x44,0xc2,0x48,0x89,0xc8,0x4c,0x89,0xc2});
        else if (i.opcode==29) {
            Type target{static_cast<uint8_t>(i.qualifier)}; extend(t,0);
            if (t.signed_integer()!=target.signed_integer()) { b({0x48,0x85,0xd2}); fail(0x88,10); }
            checked_width(target);
        } else if (i.opcode==30) { /* Bits retains the normalized equal-width representation. */ }
        else if (i.opcode==27 || i.opcode==28) {
            object(); if (i.opcode==27) { b({0x48,0x01,0xc8,0x49,0x83,0xd0,0x00,0x4d,0x85,0xc0}); fail(0x85,6); }
            b({0x49,0x3b,0x43,0x08}); fail(0x87,6); if (i.opcode==28) b({0x31,0xd2});
        } else if (i.opcode==31 || i.opcode==32) access(i);
        else unsupported(0,i.word,"target contract does not yet cover this scalar operation");
    }
public:
    explicit TargetBody(const Program& source,size_t service=SIZE_MAX,const TargetPlacement* selected=nullptr) : p(source),redirected_service(service),placement(selected) {}
    std::pair<std::vector<uint8_t>,std::vector<TargetMapRow>> derive() {
        for (const auto& f:p.functions) for (const auto& block:f.blocks) {
            blocks.emplace(block.ordinal,here());
            for (size_t index=0;index<block.instructions.size();++index) {
                const auto& i=block.instructions[index]; TargetMapRow row{i.word,f.part,i.begin,i.end,i.opcode,here(),0,0};
                b({0xbd}); u32(i.word); b({0x48,0x85,0xdb}); fail(0x84,2);
                auto edge=[&](const Edge& e,uint8_t kind) {
                    stage(e.arguments); guard(e.arguments.size()); copy(e.arguments.size()); commit(kind);
                    jump(f.blocks.at(static_cast<size_t>(e.block)).ordinal,true);
                };
                if (i.opcode==3) {
                    stage(i.arguments); guard(i.arguments.size()); copy(i.arguments.size()); commit(0);
                    b({0x49,0x83,0xec,0x10,0x4d,0x8b,0x34,0x24,0x41,0xff,0x64,0x24,0x08});
                } else if (i.opcode==4) edge(i.edges[0],0);
                else if (i.opcode==5) {
                    auto chosen=placement?placement->branches.find(i.word):std::map<uint64_t,std::pair<uint64_t,bool>>::const_iterator{};
                    bool selected=placement && chosen!=placement->branches.end();bool reverse=selected && placement->mode==2 && chosen->second.second;
                    auto counted_edge=[&](size_t arm){if(selected && placement->mode==1){b({0x49,0xff,0x87});u32(UINT64_C(0x1a10000)+16*chosen->second.first+(arm?8:0));}edge(i.edges[arm],arm?2:1);};
                    load(i.arguments[0],0); b({0x48,0x85,0xc0});
                    b({0x0f,static_cast<uint8_t>(reverse?0x85:0x84)}); size_t false_patch=bytes.size(); u32(0);
                    counted_edge(reverse?1:0); row.false_arm=here();
                    uint64_t displacement=here()-(0x5000+false_patch+4);
                    for (unsigned j=0;j<4;++j) bytes[false_patch+j]=static_cast<uint8_t>(displacement>>(8*j));
                    counted_edge(reverse?0:1);
                } else if (i.opcode==33) {
                    stage(i.arguments);
                    b({0x4d,0x8d,0x9f,0x00,0x40,0x00,0x00,0x4d,0x39,0xdc}); fail(0x83,3);
                    b({0x4d,0x89,0x34,0x24,0x4c,0x8d,0x1d}); size_t continuation=patches.size(); relative(0);
                    b({0x4d,0x89,0x5c,0x24,0x08,0x49,0x83,0xc4,0x10,0x49,0x81,0xc6}); u32(i.destination*16);
                    guard(i.arguments.size()); copy(i.arguments.size()); commit(0);
                    if(i.qualifier==redirected_service)jump(0x2400);else jump(p.functions.at(static_cast<size_t>(i.qualifier)).blocks[0].ordinal,true);
                    patches[continuation].target=here();
                } else {
                    if (!i.results.empty()) guard(static_cast<size_t>(i.destination)+i.results.size());
                    for (size_t j=0;j<i.arguments.size();++j) load(i.arguments[j],static_cast<unsigned>(j));
                    scalar(i); if (!i.results.empty()) store(static_cast<size_t>(i.destination),false);
                    commit(i.opcode==31?3:i.opcode==32?4:0);
                }
                row.limit=here(); rows.push_back(row);
            }
        }
        for (auto fix:patches) {
            uint64_t destination=fix.block?blocks.at(fix.target):fix.target;
            int64_t distance=static_cast<int64_t>(destination)-static_cast<int64_t>(0x5000+fix.displacement+4);
            if (distance<INT32_MIN || distance>INT32_MAX) unsupported(0,fix.displacement,"target relocation outside rel32");
            uint32_t bits=static_cast<uint32_t>(distance);
            for (unsigned j=0;j<4;++j) bytes[fix.displacement+j]=static_cast<uint8_t>(bits>>(8*j));
        }
        return {std::move(bytes),std::move(rows)};
    }
};
inline uint64_t field(const std::vector<uint8_t>& bytes,size_t offset,unsigned width) {
    if (offset>bytes.size() || width>bytes.size()-offset) reject(0,offset,"truncated PE field");
    uint64_t value=0; for (unsigned j=0;j<width;++j) value|=uint64_t(bytes[offset+j])<<(8*j); return value;
}
inline void require_field(const std::vector<uint8_t>& bytes,size_t offset,unsigned width,uint64_t expected) {
    if (field(bytes,offset,width)!=expected) reject(0,offset,"PE field violates target contract");
}
inline bool file_service(const Program& p) {
    size_t build_count=0,file_count=0,build_ordinal=0;
    for (size_t i=0;i<p.functions.size();++i) {
        const auto& f=p.functions[i];
        if (f.contract=="WinBuildV1") {
            ++build_count; build_ordinal=i; std::vector<Type> in;
            for (unsigned j=0;j<10;++j) { in.push_back({2}); in.push_back({6}); }
            require_types(f.inputs,in,f.part,f.begin); require_types(f.outputs,{{3},{6},{6}},f.part,f.begin);
        }
        if (f.contract=="WinFilesV1") {
            ++file_count; require_types(f.inputs,std::vector<Type>(12,Type{2}),f.part,f.begin);
            require_types(f.outputs,{{6},{6},{6},{6}},f.part,f.begin);
        }
    }
    if (build_count || file_count) {
        if (build_count!=1 || file_count!=1 || build_ordinal!=p.entry) reject(0,0,"WinBuildV1 and WinFilesV1 must appear uniquely together with build as root");
        return true;
    }
    const auto& entry=p.functions.at(static_cast<size_t>(p.entry));
    if (!entry.inputs.empty() || entry.outputs.size()>1 ||
        (!entry.outputs.empty() && (!entry.outputs[0].scalar() || entry.outputs[0].width()>32)))
        unsupported(entry.part,entry.begin,"ordinary native console entry must take no values and return at most one scalar of width <=32");
    return false;
}
inline std::vector<uint8_t> container_prefix(uint64_t text_end,bool files) {
    if (text_end<0x5000 || text_end>67108864) unsupported(0,text_end,"native initialized image outside bound");
    uint64_t data_rva=(text_end+4095)/4096*4096,text_raw=data_rva-0x2000;
    uint64_t data_size=files?0x22000000:0x210000;
    std::vector<uint8_t> bytes(8192,0);
    auto put=[&](size_t offset,unsigned width,uint64_t value) {
        if (offset>bytes.size() || width>bytes.size()-offset) throw std::logic_error("container field offset");
        for (unsigned j=0;j<width;++j) bytes[offset+j]=static_cast<uint8_t>(value>>(8*j));
    };
    auto text=[&](size_t offset,const char* value) {
        for (size_t j=0;value[j];++j) bytes.at(offset+j)=static_cast<uint8_t>(value[j]);
    };
    put(0,2,0x5a4d); put(0x3c,4,0x80); put(0x80,4,0x4550);
    put(0x84,2,0x8664); put(0x86,2,3); put(0x94,2,240); put(0x96,2,0x22);
    put(0x98,2,0x20b); put(0x9c,4,text_raw); put(0xa0,4,4096); put(0xa4,4,data_size);
    put(0xa8,4,8192); put(0xac,4,8192); put(0xb0,8,UINT64_C(0x140000000));
    put(0xb8,4,4096); put(0xbc,4,4096); put(0xc0,2,6); put(0xc8,2,6);
    put(0xd0,4,data_rva+data_size); put(0xd4,4,4096); put(0xdc,2,3); put(0xde,2,0x160);
    put(0xe0,8,0x100000); put(0xe8,8,4096); put(0xf0,8,0x100000); put(0xf8,8,4096); put(0x104,4,16);
    auto directory=[&](size_t index,uint64_t rva,uint64_t size) { put(0x108+8*index,4,rva); put(0x10c+8*index,4,size); };
    directory(1,0x1000,40); directory(3,0x1d00,36); directory(5,0x1c00,12);
    const size_t imports=files?16:3; directory(12,0x1200,8*(imports+1));
    const char* names[]={".rdata",".text",".data"};
    const uint64_t rvas[]={0x1000,0x2000,data_rva},virtuals[]={4096,text_end-8192,data_size},raws[]={4096,text_raw,0},pointers[]={4096,8192,0},flags[]={0x40000040,0x60000020,0xc0000080};
    for (size_t i=0;i<3;++i) {
        size_t at=0x188+40*i; text(at,names[i]); put(at+8,4,virtuals[i]); put(at+12,4,rvas[i]);
        put(at+16,4,raws[i]); put(at+20,4,pointers[i]); put(at+36,4,flags[i]);
    }
    put(0x1000,4,0x1100); put(0x100c,4,0x1080); put(0x1010,4,0x1200); text(0x1080,"KERNEL32.dll");
    static constexpr const char* imported[]={"ExitProcess","GetStdHandle","WriteFile","GetCommandLineW","CreateFileW","ReadFile","GetFileInformationByHandle","GetFileType","FlushFileBuffers","CloseHandle","CreateDirectoryW","MoveFileExW","FindFirstFileW","FindNextFileW","GetLastError","FindClose"};
    for (size_t i=0;i<imports;++i) {
        put(0x1100+8*i,8,0x1300+32*i); put(0x1200+8*i,8,0x1300+32*i); text(0x1302+32*i,imported[i]);
    }
    put(0x1bf0,8,UINT64_C(0x140002000)); put(0x1c00,4,0x1000); put(0x1c04,4,12); put(0x1c08,2,0xabf0);
    put(0x1d00,4,0x2000); put(0x1d04,4,0x4000); put(0x1d08,4,0x1d40);
    put(0x1d0c,4,0x4000); put(0x1d10,4,0x5000); put(0x1d14,4,0x1d60);
    put(0x1d18,4,0x5000); put(0x1d1c,4,text_end); put(0x1d20,4,0x1d80);
    const uint8_t unwind0[]={0x01,0x10,0x09,0x00,0x10,0xc2,0x0c,0xf0,0x0a,0xe0,0x08,0xd0,0x06,0xc0,0x04,0x70,0x03,0x60,0x02,0x50,0x01,0x30,0x00,0x00};
    std::copy(std::begin(unwind0),std::end(unwind0),bytes.begin()+0x1d40);
    const uint8_t unwind1[]={0x01,0x04,0x01,0x00,0x04,0x62,0x00,0x00};
    std::copy(std::begin(unwind1),std::end(unwind1),bytes.begin()+0x1d60);
    put(0x1d80,4,0x21); std::copy(bytes.begin()+0x1d00,bytes.begin()+0x1d0c,bytes.begin()+0x1d84);
    if (files) {
        const uint64_t offsets[]={0x4640000,0x4a40000,0x4a50000,0xaa60000,0xae60000,0xb260000,0xb660000,0xba60000,0xca60000,0x10a60000,0x210000,0x630000};
        const uint64_t capacities[]={0x400000,0x800,0x6000600,0x400000,0x400000,0x400000,0x400000,0x1000000,0x4000000,0x100,0x420000,0x4000001};
        for (size_t i=0;i<12;++i) {
            size_t at=0x1800+16*i; put(at,4,offsets[i]); put(at+4,4,capacities[i]); put(at+8,8,i==0 || i==3 || i==5?1:8);
        }
    }
    return bytes;
}
class FixedServices {
    std::vector<uint8_t> bytes,used;
    uint64_t origin,cursor;
    static unsigned digit(unsigned char c) {
        if (c>='0' && c<='9') return c-'0';
        if (c>='a' && c<='f') return c-'a'+10;
        throw std::logic_error("invalid normative hex byte");
    }
public:
    explicit FixedServices(uint64_t start=0x2000,size_t extent=0x3000):bytes(extent,0),used(extent,0),origin(start),cursor(start){}
    uint64_t here() const { return cursor; }
    void at(uint64_t rva) { cursor=rva; }
    void byte(uint8_t value) {
        if (cursor<origin || cursor-origin>=bytes.size() || used.at(static_cast<size_t>(cursor-origin)))
            throw std::logic_error("overlapping or oversized fixed service contract");
        size_t index=static_cast<size_t>(cursor++-origin); bytes[index]=value; used[index]=1;
    }
    void hex(const char* encoding) {
        int high=-1;
        for (size_t j=0;encoding[j];++j) {
            unsigned char c=static_cast<unsigned char>(encoding[j]); if (white(c)) continue;
            unsigned n=digit(c);
            if (high<0) high=static_cast<int>(n); else { byte(static_cast<uint8_t>(high*16+n)); high=-1; }
        }
        if (high>=0) throw std::logic_error("incomplete normative hex byte");
    }
    void imm(uint64_t n,unsigned count) { for (unsigned j=0;j<count;++j) byte(static_cast<uint8_t>(n>>(8*j))); }
    void relative(uint64_t target) {
        int64_t delta=static_cast<int64_t>(target)-static_cast<int64_t>(cursor+4);
        if (delta<INT32_MIN || delta>INT32_MAX) throw std::logic_error("fixed service rel32");
        imm(static_cast<uint32_t>(delta),4);
    }
    void jump(uint64_t target) { hex("e9"); relative(target); }
    void jcc(uint8_t condition,uint64_t target) { hex("0f"); byte(condition); relative(target); }
    void call(uint64_t target) { hex("e8"); relative(target); }
    void os(unsigned index) { hex("ff15"); relative(0x1200+8*index); }
    size_t placeholder(uint8_t condition) {
        hex("0f"); byte(condition); size_t where=static_cast<size_t>(cursor); imm(0,4); return where;
    }
    size_t placeholder() { hex("e9"); size_t where=static_cast<size_t>(cursor); imm(0,4); return where; }
    void bind(size_t where) {
        int64_t delta=static_cast<int64_t>(cursor)-static_cast<int64_t>(where+4);
        uint32_t bits=static_cast<uint32_t>(delta);
        for (unsigned j=0;j<4;++j) bytes.at(where-origin+j)=static_cast<uint8_t>(bits>>(8*j));
    }
    void root(uint64_t entry,uint64_t continuation) {
        hex("4d8da710300000 4d897424f0 4c8d1d"); relative(continuation);
        hex("4d895c24f8 48bb"); imm(UINT64_C(100000000000),8); jump(entry);
    }
    std::vector<uint8_t> take() { return std::move(bytes); }
};
inline uint64_t entry_rva(const Program& p,const std::vector<TargetMapRow>& rows,size_t ordinal) {
    uint64_t word=p.functions.at(ordinal).blocks[0].instructions[0].word;
    auto found=std::find_if(rows.begin(),rows.end(),[&](const TargetMapRow& row) { return row.word==word; });
    if (found==rows.end()) throw std::logic_error("source entry lacks target row");
    return found->start;
}
inline std::vector<uint8_t> fixed_services(const Program& p,const std::vector<TargetMapRow>& rows,uint64_t data_rva,bool files,bool player=false) {
    FixedServices c;
    c.at(0x2000); c.hex("53 55 56 57 4154 4155 4156 4157 4883ec68 4c8d3d"); c.relative(data_rva);
    c.hex("498d8700001100 49894708 4d8daf00200000 b9f5ffffff"); c.os(1); c.hex("49894720");
    if (!files) {
        c.hex("4d8db700000100"); c.root(player?0x2100:entry_rva(p,rows,static_cast<size_t>(p.entry)),0x2f00);
    } else {
        c.hex("4c8d1d"); c.relative(0x1800); c.hex("498dbf00040000 b90c000000"); uint64_t descriptor_loop=c.here();
        c.hex("418b03 4c01f8 48ab 4989c2 418b4304 48ab 498d8200000011 48ab 498b4308 48ab 4983c310 ffc9"); c.jcc(0x85,descriptor_loop);
        c.hex("49c747100c000000 498dbf00002111 b901004204 b001 f3aa"); c.os(3);
        c.hex("4889c6 498dbf00002200 b900800000"); uint64_t command_loop=c.here();
        c.hex("66ad 66ab 6685c0"); c.jcc(0x84,0x2400); c.hex("ffc9"); c.jcc(0x85,command_loop); c.jump(0x2f20);
        c.at(0x2400); c.hex("4d8db700000100 4c89f7 31c9"); uint64_t args_loop=c.here();
        c.hex("31c0 48ab 89c8 48ab ffc1 83f90c"); c.jcc(0x85,args_loop);
        size_t service=0; for (size_t i=0;i<p.functions.size();++i) if (p.functions[i].contract=="WinFilesV1") service=i;
        c.root(entry_rva(p,rows,service),0x2600);
        auto good_bool=[&]() { c.hex("85c0"); c.jcc(0x84,0x2f30); };
        auto good_handle=[&]() { c.hex("4883f8ff"); c.jcc(0x84,0x2f30); c.hex("4889c5"); };
        auto path_p=[&]() { c.hex("498d8f00102100"); };
        auto path_q=[&]() { c.hex("498d9700202100"); };
        c.at(0x2600); c.hex("664183bffe1f210000"); c.jcc(0x85,0x2f20); c.hex("664183bffe2f210000"); c.jcc(0x85,0x2f20); c.hex("498b4500");
        const uint64_t actions[]={0x26c0,0x2700,0x2800,0x2a00,0x2a40,0x2800,0x2c00,0x2b00,0x2aa0,0x2e40};
        for (unsigned action=0;action<10;++action) { c.hex("4883f8"); c.byte(static_cast<uint8_t>(action)); c.jcc(0x84,actions[action]); }
        c.jump(0x2f20); c.at(0x26c0); c.hex("418b4d10"); c.jump(0x2f10);
        c.at(0x2700); path_p(); c.hex("ba00000080 41b801000000 4531c9 48c744242003000000 48c744242800002000 48c744243000000000");
        c.os(4); good_handle(); c.hex("4889e9"); c.os(7); c.hex("83f801"); c.jcc(0x85,0x2f30);
        c.hex("4889e9 498d9700010000"); c.os(6); good_bool();
        c.hex("41f7870001000010040000"); c.jcc(0x85,0x2f30); c.hex("4183bf2801000001"); c.jcc(0x85,0x2f30);
        c.hex("4183bf2001000000"); c.jcc(0x85,0x3160); c.hex("418bb724010000 4881fe00000004"); c.jcc(0x87,0x3160);
        c.hex("493b7510"); c.jcc(0x87,0x3160);
        c.hex("4889e9 498d9700006300 448d4601 4c8d4c2438 48c744242000000000"); c.os(5); good_bool();
        c.hex("39742438"); c.jcc(0x85,0x2f30); c.jump(0x29c0);
        c.at(0x2800); c.hex("498b4510 4883f80c"); c.jcc(0x83,0x2f20);
        c.hex("48c1e005 4d8d9c0700040000 498b7520 498b5d30 4889f2 4801da"); c.jcc(0x82,0x2f20); c.hex("493b5308"); c.jcc(0x87,0x2f20);
        c.hex("4885db"); size_t marks=c.placeholder(0x85);c.hex("49837d0002");c.jcc(0x85,0x2f20);size_t empty_ready=c.placeholder();c.bind(marks);
        c.hex("498b7b10 4885ff"); size_t ready=c.placeholder(0x84); c.hex("4801f7 4889d9 b001 f3ae"); c.jcc(0x85,0x2f20); c.bind(ready);c.bind(empty_ready);
        c.hex("490333 49837d0005"); c.jcc(0x84,0x28e0); path_p();
        c.hex("ba00000040 4531c0 4531c9 48c744242001000000 48c744242880000000 48c744243000000000"); c.os(4); good_handle(); c.jump(0x2900);
        c.at(0x28e0); c.hex("498b6f20"); c.jump(0x2900);
        c.at(0x2900); c.hex("4889e9 4889f2 4989d8 4c8d4c2438 48c744242000000000"); c.os(2); good_bool();
        c.hex("395c2438"); c.jcc(0x85,0x2f30); c.hex("4889de 49837d0005"); c.jcc(0x84,0x2a80);
        c.hex("4889e9"); c.os(8); good_bool(); c.jump(0x29c0);
        c.at(0x29c0); c.hex("4889e9"); c.os(9); good_bool(); c.jump(0x2a80);
        c.at(0x2a00); path_p(); c.hex("31d2"); c.os(10); good_bool(); c.hex("31f6"); c.jump(0x2a80);
        c.at(0x2a40); path_p(); path_q(); c.hex("41b808000000"); c.os(11); good_bool(); c.hex("31f6"); c.jump(0x2a80);
        c.at(0x2a80); c.hex("49c7870000210000000000 4989b708002100"); c.jump(0x2400);
        c.at(0x2aa0); c.hex("498d8f00102100 498d9700000800"); c.os(12); good_handle();
        c.hex("418bb700000800 4889e9"); c.os(15); good_bool(); c.jump(0x2a80);
        c.at(0x2b00); path_p(); c.hex("498d9700080000"); c.os(12); good_handle(); c.hex("31f6"); uint64_t find_loop=c.here();
        c.hex("664183bf2c0800002e"); size_t count1=c.placeholder(0x85); c.hex("664183bf2e08000000"); size_t next1=c.placeholder(0x84);
        c.hex("664183bf2e0800002e"); size_t count2=c.placeholder(0x85); c.hex("664183bf3008000000"); size_t next2=c.placeholder(0x84);
        c.bind(count1); c.bind(count2); c.hex("ffc6 81fe01010000"); c.jcc(0x87,0x3160); c.bind(next1); c.bind(next2);
        c.hex("4889e9 498d9700080000"); c.os(13); c.hex("85c0"); c.jcc(0x85,find_loop); c.os(14); c.hex("83f812"); c.jcc(0x85,0x2f30);
        c.hex("4889e9"); c.os(15); good_bool(); c.jump(0x2a80);
        c.at(0x2c00); c.hex("498b7510 4881fe00004000"); c.jcc(0x87,0x2f20);
        c.hex("498b5520 4881fa00010000"); c.jcc(0x87,0x2f20); c.hex("498b4530 4883f801"); c.jcc(0x87,0x2f20);
        c.hex("418807 4885f6"); c.jcc(0x84,0x2f20); c.hex("498bbf10040000 4889f1 b001 f3ae"); c.jcc(0x85,0x2f20);
        c.hex("48c1e203 4885d2"); c.jcc(0x84,0x2f20); c.hex("498bbf30040000 4889d1 b001 f3ae"); c.jcc(0x85,0x2f20);
        c.hex("4989b708040000 49899728040000 31c0 49898710040000 49898730040000 49c747100a000000 41c6472801");
        c.hex("498dbf0000a515 b90000020c f3aa 4d8db700000100 4c89f7 498db700040000 4531c9");
        uint64_t pure_args=c.here(); c.hex("31c0 48ab 4c89c8 48ab 488b4608 4183f901"); size_t words1=c.placeholder(0x84);
        c.hex("4183f902"); size_t words2=c.placeholder(0x84); c.hex("4183f904"); size_t byte_count=c.placeholder(0x85);
        c.bind(words1); c.bind(words2); c.hex("48c1e803"); c.bind(byte_count);
        c.hex("48ab 31c0 48ab 4883c620 41ffc1 4183f90a"); c.jcc(0x85,pure_args);
        c.root(entry_rva(p,rows,static_cast<size_t>(p.entry)),0x2e00);
        c.at(0x2e00); c.hex("31c0"); c.jump(0x3100);
        c.at(0x2e40); path_p(); c.hex("498d9700080000"); c.os(12); c.hex("4883f8ff"); c.jcc(0x84,0x2e80);
        c.hex("4889c1 418bb700080000"); c.os(15); good_bool(); c.jump(0x2a80);
        c.at(0x2e80); c.os(14); c.hex("83f802"); c.jcc(0x85,0x2f30); c.hex("beffffffff"); c.jump(0x2a80);
    }
    if (!files) {
        c.at(0x2f00);
        if (!p.functions[static_cast<size_t>(p.entry)].outputs.empty()) c.hex("418b4d00"); else c.hex("31c9");
        c.jump(0x2f10);
    }
    c.at(0x2f10); c.os(0);
    if (files) { c.at(0x2f20); c.hex("b9"); c.imm(2,4); c.jump(0x2f10); c.at(0x2f30); c.hex("b9"); c.imm(6,4); c.jump(0x2f10); }
    for (unsigned f=1;f<=12;++f) { c.at(0x3000+16*f); c.hex("b8"); c.imm(f,4); c.jump(0x3100); }
    c.at(0x3100);
    if (!files) { c.hex("b905000000"); c.jump(0x2f10); }
    else {
        c.hex("41807f2800"); c.jcc(0x84,0x3160); c.hex("41894730 41803f00"); c.jcc(0x85,0x3200); c.jump(0x3180);
        c.at(0x3160); c.hex("b905000000"); c.jump(0x2f10);
        c.at(0x3180); c.hex("41837f3000"); c.jcc(0x85,0x3160);
        c.hex("41c60700 41c6472800 49c747100c000000 498dbf00002100");
        for (unsigned i=0;i<3;++i) { c.hex("498b45"); c.byte(static_cast<uint8_t>(16*i)); c.hex("48ab"); }
        c.hex("48b8"); c.imm(UINT64_C(100000000000),8); c.hex("4829d8 48ab"); c.jump(0x2400);
        c.at(0x3200); c.hex("458b4718 4b8dbc0700001100 48ba"); c.imm(UINT64_C(0xff00000000000000),8);
        c.hex("4809d0 48ab 48b8"); c.imm(UINT64_C(100000000000),8); c.hex("4829d8 48ab 41837f3000"); size_t fault_path=c.placeholder(0x85);
        c.hex("48c7c0ffffffff 48ab b803000000 48ab");
        for (unsigned i=0;i<3;++i) {
            c.hex("b8"); c.imm(i?6:3,4); c.hex("48ab 498b45"); c.byte(static_cast<uint8_t>(16*i)); c.hex("48ab 31c0 48ab");
        }
        c.hex("4183c068"); size_t flush=c.placeholder(); c.bind(fault_path); c.hex("89e8 48ab 31c0 48ab 4183c020"); c.bind(flush);
        c.hex("45894718 b9ff000000"); c.call(0x4000); c.jump(0x3180);
    }
    c.at(0x4000); c.hex("4883ec38 458b4718 4f8d8c0700001100 81f9ff000000"); size_t direct_flush=c.placeholder(0x84);
    c.hex("89ca 89e8 48c1e138 4809c8 498901 4183c008 83fa03"); size_t publish=c.placeholder(0x82);
    for (unsigned i=0;i<5;++i) { c.hex("498b47"); c.byte(static_cast<uint8_t>(64+8*i)); c.hex("498941"); c.byte(static_cast<uint8_t>(8+8*i)); }
    c.hex("4183c028"); c.bind(publish); c.hex("45894718 4181f800ff0f00"); size_t done=c.placeholder(0x82);
    c.bind(direct_flush); c.hex("498b4f20 498d9700001100 4c8d4c2430 48c744242000000000"); c.os(2);
    c.hex("85c0"); size_t failed1=c.placeholder(0x84); c.hex("8b442430 413b4718"); size_t failed2=c.placeholder(0x85);
    c.hex("41c7471800000000"); c.bind(done); c.hex("4883c438 c3"); c.bind(failed1); c.bind(failed2); c.hex("b906000000"); c.os(0);
    return c.take();
}
inline void verify_target_bytes(const Program& p,const std::vector<uint8_t>& image,const std::vector<uint8_t>& map,const std::vector<uint8_t>& origins) {
    check_origins(p,origins);
    require_field(image,0,2,0x5a4d); require_field(image,60,4,128); require_field(image,128,4,0x4550);
    require_field(image,132,2,0x8664); require_field(image,134,2,3); require_field(image,136,4,0);
    require_field(image,148,2,240); require_field(image,152,2,0x20b); require_field(image,168,4,0x2000);
    require_field(image,176,8,UINT64_C(0x140000000)); require_field(image,184,4,4096); require_field(image,188,4,4096); require_field(image,212,4,4096);
    require_field(image,392,8,UINT64_C(0x000061746164722e));
    require_field(image,404,4,4096); require_field(image,408,4,4096); require_field(image,412,4,4096);
    require_field(image,432,8,UINT64_C(0x000000747865742e)); require_field(image,444,4,8192); require_field(image,452,4,8192);
    require_field(image,472,8,UINT64_C(0x000000617461642e)); require_field(image,488,4,0);
    uint64_t text_length=field(image,440,4), text_raw=field(image,448,4);
    if (text_length<0x3000 || text_raw!=(text_length+4095)/4096*4096 || text_raw>image.size() || image.size()!=8192+text_raw)
        reject(0,440,"invalid complete PE text extent");
    require_field(image,484,4,8192+text_raw);
    auto expected=TargetBody(p).derive();
    if (text_length!=0x3000+expected.first.size()) reject(0,440,"PE body extent differs from independent source layout");
    auto prefix=container_prefix(0x5000+expected.first.size(),file_service(p));
    compare_bytes(std::vector<uint8_t>(image.begin(),image.begin()+8192),prefix.data(),prefix.size(),"complete PE headers/imports/relocations/unwind and fixed data");
    std::vector<uint8_t> body(image.begin()+0x5000,image.begin()+0x5000+expected.first.size());
    compare_bytes(body,expected.first.data(),expected.first.size(),"all native source sites including cold code");
    std::vector<uint8_t> expected_map;
    for (auto row:expected.second) {
        append64(expected_map,row.word); append64(expected_map,row.part); append64(expected_map,row.begin); append64(expected_map,row.end);
        append64(expected_map,row.opcode); append64(expected_map,row.start); append64(expected_map,row.limit); append64(expected_map,row.false_arm);
    }
    compare_bytes(map,expected_map.data(),expected_map.size(),"native source map");
    for (size_t i=static_cast<size_t>(8192+text_length);i<image.size();++i)
        if (image[i]) reject(0,i,"nonzero target text padding");
    auto services=fixed_services(p,expected.second,8192+text_raw,file_service(p));
    compare_bytes(std::vector<uint8_t>(image.begin()+0x2000,image.begin()+0x5000),services.data(),services.size(),"all startup, fixed services, faults, trace writer and slack");
}
inline void verify_target(const Program& p,const fs::path& executable,const fs::path& map_file,const fs::path& origins_file) {
    auto image=read_file(executable,67108864), map=read_file(map_file,16777216), origins=read_file(origins_file,4194304);
    verify_target_bytes(p,image,map,origins);
}
inline const std::array<const char*,7>& recovery_product_names(){static const std::array<const char*,7> names={"linked.trame","code.words","sites.tsv","origins.bin","map.bin","program.exe","build.bin"};return names;}
using RecoveryProductViews=std::array<std::pair<const uint8_t*,uint64_t>,7>;
inline void verify_written_recovery(const fs::path& directory,const RecoveryProductViews& expected){
    plain_directory(directory);std::set<std::string> missing;for(auto name:recovery_product_names())missing.insert(name);
    for(auto& entry:fs::directory_iterator(directory))if(!missing.erase(entry.path().filename().u8string()))throw Error("invalid-output",0,0,"written recovery folder contains a surplus or differently named member");
    if(!missing.empty())throw Error("invalid-output",0,0,"written recovery folder is missing a required member");
    for(size_t j=0;j<expected.size();++j){auto bytes=read_file(directory/recovery_product_names()[j],67108864);compare_bytes(bytes,expected[j].first,static_cast<size_t>(expected[j].second),std::string("written recovery ")+recovery_product_names()[j]);}
}
inline uint64_t reproduce(const Program& p,const fs::path& out) {
    EventSink no_events; BuildRun build=execute_build(p,no_events);
    auto lengths=successful_lengths(p,build); check_build_core(p,build,lengths);
    auto product=[&](size_t index) {
        const auto& region=build.machine->regions[index+3];
        return std::vector<uint8_t>(region.bytes.begin(),region.bytes.begin()+static_cast<size_t>(lengths[index]));
    };
    verify_target_bytes(p,product(5),product(4),product(3));
    fresh_directory(out);
    RecoveryProductViews written;
    for (size_t i=0;i<6;++i){auto data=build.machine->regions[3+i].bytes.data();write_file(out/recovery_product_names()[i],data,lengths[i]);written[i]={data,lengths[i]};}
    write_file(out/"build.bin",build.machine->regions[9].bytes.data(),56);
    written[6]={build.machine->regions[9].bytes.data(),56};verify_written_recovery(out,written);
    return build.execution.completed;
}
} // namespace recovery
