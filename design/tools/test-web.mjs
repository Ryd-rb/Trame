// Offline fixture tests. No release authority, machine-code validation or browser emulation.
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
const json=path=>JSON.parse(readFileSync(new URL("../"+path,import.meta.url),"utf8"));
const fixtures=path=>json("examples/web/"+path);
const schema=json("interfaces/web.schema.json");
const valid=(s,x)=>{
  if(s.$ref)return valid(schema.$defs[s.$ref.split("/").at(-1)],x);
  if(s.oneOf)return s.oneOf.filter(a=>valid(a,x)).length===1;
  if(Object.hasOwn(s,"const"))return x===s.const;
  if(s.enum)return s.enum.includes(x);
  switch(s.type){
    case "integer":return Number.isSafeInteger(x)&&x>=s.minimum&&x<=s.maximum;
    case "boolean":return typeof x==="boolean";
    case "string":return typeof x==="string"&&x.length>=(s.minLength??0)&&(!s.pattern||new RegExp(s.pattern).test(x));
    case "array":return Array.isArray(x)&&x.length>=s.minItems&&x.length<=s.maxItems&&x.every((v,i)=>valid(s.items??s.prefixItems[i],v));
    case "object":return x!==null&&typeof x==="object"&&!Array.isArray(x)&&s.required.every(k=>Object.hasOwn(x,k))&&
      Object.keys(x).every(k=>Object.hasOwn(s.properties,k)&&valid(s.properties[k],x[k]));
    default:throw Error("unsupported schema fragment");
  }
};
const check=x=>valid(schema,x);
const app=fixtures("palette.trame");
assert(check(app));
assert(!check({...app,script:"extra"}));
assert(!check({...app,bounds:{...app.bounds,queue:0}}));
assert(!check({...app,logic:{...app.logic,view:[["script","word","arg"]]}}));
// Shape-only dummy references deliberately resolve to no live artifacts.
const art=name=>({name,bytes:0,sha256:"0".repeat(64)});
const stages=["source","preopt","postopt","target","binary","circuit","faults"];
for(const profile of ["web-um16/1","web-app/1"]){
  const request={format:"trame.web-request/1",profile,run:"demo",evidence:["generation-log","challenge-results","test-plan"].map(art),
    stages:stages.map((name,i)=>({name,artifact:i<5?art(name):null,exclusion:i<5?null:"synthetic example"}))};
  for(const name of ["objective","history","contract","review","source","maps","model","tools","bundle","environment","policy"])request[name]=art(name);
  assert(check(request));
  assert(!check({...request,stages:[...request.stages].reverse()}));
  assert(!check({...request,policy:null}));
  assert(!check({...request,format:"um.request/1"}));
  const verdict={format:"trame.web-verdict/1",profile,request:art("request"),checker:art("checker"),bundle:art("bundle"),scope:art("scope"),
    status:"unresolved",stages:[],engines:[],unresolved:[art("gap")],diagnostics:[],released:null};
  assert(check(verdict));
  assert(!check({...verdict,status:"success"}));
  const entry=profile==="web-um16/1"?"core.wasm":"index.html";
  const bundle={format:"trame.web-bundle/1",profile,entry,abi:art("abi"),loader:art("loader"),
    files:[{path:entry,mediaType:entry==="core.wasm"?"application/wasm":"text/html",artifact:art("file")}]};
  assert(check(bundle));assert(!check({...bundle,entry:"../bad"}));
}
const mailbox=fixtures("mailbox.json");
function decode(hex){
  const bytes=Buffer.from(hex,"hex");
  assert.equal(bytes.toString("hex"),hex);
  assert(bytes.length>=8&&bytes.length<=app.bounds.input);
  const tag=bytes.readUInt32LE(),len=bytes.readUInt32LE(4);
  assert.equal(len,bytes.length-8);
  const sizes=new Map([[1,0],[256,2],[257,0],[258,0],[65536,6],[4,7]]);
  assert.equal(sizes.get(tag),len);
  if(tag===65536)assert(bytes.readUInt32LE(8)>0);
  if(tag===4)assert.equal(app.nodes[bytes.readUInt32LE(8)].kind,"canvas");
  return bytes.subarray(8);
}
for(const [,hex] of mailbox.valid)decode(hex);
for(const [name,hex] of mailbox.invalid)assert.throws(()=>decode(hex),undefined,name);
assert.equal(decode(mailbox.valid[1][1]).readUInt16LE(),63488);
assert.equal(decode(mailbox.valid[5][1]).subarray(4).toString("hex"),"0000ff");

const hex=(n,size)=>n.toString(16).padStart(size,"0").toUpperCase();
function evalExpr(e,env){
  if(typeof e==="string"){assert(Object.hasOwn(env,e));return env[e]}
  if(!Array.isArray(e))return e;
  const [op,a,b]=e;
  if(op==="literal")return a;
  const x=evalExpr(a,env);
  if(op==="hex4")return hex(x,4);
  if(op==="not")return !x;
  if(op==="eq")return x===evalExpr(b,env);
  if(op==="rgb565"){
    const r=x>>11,g=x>>5&63,blue=x&31;
    return "#"+hex((r<<3)|(r>>2),2)+hex((g<<2)|(g>>4),2)+hex((blue<<3)|(blue>>2),2);
  }
  throw Error("outside fixture expression subset");
}
const trace=fixtures("trace.json");
const {initial,steps,view}=app.logic, seen=new Set(), deferred=[];
let state=Object.fromEntries(initial),phase="starting",ticket=0,pending=null;
function dispatch([kind,input,code]){
  if(phase==="disposed")return [];
  if(kind==="dispose"){phase="disposed";pending=null;deferred.length=0;return ["revoke clip","unmount"]}
  if(kind==="suspend"){phase="suspended";return []}
  if(kind==="resume"){phase="active";return deferred.splice(0).flatMap(dispatch)}
  if(phase==="suspended"){assert(deferred.length<app.bounds.queue);deferred.push([kind,input,code]);return []}
  const out=[];
  function render(commands){
    for(const [op,id,e] of commands){
      if(op==="copy"){assert.equal(id,app.capabilities[0].id);assert.equal(pending,null);pending=++ticket}
      else assert(app.nodes.some(n=>n.id===id));
      out.push([op,id,evalExpr(e,state)].join(" "));
    }
  }
  if(kind==="init"){phase="active";render(view);return out}
  let on,arg;
  if(kind==="result"){
    if(input!==pending)return [];
    pending=null;on=app.capabilities[0].result;arg=code;
  }else{
    const route=app.routes.find(r=>r.trigger===kind);
    on=route.ok;
    if(kind==="commitHex4"){
      if(/^[a-fA-F0-9]{4}$/.test(input))arg=parseInt(input,16);else on=route.bad;
    }
  }
  const env={...state,arg}, selected=steps.filter(s=>s.on===on&&evalExpr(s.guard,env));
  assert.equal(selected.length,1);
  const [s]=selected;seen.add(s);
  state={...state,...Object.fromEntries(s.writes.map(([n,e])=>[n,evalExpr(e,env)]))};
  render(s.emit);if(s.redraw)render(view);
  return out;
}
for(const [event,...expected] of trace.rows){
  const out=dispatch(event);
  assert.deepEqual([state.packed,state.invalid,state.busy,phase,out],expected,JSON.stringify(event));
}
assert.equal(seen.size,steps.length);
console.log("Web format fixtures passed. Both envelope profiles, "+mailbox.valid.length+" valid and "+mailbox.invalid.length+" invalid mailbox vectors, "+trace.rows.length+" event observations.");
