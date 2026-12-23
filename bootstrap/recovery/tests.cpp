#include "campaign.hpp"
#include <functional>

using namespace recovery;
using namespace std::string_literals;
namespace {
void require(bool condition, const char* message) {
    if (!condition) throw std::runtime_error(message);
}
Program one(const std::string& source) { return SourceDecoder().decode(source,{source.size()}); }
std::string returned_function(const std::string& id,const std::string& t,const std::string& n,const std::string& contract) {
    std::string value="["+t+" '"+n+"']";
    std::string term="[s ret ["+value+"]]";
    std::string block="[b [] [] "+term+"]";
    return "[fn "+id+" [] ["+t+"] "+contract+" ["+block+"]]";
}
std::string module(const std::string& declarations,const std::string& entry="f") {
    return "!s1 (name T entry "+entry+" decls ["+declarations+"])";
}
void invalid(const std::string& source) {
    try { one(source); } catch (const Error&) { return; }
    throw std::runtime_error("malformed or unsupported source accepted");
}
Execution evaluate(const std::string& source, std::vector<Wide> arguments = {}, std::vector<Region> regions = {}, Limits limits = {}) {
    Program p = one(source); EventSink sink; Interpreter vm(p,sink,limits); vm.regions = std::move(regions); return vm.run(p.entry,arguments);
}
std::string binary(const std::string& op, const std::string& type, const std::string& a, const std::string& b) {
    std::string step="[s [[r "+type+"]] ["+op+"] [["+type+" '"+a+"'] ["+type+" '"+b+"']]]";
    std::string block="[b [] ["+step+"] [t ret [r]]]";
    return module("[fn f [] ["+type+"] C ["+block+"]]");
}
void compact_controls() {
    one("!s1 (name T entry f decls [[fn f [] [] C [[b [] [] [s ret []]]]]])");
    invalid("!s1 (name T entry f decls [[fn f [] [] C [[b [] [] [s ret []]]]]] extra 0)");
    invalid("!s1 (name T entry f decls [[fn f [] [] C [[b [] [] [s ret []]]]]] 'n\\u{61}me' Other)");
    invalid("!s1 (name T entry f decls [[fn f [] [] C [[b [] [] [s ret []]]]]]) x");
    invalid("!s1 (name T entry f decls [[fn f [] [] C [[b [] [] [s ret []]]]]])\0junk"s);
    invalid("!s1 (name T entry f decls [[fn f [] [] C [[b [] [] [s ret []]]]]])\xef\xbb\xbf");
    invalid("!s1 (name T entry f decls [[fn f [] [] C [[b [] [] [s ret []]]]]],)");
    invalid("!s1 (name '\\u{d800}' entry f decls [])");
    invalid("!s1 (name '\xc0\x80' entry f decls [])");
    invalid(module(returned_function("f","u8","00","C")));
    invalid(module(returned_function("f","u8","256","C")));
    invalid(module(returned_function("f","i8","-0","C")));
    std::string unquoted=module(returned_function("f","u8","1","C"));
    unquoted.replace(unquoted.find("'1'"),3,"1"); invalid(unquoted);
    invalid("!s1 (name T entry f decls [[fn f [] [] C [[b [] [] [s ret []]] [cold [] [[s [] [store u8] [unknown [u8 '1']]]] [r ret []]]]]])");
    invalid("!s1 (name T entry f decls [[fn f [] [] C [[b [] [] [s if [bool +] [b []] [missing []]]]]]])");
}
void integer_controls() {
    auto x = evaluate(binary("add","u128","18446744073709551615","1"));
    require(!x.fault && x.completed == 2 && x.results[0] == Wide(0,1),"u128 carry");
    x = evaluate(binary("add","u128","340282366920938463463374607431768211455","1"));
    require(x.fault == 10 && x.completed == 0,"u128 checked overflow");
    x = evaluate(binary("addw","u128","340282366920938463463374607431768211455","1"));
    require(!x.fault && zero(x.results[0]),"u128 wrapping add");
    x = evaluate(binary("sub","i128","-170141183460469231731687303715884105728","1"));
    require(x.fault == 10 && !x.completed,"i128 subtraction overflow");
    x = evaluate(binary("mul","i128","-170141183460469231731687303715884105728","-1"));
    require(x.fault == 10,"i128 multiplication overflow");
    x = evaluate(binary("div","i128","-170141183460469231731687303715884105728","-1"));
    require(x.fault == 10,"i128 quotient overflow");
    x = evaluate(binary("rem","i64","-17","5"));
    require(!x.fault && x.results[0] == Wide(UINT64_MAX-1),"signed remainder truncates toward zero");
    x = evaluate("!s1 (name T entry f decls [[fn f [] [i128] C [[b [] [[s [[r i128]] [asr] [[i128 '-170141183460469231731687303715884105728'] [u8 '127']]]] [t ret [r]]]]]])");
    require(!x.fault && x.results[0] == Wide(UINT64_MAX,UINT64_MAX),"i128 arithmetic shift fills sign");
    x = evaluate("!s1 (name T entry f decls [[fn f [] [u128] C [[b [] [[s [[r u128]] [shl] [[u128 '1'] [u8 '128']]]] [t ret [r]]]]]])");
    require(x.fault == 11,"shift equal to width rejected");
    x = evaluate("!s1 (name T entry f decls [[fn f [] [u128] C [[b [] [[s [[r u128]] [cast u128] [[i128 '-1']]]] [t ret [r]]]]]])");
    require(x.fault == 10,"negative checked unsigned cast");
    x = evaluate("!s1 (name T entry f decls [[fn f [] [u128] C [[b [] [[s [[r u128]] [bits u128] [[i128 '-1']]]] [t ret [r]]]]]])");
    require(!x.fault && x.results[0] == Wide(UINT64_MAX,UINT64_MAX),"full width reinterpretation");
    require(product({UINT64_MAX,UINT64_MAX},{UINT64_MAX,UINT64_MAX}) == Wide(1),"wide modular multiplication");
    auto d = divide({UINT64_MAX,UINT64_MAX},{0,1});
    require(d.quotient == Wide(UINT64_MAX) && d.remainder == Wide(UINT64_MAX),"wide division");
}
void memory_controls() {
    const std::string load = "!s1 (name T entry f decls [[fn f [ptr] [u64] C [[b [[p ptr]] [[s [[v u64]] [load u64] [p]]] [t ret [v]]]]]])";
    std::vector<Region> rs; rs.emplace_back(8,8,true);
    auto x = evaluate(load,{{0,0}},rs); require(x.fault == 9 && !x.completed,"uninitialized load");
    std::fill(rs[0].initialized.begin(),rs[0].initialized.end(),1); rs[0].bytes[0]=42;
    x = evaluate(load,{{0,0}},rs); require(!x.fault && x.results[0] == Wide(42),"initialized little-endian load");
    x = evaluate(load,{{1,0}},rs); require(x.fault == 8,"load interval before alignment");
    rs[0] = Region(16,8,true); std::fill(rs[0].initialized.begin(),rs[0].initialized.end(),1);
    x = evaluate(load,{{1,0}},rs); require(x.fault == 7,"misaligned load");
    x = evaluate(load,{{0,1}},rs); require(x.fault == 5,"pointer identity outside grants");
    const std::string store = "!s1 (name T entry f decls [[fn f [ptr] [] C [[b [[p ptr]] [[s [] [store u8] [p [u8 '1']]]] [t ret []]]]]])";
    rs[0].writable=false; x=evaluate(store,{{0,0}},rs); require(x.fault==8 && !x.completed,"immutable source store");
    const std::string past = "!s1 (name T entry f decls [[fn f [ptr] [u64] C [[b [[p ptr]] [[s [[q ptr]] [off] [p [i128 '16']]] [p0 [[n u64]] [pos] [q]]] [t ret [n]]]]]])";
    x=evaluate(past,{{0,0}},rs); require(!x.fault && x.results[0]==Wide(16),"one-past pointer formation");
    rs[0].bytes[0]=2;
    const std::string boolean="!s1 (name T entry f decls [[fn f [ptr] [bool] C [[b [[p ptr]] [[s [[v bool]] [load bool] [p]]] [t ret [v]]]]]])";
    x=evaluate(boolean,{{0,0}},rs); require(x.fault==12 && !x.completed,"invalid stored boolean");
}
void transfer_controls() {
    const std::string call="!s1 (name T entry f decls [[fn g [u64 u64] [u64 u64] C [[b [[x u64] [y u64]] [] [r ret [y x]]]]] [fn f [] [u64 u64] C [[b [] [[s [[x u64] [y u64]] [call g] [[u64 '3'] [u64 '7']]]] [r ret [x y]]]]]])";
    auto x=evaluate(call); require(!x.fault && x.completed==3 && x.results[0]==Wide(7) && x.results[1]==Wide(3),"parallel call and return staging");
    Limits cap; cap.fuel=4;
    const std::string loop="!s1 (name T entry f decls [[fn f [] [] C [[b [] [] [s if [bool +] [b []] [b []]]]]]])";
    x=evaluate(loop,{}, {},cap); require(x.fault==2 && x.completed==4,"global fuel remains monotonic");
    const std::string a="!s1 (name A entry a decls [[fn a [] [] CA [[b [] [] [s ret []]]]]])";
    const std::string b="!s1 (name B entry b decls [[import a procedure CA] [fn b [] [] CB [[b [] [] [s ret []]]]]])";
    SourceDecoder().decode(a+b,{a.size(),b.size()});
    std::string wrong=b; wrong.replace(wrong.find("procedure CA"),12,"procedure CC");
    bool refused=false; try { SourceDecoder().decode(a+wrong,{a.size(),wrong.size()}); } catch (const Error&) { refused=true; }
    require(refused,"unused import contract still checked");
    refused=false; try { SourceDecoder().decode(b+a,{b.size(),a.size()}); } catch (const Error&) { refused=true; }
    require(refused,"later-provider import refused");
}
void encoding_and_event_controls() {
    Program p=one(module(returned_function("f","u8","7","C")));
    const std::vector<uint64_t> expected={UINT64_C(0x00313045444f4354),0,1,0,3,0,2,0,3,3,7,0,0};
    require(p.words==expected,"independently specified minimal word stream");
    require(p.sites=="F\tf\nB\tb\nS\t8\ts\n","minimal complete site rows");
    std::ostringstream stream(std::ios::out|std::ios::binary); EventSink sink(&stream); Interpreter vm(p,sink); auto result=vm.run(p.entry,{});
    require(!result.fault && result.completed==1,"minimal return executes");
    std::string events=stream.str(); require(events.size()==64,"one event plus exact terminal record");const auto complete_events=events;
    std::istringstream input(events,std::ios::in|std::ios::binary); EventSink comparison(nullptr,&input); Interpreter replay(p,comparison); replay.run(p.entry,{});
    events[0]^=1; std::istringstream corrupt(events,std::ios::in|std::ios::binary); EventSink rejector(nullptr,&corrupt); Interpreter mutant(p,rejector);
    bool refused=false; try { mutant.run(p.entry,{}); } catch (const Error& e) { refused=e.kind=="divergence" && e.offset==0; }
    require(refused,"first divergent word recorded");
    for(unsigned mode=0;mode<3;++mode){auto changed=complete_events;if(mode==0)changed.pop_back();else if(mode==1)changed+='x';else changed[15]=0;std::istringstream malformed(changed,std::ios::in|std::ios::binary);EventSink exact(nullptr,&malformed);Interpreter check(p,exact);refused=false;try{check.run(p.entry,{});}catch(const Error& e){refused=e.kind=="divergence" && e.offset==(mode==0?63u:mode==1?64u:15u);}require(refused,"exact event terminal/EOF binding failed");}
    std::string source="!s1 (name Effects entry f decls [[fn f [ptr] [] C [[b [[p ptr]] [[first [] [store u8] [p [u8 '1']]] [second [] [store u8] [p [u8 '2']]]] [done ret []]]]]])";auto effects=one(source);std::ostringstream writes(std::ios::out|std::ios::binary);EventSink output(&writes);Interpreter writer(effects,output);writer.regions.emplace_back(1,1,true);writer.regions[0].bytes[0]=2;writer.regions[0].initialized[0]=1;writer.run(effects.entry,{Wide(0,0)});require(writer.regions[0].bytes[0]==2,"restoring store fixture final state differs");auto hidden=writes.str();hidden[32]=2;std::istringstream concealed(hidden,std::ios::in|std::ios::binary);EventSink visibility(nullptr,&concealed);Interpreter observed(effects,visibility);observed.regions.emplace_back(1,1,true);observed.regions[0].bytes[0]=2;observed.regions[0].initialized[0]=1;refused=false;try{observed.run(effects.entry,{Wide(0,0)});}catch(const Error& e){refused=e.kind=="divergence" && e.offset==32;}require(refused,"temporary memory write hidden by unchanged final bytes");
    std::vector<uint8_t> abc={'a','b','c'};
    require(sha256(abc)=="ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad","SHA-256 published abc vector");
    require(sha256({})=="e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855","SHA-256 published empty vector");
}
struct NativeFixture { std::vector<uint8_t> image,map,origins; std::vector<TargetMapRow> rows; };
NativeFixture native_fixture(const Program& p) {
    // Public construction from the normative grammar only. The real producer
    // must supply independently built positive products in the frozen bulk pass.
    NativeFixture result; auto body=TargetBody(p).derive(); result.rows=body.second;
    uint64_t end=0x5000+body.first.size(), file_size=(end+4095)/4096*4096; bool files=file_service(p);
    result.image=container_prefix(end,files); result.image.resize(static_cast<size_t>(file_size),0);
    auto services=fixed_services(p,body.second,file_size,files);
    std::copy(services.begin(),services.end(),result.image.begin()+0x2000);
    std::copy(body.first.begin(),body.first.end(),result.image.begin()+0x5000);
    for (auto row:body.second) {
        append64(result.map,row.word); append64(result.map,row.part); append64(result.map,row.begin); append64(result.map,row.end);
        append64(result.map,row.opcode); append64(result.map,row.start); append64(result.map,row.limit); append64(result.map,row.false_arm);
    }
    for (const auto& f:p.functions) { append64(result.origins,f.part); append64(result.origins,f.begin); append64(result.origins,f.end); append64(result.origins,f.joined); }
    return result;
}
void target_controls() {
    Program p=one(module(returned_function("f","u8","7","C")+" "+returned_function("cold","u8","9","D")));
    auto valid=native_fixture(p); verify_target_bytes(p,valid.image,valid.map,valid.origins);
    auto reject_target=[&](const NativeFixture& subject) {
        bool refused=false;
        try { verify_target_bytes(p,subject.image,subject.map,subject.origins); } catch (const Error&) { refused=true; }
        require(refused,"mutated native product accepted");
    };
    NativeFixture cold=valid; cold.image.at(static_cast<size_t>(cold.rows[1].start+16))^=1; reject_target(cold);
    NativeFixture headers=valid; headers.image[0x300]=1; reject_target(headers);
    NativeFixture imports=valid; imports.image[0x1302]^=1; reject_target(imports);
    NativeFixture map=valid; map.map[0]^=1; reject_target(map);
    NativeFixture origins=valid; origins.origins[8]^=1; reject_target(origins);
    NativeFixture helper=valid; helper.image[0x4000]^=1; reject_target(helper);
    NativeFixture suffix=valid; suffix.image.push_back(0); reject_target(suffix);
    // A repeatably wrong compiler product stays wrong across generations.
    // This public control is not the isolated A80 admission trial.
    NativeFixture wrong_c1=valid; wrong_c1.image.at(static_cast<size_t>(wrong_c1.rows[0].start+16))=8;
    NativeFixture wrong_c2=wrong_c1; reject_target(wrong_c1); reject_target(wrong_c2);
    std::string inputs,parameters;
    for (unsigned i=0;i<10;++i) {
        if (i) { inputs+=' '; parameters+=' '; }
        inputs+="ptr u64"; parameters+="[p"+std::to_string(i)+" ptr] [n"+std::to_string(i)+" u64]";
    }
    std::string file_inputs,file_parameters;
    for (unsigned i=0;i<12;++i) {
        if (i) { file_inputs+=' '; file_parameters+=' '; }
        file_inputs+="ptr"; file_parameters+="[p"+std::to_string(i)+" ptr]";
    }
    std::string build_term="[s ret [[u8 '0'] [u64 '1'] [u64 '1']]]";
    std::string file_term="[s ret [[u64 '0'] [u64 '0'] [u64 '0'] [u64 '0']]]";
    std::string build_block="[b ["+parameters+"] [] "+build_term+"]";
    std::string file_block="[b ["+file_parameters+"] [] "+file_term+"]";
    std::string build_fn="[fn build ["+inputs+"] [u8 u64 u64] WinBuildV1 ["+build_block+"]]";
    std::string files_fn="[fn files ["+file_inputs+"] [u64 u64 u64 u64] WinFilesV1 ["+file_block+"]]";
    std::string file_source=module(build_fn+" "+files_fn,"build");
    Program files=one(file_source); auto file_valid=native_fixture(files);
    verify_target_bytes(files,file_valid.image,file_valid.map,file_valid.origins);
    auto corrupt=file_valid; corrupt.image[0x2700]^=1;
    bool refused=false; try { verify_target_bytes(files,corrupt.image,corrupt.map,corrupt.origins); } catch (const Error&) { refused=true; }
    require(refused,"cold file service mutation accepted");
}
void finite_controls() {
    auto p=um16_source("!u1\nconst 1 1\naddw 2 0 1\nret 2 0 1\n");
    UState state; state.registers[0]=65535; while (!state.ended) um16_step(p,state);
    require(state.ticks==3 && state.outputs==std::array<uint16_t,3>{0,65535,1},"independent UM16 modular and return control");
    um16_coverage(p);
    auto bytes=std::vector<uint8_t>{'U','M','1','6',1,0,3,0,1,1,1,0,3,2,0,1,18,2,0,1};
    auto binary=um16_binary(bytes); require(binary.code.size()==3,"UM16 independent wire vector");
    bool refused=false; bytes[5]=1; try { um16_binary(bytes); } catch (const Error&) { refused=true; } require(refused,"UM16 reserved header byte accepted");
    refused=false; try { um16_source("!u1\nret 0 0 0\n\n"); } catch (const Error&) { refused=true; } require(refused,"UM16 empty instruction row accepted");
    // One source return, one counter increment, and the prescribed four results.
    auto return_source=um16_source("!u1\nret 0 0 0\n");
    const std::vector<uint8_t> module_bytes={
        0,0x61,0x73,0x6d,1,0,0,0,
        1,9,1,0x60,1,0x7f,4,0x7f,0x7f,0x7f,0x7f,
        3,2,1,0,
        7,7,1,3,'r','u','n',0,0,
        10,22,1,20,1,16,0x7f,0x20,16,0x41,1,0x6a,0x21,16,
        0x20,0,0x20,0,0x20,0,0x20,16,0x0f,0x0b};
    auto wasm=decode_w1(module_bytes,return_source); replay_w1(return_source,wasm);
    auto wrong=module_bytes; wrong[wrong.size()-3]=0; // Return register0 instead of the logical counter.
    refused=false; try { replay_w1(return_source,decode_w1(wrong,return_source)); } catch (const Error&) { refused=true; }
    require(refused,"W1 wrong terminal time accepted");
    auto extra=module_bytes; extra.push_back(0);
    refused=false; try { decode_w1(extra,return_source); } catch (const Error&) { refused=true; }
    require(refused,"W1 extra trailing section accepted");
}
void native_finite_controls() {
    auto split=um16_source("!u1\nconst 1 2048\nule 2 0 1\nbr0 2 6\nsubw 3 1 0\nmov 4 0\nret 6 4 3\nconst 5 1\nret 5 6 6\n");
    auto words=[](std::initializer_list<uint32_t> input) { std::vector<uint8_t> bytes; for(auto w:input)for(unsigned j=0;j<4;++j)bytes.push_back(static_cast<uint8_t>(w>>(8*j)));return bytes; };
    auto rv=words({0x00100293,0x00b29293,0x00a2ea63,0x40a28633,0x00050593,0x00000513,0x0100006f,0x00100513,0x00000593,0x00000613});
    replay_native(split,decode_rv64(rv));
    auto arm=words({0x52810003,0x6b03001f,0x540000a8,0x4b000062,0x2a0003e1,0x52800000,0x14000004,0x52800020,0x52800001,0x52800002});
    replay_native(split,decode_arm64(arm));
    std::vector<uint8_t> x64={0x81,0xff,0x00,0x08,0x00,0x00,0x77,0x10,0xb9,0x00,0x08,0x00,0x00,0x29,0xf9,0x89,0xfa,0x31,0xc0,0xe9,0x0f,0,0,0,0xb8,1,0,0,0,0xba,0,0,0,0,0xb9,0,0,0,0};
    replay_native(split,decode_x64_region(x64));
    auto wrong=x64;wrong[6]=0x76;
    bool refused=false;try{replay_native(split,decode_x64_region(wrong));}catch(const Error&){refused=true;}require(refused,"x86 reversed guard accepted");
    auto trap=x64;trap.push_back(0xcc);refused=false;try{decode_x64_region(trap);}catch(const Error&){refused=true;}require(refused,"x86 cold trap accepted");
    auto extension=rv;extension[0]=0x73;refused=false;try{decode_rv64(extension);}catch(const Error&){refused=true;}require(refused,"RV64 system instruction accepted");
    std::vector<uint8_t> uninitialized={0x89,0xc0};auto raw=decode_x64_region(uninitialized);std::vector<uint8_t> hits(raw.code.size(),0);
    refused=false;try{run_native(raw,0,hits);}catch(const Error&){refused=true;}require(refused,"x86 arbitrary scratch dependence accepted");
}
void package_and_monitor_controls() {
    auto closed=one(module(returned_function("f","u8","7","C")));auto raw=std::vector<uint8_t>(closed.modules[0].bytes.begin(),closed.modules[0].bytes.end());auto descriptor="!1 (format trame.sources/1 modules [[f.trame "+atom(sha256(raw))+"]])";check_source_descriptor(closed,std::vector<uint8_t>(descriptor.begin(),descriptor.end()));auto substitute=one(module(returned_function("f","u8","8","C")));bool source_refused=false;try{check_source_descriptor(substitute,std::vector<uint8_t>(descriptor.begin(),descriptor.end()));}catch(const Error&){source_refused=true;}require(source_refused,"typed original compiler source replacement accepted under old descriptor");
    auto p=um16_source("!u1\nconst 1 7\nret 1 0 1\n");auto costs=ledger(p);
    require(costs.words.size()==136 && costs.words[0]==2 && costs.words[1]==131072 && costs.words[2]==2 && costs.words[4]==3 && costs.words[5]==3 && costs.words[6]==0,"independent exact finite ledger totals");
    require(costs.words[8]==0 && costs.words[9]==0 && costs.words[72]==65536 && costs.paths.size()==131072 && costs.paths[0]==3 && costs.paths[1]==0,"finite paths and first witnesses");
    require(peak_live(p)==2,"backward peak live-cell metric");
    auto identity=um16_source("!u1\nret 0 0 0\n");auto native=decode_x64_region({0x89,0xf8,0x89,0xfa,0x89,0xf9});std::vector<uint8_t> map;append64(map,0);append64(map,0);append64(map,6);check_native_map(identity,native,map);
    auto zeros=um16_source("!u1\nret 1 1 1\n");auto zero_native=decode_x64_region({0x31,0xf6,0x89,0xf0,0x89,0xf2,0x89,0xf1});map.clear();for(uint64_t word:{64,0,2,0,2,8})append64(map,word);check_native_map(zeros,zero_native,map);
    const std::string source="!s1 (name Echo entry echo decls [[fn echo [u8] [u8] C [[b [[x u8]] [] [s ret [x]]]]]])";
    auto echo=monitored_source(source,{source.size()});require(echo.linked==source,"single monitored source bytes preserved");auto product=monitor_product(echo);require(product.code.size()==84 && product.sites.size()==3 && product.map.size()==64,"public84-byte monitored echo template");
    std::string job="!1 (args [[int '255']] buffers [] format rivo.job/1 fuel 1)";std::vector<uint8_t> job_bytes(job.begin(),job.end());
    require(monitored_result(echo,job_bytes)=="!1 (buffers [] format rivo.result/1 returns [[int '255']] status ok ticks 1 trace [[Echo echo s]])","independent monitored echo result");
    job="!1 (args [[int '255']] buffers [] format rivo.job/1 fuel 0)";job_bytes.assign(job.begin(),job.end());
    require(monitored_result(echo,job_bytes)=="!1 (buffers [] format rivo.result/1 returns [] status fuel ticks 0 trace [])","monitored fuel stops before logical observation");
}
void revision2_controls() {
    std::string source="!k2 (\nname demo\nentry sum\nconst ()\ndecls :\n  fn sum i a b ::\n    let total add a b; return total\n)\n";
    auto parsed=Revision2Reader(source).read();require(parsed.profile=='k' && parsed.root.field("decls",0).items.size()==1,"independent revision2 function/row decoding");
    auto checked=KernelChecker().check(parsed);require(checked.functions.size()==1 && checked.functions[0].parameters.size()==2,"independent lexical CPU kernel typing");
    std::string primitive="[s [[z i32]] [add] [x y]]";
    std::string block="[h [[x i32] [y i32]] ["+primitive+"] [r ret [z]]]";
    std::string expanded="!s1 (name demo entry sum decls [[fn sum [i32 i32] [i32] sum_contract ["+block+"]]])";
    auto program_graph=SourceDecoder().decode(expanded,{expanded.size()});KernelCorrespondence(checked,program_graph).check();
    auto wrong_expansion=expanded;wrong_expansion.replace(wrong_expansion.find("[add]"),5,"[sub]");bool wrong_rejected=false;try{auto wrong_graph=SourceDecoder().decode(wrong_expansion,{wrong_expansion.size()});KernelCorrespondence(checked,wrong_graph).check();}catch(const Error&){wrong_rejected=true;}require(wrong_rejected,"typed but incorrect kernel expansion accepted");
    const auto& fn=parsed.root.field("decls",0).items[0];require(fn.items.size()==5 && fn.items[2].text=="i32" && fn.items[3].items.size()==2 && fn.items[4].items.size()==2,"revision2 typed function shape and semicolon rows");
    require(fn.items[4].items[0].items[2].items[0].text=="add","revision2 nested prefix expression");
    auto refuse=[&](std::string text){bool stopped=false;try{Revision2Reader(std::move(text)).read();}catch(const Error&){stopped=true;}require(stopped,"malformed revision2 syntax accepted");};
    auto old=source;old[2]='1';refuse(old);auto tabs=source;tabs.insert(tabs.find("let total"),"\t");refuse(tabs);
    refuse("!k2 (name demo entry x const () decls [x])");
    refuse("!k2 (name demo name other)");
    refuse("!k2 uses helper:2 (name demo entry x const () decls :0)");
    std::string proof="!k2 (\nname Proof\nentry identity\nconst ()\ndecls :\n  fn identity b x ::\n    let truth and + +; let opposite inv truth; return and eq x x inv opposite\n)";
    auto program=KernelChecker().check(Revision2Reader(proof).read());PureKernelEvaluator evaluator(program);require(evaluator.prove("identity",{32})==32,"independent finite original-source bool/eager evaluation");
    std::string false_proof="!k2 (\nname Proof\nentry false_case\nconst ()\ndecls :\n  fn false_case b x ::\n    return lt x 3\n)";
    auto counterexample=KernelChecker().check(Revision2Reader(false_proof).read());PureKernelEvaluator disprover(counterexample);bool stopped=false;try{disprover.prove("false_case",{4});}catch(const Error& e){stopped=e.kind=="counterexample" && e.part==3;}require(stopped,"finite verifier did not retain smallest counterexample");
    std::string choice="!k2 (name Cond entry choose const () decls :\n  fn choose i test:b ::\n    otherwise test ::\n      return 1\n    ::\n      return 0\n)";
    auto conditional=KernelChecker().check(Revision2Reader(choice).read());require(conditional.functions[0].body.items[0].items.size()==4,"two multiline conditional body operands");
}
void graphics_controls(){
    std::string source="!g2 (name G bindings :0 decls :\n  fn v f4 a b ::\n    return v4 zero zero zero one\nentries ::\n  vertex 'v'\n)";
    auto original=std::vector<uint8_t>(source.begin(),source.end());std::vector<uint32_t> words={0x07230203,0x00010300,0,27,0};
    auto emit=[&](uint16_t opcode,std::initializer_list<uint32_t> args){words.push_back((static_cast<uint32_t>(args.size()+1)<<16)|opcode);words.insert(words.end(),args);};
    emit(17,{1});
    std::string set="GLSL.std.450";std::vector<uint32_t> encoded(1+(set.size()+4)/4,0);encoded[0]=1;for(size_t j=0;j<set.size();++j)encoded[1+j/4]|=uint32_t(static_cast<unsigned char>(set[j]))<<(8*(j%4));words.push_back((static_cast<uint32_t>(encoded.size()+1)<<16)|11);words.insert(words.end(),encoded.begin(),encoded.end());
    emit(14,{0,1});emit(15,{0,22,'v',13,14,15,16});
    emit(71,{13,11,42});emit(71,{14,11,43});emit(71,{15,11,0});emit(71,{16,30,0});emit(71,{16,14});
    emit(19,{2});emit(21,{3,32,1});emit(22,{4,32});emit(23,{5,4,4});emit(33,{6,5,3,3});emit(33,{7,2});emit(32,{8,1,3});emit(32,{9,3,5});emit(32,{10,3,3});emit(43,{4,11,0});emit(43,{4,12,0x3f800000});
    emit(59,{8,13,1});emit(59,{8,14,1});emit(59,{9,15,3});emit(59,{10,16,3});size_t global_end=words.size();
    emit(54,{5,17,0,6});emit(55,{3,18});emit(55,{3,19});emit(248,{20});size_t constructor=words.size();emit(80,{5,21,11,11,11,12});emit(254,{21});emit(56,{});
    emit(54,{2,22,0,7});emit(248,{23});emit(61,{3,24,13});emit(61,{3,25,14});emit(62,{16,25});emit(57,{5,26,17,24,25});emit(62,{15,26});emit(253,{});emit(56,{});
    auto bytes=[](const std::vector<uint32_t>& input){std::vector<uint8_t> result;for(auto word:input)for(unsigned j=0;j<4;++j)result.push_back(static_cast<uint8_t>(word>>(8*j)));return result;};
    verify_graphics(original,bytes(words));auto wrong=words;wrong[constructor+6]=11;bool refused=false;try{verify_graphics(original,bytes(wrong));}catch(const Error&){refused=true;}require(refused,"valid typed shader with wrong constructor lane accepted");
    auto surplus=words;surplus[3]=28;surplus.insert(surplus.begin()+global_end,{(4u<<16)|43u,3u,27u,7u});refused=false;try{verify_graphics(original,bytes(surplus));}catch(const Error&){refused=true;}require(refused,"source-unjustified SPIR-V constant accepted");
    Node reserved;reserved.kind=Node::String;reserved.text="fNaN";refused=false;try{graphics_identifier(reserved);}catch(const Error&){refused=true;}require(refused,"nonfinite f-prefixed identifier accepted");
}
void compute_controls(){
    std::string app="!d2 (name App title Device kernels :1 C graphics G memory ::\n  events input; words status 1\nimages :0 labels :0 report status entries ::\n  main 1 1 1 0 0 :0 :0\nindirect :0 startup :0 frame ::\n  run main 1 1 1\nloop ::\n  poll input\n  draw vertex_main fragment_main display 3 1 opaque always\n  present\n)";
    std::string compute="!c2 (name C const () decls :\n  fn main v ::\n    ret\n)";
    std::string graphics="!g2 (name G bindings :0 decls :\n  fn vertex_main f4 vertex instance ::\n    return v4 zero zero zero one\n  fn fragment_main f4 uv:f2 instance ::\n    return v4 zero zero zero one\nentries ::\n  vertex 'vertex_main'\n  fragment 'fragment_main'\n)";
    auto bytes=[](const std::string& value){return std::vector<uint8_t>(value.begin(),value.end());};std::vector<std::vector<uint8_t>> parts={bytes(app),bytes(compute),bytes(graphics)};auto subject=DeviceReader().read(parts);ComputeSourceChecker(subject).check();auto plan=device_plan(subject);auto fields=word_file(plan);require(fields[0]==0x314e414c50415254ull && fields[1]==10 && fields[3]==2 && fields[4]==0 && fields[6]==1 && fields[10]==1 && fields[12]==1 && fields[14]==1 && fields[17]==58 && fields[26]==fields.size(),"independent source graph plan header/table bounds");
    std::vector<uint32_t> words={0x07230203,0x00010300,0,18,0};auto emit=[&](uint16_t opcode,std::initializer_list<uint32_t> args){words.push_back((static_cast<uint32_t>(args.size()+1)<<16)|opcode);words.insert(words.end(),args);};emit(17,{1});emit(11,{5,0x4c534c47,0x6474732e,0x3035342e,0});emit(14,{0,1});emit(15,{5,16,0x6e69616d,0});emit(16,{16,17,1,1,1});emit(71,{8,6,4});emit(71,{9,2});emit(72,{9,0,35,0});emit(71,{13,34,0});emit(71,{13,33,2});emit(19,{1});emit(21,{2,32,1});emit(20,{3});emit(23,{4,2,3});size_t extent=words.size();emit(43,{2,7,897});emit(28,{8,2,7});emit(30,{9,8});emit(32,{10,12,9});emit(32,{11,6,2});emit(33,{12,1});emit(59,{10,13,12});emit(59,{11,14,6});emit(43,{2,15,0});emit(54,{1,16,0,12});emit(248,{17});size_t initializer=words.size();emit(62,{14,15});emit(253,{});emit(56,{});
    auto binary=[](const std::vector<uint32_t>& image){std::vector<uint8_t> result;for(auto value:image)for(unsigned j=0;j<4;++j)result.push_back(static_cast<uint8_t>(value>>(8*j)));return result;};verify_compute_modules(subject,{binary(words)});bool refused=false;auto wrong=words;wrong[extent+3]=896;try{verify_compute_modules(subject,{binary(wrong)});}catch(const Error&){refused=true;}require(refused,"private command/fault extent mutation accepted");wrong=words;wrong[initializer+1]=13;refused=false;try{verify_compute_modules(subject,{binary(wrong)});}catch(const Error&){refused=true;}require(refused,"fuel initializer redirected to private storage accepted");wrong=words;wrong.insert(wrong.end()-1,(1u<<16)|255u);refused=false;try{verify_compute_modules(subject,{binary(wrong)});}catch(const Error&){refused=true;}require(refused,"extra cold instruction after compute return accepted");
    auto bad_parts=parts;std::string unused="!c2 (name C const () decls :\n  fn cold v ::\n    return 0\n  fn main v ::\n    ret\n)";bad_parts[1]=bytes(unused);refused=false;try{auto bad=DeviceReader().read(bad_parts);ComputeSourceChecker(bad).check();}catch(const Error&){refused=true;}require(refused,"unused malformed compute helper accepted");
    std::string phase=app;size_t declaration=phase.find("indirect :0");phase.replace(declaration,11,"indirect ::\n  dispatch 1 1 1\n");size_t dispatch=phase.find("run main 1 1 1");phase.replace(dispatch,14,"via main dispatch");bad_parts=parts;bad_parts[0]=bytes(phase);refused=false;try{DeviceReader().read(bad_parts);}catch(const Error&){refused=true;}require(refused,"indirect dispatch without source producer accepted");
}
void surface_controls(){
    std::string app="!a2 (name App title Surface kernels :1 C graphics G memory ::\n  events input; words state 1\nimages :0 labels :0 init :2 call initialize check :2 call constant_word bench :2 call constant_word proofs ::\n  identity 2\nstate :1 state loop ::\n  poll input\n  draw vertex_main fragment_main display 3 1 opaque always\n  present\n)";
    std::string cpu="!k2 (name C entry initialize const () decls :\n  fn initialize v ::\n    ret\n  fn constant_word i ::\n    return 0\n  fn identity b x ::\n    return eq x x\n)";
    std::string graphics="!g2 (name G bindings :0 decls :\n  fn vertex_main f4 vertex instance ::\n    return v4 zero zero zero one\n  fn fragment_main f4 uv:f2 instance ::\n    return v4 zero zero zero one\nentries ::\n  vertex 'vertex_main'\n  fragment 'fragment_main'\n)";
    auto bytes=[](const std::string& value){return std::vector<uint8_t>(value.begin(),value.end());};std::vector<std::vector<uint8_t>> parts={bytes(app),bytes(cpu),bytes(graphics)};auto subject=SurfaceReader().read(parts);require(subject.commands.size()==3 && subject.state==2 && subject.predicates[0].cases==2,"surface command/domain/state decoding");
    std::string runtime="!s1 (name Runtime entry run decls [\n[fn run [] [] R [[b [] [] [s ret []]]]]])";
    std::vector<std::string> declarations={"[fn K_initialize [] [] K_initialize_contract [[b [] [] [s ret []]]]]","[fn K_constant_word [] [i32] K_constant_word_contract [[b [] [] [s ret [[i32 '0']]]]]]","[fn K_identity [i32] [bool] K_identity_contract [[b [[x i32]] [[s [[ok bool]] [eq] [x x]]] [t ret [ok]]]]]"};size_t insertion=runtime.find("[\n")+1;std::string linked=runtime.substr(0,insertion);for(auto& declaration:declarations)linked+=' '+declaration;linked+=runtime.substr(insertion);auto expanded=surface_expansion(subject,bytes(linked),bytes(runtime));prove_surface_predicates(subject,expanded);require(subject.predicates[0].ticks==4,"surface serialized finite tick total");auto plan=word_file(surface_plan(subject));require(plan[1]==11 && plan[16]==2 && plan[12]==0 && plan[23]==plan[26] && plan[plan[26]]==3 && plan[plan[26]+2]==1,"surface extension shape and zero compute closure");
    auto append32=[](std::vector<uint8_t>& output,uint32_t value){for(unsigned j=0;j<4;++j)output.push_back(static_cast<uint8_t>(value>>(j*8)));};std::vector<uint8_t> native;append64(native,2);append64(native,1);append64(native,2);for(unsigned j=0;j<2;++j){append32(native,1);append64(native,2);}append64(native,4);std::istringstream predicates(as_text(native));BinaryObservation predicate_observation(predicates);prove_surface_predicates(subject,expanded,&predicate_observation);bool refused=false;auto wrong=native;wrong[24]=0;std::istringstream bad_predicates(as_text(wrong));BinaryObservation bad_observation(bad_predicates);try{prove_surface_predicates(subject,expanded,&bad_observation);}catch(const Error&){refused=true;}require(refused,"wrong native finite Boolean accepted");
    std::vector<uint8_t> witness;append32(witness,0);auto emission=[&](uint32_t result,uint64_t fuel){append32(witness,result);append64(witness,fuel);append32(witness,0);};emission(0,UINT64_C(7999999999));emission(0,UINT64_C(63999999999));for(unsigned i=0;i<6;++i){if(i<4)emission(0,UINT64_C(3999999999));emission(1,UINT64_C(4000000000));}std::istringstream stream(as_text(witness));BinaryObservation observation(stream);SurfaceReplay replay(subject,expanded);replay.witness(observation,{});wrong=witness;wrong[4+12]=1;std::istringstream bad_stream(as_text(wrong));BinaryObservation bad_stream_observation(bad_stream);SurfaceReplay second(subject,expanded);refused=false;try{second.witness(bad_stream_observation,{});}catch(const Error&){refused=true;}require(refused,"native gameplay state corruption accepted");
    auto full=parts;full.push_back(bytes(runtime));auto bound=bound_application_inputs(full,bytes(runtime));require(bound.surface && bound.subjects.size()==3,"separately selected support source binding");refused=false;try{bound_application_inputs(full,bytes(runtime+" "));}catch(const Error&){refused=true;}require(refused,"different selected runtime accepted");auto changed=linked;size_t scalar=changed.find("[i32 '0']");changed[scalar+6]='1';refused=false;try{surface_expansion(subject,bytes(changed),bytes(runtime));}catch(const Error&){refused=true;}require(refused,"typed CPU expansion substitution accepted");
    std::string guide="!b2 (name App target windows-x64-vulkan13 entry main sources :3 main C G requires :1 Required build :1 Build play :1 Play notes :1 Notes verify :\n  :4 1 0 1 0\n)";auto guide_bytes=bytes(guide);auto project=SurfaceReader().read(parts,&guide_bytes);require(project.workloads.size()==1 && project.workloads[0].steps==1,"surface exact project workload decoding");guide.replace(guide.find(":4 1 0 1 0"),10,":4 neg 0 0 1 0");guide_bytes=bytes(guide);refused=false;try{SurfaceReader().read(parts,&guide_bytes);}catch(const Error&){refused=true;}require(refused,"project negative zero accepted");
    std::string memory="!k2 (name M entry bump const () decls :\n  fn bump v target:m ::\n    put target 0 ++ target.0 1\n    ret\n)";auto memory_source=KernelChecker().check(Revision2Reader(memory).read());PureKernelEvaluator memory_machine(memory_source);SurfaceMemory buffers={{7}};require(memory_machine.invoke_buffers(0,{0},buffers)==0 && buffers[0][0]==8,"independent original CPU loan load/store replay");
}
void systems_controls(){
    auto bytes=[](const std::string& value){return std::vector<uint8_t>(value.begin(),value.end());};auto contract=[](std::vector<SystemType> input,std::vector<SystemType> output,uint64_t effects){SystemContract c;c.identity="public-control";c.authority="development-only";c.bytes=1;c.inputs=std::move(input);c.outputs=std::move(output);c.effects=effects;return c;};auto task=[](uint64_t actor){SystemChoice c;c.actor=actor;return c;};
    SystemResources ledger(16);SystemHolder a{SystemHolder::Frame,1},b{SystemHolder::Frame,2};auto allocation=ledger.create(4,4,a);ledger.store({0,allocation},{5},Wide(17),a);ledger.transfer(allocation,0,4,a,b,{Wide(1),1});require(ledger.load({0,allocation},{5},a)==Wide(17) && ledger.load({0,allocation},{5},b)==Wide(17),"exact shared reads");bool refused=false;try{ledger.store({0,allocation},{3},Wide(1),a);}catch(const Error&){refused=true;}require(refused,"fractional writer accepted");ledger.transfer(allocation,0,4,b,a,{Wide(1),1});ledger.retire(allocation,a);auto fresh=ledger.create(4,4,a);require(fresh!=allocation,"allocation identity reused");refused=false;try{ledger.load({0,allocation},{3},a);}catch(const Error&){refused=true;}require(refused,"stale pointer revived after reuse");refused=false;try{system_share_add({left(Wide(1),127),127},{left(Wide(1),127),127});}catch(const Error&){refused=true;}require(refused,"128-bit dyadic sum wrapped into a valid share");
    std::string channels="!s1 (name Channels entry root decls [[fn root [] [u32] RC [[b [] [[create [[tx [tx [u32]]] [rx [rx [u32]]]] [channel [u32]] []] [spawn [[child [task [u32]]]] [spawn receive] [rx]] [publish [] [post] [tx [u32 '9']]] [join [[result u32]] [join] [child]]] [done ret [result]]]]] [fn receive [[rx [u32]]] [u32] CC [[b [[rx [rx [u32]]]] [[take [[value u32]] [take] [rx]]] [done ret [value]]]]]])";
    SystemType rx;rx.kind=SystemKind::Rx;rx.tuple={system_scalar(5)};SystemContracts contracts={{"RC",contract({}, {system_scalar(5)},UINT64_MAX)},{"CC",contract({rx},{system_scalar(5)},UINT64_MAX)}};auto source=SystemsDecoder().decode(bytes(channels),contracts);SystemModels models;models.functions["RC"]={"public-control",{}, {}};models.functions["CC"]={"public-control",{}, {}};SystemsMachine machine(source,models);auto result=machine.run({}, {},{task(0),task(0),task(0),task(1),task(1),task(0),task(0)});require(result.completed==7 && result.results.size()==1 && result.results[0].bits==Wide(9),"scheduled channel/spawn/join values and ticks");refused=false;try{SystemsMachine invalid(source,models);invalid.run({}, {},{task(0),task(0),task(1)});}catch(const Error& e){refused=e.kind=="schedule";}require(refused,"blocked receive selected as enabled transition");
    std::string linear="!s1 (name Linear entry f decls [[fn f [] [] FC [[b [] [[make [[tx [tx []]] [rx [rx []]]] [channel []] []]] [next go [end [tx tx rx]]]] [end [[a [tx []]] [b [tx []]] [r [rx []]]] [] [done ret []]]]]])";contracts={{"FC",contract({}, {},UINT64_MAX)}};refused=false;try{SystemsDecoder().decode(bytes(linear),contracts);}catch(const Error&){refused=true;}require(refused,"linear handle duplicated on one edge accepted");
    std::string layout="!s1 (name Layout entry f decls [[static value [record [[a u8] [b u32]]] '0100000002000000'] [fn f [] [] FC [[b [] [] [done ret []]]]]])";SystemsDecoder().decode(bytes(layout),contracts);layout[layout.find("01000000")+3]='1';refused=false;try{SystemsDecoder().decode(bytes(layout),contracts);}catch(const Error&){refused=true;}require(refused,"nonzero implicit static padding accepted");
    std::string dma="!s1 (name Dma entry main decls [[import dev device DC] [fn main [ptr] [] FC [[b [[p ptr]] [[submit [[t [ticket dev]]] [submit dev in] [p [u64 '4']]] [finish [[status u16] [count u64]] [finish dev] [t]] [read [[x u8]] [load u8] [p]]] [done ret []]]]]])";SystemContract device;device.kind=SystemImport::Device;device.identity="public-device";device.authority="development-only";device.bytes=1;contracts={{"DC",device},{"FC",contract({system_scalar(2)},{},UINT64_MAX)}};auto dma_source=SystemsDecoder().decode(bytes(dma),contracts);SystemModels dma_models;dma_models.functions["FC"]={"public-control",{}, {}};SystemDeviceModel transition;transition.identity="public-device";transition.dma=true;transition.separate_visibility=true;transition.maximum=4;transition.statuses={0};dma_models.devices[0]=transition;SystemInitialObject object;object.alignment=4;object.bytes.resize(4);object.initialized.resize(4);SystemChoice complete;complete.kind=SystemChoice::Completion;complete.actor=0;complete.ticket=0;complete.count=2;complete.bytes={1,2};complete.visible=false;SystemChoice visible;visible.kind=SystemChoice::Visibility;visible.actor=0;visible.ticket=0;SystemsMachine dma_machine(dma_source,dma_models);auto dma_result=dma_machine.run({{system_scalar(2),Wide(0,0)}},{object},{task(0),complete,visible,task(0),task(0),task(0)});require(dma_result.completed==6 && dma_machine.resources().objects[0].initialized==std::vector<uint8_t>({1,1,0,0}),"partial DMA initialization and delayed visibility");refused=false;try{SystemsMachine premature(dma_source,dma_models);premature.run({{system_scalar(2),Wide(0,0)}},{object},{task(0),complete,task(0)});}catch(const Error& e){refused=e.kind=="schedule";}require(refused,"finish before device visibility accepted");auto suffix=dma;std::string load="[read [[x u8]] [load u8] [p]]";auto read=suffix.find(load);suffix.replace(read,load.size(),"[offset [[q ptr]] [off] [p [i128 '2']]] [read [[x u8]] [load u8] [q]]");auto suffix_source=SystemsDecoder().decode(bytes(suffix),contracts);refused=false;try{SystemsMachine partial(suffix_source,dma_models);partial.run({{system_scalar(2),Wide(0,0)}},{object},{task(0),complete,visible,task(0),task(0),task(0),task(0)});}catch(const Error& e){refused=e.kind=="uninitialized";}require(refused,"uninitialized DMA suffix read accepted");
    std::string root="[fn root [ptr] [] RC [[b [[p ptr]] [[make [[tx [tx [ptr]]] [rx [rx [ptr]]]] [channel [ptr]] []] [spawn [[child [task [ptr]]]] [spawn receiver] [rx]] [publish [] [post] [tx p]] [offset [[q ptr]] [off] [p [i128 '2']]] [write [] [store u8] [q [u8 '7']]] [join [[returned ptr]] [join] [child]]] [done ret []]]]]";std::string receiver="[fn receiver [[rx [ptr]]] [ptr] CC [[b [[rx [rx [ptr]]]] [[take [[p ptr]] [take] [rx]] [write [] [store u8] [p [u8 '9']]]] [done ret [p]]]]]";std::string publication="!s1 (name Publish entry root decls ["+root+" "+receiver+"])";SystemType receive_ptr;receive_ptr.kind=SystemKind::Rx;receive_ptr.tuple={system_scalar(2)};contracts={{"RC",contract({system_scalar(2)},{},UINT64_MAX)},{"CC",contract({receive_ptr},{system_scalar(2)},UINT64_MAX)}};auto publish_source=SystemsDecoder().decode(bytes(publication),contracts);SystemModels publish_models;publish_models.functions["RC"]={"public-control",{}, {}};SystemGrantRule half;half.length=2;auto returned_half=half;returned_half.reference=SystemGrantRule::Output;publish_models.functions["CC"]={"public-control",{},{returned_half}};publish_models.channels[{0,"make"}]={half};object.bytes.assign(4,0xa5);object.initialized.assign(4,1);SystemsMachine published(publish_source,publish_models);auto publication_result=published.run({{system_scalar(2),Wide(0,0)}},{object},{task(0),task(0),task(0),task(1),task(1),task(1),task(0),task(0),task(0),task(0)});require(publication_result.completed==10 && published.resources().objects[0].bytes==std::vector<uint8_t>({9,0xa5,7,0xa5}),"ordered partial publication and joined rights return");auto retained=publication;auto write=retained.find("[q [u8 '7']]");retained[write+1]='p';auto retained_source=SystemsDecoder().decode(bytes(retained),contracts);refused=false;try{SystemsMachine stale_grant(retained_source,publish_models);stale_grant.run({{system_scalar(2),Wide(0,0)}},{object},{task(0),task(0),task(0),task(0),task(0)});}catch(const Error& e){refused=e.kind=="grant";}require(refused,"sender writes through retained address after publication");
    std::string deadlock="!s1 (name Deadlock entry root decls [[fn root [] [] RC [[b [] [[c1 [[t1 [tx []]] [r1 [rx []]]] [channel []] []] [c2 [[t2 [tx []]] [r2 [rx []]]] [channel []] []] [a [[a [task []]]] [spawn worker] [r1 t2]] [b [[b [task []]]] [spawn worker] [r2 t1]] [ja [] [join] [a]] [jb [] [join] [b]]] [done ret []]]]] [fn worker [[rx []] [tx []]] [] CC [[b [[rx [rx []]] [tx [tx []]]] [[take [] [take] [rx]] [post [] [post] [tx]]] [done ret []]]]]])";SystemType empty_rx,empty_tx;empty_rx.kind=SystemKind::Rx;empty_tx.kind=SystemKind::Tx;contracts={{"RC",contract({}, {},UINT64_MAX)},{"CC",contract({empty_rx,empty_tx},{},UINT64_MAX)}};auto deadlocked_source=SystemsDecoder().decode(bytes(deadlock),contracts);SystemModels deadlock_models;deadlock_models.functions["RC"]={"public-control",{}, {}};deadlock_models.functions["CC"]={"public-control",{}, {}};refused=false;try{SystemsMachine waiting(deadlocked_source,deadlock_models);waiting.run({}, {},{task(0),task(0),task(0),task(0)});}catch(const Error& e){refused=e.kind=="deadlock";}require(refused,"reachable mutual wait hidden by schedule exhaustion or idle ticks");
    std::string escape="!s1 (name Escape entry f decls [[fn f [] [ptr] FC [[b [] [[stack [[p ptr]] [stack '8'] [[u64 '1']]]] [done ret [p]]]]]])";contracts={{"FC",contract({}, {system_scalar(2)},UINT64_MAX)}};auto escaped_source=SystemsDecoder().decode(bytes(escape),contracts);SystemModels escaped_model;escaped_model.functions["FC"]={"public-control",{}, {}};refused=false;try{SystemsMachine escaped(escaped_source,escaped_model);escaped.run({}, {},{task(0),task(0)});}catch(const Error& e){refused=e.kind=="lifetime";}require(refused,"stack pointer escaped its frame");
}
void scheduled_wire_controls(){
    {SystemResources resources(8);SystemHolder original{SystemHolder::Frame,0},recipient{SystemHolder::Frame,1};uint64_t object=resources.create(4,4,original);resources.transfer(object,0,4,original,recipient,{},true);require(resources.object(object).disposal==recipient,"zero-share separate disposal transfer");bool blocked=false;try{resources.retire(object,recipient);}catch(const Error&){blocked=true;}require(blocked,"disposal alone supplied ordinary write shares");blocked=false;try{resources.transfer(object,0,5,original,recipient,{});}catch(const Error&){blocked=true;}require(blocked,"zero share skipped allocation range checking");resources.transfer(object,0,4,recipient,original,{},true);resources.retire(object,original);}
    auto bytes=[](const std::string& value){return std::vector<uint8_t>(value.begin(),value.end());};auto digest="'"+std::string(64,'0')+"'";
    std::string fn="[fn main [] [u8] FC [[entry [] [[read [[x u8]] [io_read dev status] []]] [done ret [x]]]]]";auto source=module("[import dev device DC] "+fn,"main");auto subject=scheduled_subject(bytes(source),{source.size()});
    std::string contracts="[[DC device Development 1 "+digest+" [] [] 512 [] [] [[status read u8]]] [FC fn Development 1 "+digest+" [] [u8] 512 [] [] []]]";
    std::string prefix="!1 (format trame.run/1 args [] objects [] contracts "+contracts+" channels [] services [[device 0]] ports [[0 status read 1 0]] ";auto job=prefix+"faults [[noise 0 status 0]] schedule [[flip noise 0 status 0] [task 0 0] [task 0 0]] fuel 10)";
    auto product=scheduled_product(subject,bytes(job));require(product.result=="!1 (format trame.result/1 returns [[0 0]] ticks 3)","source-bound modeled port flip result");require(product.map.size()==128 && read64(product.map.data()+8)==1 && read64(product.map.data()+48)==1 && read64(product.map.data()+56)==512,"original declaration/service effect map");require(read64(product.events.data()+16)==8 && read64(product.events.data()+32)==3 && product.events.size()==224,"modeled flip operation and ordered event codec");
    bool refused=false;auto bad=job;bad.replace(bad.find("[noise 0 status 0]"),18,"[noise 0 status 8]");try{scheduled_product(subject,bytes(bad));}catch(const Error&){refused=true;}require(refused,"out-of-width modeled fault admitted");
    bad=job;bad.replace(bad.find("[flip noise 0 status 0]"),23,"[flip other 0 status 0]");refused=false;try{scheduled_product(subject,bytes(bad));}catch(const Error&){refused=true;}require(refused,"unselected modeled fault identity admitted");
    bad=job;bad.replace(bad.find("[] [] 512"),9,"[] [] 0");refused=false;try{scheduled_product(subject,bytes(bad));}catch(const Error&){refused=true;}require(refused,"cold service operation exceeds mask");
    auto explicit_none=prefix+"schedule [[task 0 0] [task 0 0] [task 0 0]] fuel 10)";refused=false;try{scheduled_product(subject,bytes(explicit_none));}catch(const Error& e){refused=e.kind=="schedule";}require(refused,"scheduled suffix after root exit accepted");
    auto compare=[&](std::string supplied){std::istringstream input(supplied);EventSink sink(nullptr,&input);sink.record(product.events,0);sink.finish();};std::string stream(product.events.begin(),product.events.end());compare(stream);stream.back()^=1;refused=false;try{compare(stream);}catch(const Error& e){refused=e.kind=="divergence" && e.offset==product.events.size()-1;}require(refused,"scheduled final tuple tampering lacks first divergence");stream.assign(product.events.begin(),product.events.end()-1);refused=false;try{compare(stream);}catch(const Error&){refused=true;}require(refused,"scheduled truncated last record accepted");stream.assign(product.events.begin(),product.events.end());stream.push_back(0);refused=false;try{compare(stream);}catch(const Error&){refused=true;}require(refused,"scheduled trailing record accepted");
    auto pure=module(returned_function("f","u64","7","FC"));auto pure_subject=scheduled_subject(bytes(pure),{pure.size()});auto static_only=scheduled_product(pure_subject,bytes("!1 ~"));require(static_only.result=="!1 ~" && static_only.events.empty() && static_only.map.size()==64,"no-job full static source check");refused=false;try{scheduled_product(subject,bytes("!1 ~"));}catch(const Error& e){refused=e.kind=="unsupported";}require(refused,"no-job source inferred external service authority");
    std::string steps="[submit [[t [ticket dev]]] [submit dev in] [p [u64 '4']]] [finish [[s u16] [n u64]] [finish dev] [t]]";auto cancellation=module("[import dev device DC] [fn main [ptr] [] FC [[b [[p ptr]] ["+steps+"] [done ret []]]]]","main");auto cancellation_subject=scheduled_subject(bytes(cancellation),{cancellation.size()});auto cancellation_contracts="[[DC device Development 1 "+digest+" [] [] 1024 [] [] []] [FC fn Development 1 "+digest+" [ptr] [] 1024 [] [] []]]";auto cancellation_job="!1 (format trame.run/1 args [[0 1]] objects [[4 '09090909' '01010101']] contracts "+cancellation_contracts+" channels [] services [[device 0]] ports [] schedule [[task 0 0] [cancel 0 1] [cancelled 0 1] [visible 0 1] [task 0 0] [task 0 0]] fuel 10)";auto cancelled=scheduled_product(cancellation_subject,bytes(cancellation_job));require(cancelled.result=="!1 (format trame.result/1 returns [] ticks 6)","cancellation acknowledgement and separate visibility replay");bad=cancellation_job;bad.erase(bad.find("[visible 0 1] "),14);refused=false;try{scheduled_product(cancellation_subject,bytes(bad));}catch(const Error&){refused=true;}require(refused,"cancel acknowledgement bypassed visibility requirement");
}
void exercise_controls(){
    auto bytes=[](const std::string& value){return std::vector<uint8_t>(value.begin(),value.end());};std::string steps="[write [] [store u64] [p x]] [read [[r u64]] [load u64] [p]]";auto source=module("[fn touch [ptr u64] [u64] C [[b [[p ptr] [x u64]] ["+steps+"] [done ret [r]]]]]","touch");auto program=one(source);auto cases="!1 (format trame.cases/1 calls [[touch [[ptr 0 0] 9] [[words [3] [9]]] [9]]])";require(exercise_cases(program,bytes(cases))==3,"development-only original-source exercise");auto changed=std::string(cases);changed.replace(changed.find("[words [3] [9]]"),15,"[words [3] [8]]");bool refused=false;try{exercise_cases(program,bytes(changed));}catch(const Error& e){refused=e.kind=="exercise-divergence";}require(refused,"exercise accepted unexpected whole written region");changed=cases;changed.replace(changed.find("[words [3] [9]]"),15,"[words [3]]");refused=false;try{exercise_cases(program,bytes(changed));}catch(const Error& e){refused=e.kind=="exercise-fault";}require(refused,"exercise wrote read-only developer region");
}
void scheduled_directory_controls(){
    auto bytes=[](const std::string& value){return std::vector<uint8_t>(value.begin(),value.end());};auto single=module(returned_function("f","u64","7","A")+"\n\t"+returned_function("cold","u64","8","B"));auto raw=bytes(single);auto descriptor=bytes("!1 (format rivo.systems/1 main T modules [[T control.trame "+atom(sha256(raw))+"]] signatures [[A [] [u64]] [B [] [u64]]])");auto bound=scheduled_bound_subject(raw,{raw.size()},descriptor);require(bound.linked!=single && bound.linked==one(single).linked,"one-module directory uses canonical declaration join");auto checked=scheduled_product(bound,bytes("!1 ~"),&descriptor);require(checked.events.empty() && checked.map.size()==128,"one-module directory retains original occurrence inventory");auto exact=bytes("!1 (format trame.single/1 target systems/1)");auto original=scheduled_bound_subject(raw,{raw.size()},exact);require(original.linked==single,"standalone systems source preserves exact original bytes");scheduled_product(original,bytes("!1 ~"),&exact);exact.push_back('\n');bool refused=false;try{scheduled_product(original,bytes("!1 ~"),&exact);}catch(const Error&){refused=true;}require(refused,"single systems descriptor literal accepted trailing data");
    auto provider="!s1 (name Provider entry g decls ["+returned_function("g","u64","9","C")+"])";std::string block="[b [] [[call [[v u64]] [call g] []]] [done ret [v]]]";auto root=module("[import g procedure C] [fn f [] [u64] D ["+block+"]]");auto packed=bytes(provider+root);auto source=scheduled_subject(packed,{provider.size(),root.size()});auto digest="'"+std::string(64,'0')+"'";auto job="!1 (format trame.run/1 args [] objects [] contracts [[C fn Development 1 "+digest+" [] [u64] 0 [] [] []] [D fn Development 1 "+digest+" [] [u64] 0 [] [] []]] channels [] services [] ports [] schedule [] fuel 10)";auto product=scheduled_product(source,bytes(job));require(product.result=="!1 (format trame.result/1 returns [[9 0]] ticks 3)" && read64(product.map.data()+64+48)==1,"directory contracts bind original provider definitions and call ordinals");auto changed=job;changed.replace(changed.find("C fn"),4,"C procedure");refused=false;try{scheduled_product(source,bytes(changed));}catch(const Error&){refused=true;}require(refused,"removed directory import acquired independent procedure authority");
}
std::string public_web_rules(){return R"(!w1 (abi web-mailbox/1
 bounds (pages 1 queue 1 input 32 output 128 commands 4 tickets 1)
 nodes [(id swap kind button parent ~ label Swap width 0 height 0)
        (id word kind input parent ~ label Word width 0 height 0)
        (id result kind output parent ~ label Result width 0 height 0)
        (id copy kind button parent ~ label Copy width 0 height 0)
        (id note kind status parent ~ label Status width 0 height 0)]
 routes [(from swap trigger activate ok exchange bad ~)
         (from word trigger inputU16 ok assign bad malformed)
         (from copy trigger activate ok request bad ~)]
 capabilities [(id clip kind copy scope selected result completed)]
 lifecycle (suspend pause overflow reject-new failure visible-stop stale ignore dispose revoke)
 logic (kind rules initial [[first 1] [second 2] [busy -]]
   steps [(on exchange guard + writes [[first second] [second first]] emit [[text result [decimal first]]] redraw -)
          (on assign guard + writes [[first arg]] emit [] redraw +)
          (on malformed guard + writes [] emit [[invalid word +]] redraw -)
          (on request guard [not busy] writes [[busy +]] emit [[copy clip [decimal first]]] redraw -)
          (on request guard busy writes [] emit [[text note [literal Pending]]] redraw -)
          (on completed guard [eq arg 0] writes [[busy -]] emit [[text note [literal Copied]]] redraw -)
          (on completed guard [not [eq arg 0]] writes [[busy -]] emit [[text note [literal Denied]]] redraw -)]
   view [[value word [hex4 first]] [text result [decimal first]]])
 observables [state tree accessibility effects focus commands logicalTicks] progress fair-drain))";}
