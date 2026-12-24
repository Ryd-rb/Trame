#pragma once
#include "compact.hpp"
#include <array>
#include <functional>
#include <istream>
#include <iostream>
#include <memory>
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
// Transport only. It neither decodes observations nor advances logical time.
// A terminal result follows its valid prefix; it never replaces that prefix.
class ByteInput {
public:
    enum class State {More,End,Failure};
    struct Result {size_t count=0;State state=State::More;};
    struct Span {const uint8_t* data=nullptr;size_t count=0;State state=State::More;};
    using Reader=std::function<Result(uint8_t*,size_t)>;
    static constexpr size_t capacity=65536;
private:
    Reader reader;std::array<uint8_t,capacity> buffer{};
    size_t first=0,last=0;State terminal=State::More;
public:
    explicit ByteInput(Reader operation):reader(std::move(operation)){}
    explicit ByteInput(std::istream& stream):ByteInput([&stream](uint8_t* out,size_t size){
        // The generic adapter counts each successful extraction itself. A
        // throwing xsgetn cannot report an exact partially copied prefix.
        size_t count=0;
        for(;count<size;++count){
            int value;
            try{value=stream.get();}
            catch(...){return Result{count,stream.eof() && !stream.bad()?State::End:State::Failure};}
            if(stream.bad() || (stream.fail() && !stream.eof()))return Result{count,State::Failure};
            if(value==std::char_traits<char>::eof())return Result{count,State::End};
            out[count]=static_cast<uint8_t>(value);
        }
        return Result{count,State::More};
    }){}
    Span span(){
        if(first!=last)return {buffer.data()+first,last-first,State::More};
        if(terminal!=State::More)return {nullptr,0,terminal};
        Result result;
        try{result=reader(buffer.data(),buffer.size());}catch(...){result={0,State::Failure};}
        if(result.count>buffer.size() || (result.state!=State::More && result.state!=State::End && result.state!=State::Failure) || (!result.count && result.state==State::More))result={0,State::Failure};
        first=0;last=result.count;terminal=result.state;
        return last?Span{buffer.data(),last,State::More}:Span{nullptr,0,terminal};
    }
    void consume(size_t count){if(count>last-first)throw std::logic_error("byte transport consumed outside its retained prefix");first+=count;}
#ifdef _WIN32
    static Reader handle_reader(HANDLE handle){return [handle](uint8_t* out,size_t size){
        DWORD count=0;BOOL okay=ReadFile(handle,out,static_cast<DWORD>(size),&count,nullptr);
        if(okay)return Result{count,count?State::More:State::End};
        DWORD error=GetLastError();
        return Result{count,error==ERROR_BROKEN_PIPE?State::End:State::Failure};
    };}
#endif
};
// Only command entry points use this, before their first stdin extraction.
// The handle is borrowed, never rewound, replaced, closed or read elsewhere.
inline std::unique_ptr<ByteInput> standard_input_bytes(){
    if(!std::cin.good())throw Error("io",0,0,"binary standard input is already failed");
#ifdef _WIN32
    HANDLE handle=GetStdHandle(STD_INPUT_HANDLE);
    if(handle==nullptr || handle==INVALID_HANDLE_VALUE)throw Error("io",0,0,"binary standard input handle is absent");
    return std::make_unique<ByteInput>(ByteInput::handle_reader(handle));
#else
    return std::make_unique<ByteInput>(std::cin);
#endif
}
} // namespace recovery
