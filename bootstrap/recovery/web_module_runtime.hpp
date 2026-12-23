#pragma once
#include "web_module.hpp"

namespace recovery {
struct WebModuleReply {uint32_t status=0,phase=0;std::vector<uint8_t> output,state;uint64_t completed=0;bool contained=false;};
// Private synchronous source model. No browser, native child, host grant or
// external procedure is reachable through this path.
class WebModuleMachine {
    const WebModuleSource& source;std::vector<uint8_t> state;uint32_t phase=0;bool dead=false;uint64_t remaining=0,total=0,next_callback=1;
    struct Pending {size_t capability;uint64_t callback;};std::map<uint32_t,Pending> pending;
    struct Hook {uint32_t status=0;bool fault=false;std::vector<uint8_t> output;};
    Hook invoke(size_t hook,const std::vector<uint8_t>& input,uint32_t capacity,bool read_only){
        SystemModels models;models.module_abi=true;models.read_only_statics=read_only;if(source.static_declaration!=SIZE_MAX)models.static_initial.emplace(source.static_declaration,state);
        for(auto& function:source.graph.functions){SystemFunctionModel model;model.identity=source.graph.contracts.at(function.contract).identity;model.ambient_borrow=true;models.functions.emplace(function.contract,std::move(model));}
        SystemMachineLimits bounds;bounds.tasks=1;bounds.frames=64;bounds.registers=262144;bounds.objects=3;bounds.ticks=remaining;bounds.events=1000000;SystemsMachine machine(source.graph,std::move(models),bounds);
        SystemInitialObject in;in.alignment=4;in.bytes=input;in.initialized.assign(input.size(),1);in.allow_empty=true;in.writable=false;SystemInitialObject out;out.alignment=4;out.bytes.resize(capacity);out.initialized.resize(capacity);out.allow_empty=true;out.prefix_only=true;
        std::vector<SystemValue> args={{system_scalar(2),Wide(0,0)},{system_scalar(5),Wide(input.size())},{system_scalar(2),Wide(0,1)},{system_scalar(5),Wide(capacity)}};Hook reply;SystemExecution execution;
        try{execution=machine.run(args,{in,out},{},source.hooks.at(hook));}
        catch(const Error& error){
            // Resource exhaustion in the checker is unresolved, never evidence
            // of a guest rejection. Only these specified guest faults contain.
            static const std::set<std::string> faults={"module-fuel","systems-fault","bounds","alignment","access","uninitialized","boolean","identity","representation","grant"};
            if(!faults.count(error.kind))throw;reply.fault=true;
        }
        if(source.static_declaration!=SIZE_MAX && machine.resources().objects.size()>2)state=machine.resources().objects[2].bytes;
        if(reply.fault)return reply;
        if(execution.completed>remaining)throw std::logic_error("source module completed beyond shared fuel");remaining-=execution.completed;total+=execution.completed;
        if(execution.results.size()!=2 || execution.results[0].type!=system_scalar(4) || execution.results[1].type!=system_scalar(5) || execution.results[0].bits.hi || execution.results[1].bits.hi)reject(0,hook,"module hook returned an invalid tuple");
        uint64_t used=execution.results[1].bits.lo;const auto& output=machine.resources().objects.at(1);if(used>output.prefix || used>capacity){reply.fault=true;return reply;}reply.status=static_cast<uint32_t>(execution.results[0].bits.lo);reply.output.assign(output.bytes.begin(),output.bytes.begin()+static_cast<size_t>(used));return reply;
    }
    void input(const std::vector<uint8_t>& record){
        auto& app=source.boundary;if(record.size()<8 || record.size()>app.bounds.input || web_u32(record.data()+4)!=record.size()-8)reject(0,0,"module input is not exactly one bounded record");uint32_t tag=web_u32(record.data());size_t bytes=record.size()-8;auto data=record.data()+8;
        if(tag>=1 && tag<=4){if(bytes)reject(0,8,"module lifecycle payload is not empty");return;}
        if(tag>=256 && tag<65536){size_t route=(tag-256)/2;bool bad=(tag-256)&1;if(route>=app.routes.size())reject(0,tag,"module input route is not declared");const auto& r=app.routes[route];if(bad){if(r.bad==SIZE_MAX || bytes)reject(0,tag,"module bad route is not declared or has payload");return;}
            if(r.trigger=="activate"){if(bytes)reject(0,8,"module activation payload is not empty");}
            else if(r.trigger=="commitHex4" || r.trigger=="inputU16"){if(bytes!=2)reject(0,8,"module numeric payload is not u16");}
            else if(r.trigger=="toggle" || r.trigger=="focus"){if(bytes!=1 || data[0]>1)reject(0,8,"module Boolean route payload invalid");}
            else if(r.trigger=="resize" || r.trigger=="pointer"){if(bytes!=8)reject(0,8,"module coordinate payload is not a pair");if(r.trigger=="pointer"){auto& node=app.nodes.at(r.source);if(web_u32(data)>=node.width || web_u32(data+4)>=node.height)reject(0,8,"module pointer lies outside the declared canvas");}}
            else web_scalar_text(std::string(reinterpret_cast<const char*>(data),bytes));return;
        }
        if(tag>=65536 && uint64_t(tag)-65536<app.capabilities.size()){
            if(bytes!=6 || !web_u32(data) || data[4]!=1 || data[5])reject(0,8,"ungranted module completion must be exact explicit denial");auto found=pending.find(web_u32(data));if(found==pending.end() || found->second.capability!=tag-65536)reject(0,8,"module completion does not match the captured pending request");return;
        }
        reject(0,tag,"module input tag is not declared");
    }
    void commands(const std::vector<uint8_t>& bytes,bool display_only=false,bool release_only=false){
        if(bytes.size()>source.boundary.bounds.output)reject(0,0,"module output exceeds mailbox");auto staged=pending;uint64_t callback=next_callback;size_t cursor=0,count=0;
        while(cursor<bytes.size()){
            if(bytes.size()-cursor<8)reject(0,cursor,"module output header is truncated");uint32_t tag=web_u32(bytes.data()+cursor),length=web_u32(bytes.data()+cursor+4);cursor+=8;if(length<4 || length>bytes.size()-cursor || tag<1 || tag>11 || (display_only && tag>6) || (release_only && tag!=11))reject(0,cursor,"module command tag, extent or phase effect is invalid");auto data=bytes.data()+cursor;uint32_t destination=web_u32(data);
            if(tag<=6){if(destination>=source.boundary.nodes.size())reject(0,cursor,"module output node is absent");auto& kind=source.boundary.nodes[destination].kind;bool valid=tag==1?kind=="output" || kind=="status":tag==2 || tag==3?kind=="input":tag==4?kind=="canvas":tag==5?kind=="input" || kind=="button" || kind=="check":kind=="check";if(!valid)reject(0,cursor,"module output node kind differs");if(tag==1 || tag==2)web_scalar_text(std::string(reinterpret_cast<const char*>(data+4),length-4));else if(tag==4){if(length!=7)reject(0,cursor,"module color command width differs");}else if(length!=5 || data[4]>1)reject(0,cursor,"module output Boolean invalid");}
            else{
                if(destination>=source.boundary.capabilities.size())reject(0,cursor,"module output capability is absent");if(tag==11){if(length!=4)reject(0,cursor,"module release has trailing bytes");for(auto it=staged.begin();it!=staged.end();)if(it->second.capability==destination)it=staged.erase(it);else ++it;}
                else{const char* kinds[]={"copy","download","fetch","store"};if(source.boundary.capabilities[destination].kind!=kinds[tag-7] || length<8)reject(0,cursor,"module request capability kind/width differs");uint32_t ticket=web_u32(data+4);if(!ticket || staged.count(ticket) || staged.size()==source.boundary.bounds.tickets || callback==UINT64_MAX)reject(0,cursor,"module request ticket is not a fresh bounded allocation");if(tag==7)web_scalar_text(std::string(reinterpret_cast<const char*>(data+8),length-8));if(tag==9 && length!=8)reject(0,cursor,"fixed-scope fetch request must be empty");staged.emplace(ticket,Pending{destination,callback++});}
            }
            cursor+=length;if(++count>source.boundary.bounds.commands)reject(0,cursor,"module command count exceeded");
        }
        pending=std::move(staged);next_callback=callback;
    }
public:
    explicit WebModuleMachine(const WebModuleSource& value):source(value){if(value.static_declaration!=SIZE_MAX)state=value.graph.declarations[value.static_declaration].bytes;}
    uint64_t callback_identity(uint32_t ticket)const{auto found=pending.find(ticket);if(found==pending.end())reject(0,ticket,"module wire ticket has no current capture");return found->second.callback;}
    // Callback object identity is an additional sealed-adapter input; merely
    // presenting a reused numeric wire ticket cannot authorize a completion.
    void completion_identity(uint32_t ticket,uint64_t callback)const{if(callback_identity(ticket)!=callback)reject(0,ticket,"stale module callback lifetime");}
    WebModuleReply dispatch(const std::vector<uint8_t>& record){
        if(dead)reject(0,0,"contained module instance cannot be reused");input(record);uint32_t tag=web_u32(record.data());WebModuleReply result;remaining=1000000;uint64_t before=total;auto end=[&](){result.phase=phase;result.state=state;result.completed=total-before;return result;};auto fail=[&](){result.status=2;result.output.clear();result.contained=dead=true;return end();};
        if(tag==1){if(phase){result.status=1;return end();}if(source.static_declaration!=SIZE_MAX)state=source.graph.declarations[source.static_declaration].bytes;}
        else if(tag==4){if(phase!=1 && phase!=2){result.status=1;return end();}auto call=invoke(4,record,source.boundary.bounds.output,false);if(call.fault || call.status)return fail();commands(call.output,false,true);result.output=std::move(call.output);phase=3;pending.clear();dead=true;return end();}
        else if(tag==3){if(phase!=2){result.status=1;return end();}phase=1;return end();}
        else{if(phase!=1){result.status=1;return end();}if(tag==2){phase=2;return end();}}
        auto rollback=state;
        if(tag>=65536){uint32_t ticket=web_u32(record.data()+8);pending.erase(ticket);auto completion=invoke(3,record,source.boundary.bounds.output,false);if(completion.fault || completion.status || completion.output!=record)return fail();}
        auto call=invoke(tag==1?0:1,record,source.boundary.bounds.output,false);if(call.fault)return fail();if(call.status==1){if(!call.output.empty())return fail();state=std::move(rollback);result.status=1;return end();}if(call.status || call.output.empty() || call.output[0]>1)return fail();bool redraw=call.output[0]!=0;result.output.assign(call.output.begin()+1,call.output.end());
        if(redraw){auto view=invoke(2,{},static_cast<uint32_t>(source.boundary.bounds.output-result.output.size()),true);if(view.fault || view.status)return fail();commands(view.output,true);result.output.insert(result.output.end(),view.output.begin(),view.output.end());}
        commands(result.output);phase=1;return end();
    }
};
inline uint64_t replay_web_module(const WebModuleSource& source,const std::vector<uint8_t>& image,const std::vector<uint8_t>& map,const std::vector<uint8_t>& sites,const std::vector<std::vector<uint8_t>>& records,const std::vector<uint64_t>& captures={}){
    verify_web_module_wasm(source,image,map,sites);if(records.empty() || records.size()>4096)unsupported(0,0,"module replay requires1..4096 records");WebModuleMachine reference(source);WebWasmMachine actual(image,1000000000);uint32_t sequence=1;uint64_t aggregate=0;
    if(!captures.empty() && captures.size()!=records.size())reject(0,0,"module replay callback capture count differs");
    for(size_t j=0;j<records.size();++j){const auto& record=records[j];if(record.size()<8 || record.size()>source.boundary.bounds.input)reject(j,0,"module replay record extent differs");if(record.size()>67108864-aggregate)unsupported(j,0,"module replay records exceed64MiB");aggregate+=record.size();uint32_t tag=web_u32(record.data());uint64_t capture=captures.empty()?0:captures[j];if(tag>=65536){if(record.size()<14 || !capture)reject(j,0,"completion replay needs its separately captured callback allocation identity");reference.completion_identity(web_u32(record.data()+8),capture);}else if(capture)reject(j,0,"noncompletion replay carries a callback allocation identity");auto expected=reference.dispatch(record);std::copy(record.begin(),record.end(),actual.memory.begin());auto reply=actual.dispatch(tag,0,static_cast<uint32_t>(record.size()),sequence);if(reply[0]!=expected.status || reply[1]!=source.boundary.bounds.input || reply[2]!=expected.output.size() || reply[3]!=sequence)throw Error("divergence",j,0,"actual module reply differs from independent source transition");compare_bytes(std::vector<uint8_t>(actual.memory.begin()+reply[1],actual.memory.begin()+reply[1]+reply[2]),expected.output.data(),expected.output.size(),"actual module ordered output versus original source");if(!expected.contained){if(web_u32(actual.memory.data()+source.arena)!=expected.phase)throw Error("divergence",j,source.arena,"actual module lifecycle phase differs");for(size_t b=0;b<expected.state.size();++b)if(actual.memory[source.storage+b]!=expected.state[b])throw Error("divergence",j,b,"actual module static state first differs");}++sequence;if(expected.contained && j+1!=records.size())reject(j+1,0,"replay continues after a contained module fault");}
    return actual.steps();
}
} // namespace recovery
