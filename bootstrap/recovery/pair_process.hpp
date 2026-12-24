#pragma once
#include "service_transport.hpp"

namespace recovery {
struct PairReply {Node value;int exit=0;};
inline Node pair_record(const std::string& author,const std::string& critic,const std::string& status,uint64_t checked,const std::string& code,const std::string& detail,uint32_t input=65536){return m1_object({{"format",m1_text("trame.pair/1")},{"status",m1_text(status)},{"author",author.empty()?m1_null():m1_text(author)},{"critic",critic.empty()?m1_null():m1_text(critic)},{"checked",m1_unsigned(checked)},{"code",m1_text(code)},{"detail",m1_text(detail)},{"input",input>65535?m1_null():m1_unsigned(input)}});}
inline PairReply pair_failure(const std::string& author,const std::string& critic,const M1Diagnostic& error){return {pair_record(author,critic,error.exit==4?"reject":"unresolved",0,error.code,error.what(),error.input),error.exit};}
inline PairReply pair_reply(const std::array<std::vector<uint8_t>,2>& raw){
    std::string author=sha256(raw[0]),critic=sha256(raw[1]);
    try{auto first=m1_contract(raw[0]),second=m1_contract(raw[1]);m1_compare_nonresults(first,second);for(uint32_t input=0;input<65536;++input)if(m1_evaluate(first,input)!=m1_evaluate(second,input))m1_reject("contract.independent","Author and critic mathematical results differ.",input);return {pair_record(author,critic,"agreement",65536,"alignment.equal","All 65536 inputs and contract constraints agree."),0};}
    catch(const M1Diagnostic& error){return pair_failure(author,critic,error);}
}
inline int pair_cli(int argc,char** argv){
    std::array<std::vector<uint8_t>,2> raw;bool framed=false;PairReply reply{m1_null(),6};
    auto failure=[&](const M1Diagnostic& error){return pair_failure(framed?sha256(raw[0]):"",framed?sha256(raw[1]):"",error);};
    try{if(argc!=2 || std::string(argv[1])!="--stdin")m1_reject("transport.arguments","usage: trame-pair --stdin");service_binary_stdin();raw=service_frame<2>(std::cin,{0x54,0x52,0x50,0x41,0x49,0x52,0x31,0});framed=true;reply=pair_reply(raw);}
    catch(const M1Diagnostic& error){reply=failure(error);}catch(const Error& error){reply=failure(M1Diagnostic(error.kind=="io"?"checker.io":"checker.input",error.what(),65536,error.kind=="io"?6:error.kind=="unsupported"?5:4));}catch(const std::bad_alloc&){reply=failure(M1Diagnostic("checker.memory","Independent pair checker allocation limit exhausted.",65536,5));}catch(const std::exception&){reply=failure(M1Diagnostic("checker.internal","Independent pair checker internal operation failed.",65536,6));}
    try{std::string output;try{output=m1_encode(reply.value);}catch(const M1Diagnostic& error){reply=failure(error);output=m1_encode(reply.value);}return service_stdout(output,false)?reply.exit:6;}catch(...){return 6;}
}
} // namespace recovery
