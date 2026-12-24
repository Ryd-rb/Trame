#pragma once
#include "application_binding.hpp"

namespace recovery {
inline bool source_value_equal(const Node& first,const Node& second){
    if(first.kind!=second.kind)return false;
    if(first.kind==Node::String)return first.text==second.text;
    if(first.kind==Node::Unsigned || first.kind==Node::Boolean)return first.number==second.number;
    if(first.kind==Node::Null)return true;
    if(first.items.size()!=second.items.size())return false;
    if(first.kind==Node::Record){
        std::map<std::string,const Node*> fields;for(size_t j=0;j<first.items.size();j+=2)fields.emplace(first.items[j].text,&first.items[j+1]);
        for(size_t j=0;j<second.items.size();j+=2){auto found=fields.find(second.items[j].text);if(found==fields.end() || !source_value_equal(*found->second,second.items[j+1]))return false;}return true;
    }
    for(size_t j=0;j<first.items.size();++j)if(!source_value_equal(first.items[j],second.items[j]))return false;return true;
}
inline Revision2 source_syntax(const std::vector<uint8_t>& raw){try{return Revision2Reader(as_text(raw)).read();}catch(const Error& error){if(error.kind=="unsupported")reject(error.part,error.offset,"source exceeds strict revision2 syntax bounds");throw;}}
inline Node source_legacy_value(const Node& value,const Revision2& source){
    Node result=value;
    for(auto& child:result.items)child=source_legacy_value(child,source);
    if(value.kind==Node::List && source.function_forms.count(value.begin)){
        // The checker IR groups parameter pairs after the result. Legacy
        // authored values use [fn name [id type ...] result body]. Only an
        // actually parsed function form is reconstructed, never literal data.
        arity(result,5,0);Node parameters;parameters.kind=Node::List;
        for(const auto& pair:list(result.items[3],0)){arity(pair,2,0);parameters.items.insert(parameters.items.end(),pair.items.begin(),pair.items.end());}
        result.items={result.items[0],result.items[1],std::move(parameters),result.items[2],result.items[4]};
    }
    return result;
}
inline void source_migration(const std::vector<uint8_t>& old_source,const std::vector<uint8_t>& new_source){
    auto old=as_text(old_source);if(old.size()<5 || old.size()>4194304 || old[0]!='!' || std::string("kgab").find(old[1])==std::string::npos || old[2]!='1' || old[3]!=' ')reject(0,0,"migration requires a strict legacy k1/g1/a1/b1 source header");
    auto original=Parser("!1 "+old.substr(4),0).data();auto current=source_syntax(new_source);if(current.profile!=old[1])reject(0,0,"migration source profiles differ");if(!source_value_equal(original,source_legacy_value(current.root,current)))throw Error("divergence",0,0,"migration changed a decoded field, cold value or ordered operand");
}
} // namespace recovery
