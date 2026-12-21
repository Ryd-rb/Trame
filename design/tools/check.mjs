// Offline consistency and fixture checks. This utility cannot issue a certificate.
import assert from 'node:assert/strict';
import { readFileSync, readdirSync, statSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { join, dirname, relative, resolve } from 'node:path';
import { createHash } from 'node:crypto';
import { execFileSync } from 'node:child_process';
import { decode, encode, evaluate, run } from './um16.mjs';
const root=fileURLToPath(new URL('../',import.meta.url));
const read=f=>readFileSync(join(root,f),'utf8');
const json=f=>JSON.parse(read(f));
const walk=d=>readdirSync(d).flatMap(name=>{const p=join(d,name); return statSync(p).isDirectory()?walk(p):[relative(root,p).replaceAll('\\','/')];});
const files=walk(root);
for(const f of files){
  if(f.endsWith('.json')) json(f);
  if(!f.endsWith('.md')) continue;
  const md=read(f);
  assert(!md.includes('\ufffd') && md.split('\n').filter(l=>l.startsWith('```')).length%2===0,f);
  for(const [,link] of md.matchAll(/\]\(([^)#]+)(?:#[^)]*)?\)/g)) {
    if(link.startsWith('https://'))continue;
    const dest=relative(root,resolve(root,dirname(f),link)).replaceAll('\\','/');
    assert(files.includes(dest),f+' unresolved link '+link);
  }
}
if(files.includes('SHA256SUMS')){
  const recorded=new Set();
  for(const line of read('SHA256SUMS').trimEnd().split(/\r?\n/)){
    const [digest,path]=line.split('  ');
    assert(files.includes(path) && !recorded.has(path) && path!=='SHA256SUMS',path);
    recorded.add(path);
    assert.equal(createHash('sha256').update(readFileSync(join(root,path))).digest('hex'),digest,path);
  }
  assert.equal(recorded.size,files.length-1,'unexpected package contents');
}
// Validate the small subset of JSON Schema used by this package's examples.
// This is not a general schema validator. The production protocol also needs
// the duplicate-key and lexical constraints defined in chapter 07.
const schema=json('interfaces/um1.schema.json');
function valid(s,x){
  if(s.$ref) return valid(schema.$defs[s.$ref.split('/').at(-1)],x);
  if(s.oneOf) return s.oneOf.filter(a=>valid(a,x)).length===1;
  if(Object.hasOwn(s,'const'))return JSON.stringify(x)===JSON.stringify(s.const);
  if(s.enum)return s.enum.includes(x);
  if(s.type==='array')return Array.isArray(x)&&x.length>=s.minItems&&x.length<=s.maxItems&&
    x.every((v,i)=>valid(s.prefixItems?.[i]??s.items,v));
  if(s.type==='object')return x!==null && typeof x==='object' && !Array.isArray(x) &&
    s.required.every(k=>Object.hasOwn(x,k)) &&
    Object.keys(x).every(k=>Object.hasOwn(s.properties,k) && valid(s.properties[k],x[k]));
  if(s.type==='integer')return Number.isSafeInteger(x)&&x>=s.minimum&&x<=s.maximum;
  if(s.type==='string')return typeof x==='string' && x.length>=(s.minLength??0) && (!s.pattern||new RegExp(s.pattern).test(x));
  throw new Error('schema fragment not supported');
}
for(const [,key] of JSON.stringify(schema).matchAll(/"#\/\$defs\/([^"]+)"/g))assert(Object.hasOwn(schema.$defs,key),key);
const ex=f=>json('examples/split/'+f+'.json');
const [objective,contract,program,expected]=['objective','contract','program','expected'].map(ex);
for(const sample of [objective,contract,program])assert(valid(schema,sample));
assert(!valid(schema,{...program,code:[['ret',0,1,16]]}));
assert(!valid(schema,{...contract,outputs:[-1,2,3]}));
assert.equal(contract.objective,objective.id);
assert.equal(read('examples/split/split.trame'), read('examples/split/program.json'), 'Trame source fixture diverged');
const image=encode(program.code);
assert.equal(image.toString('hex'),expected.binaryHex);
const vectors=json('fixtures/isa.json').vectors;
const ops=new Set();
let invalid=0;
assert.equal(new Set(vectors.map(v=>v.id)).size,vectors.length);
for(const v of vectors){
  assert(/^(?:[0-9a-f]{2})+$/.test(v.hex),v.id);
  const bytes=Buffer.from(v.hex,'hex');
  if(v.invalid) { assert.throws(()=>decode(bytes),undefined,v.id); invalid++; continue; }
  const code=decode(bytes);
  for(const [op] of code)ops.add(op);
  assert.deepEqual(encode(code),bytes);
  const t=run(code,v.k);
  assert.deepEqual(t.result,v.expected,v.id);
  assert.equal(t.ticks,v.ticks,v.id);
}
assert.equal(ops.size,16);
console.log('Instruction fixtures:',vectors.length-invalid,'executions,',invalid,'structural rejections,',ops.size,'opcodes.');
const rows=json('fixtures/split.json');
const observed=new Map(rows.expectations.map(o=>[o.k,o]));
const histogram=new Map();
const code=decode(image);
const same=(a,b)=>a.length===b.length && a.every((x,i)=>x===b[i]);
for(let k=0;k<65536;k++){
  const t=run(code,k);
  assert(same(t.result,evaluate(contract,k)),'contract mismatch at '+k);
  assert(t.ticks<=contract.maxTicks);
  const [status,l,r]=t.result;
  if(k<=2048){ assert(status===0&&l===k&&l+r===2048); }
  else assert(status===1&&l===0&&r===0);
  const key=t.path.join(',');
  if(!histogram.has(key))histogram.set(key,{pcs:t.path,inputs:0,ticks:t.ticks,first:k,last:k});
  const rec=histogram.get(key);
  rec.last=k; rec.inputs++;
  if(observed.has(k)){
    const range=observed.get(k);
    assert.equal(range.result,status?'InvalidSplit':'ok');
    assert.deepEqual(range.ranges,status?[]:[[0,l],[l,l+r]]);
    observed.delete(k);
  }
  // Check the separate 64-bit masked rewrite from chapter 09.
  const bad=BigInt(k>2048), mask=BigInt.asUintN(64,bad-1n);
  assert(same(t.result,[Number(bad),Number(BigInt(k)&mask),Number((2048n-BigInt(k))&mask)]));
}
assert.equal(observed.size,0);
assert.deepEqual([...histogram.values()],expected.paths);
assert.equal(expected.inputs,65536);
for(const [i,b] of rows.exhaustive_oracle.inputs.entries()){
  const p=expected.paths[i];assert(p.first===b.first&&p.last===b.last&&p.inputs===b.count);
}
const ms=json('fixtures/mutations.json').mutations;
for(const m of ms) {
  const change=structuredClone(program.code);change[m.index]=m.replace;
  const altered=decode(encode(change));
  let i=0;
  while(i<65536&&same(run(altered,i).result,evaluate(contract,i))) i++;
  assert(i<65536 && i===m.first,m.id);
}
console.log('Public example: 65,536 inputs, two paths (2,049 and 63,487), masked rewrite and',ms.length,'mutations OK.');
const dead=json('fixtures/mutations.json').reachability;
const alternative=structuredClone(program.code);
for(const {index,replace} of dead.edits)alternative[index]=replace;
const alt=decode(encode(alternative));
const observedLabels=new Set();
for(let k=0;k<65536;k++){
  const t=run(alt,k), ref=run(code,k);
  assert(same(t.result,ref.result)&&t.ticks===ref.ticks);
  for(const [pc,label] of t.branches)if(pc===dead.unreachable.pc)observedLabels.add(label);
}
assert.deepEqual([...observedLabels],['zero']);
assert(!observedLabels.has(dead.unreachable.outcome));
console.log('Coverage-only mutation: exact results and ticks, but PC 4 nonzero never occurs.');
const replay=JSON.parse(execFileSync(process.execPath,[join(root,'tools','replay-example.mjs')],{encoding:'utf8'}));
assert.deepEqual(replay,ex('replay'));
for (const stage of replay.stages) assert(valid(schema.$defs.StageResult,stage));
console.log('Replay summaries: 5 identity stages, 327,680 fixture executions and stable trace digests.');
const ids=[...read('decisions.md').matchAll(/^\| ([A-Z]+-\d\d) \|/gm)].map(m=>m[1]);
const cases=json('acceptance.json').cases;
const work=json('workstreams.json').workstreams;
const map=new Map(work.map(x=>[x.id,x]));
assert.equal(map.size,work.length);
assert.equal(new Set(ids).size,ids.length);
assert.equal(new Set(cases.map(x=>x.id)).size,cases.length);
for(const x of [...cases,...work]) for(const id of x.requirements)assert(ids.includes(id),id);
for(const id of ids){
  assert(work.some(w=>w.requirements.includes(id)),'unassigned '+id);
  assert(cases.some(c=>c.requirements.includes(id)),'no acceptance coverage for '+id);
}
for(const id of rows.cases)assert(cases.some(c=>c.id===id),id);
const seen=new Set();
function visit(id,path=[]){
  assert(!path.includes(id),'cycle at '+id);
  if(seen.has(id))return;
  assert(map.has(id),id);
  for(const d of map.get(id).depends_on)visit(d,[...path,id]);
  seen.add(id);
}
for(const k of map.keys())visit(k);
if(files.includes('tasks.json')){
  const t=json('tasks.json').tasks;
  const known=new Set(),paths=new Set();
  for(const a of t) {
    assert(map.has(a.team)&&!known.has(a.id),a.id);
    for(const f of a.read)assert(files.includes(f),f);
    for(const n of a.needs)assert(known.has(n),a.id+' needs '+n);
    for(const n of a.cases)assert(cases.some(c=>c.id===n),n);
    assert.equal(a.owns,'implementation/'+a.id+'/');
    assert(!paths.has(a.owns),a.owns);paths.add(a.owns);
    for (const list of [a.read,a.needs,a.cases]) assert.equal(new Set(list).size,list.length,'duplicate dependency in '+a.id);
    known.add(a.id);
  }
  for(const c of cases)assert(t.some(a=>a.id===c.closeBy&&a.cases.includes(c.id)),'case lacks completion owner '+c.id);
  const chapters=files.filter(f=>/^spec\/\d\d-.*\.md$/.test(f));
  assert.equal(chapters.length,18);
  for(const f of chapters)assert(t.some(a=>a.read.includes(f)),'chapter absent in worker briefs '+f);
  const dispatch=(...args)=>JSON.parse(execFileSync(process.execPath,[join(root,'tools','dispatch.mjs'),...args],{encoding:'utf8'}));
  assert.deepEqual(dispatch('ready').map(x=>x.id),t.filter(x=>!x.needs.length).map(x=>x.id));
  assert.equal(dispatch('waves').flat().length,t.length);
  assert.equal(dispatch('brief','checker-core').job.team,'proof');
  console.log(t.length,'work orders in dependency order.');
}
console.log(ids.length,'requirements,',cases.length,'case definitions,',work.length,'teams. References and dependencies OK.');
execFileSync(process.execPath,[join(root,'tools','compare.mjs'),'--self-test'],{stdio:'inherit'});
for(const suite of ['specialize','proof','systems','web','lowering','exchange','generation','publication']){
  execFileSync(process.execPath,[join(root,'tools','test-'+suite+'.mjs')],{stdio:'inherit',windowsHide:true});
}
console.log('Design regressions passed. Production releases, autonomy and physical performance require their own evidence.');
