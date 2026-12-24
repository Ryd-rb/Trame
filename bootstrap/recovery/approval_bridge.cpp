#define TRAME_APPROVAL_BRIDGE_BUILD
#include "approval_bridge.h"
#include "approval_check.hpp"
#if !defined(_WIN32) || !defined(_M_X64)
#error The approval callback bridge requires Windows x64.
#endif
static_assert(sizeof(TrameApprovalBytesV1)==16,"Unexpected x64 byte-view ABI.");
static_assert(sizeof(TrameApprovalPathV1)==16,"Unexpected x64 path-view ABI.");
static_assert(sizeof(TrameApprovalStateV1)==72,"Unexpected x64 state ABI.");
static_assert(sizeof(TrameApprovalCallbacksV1)==32,"Unexpected x64 callback ABI.");
static_assert(sizeof(TrameApprovalRequestV1)==80,"Unexpected x64 request ABI.");
static_assert(sizeof(wchar_t)==2,"Windows UTF-16 paths require16-bit wchar_t.");

namespace {
using namespace recovery;
ApprovalDomain domain(uint32_t value){if(value>1)m1_reject("approval.domain","C ABI deployment domain is outside0/1.");return value?ApprovalDomain::Operational:ApprovalDomain::Development;}
std::vector<uint8_t> copy(TrameApprovalBytesV1 view){if(view.size>4194304)m1_unresolved("approval.limit","C ABI record exceeds4MiB.");if(view.size && !view.data)m1_reject("approval.arguments","Nonempty C ABI byte view has no pointer.");if(!view.size)return {};return {view.data,view.data+static_cast<size_t>(view.size)};}
fs::path path(TrameApprovalPathV1 view){if(!view.data || !view.units || view.units>32767)m1_reject("approval.arguments","C ABI path needs1..32767 explicit UTF-16 units.");std::wstring text;text.reserve(static_cast<size_t>(view.units));for(size_t j=0;j<view.units;++j){if(!view.data[j])m1_reject("approval.arguments","C ABI path contains an embedded NUL.");text.push_back(static_cast<wchar_t>(view.data[j]));}fs::path result(text);if(!result.is_absolute())m1_reject("approval.arguments","C ABI package and external pin paths must be absolute.");return result;}
class CallbackHost final:public ApprovalHost {
    TrameApprovalCallbacksV1 callbacks;
public:
    std::optional<AuthenticatedApprovalState> latest;
    explicit CallbackHost(TrameApprovalCallbacksV1 selected):callbacks(selected){}
    std::optional<AuthenticatedApprovalState> current()override{
        TrameApprovalStateV1 state{};state.size=sizeof(state);state.domain=UINT32_MAX;int32_t result=callbacks.current(callbacks.context,&state);if(result==5)return std::nullopt;if(result==6)throw M1Diagnostic("checker.io","Protected state callback reports an I/O failure.",65536,6);if(result==4)m1_reject("approval.host","Protected state callback refused its current authenticated roots.");if(result)m1_unresolved("approval.callback","Protected state callback returned an unknown status.");if(state.size!=sizeof(state))m1_reject("approval.abi","Protected state has a different exact x64 ABI size.");AuthenticatedApprovalState out;out.domain=domain(state.domain);out.authorities=m1_artifact(m1_parse(copy(state.authorities)));out.authorities_bytes=copy(state.configuration);out.head=package_canonical(copy(state.head));out.subject=package_canonical(copy(state.subject));latest=out;return out;
    }
    SignatureResult verify_ed25519(const std::array<uint8_t,32>& key,const std::vector<uint8_t>& message,const std::array<uint8_t,64>& signature)override{int32_t result=callbacks.verify_ed25519(callbacks.context,key.data(),message.data(),message.size(),signature.data());if(!result)return SignatureResult::Valid;if(result==4)return SignatureResult::Invalid;if(result==5)return SignatureResult::Unavailable;if(result==6)throw M1Diagnostic("checker.io","Approved signature callback reports an I/O failure.",65536,6);m1_unresolved("approval.callback","Approved signature callback returned an unknown status.");}
};
Node failure(const M1Diagnostic& error){return m1_object({{"format",m1_text("trame.approval-observation/1")},{"released",m1_null()},{"status",m1_text(error.exit==4?"reject":"unresolved")},{"diagnostics",m1_array({m1_finding_node(error)})}});}
}
extern "C" TRAME_APPROVAL_API uint32_t TRAME_APPROVAL_CALL trame_approval_abi_v1(void){return 1;}
namespace {
int32_t bridge_check(const TrameApprovalRequestV1* request,const TrameApprovalCallbacksV1* callbacks,uint8_t* diagnostic,uint64_t capacity,uint64_t* written){
    using namespace recovery;if(written)*written=0;
    auto output=[&](int32_t result,const Node& value){try{auto text=m1_encode(value);if(written)*written=text.size();if(!diagnostic && !capacity)return result;if(!diagnostic || capacity<text.size())return int32_t(6);std::copy(text.begin(),text.end(),diagnostic);return result;}catch(...){return int32_t(6);}};
    auto reject=[&](const M1Diagnostic& error){try{return output(error.exit,failure(error));}catch(...){return int32_t(6);}};
    try{
        if(!request || !callbacks)m1_reject("approval.arguments","C ABI request/callback table is absent.");if(request->size!=sizeof(*request) || callbacks->size!=sizeof(*callbacks) || callbacks->version!=1 || request->reserved || request->has_trial>1 || !callbacks->current || !callbacks->verify_ed25519)m1_reject("approval.abi","C ABI size,version,reserved field or callback pointer differs.");if(!request->has_trial && (request->trial.data || request->trial.size))m1_reject("trial.surplus","Absent trial must carry the exact null/zero C ABI view.");auto required_domain=domain(request->domain);auto directory=path(request->directory),pins_path=path(request->pins);auto approvals=copy(request->approvals),trial=copy(request->trial);auto selected=*callbacks;inspection_external_pins(directory,pins_path);auto raw_pins=read_file(pins_path,4194304);Um16Package package(directory,inspection_pins(raw_pins));auto closure=inspect_um16(package);CallbackHost host(selected);auto observation=check_approvals(closure,approvals,request->has_trial?&trial:nullptr,required_domain,host);
        package.revalidate();if(read_file(pins_path,4194304)!=raw_pins)m1_reject("inspection.changed","External original inspection pins changed during approval confirmation.");if(!host.latest)throw std::logic_error("approval check has no authenticated final state");auto last=*host.latest;approval_freshness(last,approval_current(host));return output(0,observation.record());
    }catch(const M1Diagnostic& error){return reject(error);}catch(const Error& error){return reject(M1Diagnostic(error.kind=="io"?"checker.io":"approval.input",error.what(),65536,error.kind=="io"?6:error.kind=="unsupported"?5:4));}catch(const fs::filesystem_error&){return reject(M1Diagnostic("checker.io","Approval confirmation filesystem operation failed.",65536,6));}catch(const std::bad_alloc&){return reject(M1Diagnostic("approval.limit","Approval confirmation allocation limit exhausted.",65536,5));}catch(...){return reject(M1Diagnostic("checker.internal","Approval confirmation remains unresolved.",65536,5));}
}
}
extern "C" TRAME_APPROVAL_API int32_t TRAME_APPROVAL_CALL trame_approval_check_v1(const TrameApprovalRequestV1* request,const TrameApprovalCallbacksV1* callbacks,uint8_t* diagnostic,uint64_t capacity,uint64_t* written){try{return bridge_check(request,callbacks,diagnostic,capacity,written);}catch(...){if(written)*written=0;return 6;}}
