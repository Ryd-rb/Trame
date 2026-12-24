#pragma once
#include "um16_closure.hpp"

namespace recovery {
// The embedding protected host supplies this interface. Nothing in a package,
// local configuration, CLI or development control selects an implementation.
// Ed25519 verification is delegated to an approved implementation; this file
// contains no cryptographic implementation, signing or acceptance operation.
enum class ApprovalDomain { Development, Operational };
enum class SignatureResult { Valid, Invalid, Unavailable };
inline std::string approval_domain(ApprovalDomain domain){return domain==ApprovalDomain::Operational?"operational":"development";}
struct AuthenticatedApprovalState {
    ApprovalDomain domain=ApprovalDomain::Development;
    M1Artifact authorities;
    std::vector<uint8_t> authorities_bytes;
    Node head,subject;
};
class ApprovalHost {
public:
    virtual ~ApprovalHost()=default;
    // Must authenticate current configuration, reservation and subject without
    // deriving them from this check's untrusted arguments. Null means withdrawn
    // or unavailable. The host retains responsibility for its protected lease.
    virtual std::optional<AuthenticatedApprovalState> current()=0;
    virtual SignatureResult verify_ed25519(const std::array<uint8_t,32>& public_key,const std::vector<uint8_t>& message,const std::array<uint8_t,64>& signature)=0;
};
struct ApprovalPrincipal {std::string actor;std::array<uint8_t,32> public_key{};};
struct ApprovalRoster {std::string domain;std::map<std::string,ApprovalPrincipal> principals;std::set<std::string> workers;};
inline ApprovalRoster approval_roster(const std::vector<uint8_t>& bytes,const M1Artifact& pin,ApprovalDomain domain){
    package_role(pin,"authorities");m1_bind(pin,"authorities",bytes);auto root=m1_parse(bytes);m1_fields(root,{"format","domain","principals","workers"});package_format(root,"trame.authorities/1");ApprovalRoster roster;roster.domain=m1_string(m1_field(root,"domain"));if(roster.domain!=approval_domain(domain))m1_reject("approval.domain","Installed authority domain differs from the protected deployment domain.");
    for(auto& worker:m1_list(m1_field(root,"workers")))if(!roster.workers.insert(m1_id(worker)).second)m1_reject("approval.worker","Authenticated worker identity is repeated.");if(roster.workers.empty())m1_reject("approval.worker","Authenticated worker set is empty.");std::set<std::string> actors=roster.workers;std::set<std::array<uint8_t,32>> keys;
    for(auto& value:m1_list(m1_field(root,"principals"))){m1_fields(value,{"role","actor","public"});auto role=m1_string(m1_field(value,"role"));if(role!="intake" && role!="meaning" && role!="challenger" && role!="checker" && role!="replay" && role!="publisher" && role!="scorer")m1_reject("approval.role","Authority roster contains an unknown protected role.");ApprovalPrincipal principal;principal.actor=m1_id(m1_field(value,"actor"));principal.public_key=package_octets<32>(m1_field(value,"public"));if(!actors.insert(principal.actor).second)m1_reject("approval.actor","Approval actor overlaps another role or an ineligible worker.");if(std::all_of(principal.public_key.begin(),principal.public_key.end(),[](uint8_t octet){return !octet;}) || !keys.insert(principal.public_key).second)m1_reject("approval.key","Protected roles reuse a key or use the zero key.");if(!roster.principals.emplace(role,std::move(principal)).second)m1_reject("approval.role","Protected role is repeated.");}
    for(auto role:{"intake","meaning","challenger","checker","replay","publisher"})if(!roster.principals.count(role))m1_unresolved("approval.missing","Installed authority roster omits a required protected role.");return roster;
}
inline Node approval_head(const ClosureFacts& facts,const Node& external){
    m1_fields(external,{"run","destination","epoch","mode","revision","objective","history","contract","policy","model","tools","checker","environment"});auto destination=m1_id(m1_field(external,"destination"));auto epoch=m1_number(m1_field(external,"epoch"),2147483647);if(!epoch)m1_reject("approval.epoch","Protected destination epoch must be positive.");if(destination!=facts.destination || epoch!=facts.epoch)m1_reject("approval.head","Protected destination or epoch differs from the retained intake/alignment scope.");
    auto expected=m1_object({{"run",m1_text(facts.run)},{"destination",m1_text(destination)},{"epoch",m1_unsigned(epoch)},{"mode",m1_text(facts.mode)},{"revision",m1_unsigned(facts.revision)},{"objective",m1_artifact_node(facts.objective)},{"history",m1_artifact_node(facts.history)},{"contract",m1_artifact_node(facts.contract)},{"policy",m1_artifact_node(facts.policy)},{"model",m1_artifact_node(facts.model)},{"tools",m1_artifact_node(facts.tools)},{"checker",m1_artifact_node(facts.checker)},{"environment",m1_artifact_node(facts.environment)}});package_value_equal(external,expected,"Authenticated current Head differs from the freshly inspected complete dependency closure.");return expected;
}
inline Node approval_subject(const ClosureFacts& facts,const Node& head){return m1_object({{"head",head},{"request",m1_artifact_node(facts.request)},{"verdict",m1_artifact_node(facts.verdict)},{"subject",m1_artifact_node(facts.binary)},{"provenance",m1_artifact_node(facts.provenance)},{"replay",m1_artifact_node(facts.replay)},{"trial",facts.trial?m1_artifact_node(*facts.trial):m1_null()},{"admission",m1_artifact_node(facts.admission)},{"manifest",m1_artifact_node(facts.manifest)}});}
inline std::vector<uint8_t> approval_message(const std::string& domain,const M1Artifact& authorities,const std::string& role,const std::string& actor,const Node& subject){auto text=m1_encode(m1_object({{"format",m1_text("trame.approval/1")},{"domain",m1_text(domain)},{"authorities",m1_artifact_node(authorities)},{"role",m1_text(role)},{"actor",m1_text(actor)},{"subject",subject}}));return {text.begin(),text.end()};}
inline AuthenticatedApprovalState approval_current(ApprovalHost& host){try{auto state=host.current();if(!state)m1_unresolved("approval.withdrawn","Protected approval state is unavailable or withdrawn.");return std::move(*state);}catch(const M1Diagnostic&){throw;}catch(...){m1_unresolved("approval.host","Protected approval state could not be authenticated.");}}
inline void approval_freshness(const AuthenticatedApprovalState& before,const AuthenticatedApprovalState& current){if(current.domain!=before.domain || !same_artifact(current.authorities,before.authorities) || current.authorities_bytes!=before.authorities_bytes || m1_encode(current.head)!=m1_encode(before.head) || m1_encode(current.subject)!=m1_encode(before.subject))m1_unresolved("approval.stale","Authenticated configuration, Head or Subject changed during verification.");}
struct ApprovalSignature {std::string role,actor;std::array<uint8_t,64> bytes{};};
inline std::vector<ApprovalSignature> approval_signatures(const Node& record,const ApprovalRoster& roster,const Node& subject,bool trial){
    m1_fields(record,{"format","subject","signatures"});package_format(record,"trame.approvals/1");auto& claimed=m1_field(record,"subject");m1_fields(claimed,{"head","request","verdict","subject","provenance","replay","trial","admission","manifest"});package_value_equal(claimed,subject,"External approval record signs a different complete Subject.");std::set<std::string> required={"intake","meaning","challenger","checker","replay","publisher"};if(trial)required.insert("scorer");std::vector<ApprovalSignature> signatures;
    for(auto& value:m1_list(m1_field(record,"signatures"))){m1_fields(value,{"role","actor","signature"});ApprovalSignature signature;signature.role=m1_string(m1_field(value,"role"));signature.actor=m1_id(m1_field(value,"actor"));signature.bytes=package_octets<64>(m1_field(value,"signature"));if(!required.erase(signature.role))m1_reject("approval.signature","External signatures contain a duplicate or surplus role.");auto principal=roster.principals.find(signature.role);if(principal==roster.principals.end())m1_unresolved("approval.missing","A required protected signer is not installed.");if(principal->second.actor!=signature.actor)m1_reject("approval.actor","External signature actor differs from its authenticated role owner.");signatures.push_back(std::move(signature));}
    if(!required.empty())m1_unresolved("approval.missing","External approval log lacks a required protected signature.");return signatures;
}
// An observation only. There is deliberately no Permit, commit or release API.
class ApprovalObservation {
    Node value;
    explicit ApprovalObservation(Node checked):value(std::move(checked)){}
    friend ApprovalObservation check_approvals(const TechnicalClosure&,const std::vector<uint8_t>&,const std::vector<uint8_t>*,ApprovalDomain,ApprovalHost&);
public:
    const Node& record()const{return value;}
};
inline ApprovalObservation check_approvals(const TechnicalClosure& closure,const std::vector<uint8_t>& approvals,const std::vector<uint8_t>* redacted_trial,ApprovalDomain required_domain,ApprovalHost& host){
    auto state=approval_current(host);if(state.domain!=required_domain)m1_reject("approval.domain","Protected host is not authenticated for the requested deployment domain.");auto& facts=closure.dependencies();if(facts.trial){if(!redacted_trial)m1_unresolved("trial.missing","Exact redacted trial bytes are required separately.");package_bytes_equal(*redacted_trial,facts.trial_bytes,"External trial bytes differ from the independently inspected exact trial.");}else if(redacted_trial)m1_reject("trial.surplus","Ordinary approvals were supplied a trial payload.");auto roster=approval_roster(state.authorities_bytes,state.authorities,required_domain);auto head=approval_head(facts,state.head);auto subject=approval_subject(facts,head);m1_fields(state.subject,{"head","request","verdict","subject","provenance","replay","trial","admission","manifest"});package_value_equal(state.subject,subject,"Authenticated expected Subject differs from freshly inspected package bytes.");auto signatures=approval_signatures(m1_parse(approvals),roster,subject,facts.trial.has_value());
    for(auto& signature:signatures){auto message=approval_message(roster.domain,state.authorities,signature.role,signature.actor,subject);SignatureResult result=SignatureResult::Unavailable;try{result=host.verify_ed25519(roster.principals.at(signature.role).public_key,message,signature.bytes);}catch(const M1Diagnostic&){throw;}catch(...){m1_unresolved("approval.crypto","Approved signature verification backend is unavailable.");}if(result==SignatureResult::Invalid)m1_reject("approval.invalid","Protected Ed25519 verification rejected an exact role message.");if(result!=SignatureResult::Valid)m1_unresolved("approval.crypto","Approved signature verification backend did not establish validity.");}
    approval_freshness(state,approval_current(host));std::vector<Node> roles;for(auto& signature:signatures)roles.push_back(m1_text(signature.role));return ApprovalObservation(m1_object({{"format",m1_text("trame.approval-observation/1")},{"domain",m1_text(roster.domain)},{"authorities",m1_artifact_node(state.authorities)},{"subject",subject},{"roles",m1_array(std::move(roles))},{"released",m1_null()}}));
}
} // namespace recovery
