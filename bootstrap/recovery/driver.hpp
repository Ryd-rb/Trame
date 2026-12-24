#pragma once
#include "files.hpp"

namespace recovery {
struct BuildRun {
    std::unique_ptr<Interpreter> machine;
    Execution execution;
};
inline BuildRun execute_build(const Program& p, EventSink& sink, Limits limits = {}) {
    const auto& root=p.functions.at(static_cast<size_t>(p.entry));
    std::vector<Type> signature;
    for (unsigned i = 0; i < 10; ++i) { signature.push_back({2}); signature.push_back({6}); }
    require_types(root.inputs,signature,root.part,root.begin);
    require_types(root.outputs,{{3},{6},{6}},root.part,root.begin);
    auto machine = std::make_unique<Interpreter>(p,sink,limits);
    auto& regions = machine->regions; regions.reserve(10);
    std::vector<uint8_t> sources,lengths;
    for (const auto& module : p.modules) {
        append64(lengths,module.bytes.size()); sources.insert(sources.end(),module.bytes.begin(),module.bytes.end());
    }
    regions.emplace_back(sources.size(),1,false); regions[0].bytes = std::move(sources); std::fill(regions[0].initialized.begin(),regions[0].initialized.end(),uint8_t{1});
    regions.emplace_back(lengths.size(),8,false); regions[1].bytes = std::move(lengths); std::fill(regions[1].initialized.begin(),regions[1].initialized.end(),uint8_t{1});
    static constexpr uint64_t capacities[8] = {UINT64_C(12583104)*8,4194304,UINT64_C(524288)*8,4194304,4194304,16777216,67108864,256};
    for (size_t i = 0; i < 8; ++i) regions.emplace_back(capacities[i],i == 1 || i == 3 ? 1 : 8,true);
    std::vector<Wide> arguments;
    for (size_t i = 0; i < 10; ++i) {
        arguments.emplace_back(0,i);
        uint64_t capacity = regions[i].bytes.size();
        if (i == 1) capacity /= 8;
        if (i == 2 || i == 4) capacity /= 8;
        arguments.emplace_back(capacity);
    }
    Execution execution = machine->run(p.entry,arguments);
    return {std::move(machine),std::move(execution)};
}
inline uint64_t initialized_word(const Region& r, size_t offset) {
    if (offset > r.bytes.size() || 8 > r.bytes.size()-offset) throw Error("internal",0,offset,"evidence word outside region");
    for (unsigned j = 0; j < 8; ++j) if (!r.initialized[offset+j]) throw Error("invalid-output",0,offset+j,"evidence includes uninitialized byte");
    return read64(r.bytes.data()+offset);
}
inline std::vector<uint64_t> successful_lengths(const Program& p, const BuildRun& build) {
    const auto& result = build.execution;
    if (result.fault) throw Error("machine-fault",result.fault,result.fault_word,"source interpreter fault after " + std::to_string(result.completed) + " completed instructions");
    if (result.results.size() != 3 || result.results[0].hi || result.results[1].hi || result.results[2].hi) throw Error("invalid-output",0,0,"build_exe result tuple is malformed");
    if (result.results[0].lo) throw Error("compiler-status",result.results[1].lo,result.results[2].lo,"build_exe returned status " + std::to_string(result.results[0].lo));
    if (result.results[1].lo != p.modules.size()) throw Error("invalid-output",result.results[1].lo,0,"successful part must equal source count");
    const auto& regions = build.machine->regions;
    std::vector<uint64_t> lengths;
    for (size_t i = 0; i < 7; ++i) lengths.push_back(initialized_word(regions[9],i*8));
    if (lengths[6] != 1) throw Error("invalid-output",0,48,"evidence version/reserved word must be one");
    if (lengths[1] > UINT64_MAX/8) throw Error("invalid-output",0,8,"code word count overflows bytes");
    lengths[1] *= 8;
    for (size_t i = 0; i < 6; ++i) {
        if (!lengths[i] || lengths[i] > regions[3+i].bytes.size()) throw Error("invalid-output",0,i*8,"evidence length exceeds output grant");
        for (size_t j = 0; j < lengths[i]; ++j)
            if (!regions[3+i].initialized[j]) throw Error("invalid-output",0,j,"published output includes uninitialized bytes");
    }
    if (result.results[2].lo != lengths[5]) throw Error("invalid-output",0,40,"returned executable length differs from evidence");
    return lengths;
}
inline void check_origins(const Program& p, const std::vector<uint8_t>& actual) {
    std::vector<uint8_t> expected;
    for (const auto& f : p.functions) { append64(expected,f.part); append64(expected,f.begin); append64(expected,f.end); append64(expected,f.joined); }
    compare_bytes(actual,expected.data(),expected.size(),"original source origins");
}
inline void check_build_core(const Program& p, const BuildRun& build, const std::vector<uint64_t>& lengths) {
    const auto& regions = build.machine->regions;
    std::vector<uint8_t> expected;
    compare_bytes(std::vector<uint8_t>(regions[3].bytes.begin(),regions[3].bytes.begin()+static_cast<size_t>(lengths[0])),reinterpret_cast<const uint8_t*>(p.linked.data()),p.linked.size(),"reproduced linked source");
    for (auto w : p.words) append64(expected,w);
    compare_bytes(std::vector<uint8_t>(regions[4].bytes.begin(),regions[4].bytes.begin()+static_cast<size_t>(lengths[1])),expected.data(),expected.size(),"reproduced TCODE01");
    compare_bytes(std::vector<uint8_t>(regions[5].bytes.begin(),regions[5].bytes.begin()+static_cast<size_t>(lengths[2])),reinterpret_cast<const uint8_t*>(p.sites.data()),p.sites.size(),"reproduced sites");
    check_origins(p,std::vector<uint8_t>(regions[6].bytes.begin(),regions[6].bytes.begin()+static_cast<size_t>(lengths[3])));
}
} // namespace recovery
