// Chapter 16. Closed, public test vector. This script can never issue a release.
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {readFileSync, mkdirSync, writeFileSync, realpathSync} from 'node:fs';
import {resolve, join, relative, dirname, basename, sep, isAbsolute} from 'node:path';
import {fileURLToPath} from 'node:url';
import {isDeepStrictEqual as same} from 'node:util';
import {decode, encode, evaluate, run} from './um16.mjs';

const root=fileURLToPath(new URL('../',import.meta.url));
const read=file=>readFileSync(join(root,file));
const jsonBytes=v=>Buffer.from(JSON.stringify(v,null,2)+'\n');
const digest=b=>createHash('sha256').update(b).digest('hex');
const ref=(name,bytes)=>({name,bytes:bytes.length,sha256:digest(bytes)});
const roles=['source','preopt','postopt','target','binary'];
const order=[...roles,'circuit','faults'];
const toolNames=['compiler','generator','runner','checker','environment','policy'];
const evidence=['generation-log','challenge-results','test-plan'];
const leaf={
  objective:'examples/split/objective.json', contract:'examples/split/contract.json',
  model:'spec/02-um16.md', compiler:'tools/um16.mjs', runner:'tools/replay-example.mjs',
  checker:'tools/test-exchange.mjs', mutations:'fixtures/mutations.json',
  ...Object.fromEntries(roles.slice(0,4).map(s=>[s,'examples/split/split.trame']))
};
const names=['history','independent','challenge-log','review','generator','environment','policy',
  'tools','generation-log','challenge-results','test-plan','request','verdict'];
const load=()=>new Map([...Object.entries(leaf).map(([k,p])=>[k,read(p)]),
  ...names.map(k=>[k,read('examples/exchange/'+k+'.json')])]);
const schema=JSON.parse(read('interfaces/um1.schema.json')).$defs;
const expected=JSON.parse(read('examples/split/expected.json'));
const gold=JSON.parse(read('examples/split/replay.json')).stages;

