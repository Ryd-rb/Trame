#include "target.hpp"
#include <functional>

using namespace recovery;
namespace {
void require(bool condition,const char* detail){if(!condition)throw std::runtime_error(detail);}
using Bytes=std::array<std::vector<uint8_t>,7>;
RecoveryProductViews views(const Bytes& data){RecoveryProductViews out;for(size_t j=0;j<data.size();++j)out[j]={data[j].data(),data[j].size()};return out;}
void write_inputs(const fs::path& directory,const Bytes& data,size_t omit=7){fresh_directory(directory);for(size_t j=0;j<data.size();++j)if(j!=omit)write_file(directory/recovery_product_names()[j],data[j]);}
void refused(const std::function<void()>& operation,const std::string& kind,uint64_t offset=0){try{operation();}catch(const Error& error){require(error.kind==kind && error.offset==offset,"Recovery post-write refusal lost its class or first divergence.");return;}throw std::runtime_error("Altered recovery post-write bytes were accepted.");}
}
int main(int argc,char** argv){
    fs::path retained;
    try{
        if(argc!=2)throw std::runtime_error("usage: recovery-bootstrap-io-tests NEW_PRIVATE_OUTDIR");retained=fs::u8path(argv[1]);fresh_directory(retained);
        // Deliberately non-executable transport bytes. This helper cannot
        // certify PE/TCODE/source semantics; reproduce checks those first.
        Bytes original;for(size_t j=0;j<original.size();++j)original[j]={static_cast<uint8_t>(j),0,1,2};auto expected=views(original);
        write_inputs(retained/"positive",original);verify_written_recovery(retained/"positive",expected);
        for(size_t changed=0;changed<7;++changed){auto data=original;data[changed][2]^=1;auto path=retained/("changed-"+std::to_string(changed));write_inputs(path,data);refused([&]{verify_written_recovery(path,expected);},"divergence",2);data=original;data[changed].push_back(3);path=retained/("suffix-"+std::to_string(changed));write_inputs(path,data);refused([&]{verify_written_recovery(path,expected);},"divergence",4);data=original;data[changed].pop_back();path=retained/("short-"+std::to_string(changed));write_inputs(path,data);refused([&]{verify_written_recovery(path,expected);},"divergence",3);path=retained/("missing-"+std::to_string(changed));write_inputs(path,original,changed);refused([&]{verify_written_recovery(path,expected);},"invalid-output");}
        auto extra=retained/"contamination";write_inputs(extra,original);write_file(extra/"extra.trc",std::vector<uint8_t>{1});refused([&]{verify_written_recovery(extra,expected);},"invalid-output");
        std::cout<<"independent recovery post-write transport controls passed; retained "<<retained.u8string()<<'\n';return 0;
    }catch(const std::exception& error){std::cerr<<error.what()<<"; retained "<<retained.u8string()<<'\n';return 1;}
}
