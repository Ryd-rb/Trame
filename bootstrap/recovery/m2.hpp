#pragma once
#include "finite.hpp"
#include <functional>

namespace recovery {
enum class NativeOp { Imm,Move,Add,Sub,Mul,And,Or,Xor,Left,Right,Extract,Insert,UnsignedLess,Compare,Test,Set,ZeroExtend,Branch,Jump };
struct NativeInstruction {
    NativeOp op=NativeOp::Imm;
    unsigned destination=0,first=0,second=UINT32_MAX,width=64,condition=0;
    uint64_t immediate=0,start=0,end=0,target=0;
    bool flags=false,direct=false,byte_write=false;
};
struct NativeProgram { std::string profile; std::vector<NativeInstruction> code; uint64_t bytes=0; };
inline uint64_t low_mask(unsigned width) { return width==64?UINT64_MAX:(uint64_t(1)<<width)-1; }
inline uint64_t sign_bits(uint64_t value,unsigned width) { return value&(uint64_t(1)<<(width-1))?value|~low_mask(width):value; }
inline int64_t signed_small(uint64_t bits,unsigned width) { return bits&(uint64_t(1)<<(width-1))?static_cast<int64_t>(bits)-(INT64_C(1)<<width):static_cast<int64_t>(bits); }
inline bool native_write_allowed(const std::string& profile,unsigned reg) {
    if (profile=="rv64i/1") return reg==0 || (reg>=5 && reg<=7) || (reg>=10 && reg<=17) || reg>=28;
    if (profile=="x86-64/1") return reg<=2 || reg==6 || reg==7 || (reg>=8 && reg<=11);
    return reg<=15 || reg==31;
}
inline void finish_native(NativeProgram& p) {
    std::map<uint64_t,size_t> boundaries; boundaries.emplace(p.bytes,p.code.size());
    for (size_t j=0;j<p.code.size();++j) {
        const auto& i=p.code[j]; boundaries.emplace(i.start,j);
        if (i.op!=NativeOp::Compare && i.op!=NativeOp::Test && i.op!=NativeOp::Branch && i.op!=NativeOp::Jump && !native_write_allowed(p.profile,i.destination))
            reject(0,i.start,"native instruction clobbers a protected register");
    }
    for (auto& i:p.code) if (i.op==NativeOp::Branch || i.op==NativeOp::Jump) {
        auto found=boundaries.find(i.target);
        if (i.target<=i.start || found==boundaries.end()) reject(0,i.start,"native branch is not forward to a complete instruction or end");
        i.target=found->second;
    }
}
inline NativeProgram decode_rv64(const std::vector<uint8_t>& bytes) {
    if (bytes.empty() || bytes.size()%4 || bytes.size()>1048576) reject(0,0,"RV64I region must be bounded and word aligned");
    NativeProgram p; p.profile="rv64i/1"; p.bytes=bytes.size();
    for (size_t at=0;at<bytes.size();at+=4) {
        uint32_t word=static_cast<uint32_t>(uint32_t(bytes[at])|(uint32_t(bytes[at+1])<<8)|(uint32_t(bytes[at+2])<<16)|(uint32_t(bytes[at+3])<<24));
        unsigned op=word&127,rd=(word>>7)&31,f3=(word>>12)&7,rs1=(word>>15)&31,rs2=(word>>20)&31,f7=word>>25;
        NativeInstruction i; i.start=at;i.end=at+4;i.destination=rd;i.first=rs1;i.width=64;
        if (op==0x37) { i.op=NativeOp::Imm; i.immediate=sign_bits(word&0xfffff000u,32); }
        else if (op==0x13) {
            i.immediate=sign_bits(word>>20,12);
            if (f3==0) i.op=NativeOp::Add;
            else if (f3==3) i.op=NativeOp::UnsignedLess;
            else if (f3==4) i.op=NativeOp::Xor;
            else if (f3==6) i.op=NativeOp::Or;
            else if (f3==7) i.op=NativeOp::And;
            else if ((f3==1 || f3==5) && (word>>26)==0) { i.op=f3==1?NativeOp::Left:NativeOp::Right;i.immediate=(word>>20)&63; }
            else reject(0,at,"RV64I immediate form outside admitted scalar subset");
        } else if (op==0x33) {
            i.second=rs2;
            if (!f7 && f3==0) i.op=NativeOp::Add;
            else if (f7==0x20 && f3==0) i.op=NativeOp::Sub;
            else if (!f7 && f3==1) i.op=NativeOp::Left;
            else if (!f7 && f3==3) i.op=NativeOp::UnsignedLess;
            else if (!f7 && f3==4) i.op=NativeOp::Xor;
            else if (!f7 && f3==5) i.op=NativeOp::Right;
            else if (!f7 && f3==6) i.op=NativeOp::Or;
            else if (!f7 && f3==7) i.op=NativeOp::And;
            else reject(0,at,"RV64I register form, extension or trap outside admitted subset");
        } else if (op==0x63) {
            i.op=NativeOp::Branch;i.direct=true;i.first=rs1;i.second=rs2;
            if (f3==0) i.condition=0;else if(f3==1)i.condition=1;else if(f3==6)i.condition=2;else if(f3==7)i.condition=3;else if(f3==4)i.condition=6;else if(f3==5)i.condition=7;else reject(0,at,"reserved RV64I branch");
            uint64_t offset=((word>>31)<<12)|(((word>>7)&1)<<11)|(((word>>25)&63)<<5)|(((word>>8)&15)<<1);
            int64_t target=static_cast<int64_t>(at)+signed_small(offset,13);
            if (target<0 || target%4) reject(0,at,"misaligned RV64I branch");i.target=static_cast<uint64_t>(target);
        } else if (op==0x6f && !rd) {
            i.op=NativeOp::Jump;uint64_t offset=((word>>31)<<20)|(((word>>12)&255)<<12)|(((word>>20)&1)<<11)|(((word>>21)&1023)<<1);
            int64_t target=static_cast<int64_t>(at)+signed_small(offset,21);if(target<0 || target%4)reject(0,at,"misaligned RV64I jump");i.target=static_cast<uint64_t>(target);
        } else reject(0,at,"RV64I unknown, memory, indirect, system or extension instruction");
        p.code.push_back(i);
    }
    finish_native(p);return p;
}
inline NativeProgram decode_x64_region(const std::vector<uint8_t>& bytes) {
    if (bytes.empty() || bytes.size()>1048576) reject(0,0,"x86-64 region outside bound");
    NativeProgram p;p.profile="x86-64/1";p.bytes=bytes.size();size_t cursor=0;
    auto byte=[&]() { if(cursor==bytes.size())reject(0,cursor,"truncated x86 instruction");return bytes[cursor++]; };
    auto unsigned32=[&]() { uint32_t v=0;for(unsigned j=0;j<4;++j)v|=uint32_t(byte())<<(8*j);return v; };
    auto condition=[](unsigned cc,uint64_t at) {
        switch(cc) {case 4:return 0u;case 5:return 1u;case 2:return 2u;case 3:return 3u;case 7:return 4u;case 6:return 5u;case 12:return 6u;case 13:return 7u;case 15:return 8u;case 14:return 9u;default:reject(0,at,"x86 condition outside admitted integer subset");}
    };
    while(cursor<bytes.size()) {
        NativeInstruction i;i.start=cursor;i.width=32;i.flags=false;uint8_t first=byte(),rex=0;
        if (first>=0x40 && first<=0x4f) {rex=first;if(rex&2)reject(0,i.start,"x86 index prefix outside register subset");i.width=(rex&8)?64:32;first=byte();}
        auto modrm=[&](unsigned& reg,unsigned& rm) {
            uint8_t m=byte();if((m>>6)!=3)reject(0,i.start,"x86 data memory operand is forbidden");reg=((m>>3)&7)+((rex&4)?8:0);rm=(m&7)+((rex&1)?8:0);
        };
        if (first>=0xb8 && first<=0xbf) { if(rex&4)reject(0,i.start,"unused x86 REX.R");i.op=NativeOp::Imm;i.destination=(first-0xb8)+((rex&1)?8:0);i.immediate=unsigned32();if(i.width==64)i.immediate|=uint64_t(unsigned32())<<32; }
        else if (first==0xe9 || first==0xeb || (first>=0x70 && first<=0x7f)) {
            if(rex)reject(0,i.start,"prefix on native transfer");int64_t displacement=first==0xe9?signed_small(unsigned32(),32):signed_small(byte(),8);
            int64_t target=static_cast<int64_t>(cursor)+displacement;if(target<0)reject(0,i.start,"negative x86 destination");i.target=static_cast<uint64_t>(target);
            if(first==0xe9 || first==0xeb)i.op=NativeOp::Jump;else{i.op=NativeOp::Branch;i.condition=condition(first&15,i.start);}
        } else if (first==0x0f) {
            uint8_t second=byte();unsigned r=0,m=0;
            if(second>=0x80 && second<=0x8f) {
                if(rex)reject(0,i.start,"prefix on native conditional transfer");int64_t displacement=signed_small(unsigned32(),32),target=static_cast<int64_t>(cursor)+displacement;
                if(target<0)reject(0,i.start,"negative x86 destination");i.op=NativeOp::Branch;i.condition=condition(second&15,i.start);i.target=static_cast<uint64_t>(target);
            } else if(second>=0x90 && second<=0x9f) {
                modrm(r,m);if(r!=0)reject(0,i.start,"noncanonical x86 SETcc ModRM extension");if(!rex && (m&7)>=4)reject(0,i.start,"high-byte registers are outside native subset");
                i.op=NativeOp::Set;i.destination=m;i.width=8;i.byte_write=true;i.condition=condition(second&15,i.start);
            } else if(second==0xb6 || second==0xb7) {
                modrm(r,m);if(second==0xb6 && !rex && (m&7)>=4)reject(0,i.start,"high-byte MOVZX outside subset");i.op=NativeOp::ZeroExtend;i.destination=r;i.first=m;
                i.immediate=second==0xb6?8:16;
            } else if(second==0xaf) {
                modrm(r,m);i.op=NativeOp::Mul;i.destination=r;i.first=r;i.second=m;i.flags=true;
            } else reject(0,i.start,"x86 two-byte opcode outside admitted subset");
        } else if (first==0x81 || first==0x83 || first==0xc1 || first==0xd1) {
            unsigned extension=0,rm=0;modrm(extension,rm);if(rex&4)reject(0,i.start,"REX.R is not an opcode extension");
            i.destination=rm;i.first=rm;i.flags=true;
            if(first==0xc1 || first==0xd1) {
                i.immediate=first==0xc1?byte():1;
                if(extension==4)i.op=NativeOp::Left;else if(extension==5)i.op=NativeOp::Right;else reject(0,i.start,"x86 shift outside logical subset");
            } else {
                i.immediate=first==0x81?sign_bits(unsigned32(),32):sign_bits(byte(),8);
                if(extension==0)i.op=NativeOp::Add;else if(extension==1)i.op=NativeOp::Or;else if(extension==4)i.op=NativeOp::And;else if(extension==5)i.op=NativeOp::Sub;else if(extension==6)i.op=NativeOp::Xor;else if(extension==7)i.op=NativeOp::Compare;else reject(0,i.start,"x86 immediate opcode extension outside subset");
            }
        } else if (first==0x05 || first==0x0d || first==0x25 || first==0x2d || first==0x35 || first==0x3d) {
            if(rex&7)reject(0,i.start,"register-extension prefix on accumulator immediate");i.destination=0;i.first=0;i.immediate=sign_bits(unsigned32(),32);i.flags=true;
            i.op=first==5?NativeOp::Add:first==0x0d?NativeOp::Or:first==0x25?NativeOp::And:first==0x2d?NativeOp::Sub:first==0x35?NativeOp::Xor:NativeOp::Compare;
        } else {
            unsigned r=0,m=0;modrm(r,m);i.destination=m;i.first=m;i.second=r;i.flags=true;
            bool reverse=(first&2)!=0;
            switch(first) {
                case 0x89:case 0x8b:i.op=NativeOp::Move;i.flags=false;break;
                case 0x01:case 0x03:i.op=NativeOp::Add;break;case 0x29:case 0x2b:i.op=NativeOp::Sub;break;
                case 0x21:case 0x23:i.op=NativeOp::And;break;case 0x09:case 0x0b:i.op=NativeOp::Or;break;
                case 0x31:case 0x33:i.op=NativeOp::Xor;break;case 0x39:case 0x3b:i.op=NativeOp::Compare;break;
                case 0x85:i.op=NativeOp::Test;reverse=false;break;default:reject(0,i.start,"x86 unknown, trap, data memory or excluded instruction");
            }
            if(reverse){i.destination=r;i.first=r;i.second=m;}
            if(i.op==NativeOp::Move){i.first=i.second;i.second=UINT32_MAX;}
        }
        i.end=cursor;p.code.push_back(i);
    }
    finish_native(p);return p;
}
inline uint64_t arm_mask(unsigned rotation,unsigned length) {
    unsigned encoded=(~length)&63,level=0;for(unsigned bit=0;bit<6;++bit)if(encoded&(1u<<bit))level=bit;
    if(!level)reject(0,0,"AArch64 invalid logical immediate");unsigned size=1u<<level,levels=size-1,s=length&levels,r=rotation&levels;
    if(s==levels)reject(0,0,"AArch64 reserved logical immediate");uint64_t element=(uint64_t(1)<<(s+1))-1;
    if(r)element=((element>>r)|(element<<(size-r)))&low_mask(size);
    uint64_t value=0;for(unsigned at=0;at<32;at+=size)value|=element<<at;return value;
}
inline unsigned arm_condition(unsigned encoded,uint64_t at) {
    switch(encoded){case 0:return 0;case 1:return 1;case 2:return 3;case 3:return 2;case 8:return 4;case 9:return 5;case 10:return 7;case 11:return 6;case 12:return 8;case 13:return 9;default:reject(0,at,"AArch64 condition outside admitted comparison subset");}
}
inline NativeProgram decode_arm64(const std::vector<uint8_t>& bytes) {
    if(bytes.empty() || bytes.size()%4 || bytes.size()>1048576)reject(0,0,"AArch64 region must be bounded and word aligned");
    NativeProgram p;p.profile="aarch64/1";p.bytes=bytes.size();
    for(size_t at=0;at<bytes.size();at+=4){
        uint32_t w=uint32_t(bytes[at])|(uint32_t(bytes[at+1])<<8)|(uint32_t(bytes[at+2])<<16)|(uint32_t(bytes[at+3])<<24);
        NativeInstruction i;i.width=32;i.start=at;i.end=at+4;i.destination=w&31;i.first=(w>>5)&31;
        if((w&0xff800000)==0x52800000){i.op=NativeOp::Imm;i.immediate=uint64_t((w>>5)&65535)<<(((w>>21)&1)*16);}
        else if((w&0x7c000000)==0x14000000 && !(w&0x80000000)){i.op=NativeOp::Jump;int64_t target=static_cast<int64_t>(at)+signed_small(w&0x3ffffff,26)*4;if(target<0)reject(0,at,"negative AArch64 branch");i.target=static_cast<uint64_t>(target);}
        else if((w&0xff000010)==0x54000000){i.op=NativeOp::Branch;i.condition=arm_condition(w&15,at);int64_t target=static_cast<int64_t>(at)+signed_small((w>>5)&0x7ffff,19)*4;if(target<0)reject(0,at,"negative AArch64 condition destination");i.target=static_cast<uint64_t>(target);}
        else if((w&0x7e000000)==0x34000000 && !(w&0x80000000)){i.op=NativeOp::Branch;i.direct=true;i.first=w&31;i.condition=(w>>24)&1;int64_t target=static_cast<int64_t>(at)+signed_small((w>>5)&0x7ffff,19)*4;if(target<0)reject(0,at,"negative AArch64 CBZ destination");i.target=static_cast<uint64_t>(target);}
        else if((w&0x7fe00c00)==0x1a800400 && ((w>>16)&31)==31 && i.first==31 && !(w&0x80000000)){
            i.op=NativeOp::Set;i.condition=arm_condition(((w>>12)&15)^1,at);
        }else if((w&0xffe08000)==0x1b000000 && ((w>>10)&31)==31){i.op=NativeOp::Mul;i.second=(w>>16)&31;}
        else if((w&0xffc00000)==0x53000000 || (w&0xffc00000)==0xd3400000){i.width=(w&0x80000000)?64:32;unsigned r=(w>>16)&63,s=(w>>10)&63;if(r>=i.width || s>=i.width)reject(0,at,"AArch64 UBFM field outside width");i.op=NativeOp::Extract;i.immediate=r|(s<<8);}
        else if((w&0xffc00000)==0xb3400000){unsigned r=(w>>16)&63,s=(w>>10)&63;if(s!=15 || r%16)reject(0,at,"AArch64 BFM outside checked16-bit lane replacement");i.width=64;i.op=NativeOp::Insert;i.immediate=(64-r)%64;}
        else if((w&0x1f800000)==0x12000000 && !(w&0x80400000)){
            unsigned op=(w>>29)&3;if(op==3 || i.destination==31)reject(0,at,"AArch64 flag/SP logical immediate outside subset");i.op=op==0?NativeOp::And:op==1?NativeOp::Or:NativeOp::Xor;i.immediate=arm_mask((w>>16)&63,(w>>10)&63);
        }else if((w&0x1f800000)==0x11000000 && !(w&0x80000000)){
            bool subtract=(w&0x40000000)!=0,set=(w&0x20000000)!=0;if(i.first==31 || (i.destination==31 && !set))reject(0,at,"AArch64 stack pointer is forbidden");
            i.op=set && i.destination==31?NativeOp::Compare:subtract?NativeOp::Sub:NativeOp::Add;if(set && !subtract && i.destination==31)reject(0,at,"AArch64 CMN outside subset");i.flags=set;i.immediate=uint64_t((w>>10)&4095)<<((w&0x00400000)?12:0);
        }else if((w&0x1f200000)==0x0b000000 && !(w&0x80000000)){
            if((w&0x00c0fc00)!=0)reject(0,at,"AArch64 shifted arithmetic outside baseline");bool subtract=(w&0x40000000)!=0,set=(w&0x20000000)!=0;i.second=(w>>16)&31;i.flags=set;
            if(set && i.destination==31){if(!subtract)reject(0,at,"AArch64 CMN outside subset");i.op=NativeOp::Compare;}else i.op=subtract?NativeOp::Sub:NativeOp::Add;
        }else if((w&0x1f200000)==0x0a000000 && !(w&0x80000000)){
            if((w&0x00c0fc00)!=0)reject(0,at,"AArch64 shifted/inverted logical form outside baseline");unsigned op=(w>>29)&3;i.second=(w>>16)&31;
            if(op==3)reject(0,at,"AArch64 ANDS outside baseline");i.op=op==0?NativeOp::And:op==1?NativeOp::Or:NativeOp::Xor;
        }else reject(0,at,"AArch64 unknown, memory, trap or excluded instruction");
        p.code.push_back(i);
    }
    finish_native(p);return p;
}
struct NativeFlags { bool z=false,c=false,n=false,o=false;unsigned known=0; };
inline NativeFlags subtract_flags(uint64_t a,uint64_t b,unsigned width) {
    uint64_t mask=low_mask(width),sign=uint64_t(1)<<(width-1),value=(a-b)&mask;
    return {value==0,a<b,(value&sign)!=0,((a^b)&(a^value)&sign)!=0,15};
}
inline bool native_condition(NativeFlags f,unsigned condition,uint64_t at) {
    static constexpr unsigned needed[]={1,1,2,2,3,3,12,12,13,13};
    if(condition>=10 || (f.known&needed[condition])!=needed[condition])reject(0,at,"native branch depends on undefined entry/operation flags");
    switch(condition){case 0:return f.z;case 1:return !f.z;case 2:return f.c;case 3:return !f.c;case 4:return !f.c&&!f.z;case 5:return f.c||f.z;case 6:return f.n!=f.o;case 7:return f.n==f.o;case 8:return !f.z && f.n==f.o;case 9:return f.z || f.n!=f.o;default:throw std::logic_error("native condition");}
}
using NativeObserver=std::function<void(size_t,const std::array<uint64_t,32>&,const std::array<uint64_t,32>&)>;
inline std::array<uint64_t,3> run_native(const NativeProgram& p,uint32_t input,std::vector<uint8_t>& coverage,const NativeObserver& observer={}) {
    std::array<uint64_t,32> registers{},known{};unsigned zero_register=UINT32_MAX,input_register=0;
    std::array<unsigned,3> outputs{};
    if(p.profile=="rv64i/1"){zero_register=0;input_register=10;outputs={10,11,12};}
    else if(p.profile=="x86-64/1"){input_register=7;outputs={0,2,1};}
    else{zero_register=31;outputs={0,1,2};}
    if(zero_register!=UINT32_MAX)known[zero_register]=UINT64_MAX;
    registers[input_register]=input;known[input_register]=UINT64_MAX;NativeFlags flags;size_t pc=0,steps=0;
    auto get=[&](unsigned reg,unsigned width,uint64_t at){uint64_t mask=low_mask(width);if(reg>=32 || (known[reg]&mask)!=mask)throw Error("uninitialized",input,at,"native instruction reads arbitrary scratch bits");return registers[reg]&mask;};
    while(pc<p.code.size()){
        if(++steps>p.code.size())reject(input,pc,"native execution violates acyclic bound");if(observer)observer(pc,registers,known);const auto& i=p.code[pc];coverage[pc]|=1;uint64_t mask=low_mask(i.width),a=0,b=0,value=0;bool write=true;
        if(i.op==NativeOp::Branch || i.op==NativeOp::Jump){
            bool taken=true;if(i.op==NativeOp::Branch){if(i.direct){a=get(i.first,i.width,i.start);b=i.second==UINT32_MAX?i.immediate&mask:get(i.second,i.width,i.start);taken=native_condition(subtract_flags(a,b,i.width),i.condition,i.start);}else taken=native_condition(flags,i.condition,i.start);coverage[pc]|=taken?2:4;}
            pc=taken?static_cast<size_t>(i.target):pc+1;continue;
        }
        if(i.op==NativeOp::Imm)value=i.immediate;
        else if(i.op==NativeOp::Set)value=native_condition(flags,i.condition,i.start);
        else if(i.op==NativeOp::ZeroExtend)value=get(i.first,static_cast<unsigned>(i.immediate),i.start);
        else if(i.op==NativeOp::Move)value=get(i.first,i.width,i.start);
        else {
            bool annihilate=i.second!=UINT32_MAX && i.first==i.second && (i.op==NativeOp::Xor || i.op==NativeOp::Sub || i.op==NativeOp::Compare);
            if(!annihilate){a=get(i.first,i.width,i.start);b=i.second==UINT32_MAX?i.immediate&mask:get(i.second,i.width,i.start);}
            switch(i.op){
                case NativeOp::Add:value=(a+b)&mask;break;case NativeOp::Sub:case NativeOp::Compare:value=(a-b)&mask;break;
                case NativeOp::Mul:value=(a*b)&mask;break;case NativeOp::And:case NativeOp::Test:value=a&b;break;case NativeOp::Or:value=a|b;break;case NativeOp::Xor:value=a^b;break;
                case NativeOp::Left:value=(a<<(b&(i.width-1)))&mask;break;case NativeOp::Right:value=a>>(b&(i.width-1));break;
                case NativeOp::Extract:{unsigned r=static_cast<unsigned>(i.immediate&255),s=static_cast<unsigned>(i.immediate>>8);value=r<=s?(a>>r)&low_mask(s-r+1):(a&low_mask(s+1))<<(i.width-r);break;}
                case NativeOp::Insert:{unsigned shift=static_cast<unsigned>(i.immediate);uint64_t lane=UINT64_C(65535)<<shift;value=(get(i.destination,64,i.start)&~lane)|((a&65535)<<shift);break;}
                case NativeOp::UnsignedLess:value=a<b;break;default:reject(input,i.start,"unmodeled native operation");
            }
            if(i.op==NativeOp::Compare || i.op==NativeOp::Test)write=false;
            if(i.flags || i.op==NativeOp::Compare || i.op==NativeOp::Test){
                if(i.op==NativeOp::Sub || i.op==NativeOp::Compare)flags=subtract_flags(a,b,i.width);
                else if(i.op==NativeOp::Add){uint64_t sign=uint64_t(1)<<(i.width-1);flags={value==0,value<a,(value&sign)!=0,(~(a^b)&(a^value)&sign)!=0,15};}
                else if(i.op==NativeOp::Mul)flags.known=0;
                else if(i.op==NativeOp::Left || i.op==NativeOp::Right){unsigned n=static_cast<unsigned>(b&(i.width-1));if(n){bool carry=i.op==NativeOp::Left?((a>>(i.width-n))&1)!=0:((a>>(n-1))&1)!=0;flags={value==0,carry,(value&(uint64_t(1)<<(i.width-1)))!=0,false,7};if(n==1){flags.o=i.op==NativeOp::Left?(((value>>(i.width-1))&1)!=carry):((a>>(i.width-1))&1)!=0;flags.known=15;}}}
                else flags={value==0,false,(value&(uint64_t(1)<<(i.width-1)))!=0,false,15};
            }
        }
        if(write && i.destination!=zero_register){
            if(i.byte_write){registers[i.destination]=(registers[i.destination]&~UINT64_C(255))|(value&255);known[i.destination]|=255;}
            else{registers[i.destination]=value&mask;known[i.destination]=UINT64_MAX;}
        }
        ++pc;
    }
    if(observer)observer(p.code.size(),registers,known);
    return {get(outputs[0],64,p.bytes),get(outputs[1],64,p.bytes),get(outputs[2],64,p.bytes)};
}
inline NativeProgram decode_native(const std::string& profile,const std::vector<uint8_t>& bytes) {
    if(profile=="rv64i/1")return decode_rv64(bytes);if(profile=="x86-64/1")return decode_x64_region(bytes);if(profile=="aarch64/1")return decode_arm64(bytes);unsupported(0,0,"unknown native finite profile");
}
inline void replay_native(const UProgram& original,const NativeProgram& target) {
    um16_coverage(original);std::vector<uint8_t> coverage(target.code.size(),0);
    for(uint32_t input=0;input<65536;++input){UState source;source.registers[0]=static_cast<uint16_t>(input);while(!source.ended)um16_step(original,source);auto actual=run_native(target,input,coverage);
        for(unsigned j=0;j<3;++j)if(actual[j]!=source.outputs[j])throw Error("divergence",input,target.bytes,"native terminal value differs from original source, with no implicit narrowing");
    }
    for(size_t pc=0;pc<target.code.size();++pc)if(!coverage[pc] || (target.code[pc].op==NativeOp::Branch && coverage[pc]!=7))reject(0,target.code[pc].start,"native instruction or branch outcome lacks a concrete witness");
}
inline void verify_m2(const std::string& profile,const fs::path& source,const fs::path& code) {
    auto p=um16_source(as_text(read_file(source,4194304)));auto target=decode_native(profile,read_file(code,1048576));replay_native(p,target);
}
} // namespace recovery
