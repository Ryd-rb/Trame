#pragma once
#include "kernel.hpp"
#include "model.hpp"

namespace recovery {
class KernelCorrespondence {
    const KernelSource& source;const Program& graph;const Function* function=nullptr;std::vector<bool> visited;std::map<std::string,size_t> functions;uint64_t matched=0;
    using Environment=std::map<std::string,Operand>;
    struct State {size_t block=0,step=0;Environment values;bool returned=false;};
    static Type type(KernelType t){return {static_cast<uint8_t>(t==KernelType::Word?10:t==KernelType::Boolean?1:t==KernelType::Void?0:2)};}
    static bool equal(Operand a,Operand b){return a.type==b.type && a.local==b.local && (a.local!=UINT64_MAX || a.value==b.value);}
    static Operand constant(int32_t value,Type t={10}){return {t,UINT64_MAX,Wide(static_cast<uint32_t>(value))};}
    void budget(uint64_t at) const {if(matched>8192)unsupported(0,at,"kernel correspondence site budget exhausted");}
    void args(const std::vector<Operand>& actual,const std::vector<Operand>& expected,uint64_t at) const {if(actual.size()!=expected.size())reject(0,at,"kernel ordered operand arity differs");for(size_t j=0;j<actual.size();++j)if(!equal(actual[j],expected[j]))reject(0,at,"kernel ordered operand/source value differs");}
    Operand primitive(State& state,uint8_t op,const std::vector<Operand>& arguments,Type output,uint64_t qualifier=0) {
        const auto& block=function->blocks.at(state.block);if(state.step>=block.instructions.size()-1)reject(0,block.instructions.back().begin,"kernel expansion omitted primitive");const auto& instruction=block.instructions[state.step++];if(instruction.opcode!=op || instruction.qualifier!=qualifier || instruction.results.size()!=(output.code?1u:0u) || (output.code && instruction.results[0].type!=output))reject(0,instruction.begin,"kernel primitive opcode, qualifier or result differs");args(instruction.arguments,arguments,instruction.begin);++matched;return {output,output.code?instruction.destination:UINT64_MAX,{}};
    }
    const Instruction& term(State& state,uint8_t opcode) {
        const auto& block=function->blocks.at(state.block);if(state.step>=block.instructions.size())reject(0,block.instructions.back().begin,"kernel transfer was already consumed");if(state.step+1!=block.instructions.size())reject(0,block.instructions[state.step].begin,"kernel expansion has extra or missing operations before transfer");const auto& t=block.instructions[state.step++];if(t.opcode!=opcode)reject(0,t.begin,"kernel control transfer differs");++matched;return t;
    }
    static std::vector<std::string> keys(const Environment& env){std::vector<std::string> result;for(const auto& item:env)result.push_back(item.first);return result;}
    static Environment project(const Environment& values,const std::vector<std::string>& names){Environment result;for(const auto& key:names)result.emplace(key,values.at(key));return result;}
    State destination(const Edge& edge,const Environment& values,bool fresh=true) {
        size_t target=static_cast<size_t>(edge.block);const auto& block=function->blocks.at(target);std::vector<Operand> ordered;for(const auto& value:values)ordered.push_back(value.second);args(edge.arguments,ordered,block.instructions[0].begin);if(block.parameters.size()!=values.size())reject(0,block.instructions[0].begin,"kernel block environment width differs");if(fresh){if(visited[target])reject(0,block.instructions[0].begin,"kernel block expected fresh lexical destination");visited[target]=true;}
        State result;result.block=target;size_t index=0;for(const auto& value:values){if(block.parameters[index].type!=value.second.type)reject(0,block.instructions[0].begin,"kernel environment parameter type differs");result.values.emplace(value.first,Operand{value.second.type,index++,{}});}return result;
    }
    Operand expression(const Node& n,State& state) {
        if(n.kind==Node::Unsigned)return constant(static_cast<int32_t>(n.number));if(n.kind==Node::Boolean)return constant(static_cast<int32_t>(n.number),{1});if(n.kind==Node::String){auto local=state.values.find(n.text);if(local!=state.values.end())return local->second;auto value=source.constants.at(n.text);return constant(value.second,type(value.first));}
        const auto& row=n.items;auto op=row[0].text;if(op=="hex"){uint32_t bits=0;for(char c:row[1].text)bits=bits*16+(c<='9'?c-'0':c<='F'?c-'A'+10:c-'a'+10);return {{10},UINT64_MAX,Wide(bits)};}budget(n.begin);if(row.size()>65)unsupported(0,n.begin,"kernel composite exceeds64 operands");std::vector<Operand> values;for(size_t j=1;j<row.size();++j)values.push_back(expression(row[j],state));
        auto call=functions.find(op);if(call!=functions.end())return primitive(state,33,values,type(source.functions[call->second].result),call->second);
        if(op=="neg" || op=="abs"){auto difference=primitive(state,9,{constant(0),values[0]},{10});if(op=="neg")return difference;auto negative=primitive(state,23,{values[0],constant(0)},{1});return primitive(state,26,{negative,difference,values[0]},{10});}
        if(op=="min" || op=="max"){auto less=primitive(state,23,values,{1});return primitive(state,26,{less,values[op=="min"?0:1],values[op=="min"?1:0]},{10});}
        if(op=="ne"){auto equal_value=primitive(state,24,values,{1});return primitive(state,20,{equal_value},{1});}
        if(op=="gt" || op=="ge")return primitive(state,op=="gt"?23:25,{values[1],values[0]},{1});
        if(op=="shl" || op=="lsr" || op=="asr"){Operand count=row[2].kind==Node::Unsigned?constant(static_cast<int32_t>(row[2].number),{3}):primitive(state,29,{values[1]},{3},3);return primitive(state,op=="shl"?16:op=="lsr"?17:18,{values[0],count},{10});}
        if(op=="bits"){Operand result;for(size_t j=0;j<values.size();++j){auto position=primitive(state,29,{values[j]},{3},3);auto flag=primitive(state,16,{constant(1),position},{10});result=j?primitive(state,22,{result,flag},{10}):flag;}return result;}
        if(op=="muldiv"){std::vector<Operand> wide;for(auto value:values)wide.push_back(primitive(state,29,{value},{11},11));auto product=primitive(state,15,{wide[0],wide[1]},{11});auto quotient=primitive(state,11,{product,wide[2]},{11});return primitive(state,29,{quotient},{10},10);}
        if(op=="get" || op=="put"){auto index=primitive(state,29,{values[1]},{12},12);auto displacement=primitive(state,15,{index,constant(4,{12})},{12});auto pointer=primitive(state,27,{values[0],displacement},{2});return op=="get"?primitive(state,31,{pointer},{10},10):primitive(state,32,{pointer,values[2]},{0},10);}
        static const std::map<std::string,uint8_t> operations={{"add",uint8_t{8}},{"sub",uint8_t{9}},{"mul",uint8_t{10}},{"div",uint8_t{11}},{"rem",uint8_t{12}},{"addw",uint8_t{13}},{"subw",uint8_t{14}},{"mulw",uint8_t{15}},{"and",uint8_t{19}},{"inv",uint8_t{20}},{"xor",uint8_t{21}},{"or",uint8_t{22}},{"lt",uint8_t{23}},{"eq",uint8_t{24}},{"le",uint8_t{25}},{"select",uint8_t{26}}};auto found=operations.find(op);if(found==operations.end())reject(0,n.begin,"kernel expansion operation not admitted");Type output=op=="lt" || op=="eq" || op=="le"?Type{1}:op=="select"?values[1].type:values[0].type;return primitive(state,found->second,values,output);
    }
    State statements(const Node& body,State state) {
        for(const auto& n:body.items){budget(n.begin);if(state.returned)reject(0,n.begin,"source statement after return");const auto& row=n.items;auto op=row[0].text;
            if(op=="let" || op=="set"){auto value=expression(row[2],state);state.values[row[1].text]=value;if(state.values.size()>96)unsupported(0,n.begin,"kernel live binding limit96");}
            else if(op=="ret"){std::vector<Operand> result;if(row.size()==2)result.push_back(expression(row[1],state));const auto& actual=term(state,3);args(actual.arguments,result,actual.begin);state.returned=true;}
            else if(op=="if"){
                auto condition=expression(row[1],state);auto branch=term(state,5);args(branch.arguments,{condition},branch.begin);auto names=keys(state.values);State yes=destination(branch.edges[0],state.values),no=destination(branch.edges[1],state.values);yes=statements(row[2],std::move(yes));
                if(row.size()==3){if(!yes.returned){auto go=term(yes,4);if(go.edges[0].block!=no.block)reject(0,go.begin,"one-arm conditional does not join false continuation");destination(go.edges[0],project(yes.values,names),false);}state=std::move(no);}
                else{no=statements(row[3],std::move(no));if(yes.returned && no.returned){state.returned=true;continue;}State* first=yes.returned?&no:&yes;auto join=term(*first,4);State continuation=destination(join.edges[0],project(first->values,names));if(!yes.returned && !no.returned){auto other=term(no,4);if(other.edges[0].block!=continuation.block)reject(0,other.begin,"conditional arms do not share lexical continuation");destination(other.edges[0],project(no.values,names),false);}state=std::move(continuation);}
            }
            else if(op=="while" || op=="for"){
                auto names=keys(state.values);Environment initial=state.values;std::string counter,upper;if(op=="for"){auto lo=expression(row[2],state),hi=expression(row[3],state);initial=state.values;counter=row[1].text;upper="#"+counter;initial.emplace(counter,lo);initial.emplace(upper,hi);if(initial.size()>96)unsupported(0,n.begin,"loop hidden bounds exceed96 bindings");}
                auto incoming=term(state,4);State head=destination(incoming.edges[0],initial);auto condition=op=="for"?primitive(head,23,{head.values.at(counter),head.values.at(upper)},{1}):expression(row[1],head);auto branch=term(head,5);args(branch.arguments,{condition},branch.begin);State body_state=destination(branch.edges[0],head.values);State exit=destination(branch.edges[1],project(head.values,names));body_state=statements(row[op=="for"?4:2],std::move(body_state));
                if(!body_state.returned){if(op=="for")body_state.values[counter]=primitive(body_state,8,{body_state.values.at(counter),constant(1)},{10});auto back=term(body_state,4);if(back.edges[0].block!=head.block)reject(0,back.begin,"loop does not return to same invariant header");destination(back.edges[0],project(body_state.values,keys(initial)),false);}state=std::move(exit);
            }
            else{auto value=expression(n,state);if(value.type.code)reject(0,n.begin,"nonvoid source statement");}
        }return state;
    }
public:
    KernelCorrespondence(const KernelSource& original,const Program& expanded):source(original),graph(expanded){for(size_t j=0;j<source.functions.size();++j)functions.emplace(source.functions[j].name,j);}
    void check(const std::string& prefix="",bool application=false) {
        if(graph.modules.size()!=1 || (!application && (graph.modules[0].name!=source.name || graph.modules[0].entry!=source.entry || graph.functions.size()!=source.functions.size())) || graph.functions.size()<source.functions.size())reject(0,0,"kernel expansion module, entry or function closure differs");
        for(size_t fn=0;fn<source.functions.size();++fn){const auto& original=source.functions[fn];function=&graph.functions[fn];if(function->name!=prefix+original.name || function->contract!=prefix+original.name+"_contract")reject(0,function->begin,"kernel function order/name/contract differs");std::vector<Type> in,out;for(auto parameter:original.parameters)in.push_back(type(parameter.second));if(original.result!=KernelType::Void)out.push_back(type(original.result));require_types(function->inputs,in,0,function->begin);require_types(function->outputs,out,0,function->begin);if(function->blocks.size()>128)unsupported(0,function->begin,"kernel expansion exceeds128 blocks");visited.assign(function->blocks.size(),false);visited[0]=true;matched=0;State state;for(size_t j=0;j<original.parameters.size();++j)state.values.emplace(original.parameters[j].first,Operand{in[j],j,{}});state=statements(original.body,std::move(state));if(!state.returned)reject(0,function->end,"kernel expansion/source lacks explicit final return");for(size_t block=0;block<visited.size();++block)if(!visited[block])reject(0,function->blocks[block].instructions[0].begin,"kernel expansion contains extra or cold unaccounted block");}
    }
};
} // namespace recovery
