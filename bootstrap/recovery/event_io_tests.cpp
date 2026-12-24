#include "runtime.hpp"
#include <sstream>
#include <functional>
#include <thread>

using namespace recovery;
namespace {
void require(bool condition,const char* detail){if(!condition)throw std::runtime_error(detail);}
void refused(const std::function<void()>& operation,const std::string& kind,uint64_t offset){try{operation();}catch(const Error& error){require(error.kind==kind && error.offset==offset,"Event transport failure lost its class or first byte position.");return;}throw std::runtime_error("Failed or altered event transport was accepted.");}
class FailingRead final:public std::streambuf {
    std::string bytes;size_t position=0,fail_at;
protected:
    int_type underflow()override{if(position==fail_at)throw std::ios_base::failure("independent read failure");if(position==bytes.size())return traits_type::eof();return traits_type::to_int_type(bytes[position]);}
    int_type uflow()override{auto value=underflow();if(!traits_type::eq_int_type(value,traits_type::eof()))++position;return value;}
public:FailingRead(std::string value,size_t at):bytes(std::move(value)),fail_at(at){}
};
class FailingWrite final:public std::streambuf {
protected:std::streamsize xsputn(const char*,std::streamsize count)override{return count?count-1:0;}
};
void read_controls(){
    std::vector<uint8_t> record={0,1,2};std::string bytes(record.begin(),record.end());
    for(bool exceptions:{false,true}){std::istringstream input(bytes);if(exceptions)input.exceptions(std::ios::failbit|std::ios::badbit);EventSink exact(nullptr,&input);exact.record(record,7);exact.finish();
        FailingRead buffer(bytes,2);std::istream failed(&buffer);if(exceptions)failed.exceptions(std::ios::badbit);EventSink failure(nullptr,&failed);refused([&]{failure.record(record,7);},"io",2);
        FailingRead end_buffer(bytes,3);std::istream failed_end(&end_buffer);if(exceptions)failed_end.exceptions(std::ios::badbit);EventSink end_failure(nullptr,&failed_end);end_failure.record(record,7);refused([&]{end_failure.finish();},"io",3);
        std::istringstream short_input(bytes.substr(0,2));if(exceptions)short_input.exceptions(std::ios::failbit|std::ios::badbit);EventSink truncated(nullptr,&short_input);refused([&]{truncated.record(record,7);},"divergence",2);
    }
    std::istringstream failbit(bytes);failbit.setstate(std::ios::failbit);EventSink failed(nullptr,&failbit);refused([&]{failed.record(record,7);},"io",0);std::istringstream suffix(bytes+'x');EventSink extra(nullptr,&suffix);extra.record(record,7);refused([&]{extra.finish();},"divergence",3);
    auto changed=bytes;changed[1]^=1;std::istringstream altered(changed);EventSink mismatch(nullptr,&altered);refused([&]{mismatch.record(record,7);},"divergence",1);
}
void write_controls(){std::vector<uint8_t> record={0,1,2};for(bool exceptions:{false,true}){FailingWrite buffer;std::ostream output(&buffer);if(exceptions)output.exceptions(std::ios::badbit);EventSink sink(&output);refused([&]{sink.record(record,7);},"io",0);}std::ostringstream output;EventSink sink(&output);sink.record(record,7);sink.finish();require(output.str()==std::string(record.begin(),record.end()),"Exact event write bytes differ.");}
struct FastCase {
    std::vector<std::vector<uint8_t>> records;
    std::vector<uint8_t> bytes;
    FastCase(){
        // Cross several buffer boundaries, including inside the largest
        // bounded terminal tuple. These are transport bytes, not a program.
        for(size_t size:{size_t(8),size_t(65527),size_t(48),size_t(65539),size_t(6176)}){
            std::vector<uint8_t> record(size);for(size_t j=0;j<size;++j)record[j]=static_cast<uint8_t>((bytes.size()+j)*37);
            bytes.insert(bytes.end(),record.begin(),record.end());records.push_back(std::move(record));
        }
    }
    void compare(ByteInput& input)const{EventSink sink(nullptr,nullptr,&input);for(size_t j=0;j<records.size();++j)sink.record(records[j],100+j);sink.finish();}
    size_t ordinal(size_t at)const{size_t end=0;for(size_t j=0;j<records.size();++j){end+=records[j].size();if(at<end)return j;}return records.size();}
};
ByteInput::Reader supplied(const std::vector<uint8_t>& bytes,size_t chunk,ByteInput::State end=ByteInput::State::End){
    return [&bytes,chunk,end,cursor=size_t(0)](uint8_t* out,size_t capacity)mutable{
        size_t count=std::min({chunk,capacity,bytes.size()-cursor});if(count)std::copy_n(bytes.data()+cursor,count,out);cursor+=count;
        return ByteInput::Result{count,cursor==bytes.size()?end:ByteInput::State::More};
    };
}
void fast_controls(){
    FastCase data;
    for(size_t chunk:{size_t(1),size_t(7),size_t(6176),ByteInput::capacity}){ByteInput input(supplied(data.bytes,chunk));data.compare(input);}
    const size_t points[]={0,7,8,65534,65535,65536,65582,131071,data.bytes.size()-1,data.bytes.size()};
    auto failure=[&](const std::vector<uint8_t>& bytes,ByteInput::State terminal,const std::string& kind,size_t at){
        ByteInput input(supplied(bytes,ByteInput::capacity,terminal));bool stopped=false;
        try{data.compare(input);}catch(const Error& error){stopped=error.kind==kind && error.offset==at && error.part==data.ordinal(at);if(kind=="divergence" && at<data.bytes.size())require(std::string(error.what()).find("word "+std::to_string(100+data.ordinal(at)))!=std::string::npos,"Fast comparison lost the original record word.");}
        require(stopped,"Fast byte adapter lost exact first error class, ordinal or position.");
    };
    for(size_t at:points){
        std::vector<uint8_t> prefix(data.bytes.begin(),data.bytes.begin()+at);if(at<data.bytes.size())failure(prefix,ByteInput::State::End,"divergence",at);
        failure(prefix,ByteInput::State::Failure,"io",at);
        if(at<data.bytes.size()){auto changed=data.bytes;changed[at]^=1;failure(changed,ByteInput::State::End,"divergence",at);}
    }
    auto suffix=data.bytes;suffix.push_back(0);failure(suffix,ByteInput::State::End,"divergence",data.bytes.size());
    // A later transport failure must not hide an earlier valid-prefix mismatch.
    auto changed=data.bytes;changed[65535]^=1;changed.resize(65537);failure(changed,ByteInput::State::Failure,"divergence",65535);
    for(bool invalid_count:{false,true}){ByteInput input([&](uint8_t*,size_t capacity){return ByteInput::Result{invalid_count?capacity+1:0,ByteInput::State::More};});EventSink sink(nullptr,nullptr,&input);refused([&]{sink.record({0},7);},"io",0);}
    ByteInput thrown([](uint8_t*,size_t)->ByteInput::Result{throw std::ios_base::failure("read operation failed");});EventSink failed(nullptr,nullptr,&thrown);refused([&]{failed.record({0},7);},"io",0);
    size_t calls=0;ByteInput terminal([&](uint8_t* bytes,size_t){++calls;bytes[0]=23;return ByteInput::Result{1,ByteInput::State::End};});auto prefix=terminal.span();require(prefix.count==1 && prefix.data[0]==23,"Terminal transport discarded its valid final prefix.");terminal.consume(1);require(terminal.span().state==ByteInput::State::End && terminal.span().state==ByteInput::State::End && calls==1,"Terminal transport reread or reset its input.");
    ByteInput invalid_state([](uint8_t*,size_t){return ByteInput::Result{0,static_cast<ByteInput::State>(99)};});EventSink invalid(nullptr,nullptr,&invalid_state);refused([&]{invalid.record({0},7);},"io",0);
}
#ifdef _WIN32
void native_fast_controls(){
    FastCase data;HANDLE read=nullptr,write=nullptr;if(!CreatePipe(&read,&write,nullptr,0))throw std::runtime_error("Cannot create independent byte-transport pipe.");
    bool written=true;
    std::thread writer;
    try{writer=std::thread([&]{size_t at=0;while(at<data.bytes.size()){DWORD done=0;DWORD size=static_cast<DWORD>(std::min<size_t>(16381,data.bytes.size()-at));if(!WriteFile(write,data.bytes.data()+at,size,&done,nullptr) || !done){written=false;break;}at+=done;}if(!CloseHandle(write))written=false;});}catch(...){CloseHandle(read);CloseHandle(write);throw;}
    try{ByteInput input(ByteInput::handle_reader(read));data.compare(input);}catch(...){CloseHandle(read);writer.join();throw;}
    bool closed=CloseHandle(read)!=FALSE;writer.join();require(written && closed,"Native transport pipe did not retain the entire exact writer stream.");
    ByteInput invalid(ByteInput::handle_reader(INVALID_HANDLE_VALUE));EventSink sink(nullptr,nullptr,&invalid);refused([&]{sink.record({0},7);},"io",0);
    for(unsigned mode=0;mode<3;++mode){
        HANDLE small_read=nullptr,small_write=nullptr;require(CreatePipe(&small_read,&small_write,nullptr,0)!=FALSE,"Cannot create native partial-read control pipe.");const uint8_t bytes[]={0,1,2,3};DWORD done=0;DWORD count=static_cast<DWORD>(mode==2?4:2);
        bool okay=WriteFile(small_write,bytes,count,&done,nullptr)!=FALSE && done==count;bool closed_writer=CloseHandle(small_write)!=FALSE;if(!okay || !closed_writer){CloseHandle(small_read);throw std::runtime_error("Cannot write native partial-read control prefix.");}
        auto native=ByteInput::handle_reader(small_read);bool closed_reader=false;
        ByteInput input([&](uint8_t* out,size_t size){auto result=native(out,size);if(mode==1 && result.count && !closed_reader){closed_reader=CloseHandle(small_read)!=FALSE;if(!closed_reader)return ByteInput::Result{result.count,ByteInput::State::Failure};}return result;});EventSink comparison(nullptr,nullptr,&input);
        try{if(mode==2){comparison.record({0,1,2},17);refused([&]{comparison.finish();},"divergence",3);}else refused([&]{comparison.record({0,1,2},17);},mode==1?"io":"divergence",2);}catch(...){if(!closed_reader)CloseHandle(small_read);throw;}
        if(!closed_reader)require(CloseHandle(small_read)!=FALSE,"Cannot close native partial-read control pipe.");
    }
}
#endif
}
int main(){size_t failures=0;auto run=[&](const char* name,void (*control)()){try{control();}catch(const std::exception& error){++failures;std::cerr<<name<<": "<<error.what()<<'\n';}catch(...){++failures;std::cerr<<name<<": unknown transport control failure\n";}};run("generic read",read_controls);run("write",write_controls);run("buffered read",fast_controls);
#ifdef _WIN32
run("native buffered read",native_fast_controls);
#endif
if(failures)return 1;std::cout<<"independent event transport controls passed\n";return 0;}
