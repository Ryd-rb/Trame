#pragma once
#include "adversary_helpers.hpp"
#include "pair_process.hpp"

namespace recovery {
inline bool same_artifact(const M1Artifact& a,const M1Artifact& b){return a.name==b.name && a.bytes==b.bytes && a.digest==b.digest;}
inline std::string package_digest(const Node& value){auto digest=m1_string(value);if(digest.size()!=64 || digest.find_first_not_of("0123456789abcdef")!=std::string::npos)m1_reject("package.digest","Object name must be64 lowercase hexadecimal digits.");return digest;}
inline void package_role(const M1Artifact& artifact,const std::string& expected){if(artifact.name!=expected)m1_reject("binding.role","Package artifact does not carry its exact role: "+expected);}
struct InspectionPins {M1Artifact manifest;std::string run;std::map<std::string,M1Artifact> tools;};
inline InspectionPins inspection_pins(const std::vector<uint8_t>& raw){
    auto root=m1_parse(raw);m1_fields(root,{"format","manifest","run","tools"});if(m1_string(m1_field(root,"format"))!="trame.inspection/1")m1_unresolved("inspection.version","Technical inspection pin version is not installed.");InspectionPins pins;pins.manifest=m1_artifact(m1_field(root,"manifest"));package_role(pins.manifest,"manifest");pins.run=m1_id(m1_field(root,"run"));const char* roles[]={"model","compiler","generator","runner","checker","environment","policy","job.adversary"};auto& tools=m1_list(m1_field(root,"tools"));if(tools.size()!=8)m1_reject("inspection.pins","Technical inspection requires eight externally selected tool/model pins.");for(size_t j=0;j<8;++j){auto reference=m1_artifact(tools[j]);package_role(reference,roles[j]);pins.tools.emplace(roles[j],std::move(reference));}auto& model=pins.tools.at("model");if(model.bytes!=7498 || model.digest!="2743501937b003c641533550f4b1f51d8bdb3fb947b2637a778df61f604542ce")m1_reject("inspection.model","Model pin is not the unchanged published UM16 specification.");return pins;
}
inline void package_plain_file(const fs::path& path){plain_directory(fs::absolute(path).parent_path());std::error_code error;auto status=fs::symlink_status(path,error);if(error || !fs::is_regular_file(status) || fs::is_symlink(status) || fs::hard_link_count(path,error)!=1 || error)m1_reject("package.file","Package object is not a regular single-link file.");
#ifdef _WIN32
    DWORD attributes=GetFileAttributesW(path.c_str());if(attributes==INVALID_FILE_ATTRIBUTES || (attributes&(FILE_ATTRIBUTE_REPARSE_POINT|FILE_ATTRIBUTE_DIRECTORY)))m1_reject("package.file","Package object is a Windows reparse point or nonregular file.");
#endif
}
class Um16Package {
    fs::path directory;std::vector<uint8_t> manifest_raw;Node manifest_value;InspectionPins selected;
    std::map<std::string,uint64_t> index;std::map<std::string,std::vector<uint8_t>> objects;
    std::map<std::string,M1Artifact> roles;std::set<std::string> used;
    void root_inventory()const{
        plain_directory(directory);std::set<std::string> names{"manifest.trc","objects"};for(auto& entry:fs::directory_iterator(directory)){auto name=entry.path().filename().u8string();if(!names.erase(name))m1_reject("package.surplus","Package root has an undeclared member.");if(name=="objects")plain_directory(entry.path());else package_plain_file(entry.path());}if(!names.empty())m1_reject("package.missing","Package root is missing manifest.trc or objects/.");
    }
    std::vector<uint8_t> object_file(const fs::path& path,uint64_t expected)const{package_plain_file(path);std::error_code error;uint64_t size=fs::file_size(path,error);if(error)throw M1Diagnostic("checker.io","Cannot size immutable package object.",65536,6);if(size!=expected)m1_reject("package.length","Actual object byte count differs from the original manifest index.");return read_file(path,expected);}
public:
    Um16Package(const fs::path& path,InspectionPins pins):directory(path),selected(std::move(pins)){
        root_inventory();manifest_raw=read_file(directory/"manifest.trc",4194304);m1_bind(selected.manifest,"manifest",manifest_raw);manifest_value=m1_parse(manifest_raw);m1_fields(manifest_value,{"format","run","profile","request","verdict","subject","policy","admission","objects"});if(m1_string(m1_field(manifest_value,"format"))!="trame.package/1")m1_unresolved("package.version","Immutable package semantic version is not installed.");if(m1_string(m1_field(manifest_value,"profile"))!="um16")m1_unresolved("package.profile","This technical verifier supports the immutable UM16 package only.");if(m1_id(m1_field(manifest_value,"run"))!=selected.run)m1_reject("package.run","Package run differs from the externally selected inspection run.");for(auto role:{"request","verdict","policy","admission"})package_role(m1_artifact(m1_field(manifest_value,role)),role);package_role(m1_artifact(m1_field(manifest_value,"subject")),"binary");
        uint64_t total=0;std::string previous;for(auto& row:m1_list(m1_field(manifest_value,"objects"))){auto& pair=m1_list(row);if(pair.size()!=2)m1_reject("package.index","Object index requires digest/count pairs.");auto digest=package_digest(pair[0]);auto size=m1_number(pair[1],2147483647);if(!previous.empty() && digest<=previous)m1_reject("package.index","Object index is not unique strictly increasing digest order.");if(size>UINT64_C(536870912)-total)m1_unresolved("package.size","Indexed immutable objects exceed512MiB.");total+=size;index.emplace(digest,size);previous=digest;}
        std::set<std::string> expected;for(auto& entry:index)expected.insert(entry.first);for(auto& entry:fs::directory_iterator(directory/"objects")){auto name=entry.path().filename().u8string();if(!expected.erase(name))m1_reject("package.surplus","Object directory contains an unlisted or differently named object.");auto raw=object_file(entry.path(),index.at(name));if(sha256(raw)!=name)m1_reject("package.digest","Actual immutable object SHA-256 differs from its indexed name.");objects.emplace(name,std::move(raw));}if(!expected.empty())m1_reject("package.missing","An indexed immutable object is missing.");
    }
    const Node& manifest()const{return manifest_value;}
    const InspectionPins& pins()const{return selected;}
    M1Artifact manifest_artifact()const{return m1_reference("manifest",manifest_raw);}
    const std::vector<uint8_t>& resolve(const Node& value,const std::string& expected){return resolve(m1_artifact(value),expected);}
    const std::vector<uint8_t>& resolve_scoped(const M1Artifact& reference,const std::string& expected){
        package_role(reference,expected);if(expected=="manifest" || expected=="head" || expected=="authorities" || expected=="approvals")m1_reject("package.external","External authority state cannot be resolved from candidate objects.");auto object=objects.find(reference.digest);if(object==objects.end())m1_reject("package.missing","Scoped immutable object is absent from the exact manifest index.");if(reference.bytes!=object->second.size())m1_reject("package.length","Scoped object byte count differs from actual immutable bytes.");used.insert(reference.digest);return object->second;
    }
    const std::vector<uint8_t>& resolve(const M1Artifact& reference,const std::string& expected){
        auto& bytes=resolve_scoped(reference,expected);auto known=roles.find(expected);if(known!=roles.end() && !same_artifact(known->second,reference))m1_reject("package.conflict","One global package role names conflicting byte identities.");roles.emplace(expected,reference);return bytes;
    }
    Node record(const Node& reference,const std::string& role){return m1_parse(resolve(reference,role));}
    const M1Artifact& role(const std::string& name)const{auto found=roles.find(name);if(found==roles.end())m1_reject("package.missing","Required scoped role was not resolved: "+name);return found->second;}
    void pin(const Node& value,const std::string& expected){auto reference=m1_artifact(value);auto found=selected.tools.find(expected);if(found==selected.tools.end() || !same_artifact(reference,found->second))m1_reject("inspection.pins","Scoped tool/model identity differs from externally selected pin: "+expected);resolve(reference,expected);}
    void complete()const{if(used.size()!=index.size())m1_reject("package.surplus","Manifest contains indexed objects outside the independently derived role closure.");for(auto& entry:index)if(!used.count(entry.first))m1_reject("package.surplus","An indexed immutable object is unbound.");}
    void revalidate()const{
        root_inventory();auto current=read_file(directory/"manifest.trc",4194304);if(current!=manifest_raw)m1_reject("package.changed","Exact original manifest changed during independent inspection.");std::set<std::string> remaining;for(auto& object:objects)remaining.insert(object.first);for(auto& entry:fs::directory_iterator(directory/"objects")){auto name=entry.path().filename().u8string();if(!remaining.erase(name))m1_reject("package.changed","Immutable object inventory changed during inspection.");auto bytes=object_file(entry.path(),index.at(name));if(bytes!=objects.at(name))m1_reject("package.changed","Original immutable object bytes changed during inspection.");}if(!remaining.empty())m1_reject("package.changed","An immutable object disappeared during inspection.");
    }
};
inline void inspection_external_pins(const fs::path& package,const fs::path& pins){plain_directory(fs::absolute(pins).parent_path());for(auto ancestor=fs::absolute(pins).parent_path();!ancestor.empty();){std::error_code error;bool same=fs::equivalent(ancestor,package,error);if(!error && same)m1_reject("inspection.external","Inspection pins must be supplied outside the candidate package.");auto parent=ancestor.parent_path();if(parent==ancestor)break;ancestor=std::move(parent);}}
} // namespace recovery