// This fixture has a unique whitespace and escape convention. Re-encoding
// rejects duplicate keys, alternate numeric spellings and noncanonical bytes.
// A production receiver accepts all legal chapter 07 spellings.
function parse(bytes){
  assert(bytes.length<=4194304);
  const x=JSON.parse(new TextDecoder('utf-8',{fatal:true,ignoreBOM:true}).decode(bytes));
  assert(bytes.equals(jsonBytes(x)),'noncanonical fixture bytes');
  function scalars(v){
    if(typeof v==='string')assert(v.isWellFormed(),'scalar string');
    if(typeof v==='number')assert(Number.isSafeInteger(v)&&v>=0);
    if(v&&typeof v==='object')for(const [k,a] of Object.entries(v)){assert(k.isWellFormed());scalars(a)}
  }
  scalars(x);
  return x;
}
function matches(s,x){
  if(s.$ref)return matches(schema[s.$ref.split('/').at(-1)],x);
  if(s.oneOf)return s.oneOf.filter(a=>matches(a,x)).length===1;
  if(Object.hasOwn(s,'const'))return same(s.const,x);
  if(s.enum)return s.enum.includes(x);
  if(s.type==='integer')return Number.isSafeInteger(x)&&x>=s.minimum&&x<=s.maximum;
  if(s.type==='string')return typeof x==='string'&&[...x].length>=(s.minLength??0)&&
    (!s.pattern||new RegExp(s.pattern).test(x));
  if(s.type==='array')return Array.isArray(x)&&x.length>=s.minItems&&x.length<=s.maxItems&&
    x.every((a,i)=>matches(s.prefixItems?.[i]??s.items,a));
  if(s.type==='object')return x!==null&&typeof x==='object'&&!Array.isArray(x)&&
    s.required.every(k=>Object.hasOwn(x,k))&&
    Object.entries(x).every(([k,v])=>Object.hasOwn(s.properties,k)&&matches(s.properties[k],v));
  return false;
}
function check(store){
  const readJSON=name=>parse(store.get(name));
  const get=(name,kind)=>{
    const x=readJSON(name);
    assert(matches(schema[kind],x),name+' schema');
    return x;
  };
  const requireRef=(r,name)=>{
    assert(store.has(name)&&same(ref(name,store.get(name)),r),'binding '+name);
  };
  const objective=get('objective','Objective'), contract=get('contract','Contract');
  const critic=get('independent','Contract'), review=get('review','Review');
  const request=get('request','Request'), verdict=get('verdict','Verdict');
  const original=JSON.parse(read(leaf.objective));
  assert(same(objective,original)&&objective.origin==='example'&&objective.parent===null,'origin');
  assert(same(readJSON('history'),[ref('objective',store.get('objective'))]),'history');
  assert.equal(contract.objective,objective.id);
  assert.equal(contract.revision,1);
  assert.equal(contract.maxTicks,16);
  assert(same({...critic,outputs:null},{...contract,outputs:null}),'critic scope');
  assert.equal(review.outcome,'aligned');
  assert.equal(review.identity,'public-comparison');
  assert.deepEqual(readJSON('challenge-log').map(x=>Object.keys(x)),Array(3).fill(['actor','claim','method','witness','finding']));
  for(const a of readJSON('challenge-log'))assert(Object.values(a).every(s=>typeof s==='string'&&s));
  const text=Buffer.from(objective.text);
  const clauses=[
    ['For every unsigned 16-bit integer k,',['/input']],
    ['return the ordered triple (0, k, 2048 - k) when k is at most 2048',['/outputs/0','/outputs/1','/outputs/2']],
    ['and (1, 0, 0) otherwise.',['/outputs/0','/outputs/1','/outputs/2']],
    ['Use no data memory or external services.',['/effects']],
    ['Finish within 16 logical ticks.',['/maxTicks']]
  ];
  let offset=0;
  assert.equal(review.clauseMap.length,clauses.length);
  for(const [i,[spelling,claims]] of clauses.entries()){
    const m=review.clauseMap[i];
    assert(m.start===offset&&m.end===offset+Buffer.byteLength(spelling)&&
      text.subarray(m.start,m.end).toString()===spelling&&same(m.claims,claims),'clause map');
    offset=m.end+1;
  }
  assert.equal(offset,text.length+1);
  for(const field of ['objective','contract','independent'])requireRef(review[field],field);
  requireRef(review.challengeLog,'challenge-log');
  for(const field of ['objective','history','contract','review','model','tools'])requireRef(request[field],field);
  assert.equal(request.run,'public-split-1');
  assert(same(request.stages.map(s=>s.name),order),'stage order');
  for(const {name,artifact,exclusion} of request.stages){
    if(roles.includes(name)){assert.equal(exclusion,null);requireRef(artifact,name)}
    else assert(artifact===null&&exclusion===expected.absent[name],'exclusion');
  }
  const tools=readJSON('tools');
  assert.deepEqual(Object.keys(tools),toolNames);
  for(const field of toolNames)requireRef(tools[field],field);
  assert.equal(request.evidence.length,evidence.length);
  evidence.forEach((role,i)=>requireRef(request.evidence[i],role));
  const plan=readJSON('test-plan');
  assert(same(plan.stages,request.stages)&&same(plan.domain,[0,65535])&&plan.step===1,'test plan');
  const log=readJSON('generation-log'),challenge=readJSON('challenge-results');
  requireRef(log.candidate,'source');
  requireRef(challenge.controls,'mutations');
  assert.equal(log.mode,'public-import');
  assert.equal(log.blindReview,false);
  assert.equal(log.modelCalls,0);
  assert.equal(readJSON('policy').release,false);
  assert.equal(readJSON('generator').model,null);
  assert.equal(readJSON('environment').profile,'UM16');
  requireRef(verdict.request,'request');requireRef(verdict.checker,'checker');
  assert(verdict.status==='reject'&&verdict.released===null&&
    same(verdict.diagnostics.map(d=>d.code),['intent.example','review.missing']),'example release');
  assert(same(verdict.stages,gold),'stage summaries');
  for(const s of verdict.stages)requireRef(s.replay,s.stage+'-stream');
  for(const name of roles.slice(0,4))assert(encode(get(name,'Program').code).equals(store.get('binary')),'subject '+name);
  assert(store.get('binary').toString('hex')===expected.binaryHex,'exact image');

  // Follow every nested Artifact from the verdict. Never concatenate a supplied
  // name to an input path. Each role has a preloaded byte string.
  const seen=new Set(), active=new Set();
  function visit(key){
    assert(!active.has(key),'reference cycle');
    if(seen.has(key))return;
    seen.add(key);active.add(key);
    function walk(v){
      if(!v||typeof v!=='object')return;
      if(Object.hasOwn(v,'sha256')){
        assert(matches(schema.Artifact,v),'artifact schema');requireRef(v,v.name);visit(v.name);
      }else for(const item of Object.values(v))walk(item);
    }
    if(names.includes(key)||leaf[key]?.endsWith('.json')||leaf[key]?.endsWith('.trame'))walk(readJSON(key));
    active.delete(key);
  }
  visit('verdict');assert.equal(seen.size,store.size,'unreferenced data');
  // The fixture is fully frozen. This final comparison also pins private
  // attachment contents that have no public wire schema.
  for(const [k,bytes] of load())assert(store.get(k).equals(bytes),'changed fixture '+k);
}

