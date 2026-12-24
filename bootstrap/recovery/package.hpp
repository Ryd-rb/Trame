#pragma once
#include "target.hpp"
#include "m2.hpp"

namespace recovery {
inline std::string atom(const std::string& value) {
    bool bare=!value.empty() && initial(static_cast<unsigned char>(value[0]));
    for(unsigned char c:value)bare=bare && continued(c);
    if(bare)return value;
    std::string result="'";for(unsigned char c:value){if(c=='\\' || c=='\'')result+='\\';if(c<32 || c>=127)reject(0,0,"package identity must be ASCII");result+=static_cast<char>(c);}return result+"'";
}
inline std::vector<uint64_t> word_file(const std::vector<uint8_t>& bytes) {
    if(bytes.size()%8)reject(0,bytes.size(),"binary evidence is not complete u64 words");std::vector<uint64_t> result;
    for(size_t j=0;j<bytes.size();j+=8)result.push_back(read64(bytes.data()+j));return result;
}
struct Ledger { std::vector<uint64_t> words,paths; };
inline Ledger ledger(const UProgram& p) {
    Ledger result;result.words.assign(136,0);result.words[0]=p.code.size();std::fill(result.words.begin()+8,result.words.end(),65536);
    result.words[4]=p.code.size()==64?UINT64_MAX:(uint64_t(1)<<p.code.size())-1;
    for(size_t pc=0;pc<p.code.size();++pc)if(p.code[pc].op==16)result.words[3]|=uint64_t(1)<<pc;
    for(uint32_t input=0;input<65536;++input){UState s;s.registers[0]=static_cast<uint16_t>(input);uint64_t visited=0,zeroes=0;
        while(!s.ended){size_t pc=static_cast<size_t>(s.pc);uint64_t bit=uint64_t(1)<<pc;visited|=bit;bool zero=p.code[pc].op==16 && !s.registers[p.code[pc].a];
            if(zero){zeroes|=bit;result.words[6]|=bit;result.words[72+pc]=std::min(result.words[72+pc],uint64_t(input));}
            else{result.words[5]|=bit;result.words[8+pc]=std::min(result.words[8+pc],uint64_t(input));}um16_step(p,s);
        }
        result.words[1]+=s.ticks;result.words[2]=std::max(result.words[2],s.ticks);result.paths.push_back(visited);result.paths.push_back(zeroes);
    }
    if(result.words[5]!=result.words[4] || result.words[6]!=result.words[3])reject(0,0,"incomplete finite source instruction/arm coverage");return result;
}
inline std::vector<uint16_t> live_in(const UProgram& p) {
    std::vector<uint16_t> live(p.code.size()+1,0);
    for(size_t pc=p.code.size();pc-->0;){auto i=p.code[pc];uint16_t out=live[pc+1];
        if(i.op==18)live[pc]=static_cast<uint16_t>((1u<<i.a)|(1u<<i.b)|(1u<<i.c));
        else if(i.op==17)live[pc]=live[i.immediate()];
        else if(i.op==16)live[pc]=static_cast<uint16_t>(out|live[i.immediate()]|(1u<<i.a));
        else if(out&(1u<<i.a)){uint16_t used=i.op==1?0:static_cast<uint16_t>(1u<<i.b);if(i.op>=3 && i.op<=13 && i.op!=10 && i.op!=11)used|=static_cast<uint16_t>(1u<<i.c);live[pc]=static_cast<uint16_t>((out&~(1u<<i.a))|used);}else live[pc]=out;
    }return live;
}
inline uint64_t peak_live(const UProgram& p) {uint64_t peak=0;for(auto set:live_in(p)){unsigned count=0;while(set){set=static_cast<uint16_t>(set&(set-1));++count;}peak=std::max(peak,uint64_t(count));}return peak;}
inline void equivalent_post(const UProgram& source,const UProgram& post,const std::string& context="post") {
    for(uint32_t input=0;input<65536;++input){UState a,b;a.registers[0]=b.registers[0]=static_cast<uint16_t>(input);while(!a.ended)um16_step(source,a);while(!b.ended)um16_step(post,b);
        // The original path, including its return, defines logical time.
        // Post steps are a separate cost: even a slower unselected proposal
        // must be checked, and an aggregate winner may cost more at one input.
        for(size_t component=0;component<3;++component)if(a.outputs[component]!=b.outputs[component])throw Error("divergence",input,0,context+" changes source exit at original logical tick "+std::to_string(a.ticks)+", component "+std::to_string(component)+", expected "+std::to_string(a.outputs[component])+", supplied "+std::to_string(b.outputs[component]));}
}
struct Span {uint64_t owner,begin,end;};
inline std::vector<Span> spans(const std::vector<uint8_t>& bytes,uint64_t extent,size_t rows) {
    auto words=word_file(bytes);if(words.empty() || words.size()%3)reject(0,0,"map requires positive contiguous triples");std::vector<Span> result;uint64_t cursor=0,last=UINT64_MAX;
    for(size_t j=0;j<words.size();j+=3){Span s{words[j],words[j+1],words[j+2]};if(s.owner!=64 && s.owner>=rows)reject(0,j*8,"map owner outside source");if(s.begin!=cursor || s.end<=s.begin || s.end>extent || s.owner==last)reject(0,j*8,"map has a gap, overlap, empty or nonmaximal span");result.push_back(s);cursor=s.end;last=s.owner;}
    if(cursor!=extent)reject(0,cursor,"map does not consume full target");return result;
}
inline void packed_map_replay(const UProgram& post,const NativeProgram& native,const std::vector<Span>& map) {
    if(map.size()!=post.code.size()+1 || map[0].owner!=64 || native.code.size()<4 || map[0].end!=native.code[3].end)unsupported(0,0,"native map is not the complete packed source-cut mapping");
    std::vector<size_t> by_instruction(native.code.size());size_t current=0;
    for(size_t j=0;j<native.code.size();++j){while(native.code[j].start>=map[current].end)++current;if(native.code[j].end>map[current].end)reject(0,native.code[j].start,"map boundary splits native instruction");by_instruction[j]=current;}
    for(size_t j=1;j<map.size();++j)if(map[j].owner!=j-1)reject(0,map[j].begin,"packed map source rows are not complete declaration order");
    std::vector<uint8_t> hits(native.code.size(),0);
    for(uint32_t input=0;input<65536;++input){UState state;state.registers[0]=static_cast<uint16_t>(input);size_t last=SIZE_MAX;
        auto observer=[&](size_t pc,const std::array<uint64_t,32>& r,const std::array<uint64_t,32>& known){if(pc==native.code.size()){if(!state.ended)throw Error("divergence",input,native.bytes,"native exits before mapped source return");return;}size_t index=by_instruction[pc];if(index==last || !index)return;last=index;uint64_t owner=map[index].owner;if(state.ended || state.pc!=owner)throw Error("divergence",input,native.code[pc].start,"native mapped path differs from source");
            unsigned base=native.profile=="rv64i/1"?13:native.profile=="x86-64/1"?8:3;
            for(unsigned cell=0;cell<16;++cell){unsigned bank=base+cell/4,shift=(cell%4)*16;if(known[bank]!=UINT64_MAX || ((r[bank]>>shift)&65535)!=state.registers[cell])throw Error("divergence",input,native.code[pc].start,"packed native source-cut cell differs");}um16_step(post,state);
        };
        auto output=run_native(native,input,hits,observer);for(unsigned j=0;j<3;++j)if(output[j]!=state.outputs[j])throw Error("divergence",input,native.bytes,"packed return differs");
    }
    for(size_t j=0;j<hits.size();++j)if(!hits[j] || (native.code[j].op==NativeOp::Branch && hits[j]!=7))reject(0,native.code[j].start,"packed native outcome lacks witness");
}
inline bool register_leaf_map(const UProgram& post,const NativeProgram& native,const std::vector<Span>& map) {
    if(native.profile!="x86-64/1" || post.code.back().op!=18)return false;
    for(size_t pc=0;pc+1<post.code.size();++pc)if(post.code[pc].op>=16)return false;
    auto live=live_in(post);bool zero=(live[0]&~1u)!=0;std::vector<uint64_t> owners;if(zero)owners.push_back(64);
    for(size_t pc=0;pc+1<post.code.size();++pc){auto i=post.code[pc];if((live[pc+1]&(1u<<i.a)) && i.op!=2 && !((i.op==10 || i.op==11) && !i.c))owners.push_back(pc);}owners.push_back(post.code.size()-1);
    if(owners.size()!=map.size())return false;for(size_t j=0;j<map.size();++j)if(owners[j]!=map[j].owner)return false;
    std::vector<size_t> by_instruction(native.code.size()),last_instruction(map.size(),SIZE_MAX);size_t span=0;
    for(size_t j=0;j<native.code.size();++j){while(native.code[j].start>=map[span].end)++span;if(native.code[j].end>map[span].end)reject(0,native.code[j].start,"register leaf map splits instruction");by_instruction[j]=span;last_instruction[span]=j;}
    if(zero){if(last_instruction[0]!=0)reject(0,0,"register leaf zero setup must be one instruction");auto i=native.code[0];if(i.destination!=6 || i.width!=32 || !((i.op==NativeOp::Xor && i.first==6 && i.second==6) || (i.op==NativeOp::Imm && !i.immediate)))reject(0,0,"register leaf lacks its declared zero definition");}
    size_t return_begin=last_instruction.back();if(return_begin<2)reject(0,0,"register leaf return lacks three moves");return_begin-=2;if(native.code[return_begin].start!=map.back().begin)reject(0,map.back().begin,"leaf return span must contain exactly three projections");
    for(unsigned j=0;j<3;++j){auto i=native.code[return_begin+j];unsigned reg=j==0?0:j==1?2:1;if(by_instruction[return_begin+j]!=map.size()-1 || i.destination!=reg || i.width!=32 || !(i.op==NativeOp::Move || (i.op==NativeOp::ZeroExtend && i.immediate==16)))reject(0,i.start,"register leaf return must project A,D,C in order");}
    std::vector<uint8_t> hits(native.code.size(),0);
    for(uint32_t input=0;input<65536;++input){UState state;state.registers[0]=static_cast<uint16_t>(input);std::array<unsigned,16> locations;locations.fill(6);locations[0]=7;size_t previous=SIZE_MAX;int pending=-1;unsigned assigned=0;
        auto observer=[&](size_t pc,const std::array<uint64_t,32>& r,const std::array<uint64_t,32>& known){if(pc==native.code.size()){if(!state.ended)throw Error("divergence",input,native.bytes,"leaf exits before source return");return;}size_t current=by_instruction[pc];if(current==previous)return;if(pending>=0){locations[static_cast<size_t>(pending)]=assigned;pending=-1;}previous=current;if(map[current].owner==64)return;size_t owner=static_cast<size_t>(map[current].owner);
            while(state.pc<owner){auto i=post.code[static_cast<size_t>(state.pc)];if(i.op==2 || ((i.op==10 || i.op==11) && !i.c))locations[i.a]=locations[i.b];else if(live[static_cast<size_t>(state.pc)+1]&(1u<<i.a))reject(input,state.pc,"leaf omitted a live computation");um16_step(post,state);}
            if(state.ended || state.pc!=owner)reject(input,owner,"leaf source row order mismatch");for(unsigned cell=0;cell<16;++cell)if(live[owner]&(1u<<cell)){unsigned reg=locations[cell];if((known[reg]&65535)!=65535 || (r[reg]&65535)!=state.registers[cell])throw Error("divergence",input,native.code[pc].start,"leaf live-cell projection differs");}
            auto source=post.code[owner];if(source.op!=18){auto last=native.code[last_instruction[current]];if(last.destination<8 || last.destination>11 || last.op==NativeOp::Compare || last.op==NativeOp::Test || last.op==NativeOp::Branch || last.op==NativeOp::Jump)reject(input,last.start,"leaf result is not in its declared computed register bank");pending=source.a;assigned=last.destination;}um16_step(post,state);
        };
        auto output=run_native(native,input,hits,observer);for(unsigned j=0;j<3;++j)if(output[j]!=state.outputs[j])throw Error("divergence",input,native.bytes,"leaf return differs from source");
    }
    for(size_t j=0;j<hits.size();++j)if(!hits[j] || native.code[j].op==NativeOp::Branch || native.code[j].op==NativeOp::Jump)reject(0,native.code[j].start,"single-block register leaf contains unreachable code or control");return true;
}
inline void folded_guard_paths(const UProgram& source,const NativeProgram& native,size_t branch) {
    size_t machine_branch=native.profile=="aarch64/1"?2:1,fall=machine_branch+1,taken=static_cast<size_t>(native.code[machine_branch].target);
    if(native.code[machine_branch].op!=NativeOp::Branch || taken<=fall || taken>=native.code.size())reject(0,0,"folded native guard lacks distinct forward arms");
    std::vector<uint8_t> coverage(native.code.size(),0);
    for(uint32_t input=0;input<65536;++input){UState state;state.registers[0]=static_cast<uint16_t>(input);while(state.pc<branch)um16_step(source,state);if(state.pc!=branch || state.ended)reject(input,branch,"guard prefix does not reach declared branch");bool zero=state.registers[source.code[branch].a]==0,observed=false;
        auto observer=[&](size_t pc,const std::array<uint64_t,32>&,const std::array<uint64_t,32>&){if(observed)return;if(pc==fall || pc==taken){if((pc==taken)!=zero)throw Error("divergence",input,native.code[pc].start,"folded native arm differs from original br0 outcome");observed=true;}};
        run_native(native,input,coverage,observer);if(!observed)reject(input,branch,"folded native guard never enters a declared arm");
    }
}
inline void check_native_map(const UProgram& post,const NativeProgram& native,const std::vector<uint8_t>& raw) {
    auto map=spans(raw,native.bytes,post.code.size());
    if(map[0].owner==64 && map.size()==post.code.size()+1 && native.code.size()>=4 && map[0].end==native.code[3].end){packed_map_replay(post,native,map);return;}
    // Two-leaf maps have explicitly specified fused ownership. Recover source
    // compare origin through copies, never from register spelling or a fixture hash.
    size_t branch=SIZE_MAX;std::array<int,16> origin;origin.fill(-1);int compare=-1;
    for(size_t pc=0;pc<post.code.size();++pc){auto i=post.code[pc];if(i.op==16){if(branch!=SIZE_MAX)break;branch=pc;compare=origin[i.a];break;}if(i.op==2)origin[i.a]=origin[i.b];else if(i.op==5 || i.op==6 || i.op==13)origin[i.a]=static_cast<int>(pc);else if(i.op==1)origin[i.a]=-1;else break;}
    if(branch!=SIZE_MAX && compare>=0){auto leaf=[&](size_t pc){while(pc<post.code.size()){auto op=post.code[pc].op;if(op==18)return pc;if(op>=16)reject(0,pc,"folded guard leaf is not straight-line");++pc;}reject(0,pc,"folded guard leaf lacks return");};size_t fall=branch+1,taken=post.code[branch].immediate(),fall_return=leaf(fall),taken_return=leaf(taken);
        std::vector<Span> expected;auto add=[&](uint64_t owner,uint64_t begin,uint64_t end){if(!expected.empty() && expected.back().owner==owner)expected.back().end=end;else expected.push_back({owner,begin,end});};
        if(native.profile=="aarch64/1" && native.code.size()==10){uint64_t owners[]={0,uint64_t(compare),branch,fall,fall,fall,fall_return,taken,taken,taken};for(size_t j=0;j<10;++j)add(owners[j],j*4,(j+1)*4);}
        else if(native.profile=="x86-64/1" && native.code.size()>=3 && native.code[0].op==NativeOp::Compare && native.code[1].op==NativeOp::Branch){add(branch,0,native.code[1].end);uint64_t taken_start=native.code.at(static_cast<size_t>(native.code[1].target)).start;add(fall_return,native.code[1].end,taken_start);add(taken_return,taken_start,native.bytes);}
        if(!expected.empty()){if(expected.size()!=map.size())reject(0,0,"folded guard map span count differs");for(size_t j=0;j<map.size();++j)if(map[j].owner!=expected[j].owner || map[j].begin!=expected[j].begin || map[j].end!=expected[j].end)reject(0,map[j].begin,"folded guard owner or boundary differs");replay_native(post,native);folded_guard_paths(post,native,branch);return;}
    }
    if(register_leaf_map(post,native,map))return;
    unsupported(0,0,"native map does not match packed, folded guard or live register-leaf contracts");
}
inline void check_plan(const Node& plan,const std::string& profile,const NativeProgram& target,const std::vector<uint8_t>& bytes) {
    if(plan.items.size()!=8 || string(plan.field("format",0),0)!="rivo.m2/1" || string(plan.field("profile",0),0)!=profile)reject(0,0,"native plan schema/profile mismatch");
    auto base_text=string(plan.field("base",0),0);if(base_text.size()!=16 || base_text.find_first_not_of("0123456789abcdef")!=std::string::npos)reject(0,0,"native base must be16 lowercase hex digits");uint64_t base=0;for(char c:base_text)base=(base<<4)|(c<='9'?c-'0':c-'a'+10);
    if(bytes.size()>UINT64_MAX-base)reject(0,0,"native address extent wraps");uint64_t end=base+bytes.size();if(profile!="x86-64/1" && base%4)reject(0,0,"native base is misaligned");if(profile=="x86-64/1" && !((base<UINT64_C(0x800000000000) && end<=UINT64_C(0x800000000000)) || base>=UINT64_C(0xffff800000000000)))reject(0,0,"x86 region crosses canonical address range");
    std::set<uint64_t> boundaries{0,target.bytes};for(auto i:target.code)boundaries.insert(i.start);uint64_t previous=0;
    for(const auto& pin:list(plan.field("pins",0),0)){arity(pin,2,0);if(pin.items[0].kind!=Node::Unsigned)reject(0,pin.begin,"pin offset must be unsigned");uint64_t offset=pin.items[0].number;auto hex=string(pin.items[1],0);if(hex.empty() || hex.size()%2 || hex.find_first_not_of("0123456789abcdef")!=std::string::npos)reject(0,pin.begin,"pin bytes must be positive lowercase hex");uint64_t count=hex.size()/2;if(offset<previous || offset>bytes.size() || count>bytes.size()-offset || !boundaries.count(offset) || !boundaries.count(offset+count))reject(0,pin.begin,"pin is overlapping or not instruction aligned");for(size_t j=0;j<count;++j){auto digit=[](char c){return c<='9'?c-'0':c-'a'+10;};if(bytes[static_cast<size_t>(offset)+j]!=(digit(hex[2*j])*16+digit(hex[2*j+1])))reject(0,offset+j,"final native pin mismatch");}previous=offset+count;}
}
inline std::vector<std::string> package_names(const std::string& profile) {
    if(profile=="windows-x64" || profile=="client/1" || profile=="device/1" || profile=="surface/1")return {"sources.bin","lengths.bin","linked.trame","code.words","sites.tsv","origins.bin","map.bin","program.exe","build.bin","input.trc"};
    if(profile=="kernel/1")return {"sources.bin","lengths.bin","linked.trame","code.words","sites.tsv","origins.bin","map.bin","signatures.trc","build.bin","input.trc"};
    if(profile=="graphics/1")return {"sources.bin","lengths.bin","bindings.trc","entries.trc","functions.trc","reads.trc","map.bin","graphics.spv","build.bin","input.trc"};
    if(profile=="rivo.sys-x64/1")return {"sources.bin","lengths.bin","linked.trame","job.trc","sites.trc","result.trc","map.bin","code.bin","build.bin","input.trc"};
    if(profile=="rivo.fragments/1" || profile=="rivo.chain/1")return {"sources.bin","lengths.bin","evidence.trc","job.trc","sites.trc","result.trc","map.bin","code.bin","build.bin","input.trc"};
    if(profile=="systems/1")return {"sources.bin","lengths.bin","linked.trame","job.trc","sites.trc","result.trc","map.bin","events.bin","build.bin","input.trc"};
    if(profile=="rv64-lab/1")return {"sources.bin","lengths.bin","selection.trc","cuts.trc","target-cuts.trc","binary-cuts.trc","claims.bin","code.bin","build.bin","input.trc"};
    if(profile=="web-app/1")return {"sources.bin","lengths.bin","linked.trame","program.wasm","sites.trc","index.html","map.bin","adapter.js","build.bin","input.trc"};
    std::string target=profile=="um16/1"?"program.um16":profile=="web-um16/1"?"program.wasm":"code.bin";
    return {"sources.bin","lengths.bin","source.um16","post.um16","paths.bin","costs.bin","map.bin",target,"build.bin","input.trc"};
}
inline std::string manifest_snapshot(const std::map<std::string,std::vector<uint8_t>>& files,const std::string& profile){std::string text="!1 (files [";bool first=true;for(const auto& name:package_names(profile)){const auto& bytes=files.at(name);if(!first)text+=' ';first=false;text+="["+name+" "+std::to_string(bytes.size())+" "+atom(sha256(bytes))+"]";}return text+"] format trame.private/1 target "+profile+")";}
inline std::string manifest_bytes(const fs::path& directory,const std::string& profile) {
    std::map<std::string,std::vector<uint8_t>> files;for(const auto& name:package_names(profile))files.emplace(name,read_file(directory/name,67108864));return manifest_snapshot(files,profile);
}
inline void same_words(const std::vector<uint64_t>& actual,const std::vector<uint64_t>& expected,const char* name) {if(actual!=expected)throw Error("divergence",0,0,std::string(name)+" exact words differ");}
inline void require_single_input(const std::vector<uint8_t>& raw,const std::string& target){std::string expected="!1 (format trame.single/1";if(!target.empty())expected+=" target "+target;expected+=')';compare_bytes(raw,reinterpret_cast<const uint8_t*>(expected.data()),expected.size(),"canonical standalone input descriptor");}
inline void check_source_descriptor(const Program& p,const std::vector<uint8_t>& raw){
    Node root=Parser(as_text(raw),0).record();if(root.items.size()!=4 || string(root.field("format",0),0)!="trame.sources/1")reject(0,0,"compiler input must bind a closed original source manifest");const auto& modules=list(root.field("modules",0),0);if(modules.size()!=p.modules.size())reject(0,0,"compiler original source count differs");std::set<std::string> paths;for(size_t j=0;j<modules.size();++j){arity(modules[j],2,j);auto spelling=string(modules[j].items[0],j),digest=string(modules[j].items[1],j);auto path=fs::u8path(spelling);if(path.empty() || path.is_absolute() || path.has_root_name())reject(j,0,"compiler source path is not relative");for(const auto& part:path)if(part.empty() || part=="." || part=="..")reject(j,0,"compiler source path is not normalized");auto key=path.generic_u8string();for(char& c:key)if(c>='A' && c<='Z')c=static_cast<char>(c-'A'+'a');if(!paths.insert(key).second)reject(j,0,"compiler source path alias repeats");if(digest.size()!=64 || digest.find_first_not_of("0123456789abcdef")!=std::string::npos)reject(j,0,"compiler source digest spelling invalid");std::vector<uint8_t> bytes(p.modules[j].bytes.begin(),p.modules[j].bytes.end());if(digest!=sha256(bytes))reject(j,0,"compiler original source digest differs");}
}
inline void check_monitored_files(const std::map<std::string,std::vector<uint8_t>>& files);
inline void check_scheduled_files(const std::map<std::string,std::vector<uint8_t>>& files);
inline void check_web_files(const std::map<std::string,std::vector<uint8_t>>& files);
inline void check_web_module_files(const std::map<std::string,std::vector<uint8_t>>& files);
inline void check_kernel_files(const std::map<std::string,std::vector<uint8_t>>& files,const std::string& profile);
inline void check_graphics_files(const std::map<std::string,std::vector<uint8_t>>& files);
inline void check_application_files(const std::map<std::string,std::vector<uint8_t>>& files,const std::string& profile,const std::vector<uint8_t>& selected_player);
inline void check_client_files(const std::map<std::string,std::vector<uint8_t>>& files,const std::vector<uint8_t>& selected_descriptor);
inline void check_rv_files(const std::map<std::string,std::vector<uint8_t>>& files);
inline void check_fixed_point_files(const std::map<std::string,std::vector<uint8_t>>& files,const std::string& profile);
struct PackageBindings {const std::vector<uint8_t>* sources;const std::vector<uint8_t>* lengths;const std::vector<uint8_t>* descriptor;};
struct PackageSnapshot {std::string profile;std::map<std::string,std::vector<uint8_t>> files;};
inline PackageSnapshot read_package_snapshot(const fs::path& directory){
    plain_directory(directory);
    auto manifest=read_file(directory/"manifest.trc",4194304);Node root=Parser(as_text(manifest),0).record();if(root.items.size()!=6 || string(root.field("format",0),0)!="trame.private/1")reject(0,0,"expected closed private package manifest");std::string profile=string(root.field("target",0),0);auto names=package_names(profile);std::set<std::string> required(names.begin(),names.end());required.insert("manifest.trc");
    for(const auto& entry:fs::directory_iterator(directory)){auto name=entry.path().filename().u8string();if(!required.erase(name) || !fs::is_regular_file(entry.symlink_status()) || fs::is_symlink(entry.symlink_status()) || fs::hard_link_count(entry.path())!=1)reject(0,0,"package contains surplus, linked or nonregular member: "+name);}if(!required.empty())reject(0,0,"package member is missing: "+*required.begin());
    PackageSnapshot snapshot;snapshot.profile=profile;uint64_t total=manifest.size();for(const auto& name:names){auto bytes=read_file(directory/name,67108864);if(bytes.size()>268435456-total)unsupported(0,0,"retained package byte pool exceeds256MiB");total+=bytes.size();snapshot.files.emplace(name,std::move(bytes));}snapshot.files.emplace("manifest.trc",std::move(manifest));return snapshot;
}
inline void validate_package_snapshot(const PackageSnapshot& snapshot){auto names=package_names(snapshot.profile);std::set<std::string> required(names.begin(),names.end());required.insert("manifest.trc");for(auto& file:snapshot.files)if(!required.erase(file.first))reject(0,0,"retained package contains surplus member: "+file.first);if(!required.empty())reject(0,0,"retained package member missing: "+*required.begin());auto& manifest=snapshot.files.at("manifest.trc");auto root=Parser(as_text(manifest),0).record();if(root.items.size()!=6 || string(root.field("format",0),0)!="trame.private/1" || string(root.field("target",0),0)!=snapshot.profile)reject(0,0,"retained package profile/manifest differs");auto expected=manifest_snapshot(snapshot.files,snapshot.profile);compare_bytes(manifest,reinterpret_cast<const uint8_t*>(expected.data()),expected.size(),"complete canonical package manifest");}
inline void check_package_snapshot(const PackageSnapshot& snapshot,const std::vector<uint8_t>* selected_player=nullptr,const PackageBindings* selected_inputs=nullptr){
    validate_package_snapshot(snapshot);const auto& files=snapshot.files;const auto& profile=snapshot.profile;
    if(selected_inputs){for(auto binding:{std::make_pair("sources.bin",selected_inputs->sources),std::make_pair("lengths.bin",selected_inputs->lengths),std::make_pair("input.trc",selected_inputs->descriptor)}){if(!binding.second)throw std::logic_error("selected package input binding missing");compare_bytes(files.at(binding.first),binding.second->data(),binding.second->size(),std::string("externally selected original ")+binding.first);}}
    auto sizes=word_file(files.at("lengths.bin"));auto evidence=word_file(files.at("build.bin"));if(evidence.size()!=7)reject(0,0,"build evidence must contain seven words");
    if(profile=="client/1"){if(!selected_player)unsupported(0,0,"client verification requires the separately selected complete client descriptor");check_client_files(files,*selected_player);return;}
    if(profile=="device/1" || profile=="surface/1"){if(!selected_player)unsupported(0,0,"application verification requires separately selected frozen player source");check_application_files(files,profile,*selected_player);return;}
    if(profile=="rivo.sys-x64/1"){check_monitored_files(files);return;}
    if(profile=="rivo.fragments/1" || profile=="rivo.chain/1"){check_fixed_point_files(files,profile);return;}
    if(profile=="systems/1"){check_scheduled_files(files);return;}
    if(profile=="rv64-lab/1"){check_rv_files(files);return;}
    if(profile=="web-app/1"){check_web_files(files);return;}
    if(profile=="kernel/1" || (profile=="windows-x64" && as_text(files.at("sources.bin")).substr(0,4)=="!k2 ")){check_kernel_files(files,profile);return;}
    if(profile=="graphics/1"){check_graphics_files(files);return;}
    if(profile=="windows-x64"){
        Program p=SourceDecoder().decode(as_text(files.at("sources.bin")),sizes);std::vector<uint8_t> words;for(auto w:p.words)append64(words,w);
        compare_bytes(files.at("linked.trame"),reinterpret_cast<const uint8_t*>(p.linked.data()),p.linked.size(),"package linked source");compare_bytes(files.at("code.words"),words.data(),words.size(),"package words");compare_bytes(files.at("sites.tsv"),reinterpret_cast<const uint8_t*>(p.sites.data()),p.sites.size(),"package sites");
        verify_target_bytes(p,files.at("program.exe"),files.at("map.bin"),files.at("origins.bin"));same_words(evidence,{files.at("linked.trame").size(),files.at("code.words").size()/8,files.at("sites.tsv").size(),files.at("origins.bin").size(),files.at("map.bin").size(),files.at("program.exe").size(),1},"Windows evidence");
        auto descriptor=Parser(as_text(files.at("input.trc")),0).record();if(string(descriptor.field("format",0),0)=="trame.single/1"){if(sizes.size()!=1)reject(0,0,"standalone Windows source partition differs");require_single_input(files.at("input.trc"),"");}else check_source_descriptor(p,files.at("input.trc"));return;
    }
    if(sizes.size()!=1 || sizes[0]!=files.at("sources.bin").size() || !sizes[0])reject(0,0,"finite package requires one exact original source part");
    auto source=um16_source(as_text(files.at("sources.bin"))),decoded=um16_binary(files.at("source.um16")),post=um16_binary(files.at("post.um16"));
    for(size_t pc=0;pc<source.code.size();++pc){if(source.code.size()!=decoded.code.size())reject(0,0,"original image row count mismatch");auto a=source.code[pc],b=decoded.code[pc];if(a.op!=b.op || a.a!=b.a || a.b!=b.b || a.c!=b.c)reject(0,pc,"original compact source/image mismatch");}
    auto a=ledger(source),b=ledger(post);equivalent_post(source,post);std::vector<uint64_t> paths=a.paths;paths.insert(paths.end(),b.paths.begin(),b.paths.end());same_words(word_file(files.at("paths.bin")),paths,"complete path masks");
    const auto& cost_bytes=files.at("costs.bin");if(cost_bytes.size()<2176)reject(0,0,"source/post cost ledgers are truncated");auto costs=word_file(std::vector<uint8_t>(cost_bytes.begin(),cost_bytes.begin()+2176));std::vector<uint64_t> leading=a.words;leading.insert(leading.end(),b.words.begin(),b.words.end());if(costs!=leading)reject(0,0,"complete source/post cost/witness ledger mismatch");
    uint64_t id=profile=="um16/1"?1:profile=="rv64i/1"?2:profile=="x86-64/1"?3:profile=="aarch64/1"?4:profile=="web-um16/1"?5:0;if(!id)unsupported(0,0,"unknown finite package profile");std::string target_name=id==1?"program.um16":id==5?"program.wasm":"code.bin";
    same_words(evidence,{files.at("source.um16").size(),files.at("post.um16").size(),files.at("paths.bin").size(),files.at("costs.bin").size(),files.at("map.bin").size(),files.at(target_name).size(),id},"finite evidence");Node plan=Parser(as_text(files.at("input.trc")),0).record();
    if(id==1 || id==5){if(files.at("source.um16")!=files.at("post.um16") || cost_bytes.size()!=2176)reject(0,0,"UM16/W1 requires identity post and no candidate tail");require_single_input(files.at("input.trc"),profile);
        std::vector<Span> expected;if(id==1){if(files.at("program.um16")!=files.at("source.um16"))reject(0,0,"UM16 target mismatch");expected.push_back({64,0,8});for(size_t pc=0;pc<post.code.size();++pc)expected.push_back({pc,8+4*pc,12+4*pc});}
        else{auto wasm=decode_w1(files.at("program.wasm"),source);replay_w1(source,wasm);size_t setup=source.code.size()-1;expected.push_back({64,0,wasm[setup].byte});for(size_t pc=0;pc<source.code.size();++pc){uint64_t begin=0,end=files.at("program.wasm").size();for(auto i:wasm)if(i.owner==static_cast<int>(pc)){if(!begin)begin=i.byte;}if(pc+1<source.code.size())for(auto i:wasm)if(i.owner==static_cast<int>(pc+1)){end=i.byte;break;}expected.push_back({pc,begin,end});}}
        auto actual=spans(files.at("map.bin"),files.at(target_name).size(),post.code.size());if(actual.size()!=expected.size())reject(0,0,"finite map count mismatch");for(size_t j=0;j<actual.size();++j)if(actual[j].owner!=expected[j].owner || actual[j].begin!=expected[j].begin || actual[j].end!=expected[j].end)reject(0,j,"finite map span mismatch");return;
    }
    const auto& raw=files.at("costs.bin");if(raw.size()>4194304 || raw.size()<2192)reject(0,2176,"native admission tail missing or too large");size_t cursor=2176;auto next=[&](){if(cursor>raw.size() || 8>raw.size()-cursor)reject(0,cursor,"truncated native admission tail");uint64_t v=read64(raw.data()+cursor);cursor+=8;return v;};uint64_t count=next(),winner=next();if(!count || count>9 || winner>=count)reject(0,2176,"invalid admission inventory");size_t selected=0;uint64_t selected_size=0,selected_ticks=0;
    for(size_t candidate=0;candidate<count;++candidate){uint64_t image_bytes=next(),ticks=next(),peak=next(),map_bytes=next(),code_bytes=next();auto take=[&](uint64_t n){if(n>raw.size()-cursor)reject(candidate,cursor,"admitted artifact length exceeds tail");std::vector<uint8_t> bytes(raw.begin()+cursor,raw.begin()+cursor+static_cast<size_t>(n));cursor+=static_cast<size_t>(n);return bytes;};auto image=take(image_bytes),map=take(map_bytes),code=take(code_bytes);auto proposal=um16_binary(image);if(candidate==0 && image!=files.at("source.um16"))reject(candidate,0,"first admitted candidate is not exact identity");auto proposal_ledger=ledger(proposal);equivalent_post(source,proposal,"admitted candidate "+std::to_string(candidate));if(ticks!=proposal_ledger.words[1] || peak!=peak_live(proposal))reject(candidate,0,"admitted metric mismatch");auto native=decode_native(profile,code);check_plan(plan,profile,native,code);check_native_map(proposal,native,map);
        if(candidate==0 || (code_bytes<=selected_size && ticks<=selected_ticks && (code_bytes<selected_size || ticks<selected_ticks))){selected=candidate;selected_size=code_bytes;selected_ticks=ticks;}
        if(candidate==winner && (image!=files.at("post.um16") || map!=files.at("map.bin") || code!=files.at("code.bin")))reject(candidate,0,"winner differs from outer exact products");
    }
    if(cursor!=raw.size() || selected!=winner)reject(0,cursor,"admission tail suffix or deterministic winner mismatch");
}
inline void check_package(const fs::path& directory,const std::vector<uint8_t>* selected_player=nullptr,const PackageBindings* selected_inputs=nullptr){auto snapshot=read_package_snapshot(directory);check_package_snapshot(snapshot,selected_player,selected_inputs);}
inline uint64_t bootstrap(const fs::path& descriptor,const fs::path& out) {
    auto frozen=read_frozen_sources(descriptor);auto lengths=word_file(frozen.lengths);auto p=SourceDecoder().decode(as_text(frozen.sources),lengths);uint64_t ticks=reproduce(p,out);
    write_file(out/"sources.bin",frozen.sources);write_file(out/"lengths.bin",frozen.lengths);write_file(out/"input.trc",frozen.descriptor);auto manifest=manifest_bytes(out,"windows-x64");write_file(out/"manifest.trc",reinterpret_cast<const uint8_t*>(manifest.data()),manifest.size());PackageBindings original{&frozen.sources,&frozen.lengths,&frozen.descriptor};check_package(out,nullptr,&original);return ticks;
}
inline void check_legacy(const fs::path& sources,const fs::path& lengths,const fs::path& directory) {
    plain_directory(directory);
    Program p=source_program(sources,lengths);std::set<std::string> names={"linked.trame","code.words","sites.tsv","origins.bin","map.bin","program.exe","build.bin"};
    for(const auto& entry:fs::directory_iterator(directory)){if(!names.erase(entry.path().filename().u8string()) || !fs::is_regular_file(entry.symlink_status()) || fs::is_symlink(entry.symlink_status()) || fs::hard_link_count(entry.path())!=1)reject(0,0,"legacy directory has surplus or linked/nonregular member");}if(!names.empty())reject(0,0,"legacy product missing");
    check_words(p,directory/"linked.trame",directory/"code.words",directory/"sites.tsv");verify_target(p,directory/"program.exe",directory/"map.bin",directory/"origins.bin");
    same_words(word_file(read_file(directory/"build.bin",56)),{fs::file_size(directory/"linked.trame"),fs::file_size(directory/"code.words")/8,fs::file_size(directory/"sites.tsv"),fs::file_size(directory/"origins.bin"),fs::file_size(directory/"map.bin"),fs::file_size(directory/"program.exe"),1},"legacy build evidence");
}
} // namespace recovery
