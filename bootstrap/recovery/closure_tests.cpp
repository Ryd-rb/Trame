#include "closure_controls.hpp"

using namespace recovery_development;
namespace {
void replace_owned(const fs::path& path,const std::vector<uint8_t>& bytes){package_plain_file(path);if(!fs::remove(path))throw std::runtime_error("Owned control file could not be replaced.");m1_exclusive_write(path,bytes.data(),bytes.size());}
void structure_controls(const Inputs& inputs,const fs::path& root){
    auto original=fixture(inputs);auto checked=inspect(original,root/"positive");auto result=inspection_result(checked);m1_fields(result,{"format","manifest","released","run","status"});require(m1_field(result,"released").kind==Node::Null && m1_string(m1_field(result,"status"))=="checked","Technical inspection acquired release authority.");auto encoded=m1_encode(result);require(encoded.back()==')' && m1_string(m1_field(result,"run"))=="development-closure","Inspection result framing or original run binding differs.");
    auto pins=original.pins;field(field(pins,"tools").items[0],"sha256")=m1_text(std::string(64,'0'));refused([&]{inspection_pins(encode(pins));},"inspection.model");pins=original.pins;std::swap(field(pins,"tools").items[1],field(pins,"tools").items[2]);refused([&]{inspection_pins(encode(pins));},"binding.role");
    auto altered=original;field(altered.manifest,"run")=m1_text("different-run");field(altered.pins,"manifest")=m1_artifact_node(m1_reference("manifest",encode(altered.manifest)));altered.write(root/"wrong-run");refused([&]{Um16Package package(root/"wrong-run",altered.bindings());},"package.run");
    altered=original;auto& index=field(altered.manifest,"objects").items;std::swap(index.front(),index.back());field(altered.pins,"manifest")=m1_artifact_node(m1_reference("manifest",encode(altered.manifest)));altered.write(root/"index-order");refused([&]{Um16Package package(root/"index-order",altered.bindings());},"package.index");
    auto missing=root/"missing-object";original.write(missing);require(fs::remove(missing/"objects"/original.objects.begin()->first),"Owned missing-object control could not remove its selected blob.");refused([&]{Um16Package package(missing,original.bindings());},"package.missing");
    auto contamination=root/"root-contamination";original.write(contamination);auto extra=raw("Additional unindexed executable bytes.");m1_exclusive_write(contamination/"extra.exe",extra.data(),extra.size());refused([&]{Um16Package package(contamination,original.bindings());},"package.surplus");
    auto misnamed=root/"misnamed-object";original.write(misnamed);m1_exclusive_write(misnamed/"objects"/std::string(64,'A'),extra.data(),extra.size());refused([&]{Um16Package package(misnamed,original.bindings());},"package.surplus");
    auto changed=root/"changed-object";original.write(changed);auto selected=original.objects.begin();auto bytes=selected->second;bytes[0]^=1;replace_owned(changed/"objects"/selected->first,bytes);refused([&]{Um16Package package(changed,original.bindings());},"package.digest");
    auto length=root/"wrong-length";original.write(length);bytes=selected->second;bytes.push_back(0);replace_owned(length/"objects"/selected->first,bytes);refused([&]{Um16Package package(length,original.bindings());},"package.length");
    auto during=root/"during-read";original.write(during);Um16Package retained(during,original.bindings());bytes=selected->second;bytes[0]^=1;replace_owned(during/"objects"/selected->first,bytes);refused([&]{retained.revalidate();},"package.changed");
    auto private_pins=root/"positive"/"local-pins.trc";refused([&]{inspection_external_pins(root/"positive",private_pins);},"inspection.external");
    auto oversized=original;field(oversized.manifest,"objects")=m1_array({m1_array({m1_text(std::string(64,'0')),m1_unsigned(536870913)})});field(oversized.pins,"manifest")=m1_artifact_node(m1_reference("manifest",encode(oversized.manifest)));oversized.write(root/"oversized-index");refused([&]{Um16Package package(root/"oversized-index",oversized.bindings());},"package.size",5);
    auto unknown=original;field(unknown.manifest,"profile")=m1_text("web-app");field(unknown.pins,"manifest")=m1_artifact_node(m1_reference("manifest",encode(unknown.manifest)));unknown.write(root/"unknown-profile");refused([&]{Um16Package package(root/"unknown-profile",unknown.bindings());},"package.profile",5);
    auto failure=inspection_failure(M1Diagnostic("checker.io","Unavailable original input.",65536,6),std::nullopt,"");require(m1_field(failure,"manifest").kind==Node::Null && m1_field(failure,"released").kind==Node::Null && m1_field(failure,"run").kind==Node::Null,"Unbound inspection failure acquired an identity or release.");
}
void semantic_controls(const Inputs& inputs,const fs::path& root){
    struct Case {const char* name;std::function<void(Mutations&)> change;const char* code;};
    std::vector<Case> cases={
        {"duplicate-input",[](Mutations& m){m.duplicate_input=true;},"inventory.completion"},
        {"stream-suffix",[](Mutations& m){m.stream_suffix=true;},"stream.truncated"},
        {"cold-code",[](Mutations& m){m.cold_binary=true;},"subject.identity"},
        {"wrong-rebuilt-meaning",[](Mutations& m){m.wrong_math=true;},"contract.result"},
        {"indexed-contamination",[](Mutations& m){m.surplus=true;},"package.surplus"},
        {"shared-context",[](Mutations& m){m.bad_isolation=true;},"alignment.isolation"},
        {"missing-meaning-input",[](Mutations& m){m.missing_context=true;},"alignment.context"},
        {"wrong-worker-model",[](Mutations& m){m.wrong_semantics=true;},"alignment.semantics"},
        {"wrong-current-epoch",[](Mutations& m){m.wrong_epoch=true;},"alignment.scope"},
        {"legacy-alignment-wrapper",[](Mutations& m){m.legacy_alignment=true;},"transport.shape"},
        {"changed-agreement-detail",[](Mutations& m){m.wrong_comparison=true;},"package.evidence"},
        {"unexpected-root-question",[](Mutations& m){m.root_question=true;},"intake.root"},
        {"public-example-origin",[](Mutations& m){m.example=true;},"intent.example"}};
    for(auto& test:cases){Mutations mutation;test.change(mutation);auto changed=fixture(inputs,mutation);auto finding=refused([&]{inspect(changed,root/test.name);},test.code);if(mutation.duplicate_input)require(finding.duplicates==std::vector<uint32_t>{2047} && finding.missing==std::vector<uint32_t>{2048},"Package A31 discarded duplicate and missing-input evidence.");if(mutation.wrong_math)require(finding.input==65535,"Rebound wrong meaning lost its first full-domain counterexample.");}
    auto unicode=std::string("a\xc3\xa9z");require(utf8_boundary(unicode,0) && utf8_boundary(unicode,1) && !utf8_boundary(unicode,2) && utf8_boundary(unicode,3) && utf8_boundary(unicode,4),"Clause boundary decoder split a UTF-8 scalar.");require(m1_string(package_canonical(encode(m1_text(unicode))))==unicode,"Canonical non-ASCII bytes changed signedness.");auto clause=m1_array({m1_object({{"start",m1_unsigned(1)},{"end",m1_unsigned(2)},{"claims",m1_array({m1_text("outputs/0")})}})});refused([&]{package_clause_map(clause,unicode);},"review.span");auto canonical=encode(m1_array());canonical.push_back('\n');refused([&]{package_canonical(canonical);},"package.canonical");
}
}
int main(int argc,char** argv){fs::path retained;try{if(argc!=3)throw std::runtime_error("usage: recovery-closure-tests MODEL SEMANTICS");Inputs inputs(fs::u8path(argv[1]),fs::u8path(argv[2]));retained=scratch();structure_controls(inputs,retained);semantic_controls(inputs,retained);std::cout<<"independent technical UM16 closure public controls passed; retained "<<retained.u8string()<<'\n';return 0;}catch(const std::exception& error){std::cerr<<error.what()<<"; retained "<<retained.u8string()<<'\n';return 1;}}
