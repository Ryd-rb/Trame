#pragma once
#include "proof_kernel.hpp"
#include "m1_inventory.hpp"
#include "service_transport.hpp"

namespace recovery {
struct DerivationFacts {M1Artifact problem,goals,derivation;uint64_t nodes=0;};
class DerivationChecked {
    DerivationFacts value;
    explicit DerivationChecked(DerivationFacts facts):value(std::move(facts)){}
    friend DerivationChecked verify_derivation(const std::vector<uint8_t>&,const std::vector<uint8_t>&,const std::vector<uint8_t>&);
public:
    const DerivationFacts& dependencies()const{return value;}
};
// PROBLEM and GOALS here are the caller's independently selected originals.
// This technical entry establishes inference validity for those exact goals.
// It cannot derive program obligations or authenticate a candidate-selected
// transition relation, environment, human objective or input closure.
inline DerivationChecked verify_derivation(const std::vector<uint8_t>& problem_bytes,const std::vector<uint8_t>& goal_bytes,const std::vector<uint8_t>& derivation_bytes){
    DerivationFacts facts{m1_reference("problem",problem_bytes),m1_reference("goals",goal_bytes),m1_reference("derivation",derivation_bytes),0};auto problem=m1_parse(problem_bytes);auto& inputs=m1_list(problem);if(inputs.empty())m1_reject("proof.problem","Frozen proof problem omits the final generated goals Artifact.");for(size_t j=0;j<inputs.size();++j){auto input=m1_artifact(inputs[j]);if(j+1==inputs.size()){if(input.name!="goals" || input.bytes!=facts.goals.bytes || input.digest!=facts.goals.digest)m1_reject("proof.problem","Final problem member does not bind the exact independently selected goals bytes.");}else if(input.name=="derivation" || input.name=="verdict" || input.name=="problem")m1_reject("proof.problem","Proof problem includes a circular derivation/verdict/container role.");}auto goals=m1_parse(goal_bytes),certificate=m1_parse(derivation_bytes);m1_fields(certificate,{"format","problem","body"});if(m1_string(m1_field(certificate,"format"))!="trame.derivation/1")m1_unresolved("proof.version","Derivation version is not installed.");m1_bind(m1_artifact(m1_field(certificate,"problem")),"problem",problem_bytes);ProofBudget budget;facts.nodes=proof_body(goals,m1_field(certificate,"body"),budget);return DerivationChecked(std::move(facts));
}
inline Node derivation_result(){return m1_object({{"format",m1_text("trame.derivation-result/1")},{"released",m1_null()},{"status",m1_text("checked")}});}
inline int derivation_failure(const M1Diagnostic& error){try{auto result=m1_object({{"format",m1_text("trame.derivation-result/1")},{"released",m1_null()},{"status",m1_text(error.exit==4?"reject":"unresolved")},{"diagnostics",m1_array({m1_finding_node(error)})}});return service_stdout(m1_encode(result),true)?error.exit:6;}catch(...){return 6;}}
inline int derivation_cli(const fs::path& problem,const fs::path& goals,const fs::path& derivation){
    auto failure=[](const M1Diagnostic& error){return derivation_failure(error);};
    try{auto p=read_file(problem,4194304),g=read_file(goals,4194304),d=read_file(derivation,4194304);auto checked=verify_derivation(p,g,d);(void)checked;if(read_file(problem,4194304)!=p || read_file(goals,4194304)!=g || read_file(derivation,4194304)!=d)m1_reject("proof.changed","Original frozen problem, goals or derivation changed before result output.");return service_stdout(m1_encode(derivation_result()),true)?0:6;}
    catch(const M1Diagnostic& error){return failure(error);}catch(const Error& error){return failure(M1Diagnostic(error.kind=="io"?"checker.io":"proof.input",error.what(),65536,error.kind=="io"?6:error.kind=="unsupported"?5:4));}catch(const fs::filesystem_error&){return failure(M1Diagnostic("checker.io","Original proof input could not be read.",65536,6));}catch(const std::bad_alloc&){return failure(M1Diagnostic("proof.limit","Independent proof memory exhausted.",65536,5));}catch(const std::exception&){return failure(M1Diagnostic("checker.internal","Independent proof operation remains unresolved.",65536,5));}
}
inline int derivation_cli(int argc,char** argv){if(argc!=5)return derivation_failure(M1Diagnostic("transport.arguments","usage: recovery derivation PROBLEM GOALS DERIVATION"));return derivation_cli(fs::u8path(argv[2]),fs::u8path(argv[3]),fs::u8path(argv[4]));}
} // namespace recovery
