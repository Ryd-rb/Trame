#pragma once
#include "m1_core.hpp"
#ifdef _WIN32
#include <fcntl.h>
#include <io.h>
#endif

namespace recovery {
template<size_t Records> inline std::array<std::vector<uint8_t>,Records> service_frame(std::istream& input,const std::array<uint8_t,8>& magic){
    auto byte=[&](){int value=input.get();if(value==std::char_traits<char>::eof()){if(input.bad())throw M1Diagnostic("checker.io","cannot read complete private service frame",65536,6);m1_reject("transport.frame","private service frame is truncated");}return static_cast<uint8_t>(value);};
    for(auto expected:magic)if(byte()!=expected)m1_reject("transport.frame","private service frame has the wrong fixed header");std::array<std::vector<uint8_t>,Records> frame;
    for(auto& raw:frame){uint32_t count=0;for(unsigned j=0;j<4;++j)count|=uint32_t(byte())<<(8*j);if(count>4194304)m1_unresolved("transport.size","private service record exceeds4MiB");raw.resize(count);for(auto& value:raw)value=byte();}
    int extra=input.get();if(extra!=std::char_traits<char>::eof())m1_reject("transport.suffix","private service frame has trailing bytes");if(input.bad())throw M1Diagnostic("checker.io","cannot check private service frame EOF",65536,6);return frame;
}
template<size_t Records> inline std::vector<uint8_t> service_frame_bytes(const std::array<std::vector<uint8_t>,Records>& frame,const std::array<uint8_t,8>& magic){std::vector<uint8_t> bytes(magic.begin(),magic.end());for(auto& raw:frame){if(raw.size()>4194304)m1_unresolved("transport.size","private service record exceeds4MiB");for(unsigned j=0;j<4;++j)bytes.push_back(static_cast<uint8_t>(raw.size()>>(8*j)));bytes.insert(bytes.end(),raw.begin(),raw.end());}return bytes;}
inline void service_binary_stdin(){
#ifdef _WIN32
    if(_setmode(_fileno(stdin),_O_BINARY)==-1)throw M1Diagnostic("checker.io","cannot select binary private service stdin",65536,6);
#endif
}
inline bool service_stdout(const std::string& text,bool newline){
#ifdef _WIN32
    if(_setmode(_fileno(stdout),_O_BINARY)==-1)return false;
#endif
    std::cout.write(text.data(),static_cast<std::streamsize>(text.size()));if(newline)std::cout.put('\n');std::cout.flush();return static_cast<bool>(std::cout);
}
inline std::string service_detail(const std::string& text,size_t maximum=4096){
    size_t cursor=0,count=0;while(cursor<text.size() && count<maximum){size_t start=cursor;unsigned char first=static_cast<unsigned char>(text[cursor++]);unsigned width=first<0x80?1:first>=0xc2 && first<=0xdf?2:first>=0xe0 && first<=0xef?3:first>=0xf0 && first<=0xf4?4:0;uint32_t scalar=width==1?first:first&((1u<<(7-width))-1);if(!width || width-1>text.size()-cursor)return "Checker diagnostic was not valid UTF-8.";for(unsigned j=1;j<width;++j){unsigned char next=static_cast<unsigned char>(text[cursor++]);if((next&0xc0)!=0x80)return "Checker diagnostic was not valid UTF-8.";scalar=(scalar<<6)|(next&63);}if((width==2 && scalar<0x80) || (width==3 && scalar<0x800) || (width==4 && scalar<0x10000) || scalar>0x10ffff || (scalar>=0xd800 && scalar<=0xdfff))return "Checker diagnostic was not valid UTF-8.";if(cursor<=start)throw std::logic_error("UTF-8 diagnostic cursor did not advance");++count;}return cursor?text.substr(0,cursor):"Checker diagnostic was empty.";
}
} // namespace recovery
