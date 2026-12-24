#pragma once
#include "m1_core.hpp"
#include <bitset>
#include <set>

namespace recovery {
inline const std::array<std::string,5>& m1_stage_names(){static const std::array<std::string,5> names={"source","preopt","postopt","target","binary"};return names;}
struct M1Bindings {std::vector<uint8_t> raw;Node value;std::string run;std::array<M1Artifact,7> references;};
inline M1Bindings m1_bindings(std::vector<uint8_t> raw){
    M1Bindings out;out.value=m1_parse(raw);m1_fields(out.value,{"format","run","model","contract","independent","stages"});if(m1_string(m1_field(out.value,"format"))!="trame.inventory-inputs/1")m1_unresolved("binding.version","inventory input metadata version is not installed");if(m1_string(m1_field(out.value,"model"))!="UM16/1")m1_unresolved("binding.model","only the installed healthy UM16/1 model is supported");out.run=m1_id(m1_field(out.value,"run"));out.references[0]=m1_artifact(m1_field(out.value,"contract"));out.references[1]=m1_artifact(m1_field(out.value,"independent"));if(out.references[0].name!="contract" || out.references[1].name!="independent")m1_reject("binding.role","contract and independent references must have their exact roles");auto& stages=m1_list(m1_field(out.value,"stages"));if(stages.size()!=7)m1_reject("binding.stages","inventory needs seven ordered stage dispositions");const char* names[]={"source","preopt","postopt","target","binary","circuit","faults"};for(size_t j=0;j<7;++j){m1_fields(stages[j],{"name","artifact","exclusion"});if(m1_string(m1_field(stages[j],"name"))!=names[j])m1_reject("binding.stages","inventory stage names/order differ");auto& artifact=m1_field(stages[j],"artifact");auto& exclusion=m1_field(stages[j],"exclusion");if(j<5){if(exclusion.kind!=Node::Null)m1_reject("binding.exclusion","an executable M1 stage was excluded");out.references[j+2]=m1_artifact(artifact);if(out.references[j+2].name!=names[j])m1_reject("binding.role","stage artifact does not carry its role-local name");}else{const char* reason=j==5?"UM16 virtual instruction semantics only":"Healthy UM16 model without fault inputs";if(artifact.kind!=Node::Null || m1_string(exclusion)!=reason)m1_reject("binding.exclusion","circuit/fault exclusion does not match the installed finite model");}}out.raw=std::move(raw);return out;
}
struct M1Count {uint32_t count=0,first=65536;void observe(uint32_t input){if(count==UINT32_MAX)m1_unresolved("inventory.count","u32 observation counter exhausted");++count;first=std::min(first,input);}};
using M1Steps=std::vector<std::pair<uint8_t,uint8_t>>;
struct M1Edge {uint32_t to=0;M1Count observed;};
inline const char* m1_edge_name(unsigned kind);
struct M1Stage {
    std::string name;M1Artifact subject;uint32_t inputs=0,instructions=0,max_ticks=0;
    std::array<uint8_t,8192> bitmap{};std::vector<uint32_t> sites;
    std::map<std::pair<uint8_t,uint8_t>,M1Edge> edges;
    std::map<uint8_t,M1Count> terminals;std::map<M1Steps,M1Count> paths;
    std::vector<uint8_t> stream;
};
class M1Ledger {
    const M1Subject& subject;const M1Contract& contract;M1Stage stage;
    bool poisoned=false,finished=false;std::set<uint32_t> duplicates;
    std::string poison_detail;
    [[noreturn]] void reject(const std::string& code,const std::string& detail,uint32_t input=65536){M1Diagnostic finding(code,detail,input);finding.stage=stage.name;throw finding;}
public:
    M1Ledger(const std::string& name,const M1Subject& bound,const M1Contract& specification):subject(bound),contract(specification){
        if(std::find(m1_stage_names().begin(),m1_stage_names().end(),name)==m1_stage_names().end())m1_reject("inventory.stage","unknown executable inventory stage");stage.name=name;stage.subject=m1_reference(name,bound.raw());stage.instructions=static_cast<uint32_t>(bound.code().code.size());stage.sites.resize(stage.instructions);
        for(size_t pc=0;pc<bound.code().code.size();++pc){auto instruction=bound.code().code[pc];auto edge=[&](uint8_t kind,uint32_t to){stage.edges.emplace(std::make_pair(static_cast<uint8_t>(pc),kind),M1Edge{to,{}});};if(instruction.op==18)stage.terminals.emplace(static_cast<uint8_t>(pc),M1Count{});else if(instruction.op==16){edge(1,instruction.immediate());edge(2,static_cast<uint32_t>(pc+1));}else edge(instruction.op==17?3:0,instruction.op==17?instruction.immediate():static_cast<uint32_t>(pc+1));}
    }
    void record(uint32_t input,const M1Trace& claim){
        if(finished)reject("inventory.closed","a consumed stage ledger cannot record observations",input);
        try{if(input>65535)reject("replay.input","observation input is outside the complete u16 domain",input);auto actual=m1_trace(subject.code(),input);if(!(actual==claim))reject("replay.trace","claimed result, tick count or ordered PC/outcome differs from independent execution",input);m1_check_trace(contract,actual,input);uint8_t bit=static_cast<uint8_t>(1u<<(input&7));if(stage.bitmap[input>>3]&bit){duplicates.insert(input);M1Diagnostic finding("completion.duplicate","input was observed more than once",input);finding.stage=stage.name;finding.duplicates.assign(duplicates.begin(),duplicates.end());throw finding;}stage.bitmap[input>>3]|=bit;++stage.inputs;stage.max_ticks=std::max(stage.max_ticks,static_cast<uint32_t>(actual.steps.size()));for(auto step:actual.steps){++stage.sites[step.first];if(step.second==4)stage.terminals.at(step.first).observe(input);else stage.edges.at(step).observed.observe(input);}stage.paths[actual.steps].observe(input);}
        catch(M1Diagnostic& error){poisoned=true;poison_detail=error.what();if(error.stage.empty())error.stage=stage.name;throw;}
        catch(const Error& error){poisoned=true;poison_detail=error.what();reject("replay.execution",error.what(),input);}
    }
    uint32_t completed_inputs()const{return stage.inputs;}
    M1Stage finish(std::vector<uint8_t> stream){
        if(finished)reject("inventory.closed","stage ledger was already consumed");finished=true;std::vector<uint32_t> missing;for(uint32_t input=0;input<65536;++input)if(!(stage.bitmap[input>>3]&(1u<<(input&7))))missing.push_back(input);
        if(poisoned || !missing.empty() || !duplicates.empty()){M1Diagnostic finding("inventory.completion",poisoned?"rejected/duplicate observations poison completion: "+poison_detail:"stage lacks complete independent observations");finding.stage=stage.name;finding.duplicates.assign(duplicates.begin(),duplicates.end());finding.missing=std::move(missing);throw finding;}
        for(size_t pc=0;pc<stage.sites.size();++pc)if(!stage.sites[pc])reject("coverage.dead","retained source site has no concrete input at PC "+std::to_string(pc));for(auto& edge:stage.edges)if(!edge.second.observed.count)reject("coverage.outcome",std::string(m1_edge_name(edge.first.second))+" at PC "+std::to_string(edge.first.first)+" has no concrete witness");for(auto& terminal:stage.terminals)if(!terminal.second.count)reject("coverage.dead","retained return has no concrete witness at PC "+std::to_string(terminal.first));
        size_t cursor=0;for(uint32_t input=0;input<65536;++input){auto actual=m1_trace(subject.code(),input);m1_check_trace(contract,actual,input);auto expected=m1_trace_record(input,actual);if(cursor>stream.size() || expected.size()>stream.size()-cursor)reject("stream.truncated","final stream ends before its complete ascending row",input);for(size_t j=0;j<expected.size();++j)if(stream[cursor+j]!=expected[j])reject("stream.mismatch","final stream first differs at byte "+std::to_string(cursor+j),input);cursor+=expected.size();}if(cursor!=stream.size())reject("stream.suffix","final stream has an extra suffix");stage.stream=std::move(stream);return std::move(stage);
    }
};
inline M1Stage m1_validate_stream(const std::string& name,const M1Subject& subject,const M1Contract& contract,const std::vector<uint8_t>& raw){
    if(raw.size()>17956864)m1_unresolved("stream.size","supplied observation stream exceeds the bounded duplicate diagnostic domain");M1Ledger ledger(name,subject,contract);size_t cursor=0,records=0;while(cursor<raw.size()){if(++records>131072)m1_unresolved("stream.records","supplied stream exceeds twice the full input inventory");if(raw.size()-cursor<9)m1_reject("stream.truncated","observation header is incomplete");auto word=[&](size_t at){return static_cast<uint16_t>(raw[at]+256u*raw[at+1]);};uint32_t input=word(cursor);M1Trace claim;for(size_t j=0;j<3;++j)claim.results[j]=word(cursor+2+2*j);unsigned ticks=raw[cursor+8];cursor+=9;if(!ticks || ticks>64)m1_reject("stream.ticks","observation tick count is outside1..64",input);if(2*ticks>raw.size()-cursor)m1_reject("stream.truncated","observation steps are incomplete",input);for(unsigned j=0;j<ticks;++j){claim.steps.emplace_back(raw[cursor],raw[cursor+1]);cursor+=2;}try{ledger.record(input,claim);}catch(const M1Diagnostic& error){if(error.code!="completion.duplicate")throw;}}
    return ledger.finish(raw);
}
class M1Verified {
    M1Bindings bound;M1Contract original,independent;std::array<M1Subject,5> subjects;
    std::array<M1Stage,5> checked;
    M1Verified(M1Bindings bindings,M1Contract contract,M1Contract other,std::array<M1Subject,5> inputs,std::array<M1Stage,5> stages):bound(std::move(bindings)),original(std::move(contract)),independent(std::move(other)),subjects(std::move(inputs)),checked(std::move(stages)){}
    friend M1Verified m1_verify(std::vector<uint8_t>,std::array<std::vector<uint8_t>,7>);
public:
    const M1Bindings& bindings()const{return bound;}
    const M1Contract& contract()const{return original;}
    const M1Contract& independent_contract()const{return independent;}
    const std::array<M1Subject,5>& inputs()const{return subjects;}
    const std::array<M1Stage,5>& stages()const{return checked;}
};
inline M1Verified m1_verify(std::vector<uint8_t> raw_bindings,std::array<std::vector<uint8_t>,7> raw){
    auto bindings=m1_bindings(std::move(raw_bindings));const char* roles[]={"contract","independent","source","preopt","postopt","target","binary"};for(size_t j=0;j<7;++j){if(raw[j].size()>4194304)m1_unresolved("transport.size","bound inventory input exceeds4MiB");m1_bind(bindings.references[j],roles[j],raw[j]);}auto contract=m1_contract(std::move(raw[0])),independent=m1_contract(std::move(raw[1]));m1_compare_nonresults(contract,independent);
    std::array<M1Subject,5> subjects={M1Subject(std::move(raw[2]),false),M1Subject(std::move(raw[3]),false),M1Subject(std::move(raw[4]),false),M1Subject(std::move(raw[5]),false),M1Subject(std::move(raw[6]),true)};for(size_t j=1;j<5;++j)if(!m1_same_code(subjects[0].code(),subjects[j].code())){M1Diagnostic finding("subject.identity","M1 requires exact decoded instruction identity across every actual stage");finding.stage=m1_stage_names()[j];throw finding;}
    std::array<M1Ledger,5> ledgers={M1Ledger("source",subjects[0],contract),M1Ledger("preopt",subjects[1],contract),M1Ledger("postopt",subjects[2],contract),M1Ledger("target",subjects[3],contract),M1Ledger("binary",subjects[4],contract)};std::array<std::vector<uint8_t>,5> streams;
    for(uint32_t input=0;input<65536;++input){auto expected=m1_evaluate(contract,input);if(expected!=m1_evaluate(independent,input))m1_reject("contract.independent","independent mathematical translation differs on full input domain",input);M1Trace previous;for(size_t j=0;j<5;++j){auto actual=m1_trace(subjects[j].code(),input);if(j && !(actual==previous)){M1Diagnostic finding("stage.correspondence","actual adjacent stage traces differ",input);finding.stage=m1_stage_names()[j];throw finding;}ledgers[j].record(input,actual);auto record=m1_trace_record(input,actual);streams[j].insert(streams[j].end(),record.begin(),record.end());previous=std::move(actual);}}
    std::array<M1Stage,5> stages={ledgers[0].finish(std::move(streams[0])),ledgers[1].finish(std::move(streams[1])),ledgers[2].finish(std::move(streams[2])),ledgers[3].finish(std::move(streams[3])),ledgers[4].finish(std::move(streams[4]))};return M1Verified(std::move(bindings),std::move(contract),std::move(independent),std::move(subjects),std::move(stages));
}
inline Node m1_first(uint32_t input){return input>=65536?m1_null():m1_unsigned(input);}
inline const char* m1_edge_name(unsigned kind){return kind==0?"next":kind==1?"zero":kind==2?"nonzero":"jump";}
inline Node m1_stage_result(const M1Stage& stage){std::vector<Node> edges;for(auto& edge:stage.edges)edges.push_back(m1_object({{"pc",m1_unsigned(edge.first.first)},{"to",m1_unsigned(edge.second.to)},{"kind",m1_text(m1_edge_name(edge.first.second))},{"count",m1_unsigned(edge.second.observed.count)},{"first",m1_first(edge.second.observed.first)}}));return m1_object({{"stage",m1_text(stage.name)},{"inputs",m1_unsigned(stage.inputs)},{"instructions",m1_unsigned(stage.instructions)},{"paths",m1_unsigned(stage.paths.size())},{"maxTicks",m1_unsigned(stage.max_ticks)},{"edges",m1_array(std::move(edges))},{"replay",m1_artifact_node(m1_reference(stage.name+"-stream",stage.stream))}});}
inline Node m1_stage_evidence(const M1Stage& stage){std::vector<Node> paths,sites,terminals;for(auto& path:stage.paths){std::vector<Node> steps;for(auto step:path.first)steps.push_back(m1_array({m1_unsigned(step.first),m1_unsigned(step.second)}));paths.push_back(m1_object({{"steps",m1_array(std::move(steps))},{"count",m1_unsigned(path.second.count)},{"first",m1_first(path.second.first)}}));}for(auto count:stage.sites)sites.push_back(m1_unsigned(count));for(auto& terminal:stage.terminals)terminals.push_back(m1_object({{"pc",m1_unsigned(terminal.first)},{"count",m1_unsigned(terminal.second.count)},{"first",m1_first(terminal.second.first)}}));return m1_object({{"subject",m1_artifact_node(stage.subject)},{"executed_paths",m1_array(std::move(paths))},{"sites",m1_array(std::move(sites))},{"terminals",m1_array(std::move(terminals))},{"bitmap_bytes",m1_unsigned(stage.bitmap.size())}});}
inline std::string m1_output(const M1Verified& result){uint64_t minimum=0;for(auto& stage:result.stages())for(auto& path:stage.paths){minimum+=path.first.size()*5;if(minimum>4194304)m1_unresolved("transport.size","complete executed-path evidence cannot fit the4MiB ordinary result");}std::vector<Node> stages,evidence;for(auto& stage:result.stages()){stages.push_back(m1_stage_result(stage));evidence.push_back(m1_stage_evidence(stage));}return m1_encode(m1_object({{"format",m1_text("trame.inventory-result/1")},{"status",m1_text("checked")},{"run",m1_text(result.bindings().run)},{"bindings",result.bindings().value},{"stages",m1_array(std::move(stages))},{"evidence",m1_array(std::move(evidence))}}));}
inline Node m1_finding_node(const M1Diagnostic& error){std::vector<Node> duplicates,missing;for(auto input:error.duplicates)duplicates.push_back(m1_unsigned(input));for(auto input:error.missing)missing.push_back(m1_unsigned(input));return m1_object({{"status",m1_text(error.exit==4?"reject":"unresolved")},{"code",m1_text(error.code)},{"detail",m1_text(error.what())},{"stage",error.stage.empty()?m1_null():m1_text(error.stage)},{"input",m1_first(error.input)},{"duplicates",m1_array(std::move(duplicates))},{"missing",m1_array(std::move(missing))}});}
inline std::string m1_failure(const M1Diagnostic& error){return m1_encode(m1_object({{"format",m1_text("trame.inventory-result/1")},{"status",m1_text(error.exit==4?"reject":"unresolved")},{"diagnostics",m1_array({m1_finding_node(error)})},{"stages",m1_array()}}));}
} // namespace recovery
