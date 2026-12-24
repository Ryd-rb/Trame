#pragma once
#include "um16_closure.hpp"

namespace recovery {
inline Node inspection_result(const TechnicalClosure& checked){auto& facts=checked.dependencies();return m1_object({{"format",m1_text("trame.inspection-result/1")},{"manifest",m1_artifact_node(facts.manifest)},{"released",m1_null()},{"run",m1_text(facts.run)},{"status",m1_text("checked")}});}
inline Node inspection_failure(const M1Diagnostic& error,const std::optional<M1Artifact>& manifest,const std::string& run){return m1_object({{"format",m1_text("trame.inspection-result/1")},{"manifest",manifest?m1_artifact_node(*manifest):m1_null()},{"released",m1_null()},{"run",run.empty()?m1_null():m1_text(run)},{"status",m1_text(error.exit==4?"reject":"unresolved")},{"diagnostics",m1_array({m1_finding_node(error)})}});}
inline int closure_cli(int argc,char** argv){
    std::optional<M1Artifact> selected_manifest;std::string selected_run;
    auto failure=[&](const M1Diagnostic& error){try{auto text=m1_encode(inspection_failure(error,selected_manifest,selected_run));return service_stdout(text,false)?error.exit:6;}catch(...){return 6;}};
    try{if(argc!=4 || std::string(argv[1])!="check")m1_reject("transport.arguments","usage: trame-closure check DIR PINS.trc");auto directory=fs::u8path(argv[2]),pin_path=fs::u8path(argv[3]);inspection_external_pins(directory,pin_path);auto raw_pins=read_file(pin_path,4194304);auto pins=inspection_pins(raw_pins);selected_manifest=pins.manifest;selected_run=pins.run;Um16Package package(directory,std::move(pins));auto checked=inspect_um16(package);auto current=read_file(pin_path,4194304);if(current!=raw_pins)m1_reject("inspection.changed","External original inspection pins changed during technical verification.");auto response=m1_encode(inspection_result(checked));return service_stdout(response,false)?0:6;}
    catch(const M1Diagnostic& error){return failure(error);}catch(const Error& error){return failure(M1Diagnostic(error.kind=="io"?"checker.io":"inspection.input",error.what(),65536,error.kind=="io"?6:error.kind=="unsupported"?5:4));}catch(const fs::filesystem_error&){return failure(M1Diagnostic("checker.io","Technical package filesystem operation failed.",65536,6));}catch(const std::bad_alloc&){return failure(M1Diagnostic("checker.memory","Technical package inspection allocation limit exhausted.",65536,5));}catch(const std::exception&){return failure(M1Diagnostic("checker.internal","Technical package inspection operation remains unresolved.",65536,5));}
}
} // namespace recovery
