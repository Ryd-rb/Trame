#pragma once
#include "fixed_points.hpp"

namespace recovery {
inline std::string application_descriptor_profile(const std::vector<uint8_t>& raw){
    auto root=Parser(as_text(raw),0).record();auto format=string(root.field("format",0),0);
    if(format=="trame.device/1")return "device/1";
    if(format=="trame.training/1" || format=="trame.feedback/1")return "surface/1";
    if(format!="trame.single/1")reject(0,0,"selected application descriptor format unknown");
    auto profile=string(root.field("target",0),0);if(profile!="device/1" && profile!="surface/1")reject(0,0,"selected descriptor is not an application target");return profile;
}
class ApplicationTree {
    fs::path directory;std::set<std::string> inventory;
    std::map<std::string,std::vector<uint8_t>> captured;
    std::set<std::string> scan()const{
        plain_directory(directory);std::set<std::string> names,folded;
        for(auto& entry:fs::directory_iterator(directory)){
            auto status=entry.symlink_status();auto name=entry.path().filename().u8string();
            if(names.size()==69 || !fs::is_regular_file(status) || fs::is_symlink(status) || fs::hard_link_count(entry.path())!=1)reject(0,0,"private application tree contains an excess, linked or nonregular member");
#ifdef _WIN32
            DWORD attributes=GetFileAttributesW(entry.path().c_str());if(attributes==INVALID_FILE_ATTRIBUTES || (attributes&(FILE_ATTRIBUTE_REPARSE_POINT|FILE_ATTRIBUTE_DIRECTORY)))reject(0,0,"private application member is a reparse point or nonregular file");
#endif
            if(!folded.insert(ascii_fold(name)).second || !names.insert(name).second)reject(0,0,"private application names have a case alias");
        }return names;
    }
public:
    explicit ApplicationTree(const fs::path& path):directory(path){inventory=scan();}
    bool contains(const std::string& name)const{return inventory.count(name)!=0;}
    const std::vector<uint8_t>& source(const std::string& stem){
        if(!identifier(stem) || stem.size()>64)reject(0,0,"selected source stem is not an ASCII identifier");
        std::string name=stem+".trame";monitor_filename(app_symbol(name));
        if(!inventory.count(name))throw Error("io",0,0,"private application source is missing or differently named: "+name);
        auto found=captured.find(name);if(found==captured.end()){auto bytes=read_file(directory/name,4194304);if(bytes.empty())reject(0,0,"application source part is empty");found=captured.emplace(name,std::move(bytes)).first;}return found->second;
    }
    void complete(const fs::path& player,const std::vector<uint8_t>& player_bytes,const fs::path& descriptor,const std::vector<uint8_t>& descriptor_bytes){
        for(auto& name:inventory)if(!captured.count(name)){
            const std::vector<uint8_t>* selected=nullptr;for(auto choice:{std::make_pair(player,&player_bytes),std::make_pair(descriptor,&descriptor_bytes)}){std::error_code error;bool same=fs::equivalent(directory/name,choice.first,error);if(!error && same)selected=choice.second;}
            if(!selected)reject(0,0,"private application tree has an unselected member: "+name);
            auto bytes=read_file(directory/name,4194304);compare_bytes(bytes,selected->data(),selected->size(),"explicitly selected metadata/player within private tree");captured.emplace(name,std::move(bytes));
        }
    }
    void revalidate()const{
        if(scan()!=inventory)reject(0,0,"private application inventory changed during verification");
        for(auto& file:captured){auto fresh=read_file(directory/file.first,4194304);compare_bytes(fresh,file.second.data(),file.second.size(),"original private application source revalidation: "+file.first);}
    }
};
inline uint64_t application_bound(const fs::path& directory,const fs::path& selected_player,const fs::path& selected_descriptor,const fs::path& product){
    auto descriptor=read_file(selected_descriptor,4194304),player=read_file(selected_player,4194304);if(player.empty())reject(0,0,"selected player source is empty");auto profile=application_descriptor_profile(descriptor);auto root_stem=application_root(descriptor,profile);ApplicationTree tree(directory);
    std::vector<std::vector<uint8_t>> parts;parts.push_back(tree.source(root_stem));auto root=Revision2Reader(as_text(parts.front())).read();if(root.profile!=(profile=="device/1"?'d':'a'))reject(0,0,"independently named application root has a different profile");std::set<std::string> names{ascii_fold(root_stem)};
    uint64_t kernel_bytes=0;for(auto& module:list(root.root.field("kernels",0),0)){auto stem=app_identifier(module);if(!names.insert(ascii_fold(stem)).second)reject(0,module.begin,"independent application sibling stem repeats");auto& bytes=tree.source(stem);if(bytes.size()>4194304-kernel_bytes)reject(0,module.begin,"independent application kernel aggregate exceeds4MiB");kernel_bytes+=bytes.size();parts.push_back(bytes);}
    auto shader=app_identifier(root.root.field("graphics",0));if(!names.insert(ascii_fold(shader)).second)reject(0,0,"independent application shader stem repeats");parts.push_back(tree.source(shader));
    if(profile=="surface/1" && tree.contains("README.trame")){if(!names.insert(ascii_fold("README")).second)reject(0,0,"surface guide aliases a named source");parts.push_back(tree.source("README"));}parts.push_back(player);tree.complete(selected_player,player,selected_descriptor,descriptor);
    std::vector<uint8_t> sources,lengths;for(auto& part:parts){if(part.empty() || part.size()>20971520-sources.size())unsupported(0,0,"independent application original byte pool exceeds20MiB");append64(lengths,part.size());sources.insert(sources.end(),part.begin(),part.end());}
    auto input=bound_application_inputs(parts,player);configure_application(input,descriptor,profile,sources,lengths);
    if(input.surface)SurfaceReader().read(input.subjects,input.guide.empty()?nullptr:&input.guide,input.root_stem);else{auto graph=DeviceReader().read(input.subjects,input.root_stem);ComputeSourceChecker(graph).check();}
    PackageBindings binding{&sources,&lengths,&descriptor};auto snapshot=read_package_snapshot(product);if(snapshot.profile!=profile)reject(0,0,"selected product target differs from independently named source");check_package_snapshot(snapshot,&player,&binding);tree.revalidate();auto fresh_descriptor=read_file(selected_descriptor,4194304),fresh_player=read_file(selected_player,4194304);compare_bytes(fresh_descriptor,descriptor.data(),descriptor.size(),"external application descriptor revalidation");compare_bytes(fresh_player,player.data(),player.size(),"externally pinned application player revalidation");return parts.size();
}
inline std::string application_feedback(const ApplicationInputs& input,const SurfaceTraining& result){
    std::string text="!1 (format trame.feedback/1 source '"+input.source_digest+"' sizes '"+input.sizes_digest+"' runs [";bool first=true;for(auto run:result.runs){if(!first)text+=' ';first=false;text+='['+std::to_string(run[0])+' '+std::to_string(run[1])+' '+std::to_string(run[2])+' '+std::to_string(run[3])+']';}text+="] branches [";first=true;for(auto counts:result.branches){if(!first)text+=' ';first=false;text+='['+std::to_string(counts[0])+' '+std::to_string(counts[1])+']';}return text+"])";
}
inline uint64_t application_training(const std::vector<uint8_t>& sources,const std::vector<uint8_t>& lengths,const std::vector<uint8_t>& descriptor,const std::vector<uint8_t>& player,const std::vector<uint8_t>& linked,const std::vector<uint8_t>& feedback){
    auto parts=application_parts(sources,word_file(lengths));auto input=bound_application_inputs(parts,player);if(!input.surface || application_descriptor_profile(descriptor)!="surface/1")reject(0,0,"application training requires original surface inputs");configure_application(input,descriptor,"surface/1",sources,lengths);if(!input.mode)reject(0,0,"application training descriptor has no selected training workloads");auto subject=SurfaceReader().read(input.subjects,input.guide.empty()?nullptr:&input.guide,input.root_stem);auto expansion=surface_expansion(subject,linked,player);prove_surface_predicates(subject,expansion);SurfaceReplay replay(subject,expansion);auto observed=replay.training(input);auto expected=application_feedback(input,observed);compare_bytes(feedback,reinterpret_cast<const uint8_t*>(expected.data()),expected.size(),"complete independently replayed training feedback and exact end");return observed.runs.size();
}
} // namespace recovery
