#pragma once
#include "source_binding.hpp"
#include "proof_progress.hpp"
#include "m1_inventory.hpp"
#include "service_transport.hpp"

namespace recovery {
struct HistoricalPin {const char* path;uint64_t bytes;const char* digest;};
inline const std::array<HistoricalPin,10>& historical_pins(){
    static const std::array<HistoricalPin,10> pins={{
        {"design/fixtures/lowering.json",2566,"cccf6bf7e8acff1f71dfff367e043a5a2885f4b89eb91b51d08ba48e900761bf"},
        {"design/fixtures/proof.json",2503,"8d187a3ab49cbaf1e119b3c9799495fc4a3ff096266febe0db66dd7d2b0376d7"},
        {"design/examples/systems/put.trame",728,"76893e312033fff78e7c087ff794cedbb1ecb965be9fb1abc099bd5599fab6b8"},
        {"design/examples/systems/contract.json",515,"a28f4e24be27bb47d0568678581efbecdb4159e4f62081f3b1e62352a82b6867"},
        {"design/examples/systems/traces.json",878,"08c3f943b3b2ed6295c94a31392337168561cb17f84a86b1c119ff2777bb1686"},
        {"design/examples/split/split.trame",456,"2978b95dcd7461035b8ed4afe75d200236798e8947f28f0f8420d71626a27581"},
        {"design/examples/split/contract.json",517,"4e181fb65414cf24d3ae735f85650e4035bd292b3ba67abc2ddeb68ed8e32773"},
        {"examples/put.trame",393,"3c218c8be2523d7364e583a196b216dd56c773f591a40c16e8d6cd7362e52f50"},
        {"examples/split.trame",84,"0c7b82d7d640ce085d3dc74421703e31178bcf099cd22749159f81cb453d606f"},
        {"examples/split.contract.trc",185,"8ac4fc2bc1e7e354ea74660193416ab63504687e42cd4b272e14b500d11705ce"}
    }};return pins;
}
inline void historical_fixture_binding(const HistoricalPin& pin,const std::vector<uint8_t>& raw){if(raw.size()!=pin.bytes || sha256(raw)!=pin.digest)m1_reject("historical.binding",std::string("Original public fixture bytes differ: ")+pin.path);}
inline std::map<std::string,std::vector<uint8_t>> historical_kit(const fs::path& directory){
    plain_directory(directory);std::set<std::string> files,dirs;
    for(auto& pin:historical_pins()){files.insert(pin.path);auto parent=fs::u8path(pin.path).parent_path();while(!parent.empty()){dirs.insert(parent.generic_u8string());parent=parent.parent_path();}}
    for(auto& entry:fs::recursive_directory_iterator(directory)){
        auto relative=entry.path().lexically_relative(directory).generic_u8string();auto status=entry.symlink_status();
        if(fs::is_symlink(status))m1_reject("historical.tree","Historical mirror contains a linked member.");
        if(fs::is_directory(status)){if(!dirs.count(relative))m1_reject("historical.tree","Historical mirror contains an unlisted directory: "+relative);plain_directory(entry.path());}
        else if(!fs::is_regular_file(status) || !files.count(relative))m1_reject("historical.tree","Historical mirror contains an unlisted or nonregular member: "+relative);
    }
    std::map<std::string,std::vector<uint8_t>> result;
    for(auto& pin:historical_pins()){auto raw=read_file(directory/fs::u8path(pin.path),4194304);historical_fixture_binding(pin,raw);result.emplace(pin.path,std::move(raw));}return result;
}
inline Node historical_literal(const char* text){std::string raw="!1 ";raw+=text;return m1_parse(std::vector<uint8_t>(raw.begin(),raw.end()));}
// Manually transcribed public input data. No old oracle or evaluator is read.
// Published diagnostic labels are bound as fixture data, not used as verdicts.
inline Node historical_lowering(){return historical_literal(R"TRAME((
 format trame.lowering-fixture/1 purpose fixture-only
 program (name split.trame bytes 456 sha256 '2978b95dcd7461035b8ed4afe75d200236798e8947f28f0f8420d71626a27581')
 contract (name contract.json bytes 517 sha256 '4e181fb65414cf24d3ae735f85650e4035bd292b3ba67abc2ddeb68ed8e32773')
 logical [(first 0 last 2048 steps [[0 0] [1 0] [2 2] [3 0] [4 0] [5 4]]) (first 2049 last 65535 steps [[0 0] [1 0] [2 1] [6 0] [7 4]])]
 regions [
 (id rv-split profile rv64i/1 image '930210009392b20063eaa2003386a24093050500130500006f000001130510009305000013060000' paths [[0 4 8 12 16 20 24] [0 4 8 28 32 36]] ticks [6 5] pins [[8 '63eaa200']])
 (id rv-mask profile rv64i/1 image '930210009392b20033b3a2009303f3ffb37575003386a2403376760013050300' paths [[0 4 8 12 16 20 24 28] [0 4 8 12 16 20 24 28]] ticks [6 5] pins [])
 (id x86-split profile x86-64/1 image '81ff000800007710b90008000029f989fab800000000eb0fb801000000ba00000000b900000000' paths [[0 6 8 13 15 17 22] [0 6 24 29 34]] ticks [6 5] pins [[15 '89fa']])
 (id arm-split profile aarch64/1 image '030081521f00036ba80000546200004be103002a0000805204000014200080520100805202008052' paths [[0 4 8 12 16 20 24] [0 4 8 28 32 36]] ticks [6 5] pins [[8 a8000054]])]
 mutants [
 (id source-ticks region rv-mask ticks [6 6] expect 'ticks 2049')
 (id rv-clobber region rv-split patch [0 '1302'] expect clobber)
 (id rv-order region rv-split patch [16 '1305000093050500'] expect 'result 1')
 (id rv-jump region rv-split patch [24 '6f00c000'] expect 'path 0')
 (id rv-no-multiply region rv-mask patch [20 '3386a202'] expect encoding)
 (id x86-bad-edge region x86-split patch [7 '11'] expect destination)
 (id x86-equal-move region x86-split patch [15 '8bd7'] expect 'pin 15')
 (id x86-trailing region x86-split patch [39 c3] expect encoding)
 (id x86-unknown region x86-split patch [1 fe] expect 'undefined read')
 (id arm-unknown region arm-split patch [4 '1f00046b'] expect 'undefined read')
 (id arm-bad-bound region arm-split patch [0 '23008152'] expect 'result 0')
 (id arm-pin region arm-split patch [8 a2000054] expect 'pin 8')]))TRAME");}
inline Node historical_contract(){return historical_literal(R"TRAME((format trame.put-contract/1 name put_contract profile UM-S module Buffer entry put inputs [ptr u64 u8] outputs [u16] buffer (bytes '2048' base '0' shareIn ['1' '0'] shareOut ['1' '0'] initial arbitrary-initialized) cases [[i-below-length '0' exactly-one-store-at-i '5' '6'] [i-at-or-above-length '1' no-store ~ '3']] services [] externalEvents []))TRAME");}
inline Node historical_traces(){return historical_literal(R"TRAME((format trame.put-vectors/1 actor '0' allocation A initialByte a5 successSites [check choose distance locate write success] invalidSites [check choose invalid] vectors [
 ['0' '0' [['2' if +] ['5' store A '0' '1' '00'] ['6' exit '0']]]
 ['7' '165' [['2' if +] ['5' store A '7' '1' a5] ['6' exit '0']]]
 ['2047' '255' [['2' if +] ['5' store A '2047' '1' ff] ['6' exit '0']]]
 ['2048' '17' [['2' if -] ['3' exit '1']]]
 ['2049' '18' [['2' if -] ['3' exit '1']]]
 ['4097' '19' [['2' if -] ['3' exit '1']]]
 ['9007199254740993' '7' [['2' if -] ['3' exit '1']]]
 ['18446744073709551615' '128' [['2' if -] ['3' exit '1']]]]))TRAME");}
