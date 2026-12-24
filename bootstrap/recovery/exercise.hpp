#pragma once
#include "systems_wire.hpp"

namespace recovery {
struct ExerciseValue {Type type;Wide value;};
inline ExerciseValue exercise_value(const Node& n,const std::vector<Region>& regions){
    if(n.kind==Node::Unsigned)return {{6},Wide(n.number)};
    if(n.kind==Node::Boolean)return {{1},Wide(n.number)};
    const auto& row=list(n,0);if(row.empty())reject(0,n.begin,"exercise value is empty");auto tag=string(row[0],0);
    if(tag=="ptr"){arity(n,3,0);uint64_t object=numeric(row[1]),offset=numeric(row[2]);if(object>=regions.size() || offset>regions[object].bytes.size())reject(0,n.begin,"exercise pointer identity or position invalid");return {{2},Wide(offset,object)};}
    auto t=type(row[0],0);if(!t.integer())reject(0,n.begin,"exercise typed value must be integer");Wide value;
    if(t.width()==128){arity(n,3,0);value={numeric(row[1]),numeric(row[2])};}
    else{arity(n,2,0);value=Wide(numeric(row[1]));if(trim(value,t.width())!=value)reject(0,n.begin,"exercise integer bits exceed declared width");}
    return {t,value};
}
inline uint64_t exercise_cases(const Program& program,const std::vector<uint8_t>& raw){
    auto root=Parser(as_text(raw),0).record();if(root.items.size()!=4 || string(root.field("format",0),0)!="trame.cases/1")reject(0,0,"exercise requires closed trame.cases/1 record");uint64_t total_ticks=0;size_t case_index=0;
    for(const auto& row:list(root.field("calls",0),0)){
        arity(row,4,0);auto id=name(row.items[0],0);size_t target=SIZE_MAX;for(size_t fn=0;fn<program.functions.size();++fn)if(program.functions[fn].name==id){if(target!=SIZE_MAX)reject(case_index,row.begin,"exercise function ambiguous");target=fn;}if(target==SIZE_MAX)reject(case_index,row.begin,"exercise function not in original source closure");const auto& function=program.functions[target];Limits limits;limits.fuel=1000000;EventSink sink;Interpreter machine(program,sink,limits);std::vector<std::vector<uint8_t>> expected;uint64_t capacity=0;
        for(const auto& region:list(row.items[2],0)){
            const auto& fields=list(region,0);if(fields.size()!=2 && fields.size()!=3)reject(case_index,region.begin,"exercise region requires initial and optional full expected contents");auto kind=string(fields[0],0);uint64_t width=kind=="words"?8:kind=="bytes"?1:0;if(!width)reject(case_index,region.begin,"exercise region kind unknown");
            auto contents=[&](const Node& n){std::vector<uint8_t> bytes;for(const auto& item:list(n,0)){uint64_t value=numeric(item);if(width==1 && value>255)reject(case_index,item.begin,"exercise byte outside0..255");if(bytes.size()>4194304-width)unsupported(case_index,item.begin,"exercise region exceeds4MiB");if(width==8)append64(bytes,value);else bytes.push_back(static_cast<uint8_t>(value));}return bytes;};
            auto initial=contents(fields[1]);auto final=fields.size()==3?contents(fields[2]):initial;if(initial.size()!=final.size())reject(case_index,region.begin,"exercise expected region extent differs");if(initial.size()>67108864-capacity || machine.regions.size()==4096)unsupported(case_index,region.begin,"exercise region pool exhausted");capacity+=initial.size();machine.regions.emplace_back(initial.size(),width,fields.size()==3);machine.regions.back().bytes=std::move(initial);std::fill(machine.regions.back().initialized.begin(),machine.regions.back().initialized.end(),uint8_t{1});expected.push_back(std::move(final));
        }
        const auto& args=list(row.items[1],0);const auto& results=list(row.items[3],0);if(args.size()!=function.inputs.size() || results.size()!=function.outputs.size())reject(case_index,row.begin,"exercise ordered signature differs");std::vector<Wide> arguments,expected_results;for(size_t j=0;j<args.size();++j){auto value=exercise_value(args[j],machine.regions);if(value.type!=function.inputs[j])reject(case_index,args[j].begin,"exercise argument type differs");arguments.push_back(value.value);}for(size_t j=0;j<results.size();++j){auto value=exercise_value(results[j],machine.regions);if(value.type!=function.outputs[j])reject(case_index,results[j].begin,"exercise expected result type differs");expected_results.push_back(value.value);}
        auto execution=machine.run(target,arguments);if(execution.fault)throw Error("exercise-fault",case_index,execution.fault_word,"development vector logical fault "+std::to_string(execution.fault));if(execution.results!=expected_results)throw Error("exercise-divergence",case_index,row.begin,"development vector returned values differ");for(size_t j=0;j<expected.size();++j)if(machine.regions[j].bytes!=expected[j])throw Error("exercise-divergence",case_index,j,"development vector complete written region differs");if(execution.completed>UINT64_MAX-total_ticks)unsupported(case_index,0,"exercise accumulated ticks overflow");total_ticks+=execution.completed;++case_index;
    }
    return total_ticks;
}
inline uint64_t exercise(const fs::path& descriptor,const fs::path& cases){auto frozen=read_frozen_sources(descriptor);auto program=SourceDecoder().decode(as_text(frozen.sources),word_file(frozen.lengths));return exercise_cases(program,read_file(cases,4194304));}
} // namespace recovery
