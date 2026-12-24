#include "runtime.hpp"
#include <sstream>
#include <functional>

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
}
int main(){try{read_controls();write_controls();std::cout<<"independent event transport controls passed\n";return 0;}catch(const std::exception& error){std::cerr<<error.what()<<'\n';return 1;}}
