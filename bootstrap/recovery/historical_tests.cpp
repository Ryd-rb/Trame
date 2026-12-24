#include "historical.hpp"
#include <functional>

using namespace recovery;
namespace {
void require(bool condition,const char* detail){if(!condition)throw std::runtime_error(detail);}
void refused(const std::function<void()>& operation,const std::string& code=""){try{operation();}catch(const M1Diagnostic& error){if(error.exit!=4)throw std::runtime_error("Historical expected exit4, got "+std::to_string(error.exit)+": "+error.code+": "+error.what());if(!code.empty() && error.code!=code)throw std::runtime_error("Historical expected "+code+", got "+error.code+": "+error.what());return;}throw std::runtime_error("Altered historical input was accepted.");}
std::vector<uint8_t> bytes(const Node& node){auto text=m1_encode(node);return {text.begin(),text.end()};}
Node& field(Node& object,const std::string& key){for(size_t j=0;j<object.items.size();j+=2)if(object.items[j].text==key)return object.items[j+1];throw std::runtime_error("Control field missing.");}
void hex_controls(){
    struct Case {const char* spelling;std::vector<uint8_t> value;};
    for(const auto& item:std::vector<Case>{{"a8000054",{0xa8,0,0,0x54}},{"c3",{0xc3}},{"fe",{0xfe}},{"a2000054",{0xa2,0,0,0x54}},{"'63eaa200'",{0x63,0xea,0xa2,0}},{"'00'",{0}}})
        require(historical_hex(historical_literal(item.spelling))==item.value,"Canonical historical string hex changed decoded bytes.");
    for(auto raw:{"a","A8","'0'","'a0x0'","0"})refused([&]{historical_hex(historical_literal(raw));},"historical.hex");
}
void binding_controls(const std::map<std::string,std::vector<uint8_t>>& kit,const std::vector<uint8_t>& vectors){
    auto parsed=historical_vectors(vectors);auto changed=vectors;changed.push_back('\n');refused([&]{historical_vectors(changed);},"historical.canonical");changed=vectors;changed.push_back(0);refused([&]{historical_vectors(changed);});changed=vectors;changed[1]='2';refused([&]{historical_vectors(changed);});
    auto redundant_quote=as_text(vectors);auto pin_at=redundant_quote.find("a8000054]]");require(pin_at!=std::string::npos,"Public ARM pin is absent from canonical historical input.");redundant_quote.replace(pin_at,8,"'a8000054'");refused([&]{historical_vectors(std::vector<uint8_t>(redundant_quote.begin(),redundant_quote.end()));},"historical.canonical");
    auto escaped_pin=as_text(vectors);escaped_pin.replace(pin_at,8,"'\\u{61}8000054'");refused([&]{historical_vectors(std::vector<uint8_t>(escaped_pin.begin(),escaped_pin.end()));},"historical.canonical");
    auto duplicate=parsed;duplicate.items.push_back(m1_text("traces"));duplicate.items.push_back(field(parsed,"traces"));refused([&]{bytes(duplicate);},"transport.shape");auto cold=parsed;
    // Work on separate mutable nodes; the immutable original snapshots remain
    // the only bound source of the positive campaign.
    cold=parsed;auto& regions=field(field(cold,"lowering"),"regions");auto& image=field(regions.items.back(),"image").text;image.back()=image.back()=='0'?'1':'0';auto raw=bytes(cold);refused([&]{historical_vectors(raw);},"historical.translation");
    auto numeric=parsed;auto& rows=field(field(numeric,"traces"),"vectors");rows.items[0].items[0]=m1_unsigned(0);raw=bytes(numeric);refused([&]{historical_vectors(raw);},"historical.translation");auto omitted=parsed;field(omitted,"products").items.pop_back();raw=bytes(omitted);refused([&]{historical_vectors(raw);},"historical.translation");
    for(auto& pin:historical_pins()){auto original=kit.at(pin.path);historical_fixture_binding(pin,original);original.back()^=1;refused([&]{historical_fixture_binding(pin,original);},"historical.binding");original=kit.at(pin.path);original.pop_back();refused([&]{historical_fixture_binding(pin,original);},"historical.binding");original=kit.at(pin.path);original.push_back(' ');refused([&]{historical_fixture_binding(pin,original);},"historical.binding");}
    auto products=historical_products();field(products.items[0],"fair").items.clear();refused([&]{historical_product_runs(products);},"historical.progress");
}
}
int main(int argc,char** argv){
    try{
        if(argc!=3)throw std::runtime_error("usage: recovery-historical-tests KITDIR VECTORS.trc");
        auto directory=fs::u8path(argv[1]);auto vectors_path=fs::u8path(argv[2]);
        auto kit=historical_kit(directory);auto vectors=read_file(vectors_path,4194304);
        hex_controls();binding_controls(kit,vectors);auto result=historical_run(directory,vectors_path);
        require(m1_field(result,"released").kind==Node::Null && m1_string(m1_field(result,"status"))=="checked" && m1_number(m1_field(result,"products"))==4 && m1_number(m1_field(result,"put_runs"))==3081,"Historical campaign lost complete bounded coverage or gained authority.");
        std::cout<<"independent historical public controls passed; technical only\n";return 0;
    }catch(const M1Diagnostic& error){std::cerr<<error.code<<" exit "<<error.exit;if(error.input!=65536)std::cerr<<" input "<<error.input;std::cerr<<": "<<error.what()<<'\n';return 1;}
    catch(const std::exception& error){std::cerr<<error.what()<<'\n';return 1;}
}
