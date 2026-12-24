#pragma once
#include "m1_inventory.hpp"
#ifdef _WIN32
#include <fcntl.h>
#include <io.h>
#else
#include <cerrno>
#include <fcntl.h>
#include <unistd.h>
#endif

namespace recovery {
using M1Frame=std::array<std::vector<uint8_t>,8>;
inline M1Frame m1_read_frame(std::istream& input){
    auto byte=[&](){int value=input.get();if(value==std::char_traits<char>::eof()){if(input.bad())throw M1Diagnostic("checker.io","cannot read inventory frame",65536,6);m1_reject("transport.frame","inventory frame is truncated");}return static_cast<uint8_t>(value);};
    const uint8_t magic[]={0x54,0x52,0x49,0x4e,0x56,0x31,0,0};for(auto expected:magic)if(byte()!=expected)m1_reject("transport.frame","inventory frame header must be TRINV1 plus two zero bytes");M1Frame frame;
    for(auto& raw:frame){uint32_t count=0;for(unsigned j=0;j<4;++j)count|=uint32_t(byte())<<(8*j);if(count>4194304)m1_unresolved("transport.size","inventory framed input exceeds4MiB");raw.resize(count);for(auto& value:raw)value=byte();}
    int extra=input.get();if(extra!=std::char_traits<char>::eof())m1_reject("transport.suffix","inventory frame has bytes after its eighth record");if(input.bad())throw M1Diagnostic("checker.io","cannot check inventory frame end",65536,6);return frame;
}
inline std::vector<uint8_t> m1_frame_bytes(const M1Frame& frame){std::vector<uint8_t> bytes={0x54,0x52,0x49,0x4e,0x56,0x31,0,0};for(auto& raw:frame){if(raw.size()>4194304)m1_unresolved("transport.size","inventory framed input exceeds4MiB");for(unsigned j=0;j<4;++j)bytes.push_back(static_cast<uint8_t>(raw.size()>>(8*j)));bytes.insert(bytes.end(),raw.begin(),raw.end());}return bytes;}
inline M1Verified m1_verify_frame(M1Frame frame){std::array<std::vector<uint8_t>,7> subjects;for(size_t j=0;j<7;++j)subjects[j]=std::move(frame[j+1]);return m1_verify(std::move(frame[0]),std::move(subjects));}
inline void m1_exclusive_write(const fs::path& path,const uint8_t* bytes,size_t count){
    plain_directory(fs::absolute(path).parent_path());
#ifdef _WIN32
    HANDLE file=CreateFileW(path.c_str(),GENERIC_WRITE,0,nullptr,CREATE_NEW,FILE_ATTRIBUTE_NORMAL,nullptr);if(file==INVALID_HANDLE_VALUE)throw M1Diagnostic("checker.io","cannot create a new inventory evidence file without replacement",65536,6);size_t written=0;bool okay=true;while(written<count){DWORD part=static_cast<DWORD>(std::min<size_t>(count-written,1048576)),done=0;if(!WriteFile(file,bytes+written,part,&done,nullptr) || done!=part){okay=false;break;}written+=done;}if(okay && !FlushFileBuffers(file))okay=false;if(!CloseHandle(file))okay=false;if(!okay)throw M1Diagnostic("checker.io","inventory evidence write/flush failed",65536,6);
#else
    int file=::open(path.c_str(),O_WRONLY|O_CREAT|O_EXCL,0600);if(file<0)throw M1Diagnostic("checker.io","cannot create a new inventory evidence file without replacement",65536,6);size_t written=0;bool okay=true;while(written<count){ssize_t done=::write(file,bytes+written,std::min<size_t>(count-written,1048576));if(done<0 && errno==EINTR)continue;if(done<=0){okay=false;break;}written+=static_cast<size_t>(done);}if(okay && ::fsync(file))okay=false;if(::close(file))okay=false;if(!okay)throw M1Diagnostic("checker.io","inventory evidence write/flush failed",65536,6);
#endif
}
inline void m1_write_inventory(const M1Verified& result,const std::string& summary,const fs::path& directory){
    fresh_directory(directory);std::set<std::string> expected{"stage-results.trc"};for(auto& stage:result.stages()){auto name=stage.name+"-stream";expected.insert(name);m1_exclusive_write(directory/name,stage.stream.data(),stage.stream.size());auto actual=read_file(directory/name,8978432);compare_bytes(actual,stage.stream.data(),stage.stream.size(),"complete newly written independent inventory stream "+stage.name);}m1_exclusive_write(directory/"stage-results.trc",reinterpret_cast<const uint8_t*>(summary.data()),summary.size());auto retained=read_file(directory/"stage-results.trc",4194304);compare_bytes(retained,reinterpret_cast<const uint8_t*>(summary.data()),summary.size(),"complete final inventory result versus stdout bytes");for(auto& entry:fs::directory_iterator(directory)){auto name=entry.path().filename().u8string();if(!expected.erase(name) || !fs::is_regular_file(entry.symlink_status()) || fs::is_symlink(entry.symlink_status()) || fs::hard_link_count(entry.path())!=1)throw M1Diagnostic("checker.io","inventory private output inventory changed",65536,6);}if(!expected.empty())throw M1Diagnostic("checker.io","inventory private output lost a required file",65536,6);
}
inline int inventory_cli(int argc,char** argv){
    bool writing=false;auto failure=[&](const M1Diagnostic& error){try{auto text=m1_failure(error);std::cout.write(text.data(),static_cast<std::streamsize>(text.size()));std::cout.flush();if(!std::cout)return 6;}catch(...){std::cerr<<"independent inventory failure output unavailable\n";return 6;}return error.exit;};
    try{
        M1Frame frame;fs::path output;std::vector<fs::path> paths;if(argc==11 && std::string(argv[1])=="--files"){for(size_t j=0;j<8;++j){paths.push_back(fs::u8path(argv[j+2]));frame[j]=read_file(paths.back(),4194304);}output=fs::u8path(argv[10]);}
        else if(argc==3 && std::string(argv[1])=="--stdin"){
#ifdef _WIN32
            if(_setmode(_fileno(stdin),_O_BINARY)==-1)throw M1Diagnostic("checker.io","cannot select binary framed stdin",65536,6);
#endif
            frame=m1_read_frame(std::cin);output=fs::u8path(argv[2]);
        }else m1_reject("transport.arguments","usage: trame-inventory --files BINDINGS CONTRACT INDEPENDENT SOURCE PREOPT POSTOPT TARGET BINARY NEW_PRIVATE_OUTDIR | --stdin NEW_PRIVATE_OUTDIR");
        auto retained=frame;auto checked=m1_verify_frame(std::move(frame));auto summary=m1_output(checked);for(size_t j=0;j<paths.size();++j){auto fresh=read_file(paths[j],4194304);if(fresh!=retained[j])m1_reject("binding.changed","original explicit input changed before inventory output creation");}writing=true;m1_write_inventory(checked,summary,output);std::cout.write(summary.data(),static_cast<std::streamsize>(summary.size()));std::cout.flush();if(!std::cout)throw M1Diagnostic("checker.io","inventory stdout write failed",65536,6);return 0;
    }catch(const M1Diagnostic& error){return failure(error);}catch(const Error& error){M1Diagnostic finding(error.kind=="io" || writing?"checker.io":"checker.input",error.what(),65536,error.kind=="io" || writing?6:error.kind=="unsupported"?5:4);return failure(finding);}catch(const std::bad_alloc&){return failure(M1Diagnostic(writing?"checker.io":"checker.memory","independent checker allocation limit exhausted",65536,writing?6:5));}catch(const fs::filesystem_error&){return failure(M1Diagnostic("checker.io","independent checker filesystem operation failed",65536,6));}catch(const std::exception&){return failure(M1Diagnostic("checker.internal","independent checker internal operation unresolved",65536,5));}
}
} // namespace recovery
