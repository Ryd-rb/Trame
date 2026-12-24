#pragma once
#include "campaign.hpp"

namespace recovery {
struct RawCompileObservation {uint8_t status=0;uint64_t position=0,ticks=0;std::vector<uint8_t> image;};
inline RawCompileObservation original_raw_compile(const Program& program,const std::vector<uint8_t>& input){
    if(input.size()>32768)unsupported(0,0,"original encoder development source exceeds32KiB");size_t target=SIZE_MAX;
    for(size_t fn=0;fn<program.functions.size();++fn)if(program.functions[fn].name=="compile"){if(target!=SIZE_MAX)reject(0,0,"named raw compile definition is ambiguous");target=fn;}
    if(target==SIZE_MAX)reject(0,0,"original source closure has no named raw compile entry");auto& function=program.functions[target];if(function.contract!="compile_contract")reject(function.part,function.begin,"raw compile contract identity differs");require_types(function.inputs,{{2},{6},{2},{6}},function.part,function.begin);require_types(function.outputs,{{3},{6}},function.part,function.begin);
    Limits limits;limits.fuel=250000;EventSink sink;Interpreter machine(program,sink,limits);machine.regions.emplace_back(input.size(),1,false);machine.regions[0].bytes=input;std::fill(machine.regions[0].initialized.begin(),machine.regions[0].initialized.end(),uint8_t{1});machine.regions.emplace_back(264,8,true);
    auto execution=machine.run(target,{Wide(0,0),Wide(input.size()),Wide(0,1),Wide(264)});if(execution.fault)throw Error("corpus-unresolved",execution.fault,execution.fault_word,"raw source compile fault or resource exhaustion cannot establish a source refusal");if(execution.results.size()!=2 || execution.results[0].hi || execution.results[0].lo>255 || execution.results[1].hi)reject(0,0,"raw compile returned a malformed typed tuple");RawCompileObservation result;result.status=static_cast<uint8_t>(execution.results[0].lo);result.position=execution.results[1].lo;result.ticks=execution.completed;
    if(!result.status){if(result.position>264)reject(0,result.position,"raw compile success exceeds its exact output grant");for(size_t b=0;b<result.position;++b)if(!machine.regions[1].initialized[b])reject(0,b,"raw compile success exposes an uninitialized output byte");result.image.assign(machine.regions[1].bytes.begin(),machine.regions[1].bytes.begin()+static_cast<size_t>(result.position));}
    return result;
}
inline uint64_t original_corpus(const fs::path& compiler,const fs::path& batch){
    auto raw=read_file(batch,4194304);if(sha256(raw)!="df837559766cd8592ee7770fe4741e4aaf333cfd6e6eb553231d18dde1540b3f")reject(0,0,"original eighteen-case batch immutable identity differs");auto root=Parser(as_text(raw),0).record();web_fields(root,{"accepted","format","linkTicks","pins","products","rust","scope","sources"});if(string(root.field("format",0),0)!="trame.compiler-rebuild/1" || string(root.field("scope",0),0)!="closed-development-modules" || numeric(root.field("accepted",0))!=7)reject(0,0,"original compiler corpus envelope differs");const auto& cases=list(root.field("products",0),0);if(cases.size()!=18)reject(0,0,"original compiler corpus must retain all18 cases");auto frozen=read_frozen_sources(compiler);auto program=SourceDecoder().decode(as_text(frozen.sources),word_file(frozen.lengths));uint64_t ticks=0,accepted=0;
    for(size_t index=0;index<cases.size();++index){const auto& row=cases[index];arity(row,5,index);auto text=string(row.items[0],index);auto result=original_raw_compile(program,std::vector<uint8_t>(text.begin(),text.end()));if(result.status!=numeric(row.items[1]))throw Error("divergence",index,0,"original corpus raw status differs");if(result.position!=numeric(row.items[2]))throw Error("divergence",index,0,"original corpus exact source offset/output length differs");if(result.ticks!=numeric(row.items[3]))throw Error("divergence",index,0,"original corpus exact completed source ticks differ");
        if(result.status){if(row.items[4].kind!=Node::Null || !result.image.empty())reject(index,row.begin,"original refusal exposed a product");}
        else{
            ++accepted;auto expected=scheduled_hex(row.items[4]);size_t at=0;while(at<result.image.size() && at<expected.size() && result.image[at]==expected[at])++at;if(at!=result.image.size() || at!=expected.size())throw Error("divergence",index,at,"original corpus exact product first differs");
            auto source=um16_source(text);std::vector<uint8_t> independent={'U','M','1','6',1,0,static_cast<uint8_t>(source.code.size()),0};for(auto i:source.code)independent.insert(independent.end(),{i.op,i.a,i.b,i.c});compare_bytes(result.image,independent.data(),independent.size(),"original corpus independent complete UM16 decoding");
        }
        if(result.ticks>UINT64_MAX-ticks)unsupported(index,0,"corpus total source ticks overflow");ticks+=result.ticks;
    }
    if(accepted!=7)reject(0,0,"original corpus successful product count differs");return ticks;
}
} // namespace recovery