void web_rules_controls(){
    auto bytes=[](const std::string& value){return std::vector<uint8_t>(value.begin(),value.end());};auto source=public_web_rules();auto program=WebRulesReader().read(bytes(source));require(prove_web_guards(program)==11,"finite independent web guard partitions");WebRulesMachine machine(program);auto initial=machine.initialize();require(initial.commands.size()==2 && initial.commands[0].value.text=="0001","web initial ordered semantic commands");auto exchanged=machine.step(machine.normalize(0,{}));require(exchanged.state[0].number==2 && exchanged.state[1].number==1 && exchanged.commands[0].value.text=="2","web writes read old state simultaneously, emit reads new state");auto malformed=machine.normalize(1,{WebType::Text,0,"01"});auto unchanged=machine.step(malformed);require(unchanged.state[0].number==2 && unchanged.commands[0].op=="invalid","noncanonical decimal takes declared bad route");auto assigned=machine.step(machine.normalize(1,{WebType::Text,0,"65535"}));require(assigned.state[0].number==65535 && assigned.commands[0].value.text=="FFFF","web bounded decimal and redraw order");
    WebRulesHost host(program);host.initialize();require(host.enqueue(2,{}) && host.drain_one() && host.outstanding()==1 && host.values()[2].number==1,"fresh immutable copy request");auto callback=host.callback_identity(1);bool refused=false;try{host.complete(1,1,0,1,callback,0);}catch(const Error&){refused=true;}require(refused,"ungranted copy reported success");host.suspend();require(host.enqueue(1,{WebType::Text,0,"9"}) && !host.enqueue(1,{WebType::Text,0,"10"}),"bounded user queue rejects new event visibly");require(host.complete(1,1,0,1,callback,1) && !host.drain_one(),"completion slot remains available during suspended full user queue");host.resume();require(host.drain_one() && host.values()[0].number==9 && host.values()[2].number==1,"queued user event precedes later completion");require(host.drain_one() && host.values()[2].number==0 && host.outstanding()==0 && host.view()[4].text=="Denied","completion retires ticket and dispatches declared result");require(!host.complete(1,1,0,1,callback,1),"consumed callback changed state");host.dispose();require(!host.is_mounted() && host.state()==WebRulesHost::Disposed && !host.complete(1,1,0,1,callback,1),"teardown suppresses stale callbacks");
    WebHostModel selected;WebCopyGrant grant;grant.authority="Development";grant.identity=std::string(64,'0');grant.bytes=1;grant.scope="selected";grant.requests={"1"};selected.copy[0]=grant;WebRulesHost permitted(program,selected);permitted.initialize();permitted.enqueue(2,{});permitted.drain_one();auto old_callback=permitted.callback_identity(1);permitted.enqueue(1,{WebType::Text,0,"9"});permitted.drain_one();require(permitted.complete(1,1,0,1,old_callback,0) && permitted.drain_one() && permitted.view()[4].text=="Copied","selected scoped copy completion remains bound to its old immutable request");permitted.enqueue(2,{});permitted.drain_one();auto reused=permitted.callback_identity(1);require(reused!=old_callback && !permitted.complete(1,1,0,1,old_callback,1) && permitted.outstanding()==1,"reused lowest wire slot rejects callback from its previous lifetime");require(permitted.complete(1,1,0,1,reused,1) && permitted.drain_one(),"fresh callback for reused wire slot completes once");
    WebRulesHost failed(program);failed.initialize(1);require(failed.state()==WebRulesHost::Failed && !failed.is_mounted() && failed.view()[1].value=="0001" && failed.view()[2].text.empty() && failed.events()[0].applied==1,"host failure preserves exact visible prefix and performs teardown");
    auto input=web_record(258,{0xff,0xff});require(web_input(program,input).event.value.number==65535,"strict finite mailbox u16 decode");input[4]=1;refused=false;try{web_input(program,input);}catch(const Error&){refused=true;}require(refused,"mailbox length disagreement accepted");auto output=web_command_record(initial.commands[0]);require(web_commands(program,output).size()==1,"strict bounded output command decode");auto memory=std::vector<uint8_t>(65536,0);std::copy(output.begin(),output.end(),memory.begin()+program.bounds.input);require(web_reply(program,memory,{0,program.bounds.input,static_cast<uint32_t>(output.size()),1},1)==output,"dispatcher reply copies exact bounded batch");refused=false;try{web_reply(program,memory,{0,program.bounds.input,static_cast<uint32_t>(output.size()),0},1);}catch(const Error&){refused=true;}require(refused,"stale dispatcher sequence accepted");refused=false;try{web_reply(program,memory,{1,program.bounds.input,static_cast<uint32_t>(output.size()),1},1);}catch(const Error&){refused=true;}require(refused,"rejected dispatcher reply exposed output bytes");refused=false;try{web_scalar_text("\xc0\x80");}catch(const Error&){refused=true;}require(refused,"overlong UTF-8 web text accepted");
    auto changed=source;changed.replace(changed.find("guard [not busy]"),16,"guard +");auto ambiguous=WebRulesReader().read(bytes(changed));refused=false;try{prove_web_guards(ambiguous);}catch(const Error& e){refused=e.kind=="unsupported";}require(refused,"ambiguous web guard claimed a complete partition");changed=source;changed.replace(changed.find("[decimal first]"),15,"arg");refused=false;try{WebRulesReader().read(bytes(changed));}catch(const Error&){refused=true;}require(refused,"web emission read event arg directly");
}
void web_target_controls(){
    auto bytes=[](const std::string& value){return std::vector<uint8_t>(value.begin(),value.end());};std::string original=R"(!w1 (abi web-mailbox/1 bounds (pages 1 queue 2 input 32 output 128 commands 4 tickets 0) nodes [(id press kind button parent ~ label Press width 0 height 0) (id output kind output parent ~ label Output width 0 height 0)] routes [(from press trigger activate ok tick bad ~)] capabilities [] lifecycle (suspend pause overflow reject-new failure visible-stop stale ignore dispose revoke) logic (kind rules initial [[counter 3]] steps [(on tick guard + writes [[counter [addw counter 1]]] emit [[text output [decimal counter]]] redraw -)] view [[text output [hex4 counter]]]) observables [state tree accessibility effects focus commands logicalTicks] progress fair-drain))";auto source=WebRulesReader().read(bytes(original));
    auto fn=[](unsigned index,const std::string& inputs,const std::string& outputs,const std::string& parameters,const std::string& steps,unsigned site,const std::string& returned){std::string term="[s"+std::to_string(site)+" ret ["+returned+"]]";std::string block="[b ["+parameters+"] ["+steps+"] "+term+"]";return "[fn f"+std::to_string(index)+" ["+inputs+"] ["+outputs+"] c"+std::to_string(index)+" ["+block+"]]";};
    std::string pick="[s0 [[v0 bool]] [eq] [p0 [u32 '0']]] [s1 [[v1 bool]] [and] [v0 [bool +]]] [s2 [[v2 u32]] [select] [v1 [u32 '1'] [u32 '0']]]";auto f0=fn(0,"u32 u16 u16","u32","[p0 u32] [p1 u16] [p2 u16]",pick,3,"v2");auto f1=fn(1,"u32 u16 u16","u16","[p0 u32] [p1 u16] [p2 u16]","[s0 [[v0 u16]] [addw] [p2 [u16 '1']]]",1,"v0");auto f2=fn(2,"u16","u16","[p0 u16]","",0,"p0");auto f3=fn(3,"u16","u16","[p0 u16]","",0,"p0");auto text="!s1 (name Web entry f0 decls ["+f0+' '+f1+' '+f2+' '+f3+"])";auto expansion=bytes(text);auto graph=checked_web_expansion(source,expansion);auto target=web_wasm_product(source,graph);auto sites=bytes(target.sites);verify_web_wasm(source,expansion,target.image,target.map,sites);require(target.map.size()==8*80 && graph.functions.size()==4,"finite W2 complete expanded and physical site inventory");
    WebRulesHost host(source);host.initialize();host.enqueue(0,{});host.drain_one();host.suspend();host.enqueue(0,{});host.resume();host.drain_one();host.dispose();require(replay_web_observations(source,expansion,target.image,target.map,sites,host.events())>0,"actual W2 bytes replay against original state, commands and lifecycle");WebWasmMachine machine(target.image);require(machine.evaluate(0,{1,0,3})==std::vector<uint32_t>{0},"structured select false arm interpreted from actual W2 bytes");require(machine.evaluate(4,{0})==std::vector<uint32_t>{0},"unused zero-capacity allocator interpreted from actual W2 bytes");auto rejected=machine.dispatch(256,1,8,1);require(rejected[0]==1 && rejected[2]==0 && rejected[3]==1,"malformed actual W2 mailbox pointer rejected before data access");
    auto changed=target.image;changed.back()^=1;bool refused=false;try{verify_web_wasm(source,expansion,changed,target.map,sites);}catch(const Error&){refused=true;}require(refused,"W2 dispatcher trailing instruction mutation accepted");changed=target.image;auto allocator=web_allocator(0,168);auto found=std::search(changed.begin(),changed.end(),allocator.begin(),allocator.end());require(found!=changed.end(),"public W2 unused allocator location");*(found+7)^=1;refused=false;try{verify_web_wasm(source,expansion,changed,target.map,sites);}catch(const Error&){refused=true;}require(refused,"cold unused W2 allocator mutation accepted");auto wrong_map=target.map;wrong_map[8*64]^=1;refused=false;try{verify_web_wasm(source,expansion,target.image,wrong_map,sites);}catch(const Error&){refused=true;}require(refused,"W2 first physical source span changed");
    auto wrong=text;wrong.replace(wrong.find("[addw]"),6,"[subw]");refused=false;try{checked_web_expansion(source,bytes(wrong));}catch(const Error&){refused=true;}require(refused,"typed wrong W2 state expansion accepted");wrong=text;size_t cursor=0;while((cursor=wrong.find("v2",cursor))!=std::string::npos){wrong.replace(cursor,2,"z2");cursor+=2;}refused=false;try{checked_web_expansion(source,bytes(wrong));}catch(const Error&){refused=true;}require(refused,"W2 noncanonical bound-name spelling accepted");wrong=text;wrong.insert(wrong.size()-2," "+fn(4,"","u16","","",0,"[u16 '0']"));refused=false;try{checked_web_expansion(source,bytes(wrong));}catch(const Error&){refused=true;}require(refused,"extra cold W2 function accepted");
    for(uint32_t value=0;value<=65535;++value){uint32_t quotient=((value*52429u)>>10)>>9;require(quotient==value/10,"normative bounded decimal quotient sequence");}
}
void web_module_controls(){
    auto bytes=[](const std::string& value){return std::vector<uint8_t>(value.begin(),value.end());};
    std::string parameters="[[input ptr] [length u32] [output ptr] [capacity u32]]";
    auto hook=[&](const std::string& id,const std::string& contract,const std::string& steps,const std::string& used){auto block="[b "+parameters+" ["+steps+"] [done ret [[u16 '0'] [u32 '"+used+"']]]]";return "[fn "+id+" [ptr u32 ptr u32] [u16 u32] "+contract+" ["+block+"]]";};
    std::string writer_block="[b [[p ptr]] [[put [] [store u8] [p [u8 '0']]]] [done ret []]]";std::string writer="[fn write [ptr] [] WC ["+writer_block+"]]";
    std::string source="!s1 (name Counter entry step decls [[static state u8 '00'] "+writer+' '+hook("init","IC","[write [] [call write] [output]]","1")+' '+hook("step","SC","[address [[p ptr]] [global state] []] [read [[x u8]] [load u8] [p]] [increment [[y u8]] [addw] [x [u8 '1']]] [store [] [store u8] [p y]] [write [] [call write] [output]]","1")+' '+hook("view","VC","","0")+' '+hook("complete","CC","","0")+' '+hook("dispose","DC","","0")+"])";
    auto app=[&](const std::string& original){return "!w1 (abi web-mailbox/1 bounds (pages 1 queue 2 input 64 output 128 commands 4 tickets 0) nodes [(id press kind button parent ~ label Press width 0 height 0) (id output kind output parent ~ label Output width 0 height 0)] routes [(from press trigger activate ok tick bad ~)] capabilities [] lifecycle (suspend pause overflow reject-new failure visible-stop stale ignore dispose revoke) logic (kind module module (name counter bytes "+std::to_string(original.size())+" sha256 "+atom(sha256(bytes(original)))+") init init step step view view complete complete dispose dispose) observables [state tree accessibility effects focus commands logicalTicks] progress fair-drain)";};
    auto checked=web_module_source(bytes(app(source)),bytes(source));require(checked.graph.functions[checked.graph.entry].name=="step" && checked.hooks[0]!=checked.graph.entry,"module retained original non-init entry");auto product=web_module_product(checked);verify_web_module_wasm(checked,product.image,product.map,bytes(product.sites));std::vector<std::vector<uint8_t>> records={web_record(1,{}),web_record(256,{}),web_record(2,{}),web_record(3,{}),web_record(256,{}),web_record(4,{})};replay_web_module(checked,product.image,product.map,bytes(product.sites),records);WebModuleMachine machine(checked);auto initialized=machine.dispatch(records[0]);auto stepped=machine.dispatch(records[1]);require(!initialized.status && initialized.output.empty() && initialized.state==std::vector<uint8_t>({0}) && stepped.state==std::vector<uint8_t>({1}),"module synchronous reborrow restored original/static rights and committed state");
    WebWasmMachine actual(product.image);auto division=actual.evaluate(checked.graph.functions.size()+1,{UINT32_MAX,10});require(division==std::vector<uint32_t>({429496729,5}),"actual cold module long-division helper");bool refused=false;auto changed=product.image;changed.back()^=1;try{verify_web_module_wasm(checked,changed,product.map,bytes(product.sites));}catch(const Error&){refused=true;}require(refused,"cold module dispatcher tail corruption accepted");changed=product.map;changed[8]^=1;refused=false;try{verify_web_module_wasm(checked,product.image,changed,bytes(product.sites));}catch(const Error&){refused=true;}require(refused,"module original declaration occurrence misbound");auto substituted=source;substituted[substituted.find("[u8 '1']")+5]='2';refused=false;try{web_module_source(bytes(app(source)),bytes(substituted));}catch(const Error&){refused=true;}require(refused,"module Artifact did not bind exact submitted original");
    auto gap=source;auto at=gap.find("[put [] [store u8] [p [u8 '0']]]");gap.replace(at,std::string("[put [] [store u8] [p [u8 '0']]]").size(),"[offset [[q ptr]] [off] [p [i128 '1']]] [put [] [store u8] [q [u8 '0']]]");auto gap_source=web_module_source(bytes(app(gap)),bytes(gap));auto gap_product=web_module_product(gap_source);WebModuleMachine gap_machine(gap_source);auto fault=gap_machine.dispatch(web_record(1,{}));require(fault.status==2 && fault.contained,"module nonprefix output initialization did not contain");replay_web_module(gap_source,gap_product.image,gap_product.map,bytes(gap_product.sites),{web_record(1,{})});refused=false;try{gap_machine.dispatch(web_record(256,{}));}catch(const Error&){refused=true;}require(refused,"contained module instance was reused");
    auto view=source;at=view.find("[p [u8 '0']]");view.replace(at,std::string("[p [u8 '0']]").size(),"[p [u8 '1']]");auto empty_view=hook("view","VC","","0"),bad_view=hook("view","VC","[address [[p ptr]] [global state] []] [write [] [store u8] [p [u8 '1']]]","0");view.replace(view.find(empty_view),empty_view.size(),bad_view);auto view_source=web_module_source(bytes(app(view)),bytes(view));auto view_product=web_module_product(view_source);WebModuleMachine view_machine(view_source);require(view_machine.dispatch(web_record(1,{})).contained,"module view escalated its read-only static loan");replay_web_module(view_source,view_product.image,view_product.map,bytes(view_product.sites),{web_record(1,{})});
}
PackageSnapshot public_windows_package(const Program& program){
    auto bytes=[](const std::string& value){return std::vector<uint8_t>(value.begin(),value.end());};PackageSnapshot snapshot;snapshot.profile="windows-x64";auto& files=snapshot.files;for(auto& part:program.modules){append64(files["lengths.bin"],part.bytes.size());files["sources.bin"].insert(files["sources.bin"].end(),part.bytes.begin(),part.bytes.end());}files["linked.trame"]=bytes(program.linked);for(auto word:program.words)append64(files["code.words"],word);files["sites.tsv"]=bytes(program.sites);auto native=native_fixture(program);files["origins.bin"]=std::move(native.origins);files["map.bin"]=std::move(native.map);files["program.exe"]=std::move(native.image);for(auto value:{files["linked.trame"].size(),files["code.words"].size()/8,files["sites.tsv"].size(),files["origins.bin"].size(),files["map.bin"].size(),files["program.exe"].size(),size_t(1)})append64(files["build.bin"],value);files["input.trc"]=bytes("!1 (format trame.sources/1 modules [[control.trame "+atom(sha256(files["sources.bin"]))+"]])");files["manifest.trc"]=bytes(manifest_snapshot(files,snapshot.profile));return snapshot;
}
void generation_controls(){
    {std::string descriptor="!1 (format trame.single/1 target um16/1)";require_single_input(std::vector<uint8_t>(descriptor.begin(),descriptor.end()),"um16/1");descriptor+='\n';bool refused=false;try{require_single_input(std::vector<uint8_t>(descriptor.begin(),descriptor.end()),"um16/1");}catch(const Error&){refused=true;}require(refused,"generated standalone descriptor accepted a trailing byte");}
    auto program=one(module(returned_function("f","u8","7","C")+" "+returned_function("cold","u8","9","D")));auto first=public_windows_package(program),second=first;PackageBindings selected{&first.files.at("sources.bin"),&first.files.at("lengths.bin"),&first.files.at("input.trc")};check_package_snapshot(first,nullptr,&selected);check_package_snapshot(second,nullptr,&selected);compare_generation_bytes(first,second,1);require(first.files.size()==11,"entire public generation package has eleven members");auto seal=[](PackageSnapshot& p){auto text=manifest_snapshot(p.files,p.profile);p.files["manifest.trc"]=std::vector<uint8_t>(text.begin(),text.end());};auto reject_bound=[&](const PackageSnapshot& changed,const char* why){bool refused=false;try{check_package_snapshot(changed,nullptr,&selected);}catch(const Error&){refused=true;}require(refused,why);};
    auto missing=first;missing.files.erase("build.bin");reject_bound(missing,"generation omitted required evidence member");auto contaminated=first;contaminated.files["hidden-helper.dll"]={0};reject_bound(contaminated,"generation admitted undeclared executable dependency");auto misbound=first;misbound.files["lengths.bin"][0]^=1;seal(misbound);reject_bound(misbound,"generation changed independently supplied original partition");auto cold=first;auto rows=TargetBody(program).derive().second;cold.files["program.exe"][static_cast<size_t>(rows[1].start+16)]^=1;seal(cold);reject_bound(cold,"generation cold code changed under a refreshed manifest");
    auto wrong_program=one(module(returned_function("f","u8","8","C")+" "+returned_function("cold","u8","9","D")));auto wrong_first=public_windows_package(wrong_program),wrong_second=wrong_first;compare_generation_bytes(wrong_first,wrong_second,1);reject_bound(wrong_first,"repeatably wrong first compiler replaced selected C0");reject_bound(wrong_second,"repeatably wrong second compiler replaced selected C0");
    auto changed=first;changed.files["code.words"][8]^=1;bool refused=false;try{compare_generation_bytes(first,changed,3);}catch(const Error& e){refused=e.kind=="divergence" && e.part==3 && e.offset==8 && std::string(e.what()).find("code.words")!=std::string::npos;}require(refused,"generation comparison lost first member/byte divergence");changed=first;changed.files["program.exe"].push_back(0);refused=false;try{compare_generation_bytes(first,changed,1);}catch(const Error& e){refused=e.kind=="divergence" && e.offset==first.files.at("program.exe").size();}require(refused,"generation complete file suffix ignored");
}
void player_target_controls(){
    std::string source="!s1 (name PublicPlayer entry wp_main decls [[fn wp_reply [ptr] [u64] WinSubmitV1 [[b [[control ptr]] [] [done ret [[u64 '0']]]]]] [fn wp_main [ptr ptr ptr] [u32] WinPlayerV1 [[b [[control ptr] [plan ptr] [buffers ptr]] [[service [[reply u64]] [call wp_reply] [control]]] [done ret [[u32 '0']]]]]]])";auto p=one(source);for(auto& f:p.functions)f.joined=f.begin;auto body=TargetBody(p,0).derive();uint64_t end=0x5000+body.first.size(),base=(end+768+4095)/4096*4096;std::vector<uint8_t> payload(8,0);auto data=player_application_data(p,body.second,0,payload);uint64_t data_rva=base+data.size();std::vector<uint8_t> image(static_cast<size_t>(data_rva),0);auto headers=player_container(end,payload.size());std::copy(headers.begin(),headers.end(),image.begin());auto fixed=player_services(p,body.second,0,end,base,payload.size(),data_rva);std::copy(fixed.begin(),fixed.end(),image.begin()+0x2000);std::copy(body.first.begin(),body.first.end(),image.begin()+0x5000);auto callbacks=player_callbacks(end,data_rva);std::copy(callbacks.begin(),callbacks.end(),image.begin()+end);std::copy(data.begin(),data.end(),image.begin()+base);std::vector<uint8_t> map,origins;for(auto& row:body.second){for(uint64_t value:{row.word,row.part,row.begin,row.end,row.opcode,row.start,row.limit,row.false_arm})append64(map,value);}for(auto& f:p.functions){append64(origins,0);append64(origins,f.begin);append64(origins,f.end);append64(origins,f.begin);}verify_player_target(p,0,image,map,origins,payload);require(field(image,0x86,2)==4 && field(image,0xa4,4)==0x1c210000 && field(image,0x188+80+8,4)==0x6008 && player_symbols().size()==152,"normative application layout and closed import count");
    auto reject_image=[&](std::vector<uint8_t> changed,const char* message){bool refused=false;try{verify_player_target(p,0,changed,map,origins,payload);}catch(const Error&){refused=true;}require(refused,message);};auto changed=image;changed[end+129]=0;reject_image(std::move(changed),"cold native callback mutation accepted");changed=image;changed[base+0x1001]='X';reject_image(std::move(changed),"closed native symbol substitution accepted");changed=image;changed[base+0x5000]='K';reject_image(std::move(changed),"fixed library policy bytes changed");changed=image;changed[base]=1;reject_image(std::move(changed),"unused CPU entry table slot accepted");changed=image;changed.back()=1;reject_image(std::move(changed),"application final padding mutation accepted");for(auto& row:body.second)if(row.opcode==33){changed=image;uint64_t target=entry_rva(p,body.second,0);int64_t delta=static_cast<int64_t>(target)-static_cast<int64_t>(row.limit);for(unsigned j=0;j<4;++j)changed[static_cast<size_t>(row.limit-4+j)]=static_cast<uint8_t>(static_cast<uint32_t>(delta)>>(8*j));reject_image(std::move(changed),"native runtime service call bypass accepted");}bool refused=false;try{player_profile(p,1);}catch(const Error&){refused=true;}require(refused,"product-local CPU scope chooses runtime function");
    std::istringstream extra("\0\1"s);BinaryObservation stream(extra);stream.number(0,1);refused=false;try{stream.end();}catch(const Error& e){refused=e.kind=="divergence" && e.offset==1;}require(refused,"native observation trailing byte accepted");
}
}
int main() {
    try {
        compact_controls(); integer_controls(); memory_controls(); transfer_controls(); encoding_and_event_controls(); target_controls(); finite_controls(); native_finite_controls(); package_and_monitor_controls(); revision2_controls(); graphics_controls(); compute_controls(); surface_controls(); systems_controls(); scheduled_wire_controls(); exercise_controls(); scheduled_directory_controls(); web_rules_controls(); web_target_controls(); web_module_controls(); generation_controls(); player_target_controls();
        std::cout << "recovery public development controls passed\n"; return 0;
    } catch (const std::exception& e) { std::cerr << e.what() << '\n'; return 1; }
}
