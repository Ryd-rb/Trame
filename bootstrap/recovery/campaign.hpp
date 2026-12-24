#pragma once
#include "web_module_runtime.hpp"

namespace recovery {
inline void compare_generation_bytes(const PackageSnapshot& expected,const PackageSnapshot& actual,uint64_t generation){
    if(expected.profile!=actual.profile)throw Error("divergence",generation,0,"generation target profile differs");std::set<std::string> names;for(auto& file:expected.files)names.insert(file.first);for(auto& file:actual.files)names.insert(file.first);
    for(auto& name:names){auto left=expected.files.find(name),right=actual.files.find(name);if(left==expected.files.end() || right==actual.files.end())throw Error("divergence",generation,0,"generation member missing or contaminated: "+name);auto& a=left->second;auto& b=right->second;size_t common=std::min(a.size(),b.size()),at=0;while(at<common && a[at]==b[at])++at;if(at!=common || a.size()!=b.size())throw Error("divergence",generation,at,"generation member "+name+" first differs; baseline bytes "+std::to_string(a.size())+", supplied bytes "+std::to_string(b.size()));}
}
inline void distinct_generation_paths(const std::vector<fs::path>& paths){for(size_t i=0;i<paths.size();++i){plain_directory(paths[i]);for(size_t j=0;j<i;++j){std::error_code error;bool same=fs::equivalent(paths[i],paths[j],error);if(error)throw Error("io",i,0,"cannot resolve generation directory identity");if(same)reject(i,0,"generation folders must be distinct directory identities");}}}
inline uint64_t generations(const fs::path& compiler,const std::vector<fs::path>& directories){
    if(directories.size()<2 || directories.size()>10)reject(0,0,"generation comparison requires2..10 folders");distinct_generation_paths(directories);auto frozen=read_frozen_sources(compiler);PackageBindings binding{&frozen.sources,&frozen.lengths,&frozen.descriptor};auto first=read_package_snapshot(directories[0]);if(first.profile!="windows-x64")reject(0,0,"compiler generations require the Windows target");check_package_snapshot(first,nullptr,&binding);
    for(size_t j=1;j<directories.size();++j){auto current=read_package_snapshot(directories[j]);if(current.profile!="windows-x64")reject(j,0,"compiler generation target differs");check_package_snapshot(current,nullptr,&binding);compare_generation_bytes(first,current,j);}return directories.size();
}
inline uint64_t compare_packages(const std::vector<uint8_t>& sources,const std::vector<uint8_t>& lengths,const std::vector<uint8_t>& descriptor,const fs::path& expected,const fs::path& actual,const std::vector<uint8_t>* player=nullptr){
    distinct_generation_paths({expected,actual});PackageBindings binding{&sources,&lengths,&descriptor};auto first=read_package_snapshot(expected);check_package_snapshot(first,player,&binding);auto second=read_package_snapshot(actual);check_package_snapshot(second,player,&binding);compare_generation_bytes(first,second,1);return 2;
}
inline uint64_t generations_bound(const std::vector<uint8_t>& sources,const std::vector<uint8_t>& lengths,const std::vector<uint8_t>& descriptor,const std::vector<fs::path>& directories,const std::vector<uint8_t>* player=nullptr){
    if(directories.size()<2 || directories.size()>10)reject(0,0,"bound generation comparison requires2..10 folders");distinct_generation_paths(directories);PackageBindings binding{&sources,&lengths,&descriptor};auto first=read_package_snapshot(directories[0]);check_package_snapshot(first,player,&binding);for(size_t j=1;j<directories.size();++j){auto next=read_package_snapshot(directories[j]);check_package_snapshot(next,player,&binding);compare_generation_bytes(first,next,j);}return directories.size();
}
} // namespace recovery
