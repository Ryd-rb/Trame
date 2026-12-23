#pragma once
#include "web_vm.hpp"

namespace recovery {
// Reviewed normative artifact bytes, independently retained in this source.
// They pin a baseline; equality does not prove JavaScript or DOM semantics.
inline std::string web_lf(std::string text){text.erase(std::remove(text.begin(),text.end(),'\r'),text.end());return text;}
inline const std::string& web_page_pin(){static const std::string bytes=web_lf(R"TRAME(<!doctype html>
<html lang="en"><head><meta charset="utf-8">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; connect-src 'self'; style-src 'unsafe-inline'; base-uri 'none'; form-action 'none'">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Trame</title>
<style>
:root{color-scheme:light dark;font:112.5%/1.5 system-ui,sans-serif}
body{margin:0 auto;padding:clamp(1rem,5vw,4rem);max-width:48rem}
main,section,li{display:grid;gap:1rem}
input,button{box-sizing:border-box;font:inherit;max-width:100%;padding:.55rem .85rem}
button{cursor:pointer}canvas{max-width:100%;height:auto}
[aria-invalid=true]{outline:3px solid #de5700}
:focus-visible{outline:3px solid #579fea;outline-offset:3px}
output,div{overflow-wrap:anywhere;white-space:pre-wrap}
</style>
<script defer src="adapter.js"></script></head>
<body><p id="notice" role="status">Loading Trame application...</p><main id="root"></main></body></html>
)TRAME");return bytes;}
inline const std::string& web_adapter_pin(){static const std::string bytes=web_lf(R"TRAME("use strict";
(()=>{
const [pages,limit,input,output,maximum,slots,length,hash,nodes,routes,ports]=@DATA@;
const root=document.getElementById("root"),notice=document.getElementById("notice");
const controls=[],fifo=[],pending=new Map(),instance={},decoder=new TextDecoder("utf-8",{fatal:true,ignoreBOM:true});
const encoder=new TextEncoder(),listeners=new AbortController(),observers=[];
let wasm,sequence=1,live=true,running=false,ready=false,paused=false,users=0,closing=false;
let background=false,wantPause=document.hidden;
function need(ok){if(!ok)throw Error("Contract");}
function stop(message){
 if(!live)return;
 live=false;ready=false;listeners.abort();
 for(const observer of observers)observer.disconnect();
 observers.length=0;pending.clear();fifo.length=0;controls.length=0;
 root.replaceChildren();notice.textContent=message;
}
function fail(){stop("The application stopped safely. Reload to restart.");}
function listen(target,event,action){
 target.addEventListener(event,e=>{if(live)try{action(e);}catch{fail();}},{signal:listeners.signal});
}
function data(bytes){return new DataView(bytes.buffer,bytes.byteOffset,bytes.byteLength);}
function pair(x,y){
 for(const n of [x,y])need(Number.isInteger(n)&&n>=0&&n<=4294967295);
 const b=new Uint8Array(8),v=data(b);
 v.setUint32(0,x,true);v.setUint32(4,y,true);return b;
}
function word(n){
 need(Number.isInteger(n)&&n>=0&&n<=65535);
 return Uint8Array.of(n&255,n>>>8);
}
function denied(request){
 if(!live||request.instance!==instance||pending.get(request.ticket)!==request||request.queued)return;
 request.queued=true;
 const b=new Uint8Array(6),v=data(b);
 v.setUint32(0,request.ticket,true);v.setUint16(4,1,true);
 fifo.push([65536+request.port,b,request]);drain();
}
function decode(b,disposing){
 const v=data(b),items=[],fresh=new Set();
 for(let i=0;i<b.length;){
  need(items.length<maximum&&i+12<=b.length);
  const t=v.getUint32(i,true),n=v.getUint32(i+4,true),id=v.getUint32(i+8,true);
  need(n>=4&&n<=b.length-i-8&&t>=1&&t<=11&&(!disposing||t===11));
  const value=b.slice(i+12,i+8+n);
  if(t<=6){
   need(id<nodes.length);
   const k=nodes[id][0];
   need([[],[3,4],[1],[1],[5],[1,2,9],[9]][t].includes(k));
   if(t<=2)items.push([t,id,decoder.decode(value)]);
   else if(t===4){need(value.length===3);items.push([t,id,value]);}
   else{need(value.length===1&&value[0]<=1);items.push([t,id,value[0]]);}
  }else if(t===11){
   need(id<ports.length&&value.length===0);items.push([t,id]);
  }else{
   need(ports[id]===t-6&&value.length>=4&&pending.size+fresh.size<slots);
   const ticket=data(value).getUint32(0,true);
   need(ticket!==0&&!fresh.has(ticket)&&!pending.has(ticket));fresh.add(ticket);
   const bytes=value.slice(4);
   if(t===7)decoder.decode(bytes);
   if(t===9)need(bytes.length===0);
   items.push([t,id,{instance,port:id,ticket,bytes,queued:false}]);
  }
  i+=8+n;
 }
 return items;
}
function apply([t,id,v]){
 if(t===11)return;
 if(t>=7){
  pending.set(v.ticket,v);
  queueMicrotask(()=>{try{denied(v);}catch{fail();}});return;
 }
 const e=controls[id];
 if(t===1)e.textContent=v;
 if(t===2)e.value=v;
 if(t===3)e.setAttribute("aria-invalid",String(!!v));
 if(t===4){
  const c=e.getContext("2d");need(c&&!c.isContextLost?.());
  c.fillStyle="rgb("+v.join(",")+")";c.fillRect(0,0,e.width,e.height);
 }
 if(t===5&&v)e.focus();
 if(t===6)e.checked=!!v;
}
function send(tag,payload=new Uint8Array()){
 const memory=wasm.memory.buffer,n=payload.length+8;
 const view=new Uint8Array(memory,0,n);
 need(memory.byteLength===pages*65536&&n<=input);
 view.set(pair(tag,payload.length));view.set(payload,8);
 const r=wasm.dispatch(tag,0,n,sequence);
 need(Array.isArray(r)&&r.length===4&&r.every(Number.isInteger));
 const [status,offset,size,reply]=r.map(x=>x>>>0);
 need(wasm.memory.buffer===memory&&reply===sequence&&offset===input&&size<=output&&(!status||!size));
 const copied=new Uint8Array(memory,input,size).slice();sequence=(sequence+1)>>>0;
 if(status===1&&tag>=256&&tag<65536){notice.textContent="Input rejected.";return;}
 need(status===0);
 const commands=decode(copied,tag===4);
 for(const command of commands){if(!live)return;apply(command);}
}
function drain(){
 if(!ready||running||!live)return;
 running=true;
 try{
  while(live){
   if(closing){send(4);stop("");break;}
   if(paused!==wantPause){send(wantPause?2:3);paused=!paused;continue;}
   if(paused||!fifo.length)break;
   const [tag,b,request]=fifo.shift();
   if(request){
    need(pending.get(request.ticket)===request&&request.queued);pending.delete(request.ticket);
   }else users--;
   send(tag,b);
  }
 }catch{fail();}finally{running=false;}
}
function route(i,b){
 if(!live||closing)return;
 if(users>=limit){notice.textContent="Queue full. Try again.";return;}
 const bad=b===null||b.length+8>input;
 need(!bad||routes[i][2]===1);
 fifo.push([256+i*2+Number(bad),bad?new Uint8Array():b,null]);users++;drain();
}
function scalar(s){
 if(typeof s!=="string"||s.length+8>input)return null;
 for(const c of s){const v=c.codePointAt(0);if(v>=55296&&v<=57343)return null;}
 return encoder.encode(s);
}
function bind([id,kind],i){
 const e=controls[id],push=b=>route(i,b);
 if(kind===1)listen(e,"change",()=>push(/^[0-9a-fA-F]{4}$/.test(e.value)?word(parseInt(e.value,16)):null));
 if(kind===2)listen(e,"input",()=>push(/^(0|[1-9][0-9]{0,4})$/.test(e.value)&&Number(e.value)<=65535?word(Number(e.value)):null));
 if(kind===3)listen(e,"click",()=>push(new Uint8Array()));
 if(kind===4)listen(e,"change",()=>push(Uint8Array.of(+e.checked)));
 if(kind===5)listen(e,"input",x=>{if(!x.isComposing)push(scalar(e.value));});
 if(kind===6){
  const observer=new ResizeObserver(()=>{if(live)try{push(pair(e.clientWidth,e.clientHeight));}catch{fail();}});
  observers.push(observer);observer.observe(e);
 }
 if(kind===7){listen(e,"focus",()=>push(Uint8Array.of(1)));listen(e,"blur",()=>push(Uint8Array.of(0)));}
 if(kind===8)listen(e,"keydown",x=>{if(x.key==="Enter"&&!x.isComposing)push(scalar(e.value));});
 if(kind===9)listen(e,"keydown",x=>push(scalar(x.key)));
 if(kind===10)listen(e,"pointerdown",x=>{
  const r=e.getBoundingClientRect();
  const a=Math.floor((x.clientX-r.left)*e.width/r.width),b=Math.floor((x.clientY-r.top)*e.height/r.height);
  push(a>=0&&a<e.width&&b>=0&&b<e.height?pair(a,b):null);
 });
 if(kind===11)listen(e,"compositionend",x=>push(scalar(x.data)));
}
function mount(){
 const tags=["","input","button","output","div","canvas","section","ol","li","input"];
 for(const [kind,parent,width,height,codes] of nodes){
  const e=document.createElement(tags[kind]),label=codes.map(c=>String.fromCodePoint(c)).join("");
  e.setAttribute("aria-label",label);
  if(kind===1)e.placeholder=label;
  if(kind===2)e.textContent=label;
  if(kind===4){e.setAttribute("role","status");e.setAttribute("aria-live","polite");}
  if(kind===5){e.width=width;e.height=height;e.textContent=label;listen(e,"contextlost",fail);}
  if(kind===6)e.setAttribute("role","group");
  if(kind===9)e.type="checkbox";
  (parent?controls[parent-1]:root).append(e);controls.push(e);
 }
 routes.forEach(bind);
}
function visibility(){wantPause=background||document.hidden;drain();}
async function start(){
 listen(document,"visibilitychange",visibility);
 listen(window,"pagehide",e=>{
  if(e.persisted){background=true;visibility();}
  else{closing=true;if(ready)drain();else stop("");}
 });
 listen(window,"pageshow",()=>{background=false;visibility();});
 const response=await fetch("program.wasm",{cache:"no-store",credentials:"omit",mode:"same-origin",redirect:"error"});
 need(response.status===200&&response.headers.get("content-type")==="application/wasm");
 const bytes=await response.arrayBuffer();need(bytes.byteLength===length);
 const digest=new Uint8Array(await crypto.subtle.digest("SHA-256",bytes));
 need(Array.from(digest,x=>x.toString(16).padStart(2,"0")).join("")===hash);
 const result=await WebAssembly.instantiate(bytes,{});
 if(!live)return;
 wasm=result.instance.exports;mount();notice.textContent="";
 running=true;send(1);running=false;ready=true;drain();
}
start().catch(fail);
})();
)TRAME");return bytes;}
inline std::vector<uint32_t> web_label_scalars(const std::string& text){web_scalar_text(text);std::vector<uint32_t> result;for(size_t cursor=0;cursor<text.size();){uint32_t first=static_cast<unsigned char>(text[cursor++]);if(first<128){result.push_back(first);continue;}unsigned count=first<224?1:first<240?2:3;uint32_t value=first&(count==1?31:count==2?15:7);for(unsigned j=0;j<count;++j)value=(value<<6)|(static_cast<unsigned char>(text[cursor++])&63);result.push_back(value);}return result;}
inline std::string web_adapter_data(const WebRulesProgram& source,const std::vector<uint8_t>& wasm){
    std::string data="[";for(uint64_t value:std::array<uint64_t,7>{source.bounds.pages,source.bounds.queue,source.bounds.input,source.bounds.output,source.bounds.commands,source.bounds.tickets,wasm.size()})data+=std::to_string(value)+',';data+='"'+sha256(wasm)+"\",[";static const std::map<std::string,unsigned> kinds={{"input",1},{"button",2},{"output",3},{"status",4},{"canvas",5},{"group",6},{"list",7},{"item",8},{"check",9}};for(size_t j=0;j<source.nodes.size();++j){if(j)data+=',';auto& node=source.nodes[j];data+='['+std::to_string(kinds.at(node.kind))+','+std::to_string(node.parent==SIZE_MAX?0:node.parent+1)+','+std::to_string(node.width)+','+std::to_string(node.height)+",[";auto scalars=web_label_scalars(node.label);for(size_t n=0;n<scalars.size();++n){if(n)data+=',';data+=std::to_string(scalars[n]);}data+="]]";}data+="],[";static const std::map<std::string,unsigned> triggers={{"commitHex4",1},{"inputU16",2},{"activate",3},{"toggle",4},{"text",5},{"resize",6},{"focus",7},{"submit",8},{"key",9},{"pointer",10},{"composition",11}};for(size_t j=0;j<source.routes.size();++j){if(j)data+=',';auto& route=source.routes[j];data+='['+std::to_string(route.source)+','+std::to_string(triggers.at(route.trigger))+','+(route.bad==SIZE_MAX?"0":"1")+']';}data+="],[";static const std::map<std::string,unsigned> ports={{"copy",1},{"download",2},{"fetch",3},{"store",4}};for(size_t j=0;j<source.capabilities.size();++j){if(j)data+=',';data+=std::to_string(ports.at(source.capabilities[j].kind));}return data+"]]";
}
inline std::string web_expected_adapter(const WebRulesProgram& source,const std::vector<uint8_t>& wasm){auto text=web_adapter_pin();size_t at=text.find("@DATA@");if(at==std::string::npos || text.find("@DATA@",at+6)!=std::string::npos)throw std::logic_error("reviewed adapter substitution marker count differs");text.replace(at,6,web_adapter_data(source,wasm));if(text.size()>4194304)unsupported(0,0,"W2 adapter exceeds4MiB");return text;}
inline void verify_web_assets(const WebRulesProgram& source,const std::vector<uint8_t>& wasm,const std::vector<uint8_t>& page,const std::vector<uint8_t>& adapter){auto expected=web_expected_adapter(source,wasm);auto& html=web_page_pin();compare_bytes(page,reinterpret_cast<const uint8_t*>(html.data()),html.size(),"reviewed immutable browser page");compare_bytes(adapter,reinterpret_cast<const uint8_t*>(expected.data()),expected.size(),"reviewed adapter and independently reconstructed source/Wasm substitution");}
inline void check_web_files(const std::map<std::string,std::vector<uint8_t>>& files){auto lengths=word_file(files.at("lengths.bin"));if(lengths.size()==2){check_web_module_files(files);return;}if(lengths.size()!=1 || !lengths[0] || lengths[0]!=files.at("sources.bin").size())reject(0,0,"W2 original source partition differs");require_single_input(files.at("input.trc"),"web-app/1");auto source=WebRulesReader().read(files.at("sources.bin"));verify_web_wasm(source,files.at("linked.trame"),files.at("program.wasm"),files.at("map.bin"),files.at("sites.trc"));WebWasmMachine decoded(files.at("program.wasm"));verify_web_assets(source,files.at("program.wasm"),files.at("index.html"),files.at("adapter.js"));same_words(word_file(files.at("build.bin")),{files.at("linked.trame").size(),files.at("program.wasm").size(),files.at("sites.trc").size(),files.at("index.html").size(),files.at("map.bin").size(),files.at("adapter.js").size(),12},"browser application evidence");}
} // namespace recovery