inline Node historical_products(){return historical_literal(R"TRAME([
 (name 'eventual service' edges [[0 0] [0 1] [1 1]] fair [[1 2]] accept [0] expect closed)
 (name 'fair starvation' edges [[0 1] [1 2] [2 1] [1 3] [3 3]] fair [[1 4] [2 4]] accept [1] expect violation)
 (name 'no fair continuation after request' edges [[0 0] [0 1] [1 1]] fair [[0]] accept [1] expect vacuous)
 (name 'blocked waiter' edges [[0 0] [0 1]] fair [] accept [1] expect deadlock)])TRAME");}
inline Node historical_vectors(const std::vector<uint8_t>& raw){
    auto parsed=m1_parse(raw);m1_fields(parsed,{"contract","lowering","products","traces"});
    auto expected=m1_object({{"contract",historical_contract()},{"lowering",historical_lowering()},{"products",historical_products()},{"traces",historical_traces()}});
    if(m1_encode(parsed)!=as_text(raw))m1_reject("historical.canonical","Historical translated input must have exact canonical bytes and no suffix.");
    if(m1_encode(parsed)!=m1_encode(expected))m1_reject("historical.translation","Translated public input differs from its reviewed original fixture structure.");return parsed;
}
inline std::vector<uint8_t> historical_hex(const Node& text){
    // Historical vectors use canonical compact strings: a leading letter is
    // bare, while a leading digit is quoted. The whole vector is already
    // bound canonically and exactly by historical_vectors(). Job-specific
    // scheduled_hex quotation rules do not apply to this transport.
    try{return unhex(text);}catch(const Error& error){m1_reject("historical.hex",error.what());}
}
inline uint64_t historical_decimal(const Node& node){auto text=m1_string(node);if(text.empty() || (text.size()>1 && text[0]=='0'))m1_reject("historical.decimal","Public decimal string is not canonical.");uint64_t value=0;for(unsigned char c:text){if(c<'0' || c>'9' || value>(UINT64_MAX-(c-'0'))/10)m1_reject("historical.decimal","Public decimal string exceeds u64.");value=value*10+c-'0';}return value;}
inline std::vector<uint64_t> historical_numbers(const Node& row){std::vector<uint64_t> out;for(auto& n:m1_list(row))out.push_back(m1_number(n));return out;}
inline void historical_native_check(const UProgram& original,const Node& fixture,const std::vector<uint8_t>& bytes,const Node& ticks,bool pins){
    if(pins)for(auto& row:m1_list(m1_field(fixture,"pins"))){arity(row,2,0);auto offset=m1_number(row.items[0]);auto required=historical_hex(row.items[1]);if(offset>bytes.size() || required.size()>bytes.size()-offset || !std::equal(required.begin(),required.end(),bytes.begin()+static_cast<size_t>(offset)))m1_reject("historical.pin","Pinned original instruction bytes differ at byte "+std::to_string(offset)+'.');}
    NativeProgram target;
    try{target=decode_native(m1_string(m1_field(fixture,"profile")),bytes);}catch(const Error& error){auto message=std::string(error.what());auto code=message.find("clobbers")!=std::string::npos?"historical.clobber":message.find("branch is not forward")!=std::string::npos?"historical.destination":"historical.encoding";throw M1Diagnostic(code,message);}
    auto& expected_paths=m1_list(m1_field(fixture,"paths"));auto logical_ticks=historical_numbers(ticks);if(expected_paths.size()!=2 || logical_ticks.size()!=2)m1_reject("historical.shape","CPU fixture must have both source paths.");std::vector<uint8_t> coverage(target.code.size());
    for(uint32_t input=0;input<65536;++input){size_t arm=input<=2048?0:1;UState state;state.registers[0]=static_cast<uint16_t>(input);while(!state.ended)um16_step(original,state);if(state.ticks!=logical_ticks[arm])m1_reject("historical.ticks","Public source tick projection first differs.",input);
        std::vector<uint64_t> path;std::array<uint64_t,3> actual;
        try{actual=run_native(target,input,coverage,[&](size_t pc,const auto&,const auto&){if(pc<target.code.size())path.push_back(target.code[pc].start);});}catch(const Error& error){if(error.kind=="uninitialized")throw M1Diagnostic("historical.undefined-read",error.what(),input);throw;}
        if(path!=historical_numbers(expected_paths[arm]))m1_reject("historical.path","Physical executed instruction path first differs.",input);
        for(unsigned j=0;j<3;++j)if(actual[j]!=state.outputs[j])m1_reject("historical.result","Physical full-width result first differs at tuple index "+std::to_string(j)+'.',input);
    }
    for(size_t pc=0;pc<coverage.size();++pc)if(!coverage[pc] || (target.code[pc].op==NativeOp::Branch && coverage[pc]!=7))m1_reject("historical.coverage","Native instruction or outcome lacks a full-domain witness.");
}
inline void historical_lowering_runs(const UProgram& original,const Node& data){
    auto& logical=m1_list(m1_field(data,"logical"));if(logical.size()!=2)m1_reject("historical.logical","Public source logical partition is incomplete.");
    for(uint32_t input=0;input<65536;++input){auto& row=logical[input<=2048?0:1];if(input<m1_number(m1_field(row,"first")) || input>m1_number(m1_field(row,"last")))m1_reject("historical.logical","Source input lies outside its claimed partition.",input);std::vector<Node> steps;UState state;state.registers[0]=static_cast<uint16_t>(input);while(!state.ended){auto pc=state.pc;auto ins=original.code.at(static_cast<size_t>(pc));uint64_t outcome=ins.op==16?(state.registers[ins.a]?2:1):ins.op==17?3:ins.op==18?4:0;steps.push_back(m1_array({m1_unsigned(pc),m1_unsigned(outcome)}));um16_step(original,state);}if(m1_encode(m1_array(steps))!=m1_encode(m1_field(row,"steps")))m1_reject("historical.logical","Actual original source path differs from the public full site/outcome log.",input);}
    std::map<std::string,const Node*> regions;for(auto& region:m1_list(m1_field(data,"regions"))){auto id=m1_string(m1_field(region,"id"));if(!regions.emplace(id,&region).second)m1_reject("historical.region","CPU region identity repeats.");historical_native_check(original,region,historical_hex(m1_field(region,"image")),m1_field(region,"ticks"),true);}
    struct Expected {const char* code;uint32_t input;};
    static const std::array<Expected,12> expected={{{"historical.ticks",2049},{"historical.clobber",65536},{"historical.result",1},{"historical.path",0},{"historical.encoding",65536},{"historical.destination",65536},{"historical.pin",65536},{"historical.encoding",65536},{"historical.undefined-read",0},{"historical.undefined-read",0},{"historical.result",0},{"historical.pin",65536}}};
    auto& mutants=m1_list(m1_field(data,"mutants"));if(mutants.size()!=expected.size())m1_reject("historical.mutants","CPU mutant inventory is incomplete.");
    for(size_t j=0;j<mutants.size();++j){auto& mutant=mutants[j];auto found=regions.find(m1_string(m1_field(mutant,"region")));if(found==regions.end())m1_reject("historical.region","CPU mutant names an absent region.");auto& region=*found->second;auto bytes=historical_hex(m1_field(region,"image"));const Node* ticks=&m1_field(region,"ticks");bool tick_mutant=m1_string(m1_field(mutant,"id"))=="source-ticks";
        if(tick_mutant)ticks=&m1_field(mutant,"ticks");else{auto& patch=m1_list(m1_field(mutant,"patch"));auto offset=m1_number(patch[0]);auto replacement=historical_hex(patch[1]);if(offset>bytes.size() || replacement.size()>1048576-offset)m1_reject("historical.patch","Public patch exceeds bounded region.");if(offset+replacement.size()>bytes.size())bytes.resize(static_cast<size_t>(offset+replacement.size()));std::copy(replacement.begin(),replacement.end(),bytes.begin()+static_cast<size_t>(offset));}
        bool rejected=false;try{historical_native_check(original,region,bytes,*ticks,true);}catch(const M1Diagnostic& error){if(error.code!=expected[j].code || error.input!=expected[j].input)throw;rejected=true;}if(!rejected)m1_reject("historical.mutant","Independent CPU decoder/replay admitted a diagnostic mutant.");
        if(m1_string(m1_field(mutant,"id"))=="x86-equal-move")historical_native_check(original,region,bytes,*ticks,false);
    }
}
inline uint64_t historical_product_runs(const Node& data){
    auto& products=m1_list(data);static const std::array<ProofProgressKind,4> expected={ProofProgressKind::Closed,ProofProgressKind::InfiniteViolation,ProofProgressKind::Unrealizable,ProofProgressKind::Deadlock};if(products.size()!=expected.size())m1_reject("historical.products","Public finite-product inventory is incomplete.");
    for(size_t j=0;j<products.size();++j){auto& row=products[j];ProofFiniteProduct graph;graph.initial={0};for(auto& edge:m1_list(m1_field(row,"edges"))){arity(edge,2,0);auto a=static_cast<uint32_t>(m1_number(edge.items[0],65535)),b=static_cast<uint32_t>(m1_number(edge.items[1],65535));graph.states=std::max(graph.states,std::max(a,b)+1);graph.edges.emplace_back(a,b);}for(auto& set:m1_list(m1_field(row,"fair"))){std::vector<uint32_t> members;for(auto& edge:m1_list(set))members.push_back(static_cast<uint32_t>(m1_number(edge,1048575)));graph.fairness.push_back(std::move(members));}for(auto& state:m1_list(m1_field(row,"accept")))graph.accepting.push_back(static_cast<uint32_t>(m1_number(state,65535)));for(uint32_t state=0;state<graph.states;++state)graph.require_infinite.push_back(state);auto result=proof_finite_product(graph);if(result.kind!=expected[j])m1_reject("historical.progress","Independent finite-product result differs for "+m1_string(m1_field(row,"name"))+'.');proof_progress_replay(graph,result);}return products.size();
}
inline SystemContracts historical_put_contracts(){SystemContract c;c.identity="3c218c8be2523d7364e583a196b216dd56c773f591a40c16e8d6cd7362e52f50";c.authority="public-historical-vector";c.bytes=393;c.kind=SystemImport::Procedure;c.inputs={system_scalar(2),system_scalar(6),system_scalar(3)};c.outputs={system_scalar(4)};c.effects=SysWrite;return {{"put_contract",std::move(c)}};}
struct HistoricalPutRun {SystemExecution execution;SystemResources memory;};
inline HistoricalPutRun historical_put_execute(const SystemsProgram& program,uint64_t index,uint8_t byte){
    auto contracts=historical_put_contracts();SystemModels models;models.functions.emplace("put_contract",SystemFunctionModel{contracts.at("put_contract").identity,{}, {}});SystemInitialObject object;object.bytes.assign(2048,0xa5);object.initialized.assign(2048,1);SystemMachineLimits limits;limits.ticks=16;SystemsMachine machine(program,std::move(models),limits);auto result=machine.run({{system_scalar(2),Wide(0,0)},{system_scalar(6),Wide(index)},{system_scalar(3),Wide(byte)}},{object},{});return {std::move(result),machine.resources()};
}
inline void historical_put_observation(const HistoricalPutRun& run,uint64_t index,uint8_t byte,const Node& traces,const Node* vector=nullptr){
    bool inside=index<2048;auto& execution=run.execution;auto& wanted=m1_list(m1_field(traces,inside?"successSites":"invalidSites"));
    if(execution.completed!=(inside?6u:3u) || execution.events.size()!=wanted.size())m1_reject("historical.put-ticks","Original put completed tick/site count differs.");
    if(execution.results.size()!=1 || execution.results[0].type!=system_scalar(4) || execution.results[0].bits!=Wide(inside?0:1))m1_reject("historical.put-status","Original put returned the wrong exact typed status.");
    std::vector<Node> actual;size_t stores=0,returns=0;
    for(size_t j=0;j<execution.events.size();++j){auto& event=execution.events[j];if(event.tick!=j+1 || event.actor || event.function || event.site!=m1_string(wanted[j]))m1_reject("historical.put-sites","Original put full ordered site/actor log differs at tick "+std::to_string(j+1)+'.');auto tick=m1_text(std::to_string(event.tick));
        static const std::array<const char*,6> success_ops={"lt","if","cast","off","store","ret"};static const std::array<const char*,3> invalid_ops={"lt","if","ret"};if(event.opcode!=(inside?success_ops[j]:invalid_ops[j]))m1_reject("historical.put-sites","Original put site opcode differs.");
        if(event.opcode=="if"){if(event.decision!=(inside?1:0))m1_reject("historical.put-outcome","Original put branch outcome differs.");Node decision;decision.kind=Node::Boolean;decision.number=inside?1:0;actual.push_back(m1_array({tick,m1_text("if"),decision}));}
        else if(event.decision!=-1)m1_reject("historical.put-outcome","Nonbranch put site contains a branch observation.");
        for(auto& effect:event.effects){if(effect.kind==SysSynchronize){if(event.opcode!="ret" || effect.object || effect.offset || effect.width!=2048 || effect.from!=SystemHolder{SystemHolder::Frame,0} || effect.to!=SystemHolder{SystemHolder::External,0} || !effect.share.whole() || effect.disposal || !effect.bytes.empty())m1_reject("historical.put-grant","Original put emits an unexpected grant transition.");++returns;continue;}if(effect.kind!=SysWrite || event.opcode!="store" || !inside || effect.object || effect.offset!=index || effect.width!=1 || effect.bytes!=std::vector<uint8_t>{byte})m1_reject("historical.put-store","Original put emits a wrong, extra or reordered effect.");++stores;static const char* digits="0123456789abcdef";std::string value;value+=digits[byte>>4];value+=digits[byte&15];actual.push_back(m1_array({tick,m1_text("store"),m1_text("A"),m1_text(std::to_string(effect.offset)),m1_text(std::to_string(effect.width)),m1_text(value)}));}
        if(event.opcode=="ret")actual.push_back(m1_array({tick,m1_text("exit"),m1_text(std::to_string(execution.results[0].bits.lo))}));
    }
    if(stores!=(inside?1u:0u))m1_reject("historical.put-store","Original put did not perform exactly its required store count, including no-op stores.");
    if(returns!=1)m1_reject("historical.put-grant","Original put does not return the original byte grant exactly once.");
    if(vector && m1_encode(m1_array(actual))!=m1_encode(*vector))m1_reject("historical.put-trace","Original put effect/branch/exit trace differs from a public vector.");
    if(run.memory.objects.size()!=1)m1_reject("historical.put-object","Original put changed the allocation inventory.");auto& object=run.memory.objects[0];if(!object.live || object.kind!=SystemObject::Initial || object.id || object.alignment!=1 || object.bytes.size()!=2048 || object.initialized.size()!=2048 || object.disposal!=SystemHolder{SystemHolder::External,0})m1_reject("historical.put-object","Original put changed the caller allocation identity/lifetime/extent.");
    for(size_t j=0;j<2048;++j)if(object.bytes[j]!=(inside && j==index?byte:0xa5) || object.initialized[j]!=1)m1_reject("historical.put-bytes","Original put memory or initialization first differs at byte "+std::to_string(j)+'.');uint64_t cursor=0;for(auto& segment:object.segments){if(segment.begin!=cursor || segment.end<=segment.begin || segment.end>2048 || segment.shares.size()!=1 || segment.shares.begin()->first!=SystemHolder{SystemHolder::External,0} || !segment.shares.begin()->second.whole())m1_reject("historical.put-grant","Original put did not restore the complete original byte grants.");cursor=segment.end;}if(cursor!=2048)m1_reject("historical.put-grant","Original put final byte grants are incomplete.");
}
template<class Operation> inline void historical_denied(Operation operation,const char* code){bool refused=false;try{operation();}catch(const M1Diagnostic& error){if(error.code!=code)throw;refused=true;}if(!refused)m1_reject("historical.control","Independent historical control was not rejected.");}
template<class Operation> inline void historical_resource_denied(Operation operation,const char* kind){bool refused=false;try{operation();}catch(const Error& error){if(error.kind!=kind)throw;refused=true;}if(!refused)m1_reject("historical.control","Independent resource control was not rejected.");}
struct HistoricalPutFacts {uint64_t runs=0,ticks=0;};
inline HistoricalPutFacts historical_put_runs(const std::vector<uint8_t>& raw,const Node& traces){
    auto source=SystemsDecoder().decode(raw,historical_put_contracts());if(source.name!="Buffer" || source.entry || source.declarations.size()!=1 || source.functions.size()!=1 || source.functions[0].name!="put" || source.functions[0].blocks.size()!=3 || source.functions[0].effects!=SysWrite)m1_reject("historical.put-source","Original put closure or complete derived effect set differs.");HistoricalPutFacts facts;auto check=[&](uint64_t index,uint8_t byte,const Node* trace=nullptr){auto run=historical_put_execute(source,index,byte);historical_put_observation(run,index,byte,traces,trace);++facts.runs;facts.ticks+=run.execution.completed;return run;};
    for(auto& row:m1_list(m1_field(traces,"vectors"))){arity(row,3,0);check(historical_decimal(row.items[0]),static_cast<uint8_t>(historical_decimal(row.items[1])),&row.items[2]);}
    for(uint64_t index=0;index<2048;++index)check(index,static_cast<uint8_t>(index%256));for(uint64_t index:{UINT64_C(0),UINT64_C(2047),UINT64_C(2048),UINT64_MAX})for(unsigned byte=0;byte<256;++byte)check(index,static_cast<uint8_t>(byte));
    // A no-op store remains an observed store; a forged status must fail even
    // when the final byte array is otherwise correct.
    auto unchanged=check(7,0xa5);auto wrong=unchanged;wrong.execution.results[0].bits=Wide(1);historical_denied([&]{historical_put_observation(wrong,7,0xa5,traces);},"historical.put-status");auto missing=unchanged;missing.execution.events[4].effects.clear();historical_denied([&]{historical_put_observation(missing,7,0xa5,traces);},"historical.put-store");auto wrong_arm=unchanged;wrong_arm.execution.events[1].decision=0;historical_denied([&]{historical_put_observation(wrong_arm,7,0xa5,traces);},"historical.put-outcome");
    auto bounds=source;for(auto& block:bounds.functions[0].blocks)for(auto& instruction:block.instructions)if(instruction.site=="check")instruction.arguments[1].bits=Wide(2049);historical_resource_denied([&]{historical_put_execute(bounds,2048,17);},"bounds");
    auto resources=unchanged.memory;SystemHolder caller{SystemHolder::External,0},other{SystemHolder::External,1};resources.transfer(0,0,2048,caller,other,{Wide(1),1});historical_resource_denied([&]{resources.store({7,0},{3},Wide(9),caller);},"grant");resources.transfer(0,0,2048,other,caller,{Wide(1),1});resources.transfer(0,0,1,caller,other,SystemShare::full());historical_resource_denied([&]{resources.require({0,0},2048,caller,true);},"grant");resources.transfer(0,0,1,other,caller,SystemShare::full());resources.objects[0].segments.back().end=2047;historical_resource_denied([&]{resources.require({0,0},2048,caller,true);},"grant");resources=unchanged.memory;resources.retire(0,caller);historical_resource_denied([&]{resources.store({0,0},{3},Wide(9),caller);},"identity");
    return facts;
}
inline Node historical_run(const fs::path& directory,const fs::path& vectors){
    auto kit=historical_kit(directory);auto raw=read_file(vectors,4194304);auto data=historical_vectors(raw);auto original=um16_source(as_text(kit.at("examples/split.trame")));auto contract=m1_contract(kit.at("examples/split.contract.trc"));for(uint32_t input=0;input<65536;++input)m1_check_trace(contract,m1_trace(original,input),input);um16_coverage(original);historical_lowering_runs(original,m1_field(data,"lowering"));auto products=historical_product_runs(m1_field(data,"products"));auto put=historical_put_runs(kit.at("examples/put.trame"),m1_field(data,"traces"));
    if(historical_kit(directory)!=kit || read_file(vectors,4194304)!=raw)m1_reject("historical.changed","Historical original mirror or translated input changed before output.");std::vector<Node> inputs;static const std::array<const char*,10> names={"lowering","proof","systems-source-json","systems-contract-json","systems-traces-json","split-source-json","split-contract-json","put-source","split-source","split-contract"};for(size_t j=0;j<historical_pins().size();++j){auto& pin=historical_pins()[j];inputs.push_back(m1_artifact_node(m1_reference(names[j],kit.at(pin.path))));}return m1_object({{"format",m1_text("trame.historical-result/1")},{"released",m1_null()},{"status",m1_text("checked")},{"inputs",m1_array(inputs)},{"vectors",m1_artifact_node(m1_reference("vectors",raw))},{"domain",m1_unsigned(65536)},{"regions",m1_unsigned(4)},{"mutants",m1_unsigned(12)},{"unpinned_equal_move",m1_text("checked")},{"put_runs",m1_unsigned(put.runs)},{"put_ticks",m1_unsigned(put.ticks)},{"products",m1_unsigned(products)}});
}
inline int historical_failure(const M1Diagnostic& error){try{return service_stdout(m1_encode(m1_object({{"format",m1_text("trame.historical-result/1")},{"released",m1_null()},{"status",m1_text(error.exit==4?"reject":"unresolved")},{"diagnostics",m1_array({m1_finding_node(error)})}})),true)?error.exit:6;}catch(...){return 6;}}
inline int historical_cli(int argc,char** argv){try{if(argc!=4)m1_reject("transport.arguments","usage: recovery historical KITDIR VECTORS.trc");auto result=historical_run(fs::u8path(argv[2]),fs::u8path(argv[3]));return service_stdout(m1_encode(result),true)?0:6;}catch(const M1Diagnostic& error){return historical_failure(error);}catch(const Error& error){return historical_failure(M1Diagnostic(error.kind=="io"?"checker.io":"historical.input",error.what(),65536,error.kind=="io"?6:error.kind=="unsupported"?5:4));}catch(const fs::filesystem_error&){return historical_failure(M1Diagnostic("checker.io","Historical mirror operation failed.",65536,6));}catch(const std::bad_alloc&){return historical_failure(M1Diagnostic("historical.limit","Historical checking memory exhausted.",65536,5));}catch(...){return historical_failure(M1Diagnostic("checker.internal","Historical checking remains unresolved.",65536,5));}}
} // namespace recovery
