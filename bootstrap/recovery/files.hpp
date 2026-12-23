#pragma once
#include "runtime.hpp"
#include <filesystem>
#include <iomanip>
#include <sstream>
#ifdef _WIN32
#ifndef NOMINMAX
#define NOMINMAX
#endif
#ifndef WIN32_LEAN_AND_MEAN
#define WIN32_LEAN_AND_MEAN
#endif
#include <windows.h>
#endif

namespace recovery {
namespace fs = std::filesystem;
inline void plain_directory(const fs::path& directory) {
    auto absolute=fs::absolute(directory);fs::path current=absolute.root_path();
    for(const auto& part:absolute.relative_path()){
        if(part=="..")throw Error("io",0,0,"parent traversal is not a closed directory path");if(part==".")continue;current/=part;
        std::error_code ec;auto status=fs::symlink_status(current,ec);if(ec || fs::is_symlink(status) || !fs::is_directory(status))throw Error("io",0,0,"closed directory path contains a link or non-directory");
#ifdef _WIN32
        DWORD attributes=GetFileAttributesW(current.c_str());if(attributes==INVALID_FILE_ATTRIBUTES || (attributes&FILE_ATTRIBUTE_REPARSE_POINT) || !(attributes&FILE_ATTRIBUTE_DIRECTORY))throw Error("io",0,0,"closed directory path contains a Windows reparse point or non-directory");
#endif
    }
}
inline std::vector<uint8_t> read_file(const fs::path& path, uint64_t bound) {
    plain_directory(fs::absolute(path).parent_path());
    std::error_code ec;
    auto status = fs::symlink_status(path,ec);
    if (ec || fs::is_symlink(status) || !fs::is_regular_file(status)) throw Error("io",0,0,"input is not a regular nonsymlink file: " + path.u8string());
    if(fs::hard_link_count(path,ec)!=1 || ec)throw Error("io",0,0,"input must be a single-link ordinary file");
#ifdef _WIN32
    DWORD attributes=GetFileAttributesW(path.c_str());if(attributes==INVALID_FILE_ATTRIBUTES || (attributes&(FILE_ATTRIBUTE_REPARSE_POINT|FILE_ATTRIBUTE_DIRECTORY)))throw Error("io",0,0,"input has Windows reparse or directory attributes");
#endif
    uint64_t length = fs::file_size(path,ec);
    if (ec) throw Error("io",0,0,"cannot size input file");
    if (length > bound || length > std::numeric_limits<size_t>::max()) unsupported(0,length,"input file exceeds configured bound");
    std::ifstream in(path,std::ios::binary);
    if (!in) throw Error("io",0,0,"cannot open input file");
    std::vector<uint8_t> result(static_cast<size_t>(length));
    if (length) in.read(reinterpret_cast<char*>(result.data()),static_cast<std::streamsize>(length));
    if (!in) throw Error("io",0,0,"input could not be completely read");
    int extra=in.get();
    if (extra != std::char_traits<char>::eof() || in.bad()) throw Error("io",0,0,"input changed or EOF could not be checked");
    return result;
}
inline std::string as_text(const std::vector<uint8_t>& bytes) {
    return std::string(bytes.begin(),bytes.end());
}
inline void write_file(const fs::path& path, const uint8_t* bytes, uint64_t count) {
    plain_directory(fs::absolute(path).parent_path());std::error_code error;auto status=fs::symlink_status(path,error);if((!error && status.type()!=fs::file_type::not_found) || (error && error!=std::errc::no_such_file_or_directory))throw Error("io",0,0,"refusing existing, linked or uninspectable output file");
    std::ofstream out(path,std::ios::binary|std::ios::out|std::ios::trunc);
    if (!out) throw Error("io",0,0,"cannot create output file");
    if (count) out.write(reinterpret_cast<const char*>(bytes),static_cast<std::streamsize>(count));
    out.flush();
    if (!out) throw Error("io",0,count,"could not completely write output file");
    out.close();
    if (!out) throw Error("io",0,count,"could not close output file");
}
inline void write_file(const fs::path& path, const std::vector<uint8_t>& bytes) { write_file(path,bytes.data(),bytes.size()); }
inline void fresh_directory(const fs::path& path) {
    plain_directory(fs::absolute(path).parent_path());
    std::error_code ec;
    if (!fs::create_directory(path,ec) || ec) throw Error("io",0,0,"destination must be a new directory with existing parent");
}
inline std::vector<uint64_t> lengths_file(const fs::path& path) {
    auto bytes = read_file(path,33554432);
    if (bytes.empty() || bytes.size()%8) reject(0,0,"length table must contain positive little-endian u64 words");
    std::vector<uint64_t> result;
    for (size_t i = 0; i < bytes.size(); i += 8) result.push_back(read64(bytes.data()+i));
    return result;
}
inline Program source_program(const fs::path& src, const fs::path& sizes) {
    auto bytes = read_file(src,4194304); auto lengths = lengths_file(sizes);
    return SourceDecoder().decode(as_text(bytes),lengths);
}
inline void compare_bytes(const std::vector<uint8_t>& actual, const uint8_t* expected, size_t count, const std::string& label) {
    size_t common = std::min(actual.size(),count);
    for (size_t i = 0; i < common; ++i)
        if (actual[i] != expected[i]) throw Error("divergence",0,i,label + " first byte differs: source " + std::to_string(expected[i]) + ", supplied " + std::to_string(actual[i]));
    if (actual.size() != count) throw Error("divergence",0,common,label + " length differs: source " + std::to_string(count) + ", supplied " + std::to_string(actual.size()));
}
inline void check_words(const Program& p, const fs::path& linked, const fs::path& code, const fs::path& sites) {
    auto linked_bytes = read_file(linked,4194304);
    compare_bytes(linked_bytes,reinterpret_cast<const uint8_t*>(p.linked.data()),p.linked.size(),"linked source");
    auto code_bytes = read_file(code,4194304); std::vector<uint8_t> expected;
    expected.reserve(p.words.size()*8);
    for (auto w : p.words) append64(expected,w);
    compare_bytes(code_bytes,expected.data(),expected.size(),"TCODE01");
    auto site_bytes = read_file(sites,4194304);
    compare_bytes(site_bytes,reinterpret_cast<const uint8_t*>(p.sites.data()),p.sites.size(),"sites");
}
inline uint32_t rotate(uint32_t v, unsigned n) { return (v >> n) | (v << (32-n)); }
inline std::string sha256(const std::vector<uint8_t>& original) {
    static constexpr uint32_t constants[64] = {
        0x428a2f98,0x71374491,0xb5c0fbcf,0xe9b5dba5,0x3956c25b,0x59f111f1,0x923f82a4,0xab1c5ed5,
        0xd807aa98,0x12835b01,0x243185be,0x550c7dc3,0x72be5d74,0x80deb1fe,0x9bdc06a7,0xc19bf174,
        0xe49b69c1,0xefbe4786,0x0fc19dc6,0x240ca1cc,0x2de92c6f,0x4a7484aa,0x5cb0a9dc,0x76f988da,
        0x983e5152,0xa831c66d,0xb00327c8,0xbf597fc7,0xc6e00bf3,0xd5a79147,0x06ca6351,0x14292967,
        0x27b70a85,0x2e1b2138,0x4d2c6dfc,0x53380d13,0x650a7354,0x766a0abb,0x81c2c92e,0x92722c85,
        0xa2bfe8a1,0xa81a664b,0xc24b8b70,0xc76c51a3,0xd192e819,0xd6990624,0xf40e3585,0x106aa070,
        0x19a4c116,0x1e376c08,0x2748774c,0x34b0bcb5,0x391c0cb3,0x4ed8aa4a,0x5b9cca4f,0x682e6ff3,
        0x748f82ee,0x78a5636f,0x84c87814,0x8cc70208,0x90befffa,0xa4506ceb,0xbef9a3f7,0xc67178f2};
    uint32_t h[8] = {0x6a09e667,0xbb67ae85,0x3c6ef372,0xa54ff53a,0x510e527f,0x9b05688c,0x1f83d9ab,0x5be0cd19};
    size_t padded = ((original.size()+9+63)/64)*64;
    for (size_t base = 0; base < padded; base += 64) {
        uint32_t words[64]{};
        for (size_t j = 0; j < 64; ++j) {
            size_t index = base+j; uint8_t b = 0;
            if (index < original.size()) b = original[index];
            else if (index == original.size()) b = 0x80;
            else if (index >= padded-8) b = static_cast<uint8_t>((uint64_t(original.size())*8) >> ((padded-1-index)*8));
            words[j/4] |= uint32_t(b) << ((3-j%4)*8);
        }
        for (size_t j = 16; j < 64; ++j) {
            uint32_t a=words[j-15], b=words[j-2];
            words[j] = words[j-16] + (rotate(a,7)^rotate(a,18)^(a>>3)) + words[j-7] + (rotate(b,17)^rotate(b,19)^(b>>10));
        }
        uint32_t a=h[0], b=h[1], c=h[2], d=h[3], e=h[4], f=h[5], g=h[6], z=h[7];
        for (size_t j = 0; j < 64; ++j) {
            uint32_t x = z+(rotate(e,6)^rotate(e,11)^rotate(e,25))+((e&f)^(~e&g))+constants[j]+words[j];
            uint32_t y = (rotate(a,2)^rotate(a,13)^rotate(a,22))+((a&b)^(a&c)^(b&c));
            z=g; g=f; f=e; e=d+x; d=c; c=b; b=a; a=x+y;
        }
        h[0]+=a; h[1]+=b; h[2]+=c; h[3]+=d; h[4]+=e; h[5]+=f; h[6]+=g; h[7]+=z;
    }
    std::ostringstream result; result << std::hex << std::setfill('0');
    for (auto v : h) result << std::setw(8) << v;
    return result.str();
}
struct FrozenSources { std::vector<uint8_t> sources,lengths,descriptor; };
inline FrozenSources read_frozen_sources(const fs::path& manifest) {
    auto raw = read_file(manifest,4194304); Node root = Parser(as_text(raw),0).record();
    if (root.items.size() != 4 || string(root.field("format",0),0) != "trame.sources/1") reject(0,0,"expected closed trame.sources/1 manifest");
    const auto& modules = list(root.field("modules",0),0);
    if (modules.empty()) reject(0,0,"source manifest has no modules");
    fs::path base = fs::canonical(manifest).parent_path();
    std::set<std::string> paths; std::vector<uint8_t> sources,lengths;
    for (size_t part = 0; part < modules.size(); ++part) {
        const auto& item = modules[part]; arity(item,2,part);
        std::string relative = string(item.items[0],part), digest = string(item.items[1],part);
        fs::path path = fs::u8path(relative);
        if (path.empty() || path.is_absolute() || path.has_root_name()) reject(part,item.begin,"manifest source path must be relative");
        fs::path current = base;
        for (const auto& component : path) {
            if (component == ".." || component == "." || component.empty()) reject(part,item.begin,"manifest source path must be direct and normalized");
            current /= component;
            std::error_code ec; auto s = fs::symlink_status(current,ec);
            if (ec || fs::is_symlink(s)) reject(part,item.begin,"manifest source path cannot contain links");
        }
        if (!paths.insert(fs::canonical(current).u8string()).second) reject(part,item.begin,"duplicate source path");
        if (digest.size() != 64 || digest.find_first_not_of("0123456789abcdef") != std::string::npos) reject(part,item.begin,"invalid source SHA-256 spelling");
        auto bytes = read_file(current,4194304);
        if (bytes.empty() || bytes.size() > 4194304-sources.size()) unsupported(part,bytes.size(),"source closure exceeds batch bound");
        if (sha256(bytes) != digest) reject(part,item.begin,"original source SHA-256 mismatch");
        append64(lengths,bytes.size()); sources.insert(sources.end(),bytes.begin(),bytes.end());
    }
    std::vector<uint64_t> counts;
    for (size_t i = 0; i < lengths.size(); i += 8) counts.push_back(read64(lengths.data()+i));
    // Validate the complete original closure before publishing its packed snapshot.
    SourceDecoder().decode(as_text(sources),counts);
    return {std::move(sources),std::move(lengths),std::move(raw)};
}
inline void freeze_sources(const fs::path& manifest,const fs::path& out) {
    auto inputs=read_frozen_sources(manifest);fresh_directory(out);
    write_file(out/"sources.bin",inputs.sources);write_file(out/"lengths.bin",inputs.lengths);write_file(out/"compiler.trc",inputs.descriptor);
}
} // namespace recovery