// Write streams from the model. Separate fixed split checks below reconstruct
// expected rows and labels directly, without using a supplied path summary.
function replay(store){
  const obj=k=>parse(store.get(k));
  const author=obj('contract'), alternative=obj('independent');
  const controls=obj('mutations'), challenges=obj('challenge-results');
  assert.deepEqual(challenges.rejected,controls.mutations.map(m=>[m.id,m.first]));
  const source=obj('source').code;
  for(const m of controls.mutations){
    const changed=structuredClone(source);changed[m.index]=m.replace;
    let k=0;
    while(k<65536&&same(run(changed,k).result,evaluate(author,k)))k++;
    assert.equal(k,m.first);
  }
  const dead=structuredClone(source);
  for(const edit of controls.reachability.edits)dead[edit.index]=edit.replace;
  assert.deepEqual(challenges.dead,controls.reachability.unreachable);
  const actual=new Set();
  for(let k=0;k<65536;k++){
    const a=evaluate(author,k),b=evaluate(alternative,k), d=run(dead,k);
    assert(same(a,b)&&same(a,d.result),'contract mismatch '+k);
    assert(k<=2048 ? b[0]===0&&b[1]===k&&b[1]+b[2]===2048 : same(b,[1,0,0]));
    assert.equal(d.ticks,k<=2048?6:5);
    for(const [pc,kind] of d.branches)if(pc===challenges.dead.pc)actual.add(kind);
  }
  assert.deepEqual([...actual],['zero']);
  store.set('binary',encode(source));
  for(const stage of roles){
    const code=stage==='binary'?decode(store.get('binary')):obj(stage).code;
    const rows=Buffer.alloc(gold.find(s=>s.stage===stage).replay.bytes);
    let at=0;
    for(let k=0;k<65536;k++){
      const trace=run(code,k);
      rows.writeUInt16LE(k,at);at+=2;
      for(const value of trace.result){rows.writeUInt16LE(value,at);at+=2}
      rows[at++]=trace.ticks;
      const branch=new Map(trace.branches);
      for(const pc of trace.path){
        const op=code[pc][0];
        rows[at++]=pc;rows[at++]=op==='ret'?4:op==='jmp'?3:op==='br0'?(branch.get(pc)==='zero'?1:2):0;
      }
    }
    assert.equal(at,rows.length);
    checkRows(rows);
    store.set(stage+'-stream',rows);
  }
}
function checkRows(rows){
  const left=Buffer.from([0,0,1,0,2,2,3,0,4,0,5,4]);
  const right=Buffer.from([0,0,1,0,2,1,6,0,7,4]);
  let at=0;
  for(let k=0;k<65536;k++){
    const path=k<=2048?left:right;
    assert.equal(rows.readUInt16LE(at),k,'record index');
    assert(rows.readUInt16LE(at+2)===(k<=2048?0:1)&&rows.readUInt16LE(at+4)===(k<=2048?k:0)&&
      rows.readUInt16LE(at+6)===(k<=2048?2048-k:0),'result');
    assert.equal(rows[at+8],path.length/2,'ticks');
    assert(path.equals(rows.subarray(at+9,at+9+path.length)),'path');
    at+=9+path.length;
  }
  assert.equal(at,rows.length,'end of stream');
}
const store=load();
replay(store);check(store);
let controls=0;
function mutate(key,edit,pattern){
  const copy=new Map(store), doc=parse(copy.get(key));
  edit(doc);copy.set(key,jsonBytes(doc));
  assert.throws(()=>check(copy),pattern);
  controls++;
}
mutate('objective',v=>v.origin='human',/origin/);
mutate('history',v=>v.push(v[0]),/history/);
mutate('independent',v=>v.maxTicks=17,/critic scope/);
mutate('review',v=>v.clauseMap[2].end++,/clause map/);
mutate('request',v=>v.stages.reverse(),/stage order/);
mutate('request',v=>v.stages[5].exclusion='pending',/exclusion/);
mutate('request',v=>v.evidence[0]=v.evidence[1],/binding generation-log/);
mutate('request',v=>v.model.bytes++,/binding model/);
mutate('verdict',v=>v.checker=v.request,/binding checker/);
mutate('verdict',v=>v.stages[0].edges[2].count++,/stage summaries/);
mutate('verdict',v=>v.stages[4].replay=v.stages[3].replay,/stage summaries/);
mutate('verdict',v=>{v.status='eligible';v.diagnostics=[];v.released=ref('binary',store.get('binary'))},/example release/);
mutate('verdict',v=>v.unexpected=true,/verdict schema/);
const changed=new Map(store), binary=Buffer.from(store.get('binary'));
binary[8]^=1;changed.set('binary',binary);
assert.throws(()=>check(changed),/binding binary/);controls++;
const bad=Buffer.from(store.get('binary-stream'));
for(const [off,what] of [[21,/record index/],[2,/result/],[8,/ticks/],[10,/path/]]){
  bad[off]^=1;assert.throws(()=>checkRows(bad),what);bad[off]^=1;controls++;
}
assert.throws(()=>checkRows(Buffer.concat([bad,Buffer.of(0)])),/end of stream/);controls++;
assert.throws(()=>parse(Buffer.from('{"id":"a","\\u0069d":"b"}')),/noncanonical/);controls++;

const args=process.argv.slice(2);
if(args.length){
  assert(args.length===2&&args[0]==='--export','Expected --export NEW_DIRECTORY');
  const dest=resolve(args[1]);
  const file=join(realpathSync(dirname(dest)),basename(dest));
  const rel=relative(realpathSync(root),file);
  assert(isAbsolute(rel)||rel==='..'||rel.startsWith('..'+sep),'Keep fixtures outside the frozen design');
  mkdirSync(file);
  for(const [key,bytes] of store)writeFileSync(join(file,key),bytes,{flag:'wx'});
  console.log('Exported public test data only. Begin with the file named verdict.');
}
console.log('Public M1 exchange passed with '+store.size+' artifacts, five full streams and '+controls+' negative controls. Example release rejected.');
