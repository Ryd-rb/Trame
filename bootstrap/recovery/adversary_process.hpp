#pragma once
#include "m1_inventory.hpp"
#include "service_transport.hpp"

namespace recovery {
using AdversaryFrame=std::array<std::vector<uint8_t>,3>;
struct AdversaryChecked {std::array<M1Artifact,3> inputs;std::array<M1Stage,2> stages;};
inline std::array<M1Artifact,3> adversary_references(const AdversaryFrame& raw){return {m1_reference("contract",raw[0]),m1_reference("source",raw[1]),m1_reference("binary",raw[2])};}
inline Node adversary_input_node(const std::array<M1Artifact,3>& inputs){std::vector<Node> values;for(auto& input:inputs)values.push_back(m1_artifact_node(input));return m1_array(std::move(values));}
inline AdversaryChecked adversary_verify(const AdversaryFrame& raw){
    auto references=adversary_references(raw);auto contract=m1_contract(raw[0]);M1Subject source(raw[1],false),binary(raw[2],true);if(!m1_same_code(source.code(),binary.code())){M1Diagnostic finding("subject.identity","Source and binary decoded instructions differ.");finding.stage="binary";throw finding;}M1Ledger source_ledger("source",source,contract),binary_ledger("binary",binary,contract);std::vector<uint8_t> source_stream,binary_stream;
    for(uint32_t input=0;input<65536;++input){auto first=m1_trace(source.code(),input),second=m1_trace(binary.code(),input);if(!(first==second)){M1Diagnostic finding("stage.correspondence","Actual source and binary traces differ.",input);finding.stage="binary";throw finding;}source_ledger.record(input,first);binary_ledger.record(input,second);auto a=m1_trace_record(input,first),b=m1_trace_record(input,second);source_stream.insert(source_stream.end(),a.begin(),a.end());binary_stream.insert(binary_stream.end(),b.begin(),b.end());}
    return {std::move(references),{source_ledger.finish(std::move(source_stream)),binary_ledger.finish(std::move(binary_stream))}};
}
inline Node adversary_report(const AdversaryChecked& checked){uint64_t minimum=0;for(auto& stage:checked.stages)for(auto& path:stage.paths){minimum+=path.first.size()*5;if(minimum>4194304)m1_unresolved("transport.size","Complete challenge path evidence exceeds4MiB.");}std::vector<Node> stages,evidence;for(auto& stage:checked.stages){stages.push_back(m1_stage_result(stage));evidence.push_back(m1_stage_evidence(stage));}return m1_object({{"format",m1_text("trame.challenge-result/1")},{"model",m1_text("UM16/1")},{"inputs",adversary_input_node(checked.inputs)},{"stages",m1_array(std::move(stages))},{"evidence",m1_array(std::move(evidence))}});}
struct AdversaryReply {Node value;int exit=0;};
inline AdversaryReply adversary_failure(const std::array<M1Artifact,3>* inputs,const M1Diagnostic& error){M1Diagnostic bounded(error.code,service_detail(error.what()),error.input,error.exit);bounded.stage=error.stage;bounded.duplicates=error.duplicates;bounded.missing=error.missing;return {m1_object({{"format",m1_text("trame.adversary-result/1")},{"status",m1_text(error.exit==4?"reject":"unresolved")},{"inputs",inputs?adversary_input_node(*inputs):m1_null()},{"value",m1_null()},{"diagnostics",m1_array({m1_finding_node(bounded)})}}),error.exit};}
inline AdversaryReply adversary_reply(const AdversaryFrame& raw){auto inputs=adversary_references(raw);try{auto checked=adversary_verify(raw);return {m1_object({{"format",m1_text("trame.adversary-result/1")},{"status",m1_text("checked")},{"inputs",adversary_input_node(inputs)},{"value",adversary_report(checked)},{"diagnostics",m1_array()}}),0};}catch(const M1Diagnostic& error){return adversary_failure(&inputs,error);}}
inline int adversary_cli(int argc,char** argv){
    AdversaryFrame raw;bool framed=false;AdversaryReply reply{m1_null(),6};auto failure=[&](const M1Diagnostic& error){if(!framed)return adversary_failure(nullptr,error);auto inputs=adversary_references(raw);return adversary_failure(&inputs,error);};
    try{if(argc!=2 || std::string(argv[1])!="--stdin")m1_reject("transport.arguments","usage: trame-adversary --stdin");service_binary_stdin();raw=service_frame<3>(std::cin,{0x54,0x52,0x41,0x44,0x56,0x31,0,0});framed=true;reply=adversary_reply(raw);}
    catch(const M1Diagnostic& error){reply=failure(error);}catch(const Error& error){reply=failure(M1Diagnostic(error.kind=="io"?"checker.io":"checker.input",error.what(),65536,error.kind=="io"?6:error.kind=="unsupported"?5:4));}catch(const std::bad_alloc&){reply=failure(M1Diagnostic("checker.memory","Independent challenge checker allocation limit exhausted.",65536,5));}catch(const std::exception&){reply=failure(M1Diagnostic("checker.internal","Independent challenge checker internal operation failed.",65536,6));}
    try{std::string output;try{output=m1_encode(reply.value);}catch(const M1Diagnostic& error){reply=failure(error);output=m1_encode(reply.value);}return service_stdout(output,true)?reply.exit:6;}catch(...){return 6;}
}
} // namespace recovery
