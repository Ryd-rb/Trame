#pragma once
#include "web_correspondence.hpp"

namespace recovery {
class WebCode {
public:
    std::vector<uint8_t> bytes;
    void op(uint8_t value){if(bytes.size()>=4194304)unsupported(0,bytes.size(),"W2 instruction stream exceeds4MiB");bytes.push_back(value);}
    void C(uint32_t value){op(0x41);web_sleb32(bytes,value);}
    void G(uint64_t index){op(0x20);web_uleb(bytes,index);}
    void S(uint64_t index){op(0x21);web_uleb(bytes,index);}
    void call(uint64_t index){op(0x10);web_uleb(bytes,index);}
    void memory(uint8_t opcode,uint32_t offset=0){op(opcode);op(0);web_uleb(bytes,offset);}
    void L(){memory(0x28);}void W(uint32_t offset=0){memory(0x36,offset);}void B(){memory(0x2d);}void H(){memory(0x2f);}
    void If(){op(0x04);op(0x40);}void Else(){op(0x05);}void End(){op(0x0b);}
    void add(){op(0x6a);}void sub(){op(0x6b);}void mul(){op(0x6c);}void lt(){op(0x49);}void eq(){op(0x46);}void eqz(){op(0x45);}
    void fail(uint32_t status,uint32_t input){If();C(status);C(input);C(0);G(3);op(0x0f);End();}
    void ok(uint32_t input){C(0);C(input);C(0);G(3);op(0x0f);}
    void size(uint32_t total,uint32_t input){G(2);C(total);eq();eqz();fail(1,input);}
    void address(uint64_t local,uint32_t tickets){G(local);C(4);mul();C(tickets);add();}
    void state(size_t count){for(size_t j=0;j<count;++j)G(13+j);}
    void arguments(size_t count){G(4);G(5);state(count);}
    void quotient10(){C(52429);mul();C(10);op(0x76);C(9);op(0x76);}
    void next(uint32_t count){G(7);C(count);add();S(7);}
    void byte(const std::function<void()>& value){G(7);value();memory(0x3a);next(1);}
    void hex(const std::function<void()>& value){value();C(15);op(0x71);S(11);byte([&](){G(11);C(48);add();C(9);G(11);lt();C(7);mul();add();});}
};
inline std::vector<uint8_t> web_body(const WebCode& code,uint64_t locals){std::vector<uint8_t> body;body.push_back(locals?1:0);if(locals){web_uleb(body,locals);body.push_back(0x7f);}body.insert(body.end(),code.bytes.begin(),code.bytes.end());return body;}
inline std::vector<uint8_t> web_allocator(uint32_t slots,uint32_t tickets){WebCode c;c.op(0x03);c.op(0x40);c.G(1);c.C(slots);c.lt();c.If();c.address(1,tickets);c.L();c.eqz();c.If();c.address(1,tickets);c.G(0);c.C(1);c.add();c.W();c.G(1);c.C(1);c.add();c.op(0x0f);c.End();c.G(1);c.C(1);c.add();c.S(1);c.op(0x0c);web_uleb(c.bytes,1);c.End();c.End();c.C(0);c.End();return web_body(c,1);}
inline void web_dispatch_command(WebCode& c,const WebRulesProgram& source,const WebCommand& command,size_t function,size_t allocator){
    const uint32_t input=source.bounds.input,output=source.bounds.output;const auto& expression=command.expression;bool copy=command.op=="copy";uint32_t header=copy?16:12,tag=command.op=="text"?1:command.op=="value"?2:command.op=="invalid"?3:command.op=="fill"?4:command.op=="focusIf"?5:command.op=="checked"?6:copy?7:0;if(!tag)reject(0,command.at,"W2 dispatcher command outside finite binding");
    c.state(source.initial.size());c.call(function);c.S(9);
    if(expression.type==WebType::Boolean){c.C(1);c.S(10);}else if(command.op=="fill"){c.C(3);c.S(10);}else if(expression.type==WebType::Color){c.C(7);c.S(10);}else if(expression.op=="hex4"){c.C(4);c.S(10);}else if(expression.op=="literal"){c.C(static_cast<uint32_t>(expression.literal.text.size()));c.S(10);}else if(expression.op=="decimal"){c.C(1);c.S(10);uint32_t power=10;for(uint32_t j=1;j<=4;++j){c.C(power-1);c.G(9);c.lt();c.If();c.C(j+1);c.S(10);c.End();power*=10;}}else reject(0,command.at,"W2 dispatcher expression format unknown");
    c.C(input+output);c.G(7);c.G(10);c.add();c.C(header);c.add();c.lt();c.fail(2,input);
    if(copy){c.C(static_cast<uint32_t>(command.target));c.call(allocator);c.S(8);c.G(8);c.eqz();c.fail(2,input);}
    c.G(7);c.C(tag);c.W();c.G(7);c.G(10);c.C(header-8);c.add();c.W(4);c.G(7);c.C(static_cast<uint32_t>(command.target));c.W(8);if(copy){c.G(7);c.G(8);c.W(12);}c.next(header);
    if(expression.type==WebType::Boolean)c.byte([&](){c.G(9);});
    else if(expression.op=="literal"){for(unsigned char byte:expression.literal.text)c.byte([&](){c.C(byte);});}
    else if(expression.op=="decimal"){for(unsigned digit=5;digit-->0;){if(digit){c.C(digit);c.G(10);c.lt();c.If();}c.G(9);for(unsigned j=0;j<digit;++j)c.quotient10();c.S(11);c.byte([&](){c.G(11);c.G(11);c.quotient10();c.C(10);c.mul();c.sub();c.C(48);c.add();});if(digit)c.End();}}
    else if(expression.op=="hex4"){for(uint32_t shift:{12u,8u,4u,0u})c.hex([&](){c.G(9);c.C(shift);c.op(0x76);});}
    else if(expression.type==WebType::Color){if(command.op!="fill")c.byte([&](){c.C(35);});const uint32_t shifts[]={11,5,0},widths[]={5,6,5};for(size_t channel=0;channel<3;++channel){uint32_t width=widths[channel];c.G(9);c.C(shifts[channel]);c.op(0x76);c.C((1u<<width)-1);c.op(0x71);c.S(11);c.G(11);c.C(8-width);c.op(0x74);c.G(11);c.C(2*width-8);c.op(0x76);c.add();c.S(10);if(command.op=="fill")c.byte([&](){c.G(10);});else{c.hex([&](){c.G(10);c.C(4);c.op(0x76);});c.hex([&](){c.G(10);});}}}
    else reject(0,command.at,"W2 dispatcher content has no selected format");
}
inline std::vector<uint8_t> web_dispatcher(const WebRulesProgram& source,size_t allocator){
    const uint32_t input=source.bounds.input;const size_t cells=source.initial.size();uint32_t arena=static_cast<uint32_t>((uint64_t(input)+source.bounds.output+3)/4*4),tickets=arena+4+static_cast<uint32_t>(cells)*4;WebCode c;
    c.G(1);c.fail(1,input);c.G(2);c.C(8);c.lt();c.fail(1,input);c.C(input);c.G(2);c.lt();c.fail(1,input);c.C(0);c.L();c.G(0);c.eq();c.eqz();c.fail(1,input);c.C(4);c.L();c.G(2);c.C(8);c.sub();c.eq();c.eqz();c.fail(1,input);c.C(input);c.S(7);
    c.G(0);c.C(1);c.eq();c.If();c.size(8,input);c.C(arena);c.L();c.fail(1,input);c.C(1);c.S(12);for(size_t j=0;j<cells;++j){c.C(source.initial[j].number);c.S(13+j);}c.C(arena);c.C(1);c.W();c.Else();
    c.G(0);c.C(4);c.eq();c.If();c.size(8,input);c.C(arena);c.L();c.C(1);c.eq();c.C(arena);c.L();c.C(2);c.eq();c.op(0x72);c.eqz();c.fail(1,input);c.C(arena);c.C(3);c.W();c.ok(input);c.End();
    c.G(0);c.C(3);c.eq();c.If();c.size(8,input);c.C(arena);c.L();c.C(2);c.eq();c.eqz();c.fail(1,input);c.C(arena);c.C(1);c.W();c.ok(input);c.End();
    c.C(arena);c.L();c.C(1);c.eq();c.eqz();c.fail(1,input);c.G(0);c.C(2);c.eq();c.If();c.size(8,input);c.C(arena);c.C(2);c.W();c.ok(input);c.End();
    auto route=[&](uint32_t tag,size_t event,const std::string& trigger,bool bad){c.G(0);c.C(tag);c.eq();c.If();c.size(bad || trigger=="activate"?8:trigger=="toggle"?9:10,input);c.C(static_cast<uint32_t>(event)+1);c.S(4);if(!bad && trigger!="activate"){c.C(8);if(trigger=="toggle")c.B();else c.H();c.S(5);if(trigger=="toggle"){c.C(1);c.G(5);c.lt();c.fail(1,input);}}c.End();};
    for(size_t j=0;j<source.routes.size();++j){auto& r=source.routes[j];route(256+static_cast<uint32_t>(j)*2,r.ok,r.trigger,false);if(r.bad!=SIZE_MAX)route(257+static_cast<uint32_t>(j)*2,r.bad,r.trigger,true);}
    for(size_t j=0;j<source.capabilities.size();++j){size_t event=SIZE_MAX;for(size_t k=0;k<source.events.size();++k)if(source.events[k].name==source.capabilities[j].result)event=k;if(event==SIZE_MAX)throw std::logic_error("W2 capability result event absent");c.G(0);c.C(65536+static_cast<uint32_t>(j));c.eq();c.If();c.size(14,input);c.C(8);c.L();c.S(8);c.G(8);c.eqz();c.fail(1,input);c.C(source.bounds.tickets);c.G(8);c.lt();c.fail(1,input);c.C(12);c.H();c.S(5);c.C(5);c.G(5);c.lt();c.fail(1,input);c.G(8);c.C(1);c.sub();c.S(8);c.address(8,tickets);c.L();c.C(static_cast<uint32_t>(j)+1);c.eq();c.eqz();c.fail(1,input);c.address(8,tickets);c.C(0);c.W();c.C(static_cast<uint32_t>(event)+1);c.S(4);c.End();}
    c.G(4);c.eqz();c.fail(1,input);c.G(4);c.C(1);c.sub();c.S(4);for(size_t j=0;j<cells;++j){c.C(arena+4+static_cast<uint32_t>(j)*4);c.L();c.S(13+j);}c.arguments(cells);c.call(0);c.S(6);c.G(6);c.eqz();c.fail(2,input);
    for(size_t r=0;r<source.rules.size();++r){c.G(6);c.C(static_cast<uint32_t>(r)+1);c.eq();c.If();c.arguments(cells);c.call(r+1);for(size_t j=cells;j-->0;)c.S(13+j);c.C(source.rules[r].redraw?1:0);c.S(12);c.End();}c.End();
    for(size_t j=0;j<cells;++j){c.C(arena+4+static_cast<uint32_t>(j)*4);c.G(13+j);c.W();}size_t function=1+source.rules.size();for(size_t r=0;r<source.rules.size();++r){auto& rule=source.rules[r];if(!rule.emit.empty()){c.G(6);c.C(static_cast<uint32_t>(r)+1);c.eq();c.If();for(auto& command:rule.emit)web_dispatch_command(c,source,command,function++,allocator);c.End();}}
    c.G(12);c.If();for(auto& command:source.view)web_dispatch_command(c,source,command,function++,allocator);c.End();if(function!=allocator)throw std::logic_error("W2 command function inventory mismatch");c.C(0);c.C(input);c.G(7);c.C(input);c.sub();c.G(3);c.End();return web_body(c,9+cells);
}
struct WebWasmProduct {std::vector<uint8_t> image,map;std::string sites;};
inline WebWasmProduct web_wasm_product(const WebRulesProgram& source,const Program& graph){
    web_batch_bounds(source);auto pure=web_pure_functions(graph);size_t count=pure.size()+2;uint64_t sites=0;for(auto& f:pure)sites+=f.sites.size();if(sites>65536)unsupported(0,0,"W2 expanded site limit exceeded");uint32_t arena=static_cast<uint32_t>((uint64_t(source.bounds.input)+source.bounds.output+3)/4*4),tickets=arena+4+static_cast<uint32_t>(source.initial.size())*4;if(uint64_t(tickets)+uint64_t(source.bounds.tickets)*4>uint64_t(source.bounds.pages)*65536)reject(0,0,"W2 fixed memory layout exceeds pages");
    WebWasmProduct product;product.image={0,0x61,0x73,0x6d,1,0,0,0};auto section=[&](uint8_t id,const std::vector<uint8_t>& body){product.image.push_back(id);web_uleb(product.image,body.size());product.image.insert(product.image.end(),body.begin(),body.end());if(product.image.size()>4194304)unsupported(0,0,"W2 Wasm exceeds4MiB");};std::vector<uint8_t> types;web_uleb(types,count);for(auto& function:pure)types.insert(types.end(),function.type.begin(),function.type.end());types.insert(types.end(),{0x60,1,0x7f,1,0x7f,0x60,4,0x7f,0x7f,0x7f,0x7f,4,0x7f,0x7f,0x7f,0x7f});section(1,types);
    std::vector<uint8_t> functions;web_uleb(functions,count);for(size_t j=0;j<count;++j)web_uleb(functions,j);section(3,functions);std::vector<uint8_t> memory={1,1};web_uleb(memory,source.bounds.pages);web_uleb(memory,source.bounds.pages);section(5,memory);std::vector<uint8_t> exports={2,6,'m','e','m','o','r','y',2,0,8,'d','i','s','p','a','t','c','h',0};web_uleb(exports,pure.size()+1);section(7,exports);
    std::vector<uint8_t> code;web_uleb(code,count);auto body=[&](const std::vector<uint8_t>& bytes){web_uleb(code,bytes.size());code.insert(code.end(),bytes.begin(),bytes.end());};for(auto& function:pure)body(function.body);body(web_allocator(source.bounds.tickets,tickets));body(web_dispatcher(source,pure.size()));section(10,code);product.map=web_site_map(graph,pure);product.sites=web_sites_record(graph);return product;
}
inline Program verify_web_wasm(const WebRulesProgram& source,const std::vector<uint8_t>& expansion,const std::vector<uint8_t>& wasm,const std::vector<uint8_t>& map,const std::vector<uint8_t>& sites){auto graph=checked_web_expansion(source,expansion);auto expected=web_wasm_product(source,graph);compare_bytes(wasm,expected.image.data(),expected.image.size(),"complete W2 Wasm, cold functions, allocator and dispatcher");compare_bytes(map,expected.map.data(),expected.map.size(),"W2 expanded occurrence and physical instruction map");compare_bytes(sites,reinterpret_cast<const uint8_t*>(expected.sites.data()),expected.sites.size(),"W2 expanded site record");return graph;}
} // namespace recovery
