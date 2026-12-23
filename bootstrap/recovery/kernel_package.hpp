#pragma once
#include "monitor.hpp"
#include "correspondence.hpp"

namespace recovery {
struct CheckedKernel {KernelSource source;Program expanded;};
inline CheckedKernel checked_kernel(const std::vector<uint8_t>& original,const std::vector<uint8_t>& expansion) {
    auto parsed=Revision2Reader(as_text(original)).read();auto source=KernelChecker().check(parsed);auto graph=SourceDecoder().decode(as_text(expansion),{expansion.size()});
    for(auto& function:graph.functions)function.joined=function.begin;
    KernelCorrespondence(source,graph).check();return {std::move(source),std::move(graph)};
}
inline void check_kernel_files(const std::map<std::string,std::vector<uint8_t>>& files,const std::string& profile) {
    auto lengths=word_file(files.at("lengths.bin"));if(lengths.size()!=1 || !lengths[0] || lengths[0]!=files.at("sources.bin").size())reject(0,0,"kernel package requires one exact original source part");
    auto checked=checked_kernel(files.at("sources.bin"),files.at("linked.trame"));const auto& graph=checked.expanded;
    std::vector<uint8_t> words;for(auto word:graph.words)append64(words,word);compare_bytes(files.at("code.words"),words.data(),words.size(),"kernel portable code");compare_bytes(files.at("sites.tsv"),reinterpret_cast<const uint8_t*>(graph.sites.data()),graph.sites.size(),"kernel source sites");check_origins(graph,files.at("origins.bin"));
    Node descriptor=Parser(as_text(files.at("input.trc")),0).record();if(string(descriptor.field("format",0),0)!="trame.single/1")reject(0,0,"kernel descriptor format mismatch");
    std::string target=profile=="kernel/1"?"signatures.trc":"program.exe";uint64_t id=profile=="kernel/1"?7:1;
    if(profile=="kernel/1"){
        if(descriptor.items.size()!=4 || string(descriptor.field("target",0),0)!="kernel/1")reject(0,0,"kernel descriptor target mismatch");
        std::string signatures="!1 (format trame.kernel/1 signatures [";bool first=true;for(const auto& function:graph.functions){if(!first)signatures+=' ';first=false;signatures+='['+atom(function.name)+" [";for(size_t j=0;j<function.inputs.size();++j){if(j)signatures+=' ';signatures+=function.inputs[j].spelling();}signatures+="] [";for(size_t j=0;j<function.outputs.size();++j){if(j)signatures+=' ';signatures+=function.outputs[j].spelling();}signatures+="]]";}signatures+="])";
        compare_bytes(files.at(target),reinterpret_cast<const uint8_t*>(signatures.data()),signatures.size(),"kernel function signatures");std::vector<uint8_t> map;for(const auto& function:graph.functions)for(const auto& block:function.blocks)for(const auto& instruction:block.instructions){append64(map,instruction.word);append64(map,0);append64(map,instruction.begin);append64(map,instruction.end);append64(map,instruction.opcode);append64(map,0);append64(map,0);append64(map,0);}compare_bytes(files.at("map.bin"),map.data(),map.size(),"complete kernel map without native ranges");
    }else{
        if(descriptor.items.size()!=2)reject(0,0,"standalone Windows kernel descriptor has extensions");verify_target_bytes(graph,files.at(target),files.at("map.bin"),files.at("origins.bin"));
    }
    same_words(word_file(files.at("build.bin")),{files.at("linked.trame").size(),files.at("code.words").size()/8,files.at("sites.tsv").size(),files.at("origins.bin").size(),files.at("map.bin").size(),files.at(target).size(),id},"kernel build evidence");
}
inline uint64_t prove_kernel_expansion(const CheckedKernel& program,const std::string& predicate,const std::vector<uint32_t>& bounds) {
    PureKernelEvaluator original(program.source);uint64_t cases=original.prove(predicate,bounds);size_t ordinal=SIZE_MAX;for(size_t j=0;j<program.expanded.functions.size();++j)if(program.expanded.functions[j].name==predicate)ordinal=j;if(ordinal==SIZE_MAX)reject(0,0,"expanded predicate missing");std::vector<bool> visited(program.expanded.functions.size(),false);
    std::function<void(size_t)> dependency=[&](size_t fn){if(visited[fn])return;visited[fn]=true;const auto& function=program.expanded.functions[fn];for(auto t:function.inputs)if(t.code==2)reject(0,function.begin,"finite expansion has pointer dependency");for(const auto& block:function.blocks){if(block.registers>512)unsupported(0,function.begin,"finite expansion exceeds512 scalar locals");for(const auto& instruction:block.instructions){if(instruction.opcode==31 || instruction.opcode==32)reject(0,instruction.begin,"finite expansion has a memory effect");if(instruction.opcode==33)dependency(static_cast<size_t>(instruction.qualifier));}}};dependency(ordinal);
    uint64_t total=0;std::vector<Wide> arguments(bounds.size());std::vector<uint32_t> tuple(bounds.size(),0);
    for(uint64_t sample=0;sample<cases;++sample){for(size_t j=0;j<tuple.size();++j)arguments[j]=Wide(tuple[j]);Limits limits;limits.frames=24;limits.registers=24*512;limits.transfer=64;limits.fuel=UINT64_C(1000000000)-total;EventSink sink;Interpreter machine(program.expanded,sink,limits);auto result=machine.run(ordinal,arguments);if(result.fault==2 || result.fault==3)unsupported(sample,result.fault_word,"finite expansion instruction/frame budget exhausted");if(result.fault || result.results.size()!=1 || result.result_types[0].code!=1 || result.results[0]!=Wide(1))throw Error("predicate-fault",sample,result.fault_word,"expanded finite predicate faults or is false");total+=result.completed;for(size_t axis=0;axis<tuple.size();++axis){if(++tuple[axis]<bounds[axis])break;tuple[axis]=0;}}
    return total;
}
} // namespace recovery
