#include "historical.hpp"
#include <functional>

using namespace recovery;
namespace {
void require(bool condition,const char* detail){if(!condition)throw std::runtime_error(detail);}
void refused(const std::function<void()>& operation,const std::string& code=""){try{operation();}catch(const M1Diagnostic& error){require(error.exit==4,"Historical refusal changed status class.");if(!code.empty())require(error.code==code,"Historical refusal changed diagnostic.");return;}throw std::runtime_error("Altered historical input was accepted.");}
std::vector<uint8_t> bytes(const Node& node){auto text=m1_encode(node);return {text.begin(),text.end()};}
Node& field(Node& object,const std::string& key){for(size_t j=0;j<object.items.size();j+=2)if(object.items[j].text==key)return object.items[j+1];throw std::runtime_error("Control field missing.");}
void binding_controls(const std::map<std::string,std::vector<uint8_t>>& kit,const std::vector<uint8_t>& vectors){
    auto parsed=historical_vectors(vectors);auto changed=vectors;changed.push_back('\n');refused([&]{historical_vectors(changed);},"historical.canonical");changed=vectors;changed.push_back(0);refused([&]{historical_vectors(changed);});changed=vectors;changed[1]='2';refused([&]{historical_vectors(changed);});
    auto duplicate=parsed;duplicate.items.push_back(m1_text("traces"));duplicate.items.push_back(field(parsed,"traces"));refused([&]{bytes(duplicate);},"transport.shape");auto cold=parsed;
    // Work on separate mutable nodes; the immutable original snapshots remain
    // the only bound source of the positive campaign.
    cold=parsed;auto& regions=field(field(cold,"lowering"),"regions");auto& image=field(regions.items.back(),"image").text;image.back()=image.back()=='0'?'1':'0';auto raw=bytes(cold);refused([&]{historical_vectors(raw);},"historical.translation");
    auto numeric=parsed;auto& rows=field(field(numeric,"traces"),"vectors");rows.items[0].items[0]=m1_unsigned(0);raw=bytes(numeric);refused([&]{historical_vectors(raw);},"historical.translation");auto omitted=parsed;field(omitted,"products").items.pop_back();raw=bytes(omitted);refused([&]{historical_vectors(raw);},"historical.translation");
    for(auto& pin:historical_pins()){auto original=kit.at(pin.path);historical_fixture_binding(pin,original);original.back()^=1;refused([&]{historical_fixture_binding(pin,original);},"historical.binding");original=kit.at(pin.path);original.pop_back();refused([&]{historical_fixture_binding(pin,original);},"historical.binding");original=kit.at(pin.path);original.push_back(' ');refused([&]{historical_fixture_binding(pin,original);},"historical.binding");}
    auto products=historical_products();field(products.items[0],"fair").items.clear();refused([&]{historical_product_runs(products);},"historical.progress");
}
}
int main(int argc,char** argv){try{if(argc!=3)throw std::runtime_error("usage: recovery-historical-tests KITDIR VECTORS.trc");auto directory=fs::u8path(argv[1]);auto vectors_path=fs::u8path(argv[2]);auto kit=historical_kit(directory);auto vectors=read_file(vectors_path,4194304);binding_controls(kit,vectors);auto result=historical_run(directory,vectors_path);require(m1_field(result,"released").kind==Node::Null && m1_string(m1_field(result,"status"))=="checked" && m1_number(m1_field(result,"products"))==4 && m1_number(m1_field(result,"put_runs"))==3081,"Historical campaign lost complete bounded coverage or gained authority.");std::cout<<"independent historical public controls passed; technical only\n";return 0;}catch(const std::exception& error){std::cerr<<error.what()<<'\n';return 1;}}
