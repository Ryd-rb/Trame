#pragma once
#include "revision2.hpp"

namespace recovery {
enum class KernelType {Word,Boolean,Buffer,View,Void};
struct KernelBinding {KernelType type;bool immutable=false;};
struct KernelFunction {std::string name;KernelType result;std::vector<std::pair<std::string,KernelType>> parameters;Node body;};
struct KernelSource {std::string name,entry;std::map<std::string,std::pair<KernelType,int32_t>> constants;std::vector<KernelFunction> functions;};
class KernelChecker {
    KernelSource result;std::map<std::string,size_t> functions;std::map<std::string,const Node*> constants;std::set<std::string> active_constants;std::vector<unsigned> call_depth;unsigned current_depth=1,current_blocks=1;
    using Environment=std::map<std::string,KernelBinding>;
    static std::string id(const Node& n) {auto value=name(n,0);if(value.size()>64)unsupported(0,n.begin,"kernel identifier exceeds64 bytes");return value;}
    static KernelType type_name(const Node& n) {auto value=string(n,0);if(value=="i32")return KernelType::Word;if(value=="bool")return KernelType::Boolean;if(value=="buf")return KernelType::Buffer;if(value=="view")return KernelType::View;if(value=="void")return KernelType::Void;reject(0,n.begin,"unknown kernel type");}
    static void same(KernelType actual,KernelType expected,uint64_t at) {if(actual!=expected)reject(0,at,"kernel expression type mismatch");}
    std::pair<KernelType,int32_t> constant(const std::string& key) {
        auto prior=result.constants.find(key);if(prior!=result.constants.end())return prior->second;auto found=constants.find(key);if(found==constants.end())reject(0,0,"undefined kernel constant");if(!active_constants.insert(key).second)reject(0,found->second->begin,"cyclic kernel constants");const Node& n=*found->second;std::pair<KernelType,int32_t> value;
        if(n.kind==Node::Unsigned){if(n.number>INT32_MAX)reject(0,n.begin,"kernel constant outside nonnegative i32");value={KernelType::Word,static_cast<int32_t>(n.number)};}
        else if(n.kind==Node::Boolean)value={KernelType::Boolean,static_cast<int32_t>(n.number)};
        else if(n.kind==Node::List && !n.items.empty() && n.items[0].kind==Node::String){auto op=n.items[0].text;if(op=="hex"){arity(n,2,0);auto digits=string(n.items[1],0);if(digits.empty() || digits.size()>8 || digits.find_first_not_of("0123456789abcdefABCDEF")!=std::string::npos)reject(0,n.begin,"kernel hex literal requires1..8 hex digits");uint32_t bits=0;for(char c:digits)bits=bits*16+(c<='9'?c-'0':c<='F'?c-'A'+10:c-'a'+10);value={KernelType::Word,bits<=INT32_MAX?static_cast<int32_t>(bits):-1-static_cast<int32_t>(~bits)};}
            else if(op=="bits"){if(n.items.size()<2 || n.items.size()>33)reject(0,n.begin,"kernel constant bits arity");uint32_t bits=0;for(size_t j=1;j<n.items.size();++j){int32_t position;if(n.items[j].kind==Node::Unsigned && n.items[j].number<=31)position=static_cast<int32_t>(n.items[j].number);else if(n.items[j].kind==Node::String){auto referenced=constants.find(id(n.items[j]));if(referenced==constants.end() || referenced->second->kind!=Node::Unsigned || referenced->second->number>31)reject(0,n.items[j].begin,"constant bits may reference only plain natural positions");position=static_cast<int32_t>(referenced->second->number);}else reject(0,n.items[j].begin,"kernel bit position is not a constant word");if(position<0 || position>31)reject(0,n.items[j].begin,"kernel constant bit outside0..31");bits|=uint32_t(1)<<position;}value={KernelType::Word,bits<=INT32_MAX?static_cast<int32_t>(bits):-1-static_cast<int32_t>(~bits)};}
            else reject(0,n.begin,"kernel constant operation not admitted");
        }else reject(0,n.begin,"kernel constant must be word, bool, hex or fixed bits");active_constants.erase(key);result.constants.emplace(key,value);return value;
    }
    KernelType expression(const Node& n,const Environment& env,unsigned depth=0) {
        if(depth>128)unsupported(0,n.begin,"kernel expression depth bound");if(n.kind==Node::Unsigned){if(n.number>INT32_MAX)reject(0,n.begin,"kernel literal outside nonnegative i32");return KernelType::Word;}if(n.kind==Node::Boolean)return KernelType::Boolean;
        if(n.kind==Node::String){auto key=id(n);auto local=env.find(key);if(local!=env.end())return local->second.type;auto value=result.constants.find(key);if(value!=result.constants.end())return value->second.first;reject(0,n.begin,"unavailable kernel binding");}
        const auto& row=list(n,0);if(row.empty())reject(0,n.begin,"empty kernel expression");std::string op=string(row[0],0);auto count=[&](size_t wanted){if(row.size()!=wanted+1)reject(0,n.begin,"kernel expression arity mismatch");};auto argument=[&](size_t j){return expression(row[j],env,depth+1);};auto word=[&](size_t j){same(argument(j),KernelType::Word,row[j].begin);};
        if(op=="hex"){count(1);auto digits=string(row[1],0);if(digits.empty() || digits.size()>8 || digits.find_first_not_of("0123456789abcdefABCDEF")!=std::string::npos)reject(0,n.begin,"invalid kernel hex literal");return KernelType::Word;}
        if(op=="bits"){if(row.size()<2 || row.size()>33)reject(0,n.begin,"kernel bits arity mismatch");for(size_t j=1;j<row.size();++j){word(j);if(row[j].kind==Node::Unsigned && row[j].number>31)reject(0,row[j].begin,"literal bit position outside0..31");}return KernelType::Word;}
        static const std::set<std::string> arithmetic={"add","sub","mul","div","rem","addw","subw","mulw","shl","lsr","asr","min","max"};
        if(arithmetic.count(op)){count(2);word(1);word(2);if((op=="shl" || op=="lsr" || op=="asr") && row[2].kind==Node::Unsigned && row[2].number>31)reject(0,row[2].begin,"literal shift outside0..31");return KernelType::Word;}
        if(op=="muldiv"){count(3);word(1);word(2);word(3);return KernelType::Word;}
        if(op=="neg" || op=="abs"){count(1);word(1);return KernelType::Word;}
        if(op=="inv"){count(1);auto t=argument(1);if(t!=KernelType::Word && t!=KernelType::Boolean)reject(0,n.begin,"kernel inv requires scalar");return t;}
        if(op=="and" || op=="or" || op=="xor"){count(2);auto a=argument(1),b=argument(2);if(a!=KernelType::Word && a!=KernelType::Boolean)reject(0,n.begin,"kernel bitwise operation requires scalar");same(b,a,n.begin);return a;}
        if(op=="lt" || op=="le" || op=="gt" || op=="ge"){count(2);word(1);word(2);return KernelType::Boolean;}
        if(op=="eq" || op=="ne"){count(2);auto a=argument(1);if(a!=KernelType::Word && a!=KernelType::Boolean)reject(0,n.begin,"kernel equality requires scalar");same(argument(2),a,n.begin);return KernelType::Boolean;}
        if(op=="select"){count(3);same(argument(1),KernelType::Boolean,row[1].begin);auto t=argument(2);if(t!=KernelType::Word && t!=KernelType::Boolean)reject(0,n.begin,"kernel select cannot bind pointers");same(argument(3),t,row[3].begin);return t;}
        if(op=="get" || op=="put"){count(op=="get"?2:3);auto t=argument(1);if(t!=KernelType::Buffer && t!=KernelType::View)reject(0,n.begin,"kernel indexed access requires a loan");if(op=="put" && t!=KernelType::Buffer)reject(0,n.begin,"kernel write through view is forbidden");word(2);if(op=="put"){word(3);return KernelType::Void;}return KernelType::Word;}
        auto callee=functions.find(op);if(callee==functions.end())reject(0,n.begin,"kernel call is unresolved, forward or recursive");current_depth=std::max(current_depth,call_depth[callee->second]+1);const auto& target=result.functions[callee->second];count(target.parameters.size());for(size_t j=0;j<target.parameters.size();++j){auto actual=argument(j+1),wanted=target.parameters[j].second;if(!(actual==KernelType::Buffer && wanted==KernelType::View))same(actual,wanted,row[j+1].begin);}return target.result;
    }
    bool statements(const Node& body,Environment env,KernelType output,unsigned nesting=0) {
        if(nesting>128)unsupported(0,body.begin,"kernel lexical nesting limit");bool returned=false;for(const auto& statement:list(body,0)){if(returned)reject(0,statement.begin,"kernel statement follows unconditional return");const auto& row=list(statement,0);if(row.empty())reject(0,statement.begin,"empty kernel statement");auto op=string(row[0],0);
            if(op=="let" || op=="set"){arity(statement,3,0);auto key=id(row[1]);auto value=expression(row[2],env);if(value!=KernelType::Word && value!=KernelType::Boolean)reject(0,statement.begin,"kernel pointer bindings are forbidden");auto prior=env.find(key);if(op=="let"){if(prior!=env.end() || result.constants.count(key))reject(0,row[1].begin,"kernel binding shadows a live name");env.emplace(key,KernelBinding{value,false});if(env.size()>96)unsupported(0,statement.begin,"kernel live bindings exceed96");}else{if(prior==env.end() || prior->second.immutable)reject(0,row[1].begin,"kernel set requires mutable existing binding");same(value,prior->second.type,row[2].begin);}}
            else if(op=="ret"){if(output==KernelType::Void){arity(statement,1,0);}else{arity(statement,2,0);same(expression(row[1],env),output,row[1].begin);}returned=true;}
            else if(op=="if"){if(row.size()!=3 && row.size()!=4)reject(0,statement.begin,"kernel conditional shape");same(expression(row[1],env),KernelType::Boolean,row[1].begin);bool yes=statements(row[2],env,output,nesting+1),no=false;if(row.size()==4)no=statements(row[3],env,output,nesting+1);returned=yes&&no;current_blocks+=2+static_cast<unsigned>(row.size()==4 && !returned);}
            else if(op=="while"){arity(statement,3,0);same(expression(row[1],env),KernelType::Boolean,row[1].begin);statements(row[2],env,output,nesting+1);current_blocks+=3;}
            else if(op=="for"){arity(statement,5,0);auto key=id(row[1]);if(env.count(key) || result.constants.count(key))reject(0,row[1].begin,"kernel for counter shadows live name");same(expression(row[2],env),KernelType::Word,row[2].begin);same(expression(row[3],env),KernelType::Word,row[3].begin);auto inner=env;inner.emplace(key,KernelBinding{KernelType::Word,true});inner.emplace("#"+key,KernelBinding{KernelType::Word,true});if(inner.size()>96)unsupported(0,statement.begin,"loop hidden bounds exceed96 bindings");statements(row[4],inner,output,nesting+1);current_blocks+=3;}
            else same(expression(statement,env),KernelType::Void,statement.begin);
            if(current_blocks>128)unsupported(0,statement.begin,"kernel source exceeds128 control blocks");
        }return returned;
    }
public:
    KernelSource check(const Revision2& parsed) {
        if(parsed.profile!='k')reject(0,0,"kernel checker requires !k2 source");const Node& root=parsed.root;if(root.items.size()!=8)reject(0,root.begin,"kernel root requires exactly name,entry,const,decls");result.name=id(root.field("name",0));result.entry=id(root.field("entry",0));const auto& values=root.field("const",0);if(values.kind!=Node::Record)reject(0,values.begin,"kernel constants require a map");for(size_t j=0;j<values.items.size();j+=2)constants.emplace(id(values.items[j]),&values.items[j+1]);for(const auto& value:constants)constant(value.first);
        const auto& decls=list(root.field("decls",0),0);if(decls.empty() || decls.size()>1024)unsupported(0,root.begin,"kernel declaration bound1..1024");
        static const std::set<std::string> reserved={"let","set","ret","if","for","while","hex","bits","neg","abs","inv","add","sub","mul","div","rem","addw","subw","mulw","shl","lsr","asr","and","or","xor","eq","ne","lt","le","gt","ge","min","max","muldiv","select","get","put"};
        for(const auto& declaration:decls){arity(declaration,5,0);if(string(declaration.items[0],0)!="fn")reject(0,declaration.begin,"kernel declaration must be fn");KernelFunction f;f.name=id(declaration.items[1]);if(reserved.count(f.name))unsupported(0,declaration.begin,"CPU function/primitive name collision requires an explicit disambiguation contract");if(functions.count(f.name))reject(0,declaration.begin,"duplicate kernel function");f.result=type_name(declaration.items[2]);if(f.result==KernelType::Buffer || f.result==KernelType::View)reject(0,declaration.begin,"kernel cannot return a pointer");Environment env;
            for(const auto& parameter:list(declaration.items[3],0)){arity(parameter,2,0);auto key=id(parameter.items[0]);auto type=type_name(parameter.items[1]);if(type==KernelType::Void || result.constants.count(key) || !env.emplace(key,KernelBinding{type,type==KernelType::Buffer || type==KernelType::View}).second)reject(0,parameter.begin,"invalid, duplicate or shadowing kernel parameter");f.parameters.emplace_back(key,type);}if(f.parameters.size()>64)unsupported(0,declaration.begin,"kernel parameter bound64");f.body=declaration.items[4];current_depth=1;current_blocks=1;if(!statements(f.body,env,f.result))reject(0,f.body.begin,"kernel has a syntactic exit without explicit return");if(current_depth>64)unsupported(0,f.body.begin,"kernel call depth exceeds64");call_depth.push_back(current_depth);functions.emplace(f.name,result.functions.size());result.functions.push_back(std::move(f));}
        if(!functions.count(result.entry))reject(0,root.begin,"kernel entry must name a defined function");return std::move(result);
    }
};
class PureKernelEvaluator {
    const KernelSource& source;std::map<std::string,size_t> functions;std::vector<int> purity;uint64_t work=0,budget;unsigned active=0,depth_limit=24;size_t current_function=0;
    std::vector<std::vector<int32_t>>* buffers=nullptr;std::function<void(size_t,uint64_t,bool)> observation;
    using Values=std::map<std::string,int32_t>;
    struct Return {bool returned=false;int32_t value=0;};
    void charge(uint64_t at) {if(work==budget)unsupported(0,at,"independent source evaluation work budget exhausted");++work;}
    static int32_t checked(int64_t value,uint64_t at) {if(value<INT32_MIN || value>INT32_MAX)throw Error("source-fault",0,at,"checked i32 overflow");return static_cast<int32_t>(value);}
    static int32_t bits(uint32_t value) {return value<=INT32_MAX?static_cast<int32_t>(value):-1-static_cast<int32_t>(~value);}
    KernelType runtime_type(const Node& v) const {
        if(v.kind==Node::Boolean)return KernelType::Boolean;if(v.kind==Node::Unsigned)return KernelType::Word;
        if(v.kind==Node::String){auto c=source.constants.find(v.text);if(c!=source.constants.end())return c->second.first;auto t=runtime_types.find(v.text);if(t==runtime_types.end())throw std::logic_error("runtime scalar type missing");return t->second;}
        auto h=v.items[0].text;if(h=="eq" || h=="ne" || h=="lt" || h=="le" || h=="gt" || h=="ge")return KernelType::Boolean;
        if(h=="inv" || h=="and" || h=="or" || h=="xor")return runtime_type(v.items[1]);if(h=="select")return runtime_type(v.items[2]);auto fn=functions.find(h);return fn==functions.end()?KernelType::Word:source.functions[fn->second].result;
    }
    void dependencies(const Node& n) {
        if(n.kind!=Node::List)return;if(!n.items.empty() && n.items[0].kind==Node::String){auto op=n.items[0].text;if(op=="get" || op=="put")reject(0,n.begin,"finite predicate has an impure array dependency");auto fn=functions.find(op);if(fn!=functions.end())pure(fn->second);}
        for(const auto& child:n.items)dependencies(child);
    }
    void pure(size_t fn) {
        if(purity[fn]==1)return;if(purity[fn]==-1)reject(0,0,"recursive finite dependency");purity[fn]=-1;const auto& function=source.functions[fn];for(auto parameter:function.parameters)if(parameter.second==KernelType::Buffer || parameter.second==KernelType::View)reject(0,function.body.begin,"finite dependency has array parameters");dependencies(function.body);purity[fn]=1;
    }
    int32_t expression(const Node& n,Values& values) {
        charge(n.begin);if(n.kind==Node::Unsigned)return static_cast<int32_t>(n.number);if(n.kind==Node::Boolean)return static_cast<int32_t>(n.number);if(n.kind==Node::String){auto local=values.find(n.text);if(local!=values.end())return local->second;auto constant=source.constants.find(n.text);if(constant==source.constants.end())throw std::logic_error("checked source binding missing");return constant->second.second;}
        const auto& row=n.items;auto op=row[0].text;
        if(op=="hex"){uint32_t value=0;for(char c:row[1].text)value=value*16+(c<='9'?c-'0':c<='F'?c-'A'+10:c-'a'+10);return bits(value);}
        std::vector<int32_t> arguments;arguments.reserve(row.size()-1);for(size_t j=1;j<row.size();++j)arguments.push_back(expression(row[j],values));auto call=functions.find(op);if(call!=functions.end())return invoke(call->second,arguments);
        int32_t a=arguments.empty()?0:arguments[0],b=arguments.size()>1?arguments[1]:0;uint32_t ua=static_cast<uint32_t>(a),ub=static_cast<uint32_t>(b);
        if(op=="get" || op=="put"){if(!buffers || a<0 || static_cast<size_t>(a)>=buffers->size() || b<0 || static_cast<size_t>(b)>=buffers->at(static_cast<size_t>(a)).size())throw Error("source-fault",0,n.begin,"surface buffer index outside grant");auto& cell=buffers->at(static_cast<size_t>(a))[static_cast<size_t>(b)];if(op=="get")return cell;if(runtime_type(row[1])!=KernelType::Buffer)throw Error("source-fault",0,n.begin,"surface store through immutable loan");cell=arguments[2];return 0;}
        if(op=="add")return checked(int64_t(a)+b,n.begin);if(op=="sub")return checked(int64_t(a)-b,n.begin);if(op=="mul")return checked(int64_t(a)*b,n.begin);
        if(op=="addw")return bits(ua+ub);if(op=="subw")return bits(ua-ub);if(op=="mulw")return bits(ua*ub);
        if(op=="div" || op=="rem"){if(!b)throw Error("source-fault",0,n.begin,"division-by-zero");int64_t quotient=int64_t(a)/b;checked(quotient,n.begin);return op=="div"?static_cast<int32_t>(quotient):static_cast<int32_t>(int64_t(a)%b);}
        if(op=="muldiv"){if(!arguments[2])throw Error("source-fault",0,n.begin,"division-by-zero");return checked((int64_t(a)*b)/arguments[2],n.begin);}
        if(op=="neg")return checked(-int64_t(a),n.begin);if(op=="abs")return checked(a<0?-int64_t(a):int64_t(a),n.begin);
        if(op=="min")return std::min(a,b);if(op=="max")return std::max(a,b);
        if(op=="lt")return a<b;if(op=="le")return a<=b;if(op=="gt")return a>b;if(op=="ge")return a>=b;if(op=="eq")return a==b;if(op=="ne")return a!=b;
        if(op=="and")return bits(ua&ub);if(op=="or")return bits(ua|ub);if(op=="xor")return bits(ua^ub);
        if(op=="select")return arguments[a?1:2];
        if(op=="inv"){
            // The typed expression determines bool versus word without guessing
            // from a runtime value that happens to be0 or1.
            return runtime_type(row[1])==KernelType::Boolean?!a:bits(~ua);
        }
        if(op=="shl" || op=="lsr" || op=="asr"){if(b<0 || b>31)throw Error("source-fault",0,n.begin,"shift outside0..31");unsigned count=static_cast<unsigned>(b);if(op=="shl")return bits(ua<<count);uint32_t value=ua>>count;if(op=="asr" && a<0 && count)value|=UINT32_MAX<<(32-count);return bits(value);}
        if(op=="bits"){uint32_t value=0;for(auto position:arguments){if(position<0 || position>31)throw Error("source-fault",0,n.begin,"bit position outside0..31");value|=uint32_t(1)<<position;}return bits(value);}
        reject(0,n.begin,"finite source operation not implemented");
    }
    std::map<std::string,KernelType> runtime_types;
    Return statements(const Node& body,Values& values) {
        std::set<std::string> original;for(const auto& item:values)original.insert(item.first);Return result;
        for(const auto& node:body.items){charge(node.begin);const auto& row=node.items;auto op=row[0].text;
            if(op=="let" || op=="set"){int32_t value=expression(row[2],values);values[row[1].text]=value;if(op=="let"){
                    runtime_types[row[1].text]=runtime_type(row[2]);}}
            else if(op=="ret"){result={true,row.size()==1?0:expression(row[1],values)};break;}
            else if(op=="if"){bool condition=expression(row[1],values)!=0;charge(node.begin);if(observation)observation(current_function,node.begin,condition);if(condition)result=statements(row[2],values);else if(row.size()==4)result=statements(row[3],values);if(result.returned)break;}
            else if(op=="while"){while(true){bool condition=expression(row[1],values)!=0;charge(node.begin);if(observation)observation(current_function,node.begin,condition);if(!condition)break;result=statements(row[2],values);if(result.returned)break;}if(result.returned)break;}
            else if(op=="for"){int32_t begin=expression(row[2],values),end=expression(row[3],values);auto name=row[1].text;runtime_types[name]=KernelType::Word;for(int64_t index=begin;;++index){charge(node.begin);if(observation)observation(current_function,node.begin,index<end);if(index>=end)break;values[name]=static_cast<int32_t>(index);result=statements(row[4],values);if(result.returned)break;}values.erase(name);runtime_types.erase(name);if(result.returned)break;}
            else expression(node,values);
        }
        for(auto it=values.begin();it!=values.end();)if(!original.count(it->first)){runtime_types.erase(it->first);it=values.erase(it);}else ++it;return result;
    }
public:
    explicit PureKernelEvaluator(const KernelSource& program,uint64_t limit=UINT64_C(4000000000)):source(program),budget(limit){for(size_t j=0;j<source.functions.size();++j)functions.emplace(source.functions[j].name,j);purity.assign(source.functions.size(),0);}
    int32_t invoke(size_t fn,const std::vector<int32_t>& arguments) {
        if(active==depth_limit)unsupported(0,0,"source call depth budget exhausted");++active;const auto& f=source.functions.at(fn);if(arguments.size()!=f.parameters.size())reject(0,f.body.begin,"source argument arity mismatch");size_t saved_function=current_function;current_function=fn;auto saved_types=std::move(runtime_types);runtime_types.clear();Values values;for(size_t j=0;j<arguments.size();++j){values.emplace(f.parameters[j].first,arguments[j]);runtime_types.emplace(f.parameters[j].first,f.parameters[j].second);}Return result=statements(f.body,values);runtime_types=std::move(saved_types);current_function=saved_function;--active;if(!result.returned)throw std::logic_error("checked source failed to return");return result.value;
    }
    uint64_t prove(const std::string& name,const std::vector<uint32_t>& bounds) {
        auto found=functions.find(name);if(found==functions.end())reject(0,0,"finite predicate does not name a function");size_t fn=found->second;const auto& function=source.functions[fn];if(function.result!=KernelType::Boolean || function.parameters.size()!=bounds.size() || bounds.empty() || bounds.size()>8)reject(0,0,"finite predicate requires bool result and1..8 word axes");uint64_t cases=1;for(size_t j=0;j<bounds.size();++j){if(function.parameters[j].second!=KernelType::Word || !bounds[j] || bounds[j]>INT32_MAX || cases>8388608/bounds[j])unsupported(0,0,"finite domain is empty, mistyped or exceeds8388608 tuples");cases*=bounds[j];}pure(fn);std::vector<int32_t> tuple(bounds.size(),0);for(uint64_t sample=0;sample<cases;++sample){if(invoke(fn,tuple)!=1){std::string witness;for(auto value:tuple)witness+=(witness.empty()?"":" ")+std::to_string(value);throw Error("counterexample",sample,0,"finite source predicate is false at ["+witness+"]");}for(size_t axis=bounds.size();axis-->0;){if(++tuple[axis]<static_cast<int32_t>(bounds[axis]))break;tuple[axis]=0;}}return cases;
    }
    uint64_t work_units() const {return work;}
    void work_allowance(uint64_t additional){budget=additional>UINT64_MAX-work?UINT64_MAX:work+additional;}
    void observe(std::function<void(size_t,uint64_t,bool)> listener){observation=std::move(listener);}
    int32_t invoke_buffers(size_t fn,const std::vector<int32_t>& arguments,std::vector<std::vector<int32_t>>& memory){if(active || buffers)throw std::logic_error("surface source invocation is not at root");buffers=&memory;depth_limit=64;auto result=invoke(fn,arguments);buffers=nullptr;depth_limit=24;return result;}
};
} // namespace recovery
