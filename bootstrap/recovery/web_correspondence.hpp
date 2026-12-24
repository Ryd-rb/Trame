#pragma once
#include "web_runtime.hpp"

namespace recovery {
class WebRulesCorrespondence {
    const WebRulesProgram& source;const Program& expanded;size_t function=0,position=0;std::vector<Operand> state;Operand event,argument;
    static Type scalar(WebType type){if(type==WebType::Boolean)return {1};if(type==WebType::Word || type==WebType::Text || type==WebType::Color)return {4};throw std::logic_error("web absent value has no expanded scalar type");}
    static Operand constant(Type type,uint64_t value){return {type,UINT64_MAX,Wide(value)};}
    static bool equal(const Operand& a,const Operand& b){return a.type==b.type && a.local==b.local && (a.local!=UINT64_MAX || a.value==b.value);}
    void tuple(const std::vector<Operand>& actual,const std::vector<Operand>& expected,uint64_t at)const{if(actual.size()!=expected.size())reject(0,at,"W2 expanded operand tuple length differs");for(size_t j=0;j<actual.size();++j)if(!equal(actual[j],expected[j]))reject(0,at,"W2 expanded ordered operand/value differs");}
    const Instruction& next(){const auto& instructions=expanded.functions[function].blocks[0].instructions;if(position==instructions.size())reject(0,0,"W2 expansion omitted a source operation");return instructions[position++];}
    Operand step(uint8_t opcode,Type type,const std::vector<Operand>& operands){auto& i=next();if(i.opcode!=opcode || i.qualifier || !i.edges.empty() || i.results.size()!=1 || i.results[0].type!=type)reject(0,i.begin,"W2 expanded operator, qualifier or result differs");tuple(i.arguments,operands,i.begin);return {type,i.destination,{}};}
    Operand expression(const WebExpression& e){
        if(e.op=="constant")return constant(scalar(e.type),e.literal.number);
        if(e.op=="literal")return constant({4},0);
        if(e.op=="cell")return state.at(e.cell);
        if(e.op=="arg"){if(e.type==WebType::Boolean)return step(24,{1},{argument,constant({4},1)});if(e.type!=WebType::Word)reject(0,e.at,"W2 expanded arg has non-wire scalar type");return argument;}
        if(e.op=="decimal" || e.op=="hex4" || e.op=="rgb565")return expression(e.arguments[0]);
        if(e.op=="eq" && e.arguments[0].type==WebType::Text){
            auto& a=e.arguments[0];auto& b=e.arguments[1];auto left=expression(a),right=expression(b);if(a.op=="literal" && b.op=="literal")return constant({1},a.literal.text==b.literal.text);
            if(a.op=="literal" || b.op=="literal"){const auto& text=a.op=="literal"?a.literal.text:b.literal.text;const auto& format=a.op=="literal"?b:a;auto value=a.op=="literal"?right:left;uint32_t number=0;bool valid=!text.empty();if(format.op=="hex4"){valid=text.size()==4;if(valid)for(unsigned char c:text){unsigned digit=c>='0' && c<='9'?c-'0':c>='A' && c<='F'?c-'A'+10:16;if(digit==16){valid=false;break;}number=number*16+digit;}}
                else if(format.op=="decimal"){valid=!text.empty() && (text.size()==1 || text[0]!='0');if(valid)for(unsigned char c:text){if(c<'0' || c>'9' || number>(65535u-static_cast<unsigned>(c-'0'))/10u){valid=false;break;}number=number*10+c-'0';}}else reject(0,e.at,"W2 text equality format unknown");return valid?step(24,{1},{value,constant({4},number)}):constant({1},0);
            }
            if(a.op==b.op)return step(24,{1},{left,right});if((a.op!="decimal" && a.op!="hex4") || (b.op!="decimal" && b.op!="hex4"))reject(0,e.at,"W2 cross text format unknown");auto decimal=a.op=="decimal"?left:right,hex=a.op=="hex4"?left:right;auto lower=step(25,{1},{constant({4},1000),decimal});auto upper=step(25,{1},{decimal,constant({4},9999)});auto range=step(19,{1},{lower,upper});Operand accumulated;bool first=true;for(uint64_t divisor:{1000u,100u,10u,1u}){auto quotient=step(11,{4},{decimal,constant({4},divisor)});auto digit=step(12,{4},{quotient,constant({4},10)});if(first){accumulated=digit;first=false;}else{auto product=step(15,{4},{accumulated,constant({4},16)});accumulated=step(13,{4},{product,digit});}}auto same=step(24,{1},{accumulated,hex});return step(19,{1},{range,same});
        }
        std::vector<Operand> inputs;for(auto& child:e.arguments)inputs.push_back(expression(child));uint8_t opcode=e.op=="not"?20:e.op=="and"?19:e.op=="or"?22:e.op=="xor"?21:e.op=="addw"?13:e.op=="subw"?14:e.op=="eq"?24:e.op=="lt"?23:0;if(!opcode)reject(0,e.at,"W2 source expression has no selected scalar lowering");return step(opcode,scalar(e.type),inputs);
    }
    void begin(const std::vector<Type>& inputs,const std::vector<Type>& outputs,bool event_parameters){
        if(function>=expanded.functions.size())reject(0,0,"W2 expansion omitted function");const auto& f=expanded.functions[function];if(f.inputs!=inputs || f.outputs!=outputs || f.blocks.size()!=1)reject(0,f.begin,"W2 function signature or one-block structure differs");position=0;state.clear();size_t base=event_parameters?2:0;if(event_parameters){event={{5},0,{}};argument={{4},1,{}};}for(size_t j=0;j<source.initial.size();++j)state.push_back({scalar(source.initial[j].type),base+j,{}});
    }
    void finish(const std::vector<Operand>& outputs){auto& ret=next();if(ret.opcode!=3 || ret.qualifier || !ret.edges.empty() || !ret.results.empty())reject(0,ret.begin,"W2 expansion function does not return exactly once");tuple(ret.arguments,outputs,ret.begin);if(position!=expanded.functions[function].blocks[0].instructions.size())reject(0,ret.end,"W2 expansion has extra cold operations");++function;}
public:
    WebRulesCorrespondence(const WebRulesProgram& original,const Program& graph):source(original),expanded(graph){}
    void check(){
        if(source.initial.size()>253 || source.rules.size()>4096)unsupported(0,0,"W2 finite binding exceeds253 cells/4096 rules");prove_web_guards(source);size_t commands=source.view.size();for(auto& rule:source.rules)commands+=rule.emit.size();if(expanded.functions.size()!=1+source.rules.size()+commands)reject(0,0,"W2 complete function inventory differs");std::vector<Type> state_types;for(auto& cell:source.initial)state_types.push_back(scalar(cell.type));std::vector<Type> inputs={{5},{4}};inputs.insert(inputs.end(),state_types.begin(),state_types.end());
        begin(inputs,{{5}},true);Operand choice=constant({5},0);for(size_t j=0;j<source.rules.size();++j){auto& rule=source.rules[j];auto match=step(24,{1},{event,constant({5},rule.event)});auto guard=expression(rule.guard);auto test=step(19,{1},{match,guard});choice=step(26,{5},{test,constant({5},j+1),choice});}finish({choice});
        for(auto& rule:source.rules){begin(inputs,state_types,true);auto results=state;for(auto& write:rule.writes)results[write.first]=expression(write.second);finish(results);}
        auto command=[&](const WebCommand& c){Type result=scalar(c.expression.type);begin(state_types,{result},false);finish({expression(c.expression)});};for(auto& rule:source.rules)for(auto& c:rule.emit)command(c);for(auto& c:source.view)command(c);if(function!=expanded.functions.size())throw std::logic_error("W2 function walk incomplete");
    }
};
inline std::string web_expansion_spelling(const Program& p){
    std::string text="!s1 (name Web entry f0 decls [";static const std::map<uint8_t,std::string> names={{uint8_t{11},"div"},{uint8_t{12},"rem"},{uint8_t{13},"addw"},{uint8_t{14},"subw"},{uint8_t{15},"mulw"},{uint8_t{19},"and"},{uint8_t{20},"inv"},{uint8_t{21},"xor"},{uint8_t{22},"or"},{uint8_t{23},"lt"},{uint8_t{24},"eq"},{uint8_t{25},"le"},{uint8_t{26},"select"}};auto types=[](const std::vector<Type>& values){std::string out="[";for(size_t j=0;j<values.size();++j){if(j)out+=' ';out+=values[j].spelling();}return out+']';};
    for(size_t fn=0;fn<p.functions.size();++fn){if(fn)text+=' ';auto& f=p.functions[fn];if(f.blocks.size()!=1)reject(0,f.begin,"W2 canonical function must have one block");auto& block=f.blocks[0];auto operand=[&](const Operand& value){if(value.local!=UINT64_MAX)return std::string(value.local<f.inputs.size()?"p":"v")+std::to_string(value.local<f.inputs.size()?value.local:value.local-f.inputs.size());if(value.type.code==1)return std::string("[bool ")+(value.value.lo?"+":"-")+"]";if(value.value.hi || (value.type.code!=4 && value.type.code!=5))reject(0,f.begin,"W2 expansion literal outside its scalar subset");return '['+value.type.spelling()+" '"+std::to_string(value.value.lo)+"']";};auto tuple=[&](const std::vector<Operand>& values){std::string out="[";for(size_t j=0;j<values.size();++j){if(j)out+=' ';out+=operand(values[j]);}return out+']';};text+="[fn f"+std::to_string(fn)+' '+types(f.inputs)+' '+types(f.outputs)+" c"+std::to_string(fn)+" [[b [";for(size_t j=0;j<f.inputs.size();++j){if(j)text+=' ';text+="[p"+std::to_string(j)+' '+f.inputs[j].spelling()+']';}text+="] [";if(block.instructions.empty())reject(0,f.begin,"W2 canonical function lacks return");for(size_t j=0;j+1<block.instructions.size();++j){if(j)text+=' ';auto& i=block.instructions[j];auto op=names.find(i.opcode);if(op==names.end() || i.results.size()!=1 || i.qualifier || !i.edges.empty())reject(0,i.begin,"W2 canonical step outside selected lowering");text+="[s"+std::to_string(j)+" [[v"+std::to_string(j)+' '+i.results[0].type.spelling()+"]] ["+op->second+"] "+tuple(i.arguments)+']';}auto& ret=block.instructions.back();if(ret.opcode!=3)reject(0,ret.begin,"W2 canonical terminator differs");text+="] [s"+std::to_string(block.instructions.size()-1)+" ret "+tuple(ret.arguments)+"]]]]";}
    return text+"])";
}
inline Program checked_web_expansion(const WebRulesProgram& source,const std::vector<uint8_t>& raw){auto graph=SourceDecoder().decode(as_text(raw),{raw.size()});WebRulesCorrespondence(source,graph).check();auto expected=web_expansion_spelling(graph);compare_bytes(raw,reinterpret_cast<const uint8_t*>(expected.data()),expected.size(),"canonical full W2 source expansion");return graph;}
inline void web_uleb(std::vector<uint8_t>& out,uint64_t value){do{uint8_t byte=static_cast<uint8_t>(value&127);value>>=7;out.push_back(static_cast<uint8_t>(byte|(value?128:0)));}while(value);}
inline void web_sleb32(std::vector<uint8_t>& out,uint32_t bits){int64_t value=bits;if(bits>=UINT32_C(0x80000000))value-=INT64_C(0x100000000);for(;;){uint8_t byte=static_cast<uint8_t>(static_cast<uint64_t>(value)&127);value=value>=0?value/128:-((-value+127)/128);bool last=(value==0 && !(byte&64)) || (value==-1 && (byte&64));out.push_back(static_cast<uint8_t>(byte|(last?0:128)));if(last)return;}}
struct WebPureFunction {std::vector<uint8_t> type,body,instructions;std::vector<std::pair<uint64_t,uint64_t>> sites;};
inline std::vector<WebPureFunction> web_pure_functions(const Program& graph){
    std::vector<WebPureFunction> out;
    for(auto& f:graph.functions){
        WebPureFunction function;function.type.push_back(0x60);web_uleb(function.type,f.inputs.size());function.type.insert(function.type.end(),f.inputs.size(),0x7f);web_uleb(function.type,f.outputs.size());function.type.insert(function.type.end(),f.outputs.size(),0x7f);auto& code=function.instructions;
        auto literal=[&](uint32_t value){code.push_back(0x41);web_sleb32(code,value);};
        auto argument=[&](const Operand& value){if(value.local!=UINT64_MAX){code.push_back(0x20);web_uleb(code,value.local);}else{if(value.value.hi || value.value.lo>UINT32_MAX)reject(0,f.begin,"W2 pure Wasm literal exceedsi32");literal(static_cast<uint32_t>(value.value.lo));}};
        auto store=[&](uint64_t local){code.push_back(0x21);web_uleb(code,local);};
        auto quotient10=[&](){literal(52429);code.push_back(0x6c);literal(10);code.push_back(0x76);literal(9);code.push_back(0x76);};
        auto& block=f.blocks[0];
        for(auto& i:block.instructions){uint64_t begin=code.size();
            if(i.opcode==3){for(auto& value:i.arguments)argument(value);code.push_back(0x0b);}
            else if(i.opcode==26){argument(i.arguments[0]);code.push_back(0x04);code.push_back(0x40);argument(i.arguments[1]);store(i.destination);code.push_back(0x05);argument(i.arguments[2]);store(i.destination);code.push_back(0x0b);}
            else if(i.opcode==11){if(i.arguments.size()!=2 || i.arguments[1].local!=UINT64_MAX || i.arguments[1].value.hi)reject(0,i.begin,"W2 division requires a selected constant divisor");uint64_t divisor=i.arguments[1].value.lo;if(divisor!=1 && divisor!=10 && divisor!=100 && divisor!=1000)reject(0,i.begin,"W2 division constant outside decimal conversion");argument(i.arguments[0]);while(divisor>1){quotient10();divisor/=10;}store(i.destination);}
            else if(i.opcode==12){if(i.arguments.size()!=2 || i.arguments[1].local!=UINT64_MAX || i.arguments[1].value!=Wide(10))reject(0,i.begin,"W2 remainder requires divisor10");argument(i.arguments[0]);argument(i.arguments[0]);quotient10();literal(10);code.push_back(0x6c);code.push_back(0x6b);store(i.destination);}
            else{for(auto& value:i.arguments)argument(value);uint8_t op=i.opcode==13?0x6a:i.opcode==14?0x6b:i.opcode==15?0x6c:i.opcode==19?0x71:i.opcode==20?0x45:i.opcode==21?0x73:i.opcode==22?0x72:i.opcode==23?0x49:i.opcode==24?0x46:i.opcode==25?0x4d:0;if(!op)reject(0,i.begin,"W2 pure Wasm opcode outside selected lowering");code.push_back(op);if(i.opcode>=13 && i.opcode<=15){literal(65535);code.push_back(0x71);}store(i.destination);}
            function.sites.push_back({begin,code.size()});
        }
        size_t steps=block.instructions.size()-1;function.body.push_back(steps?1:0);if(steps){web_uleb(function.body,steps);function.body.push_back(0x7f);}function.body.insert(function.body.end(),code.begin(),code.end());out.push_back(std::move(function));
    }
    return out;
}
inline std::vector<uint8_t> web_site_map(const Program& graph,const std::vector<WebPureFunction>& functions){std::vector<uint8_t> out;for(size_t fn=0;fn<graph.functions.size();++fn){auto& block=graph.functions[fn].blocks[0];for(size_t site=0;site<block.instructions.size();++site){auto& i=block.instructions[site];for(uint64_t value:std::array<uint64_t,8>{0,uint64_t(fn),0,uint64_t(site),i.begin,i.end,0,0})append64(out,value);}}for(auto& function:functions)for(auto span:function.sites){append64(out,span.first);append64(out,span.second);}return out;}
inline std::string web_sites_record(const Program& graph){std::string text="!1 (format trame.sites/1 sites [";bool first=true;for(auto& f:graph.functions)for(auto& i:f.blocks[0].instructions){if(!first)text+=' ';first=false;text+="[Web "+f.name+' '+i.site+']';}return text+"])";}
} // namespace recovery
