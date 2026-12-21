// Executable design for a first candidate generator. Test-only oracle, no authentication.
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {encode,decode,run,evaluate} from './um16.mjs';

const opcodes=new Map([['add','addw'],['sub','subw'],['mul','mulw'],['lt','ult'],['le','ule'],['eq','eq']]);
const expressionKey=JSON.stringify;
const fail=message=>{throw Error(message)};
function languageCheck(c){
  assert.deepEqual(Object.keys(c).sort(),['effects','format','input','maxTicks','objective','outputs','profile','revision']);
  assert(c.format==='um.contract/1'&&c.profile==='UM16'&&c.input==='u16');
  assert(typeof c.objective==='string'&&/^[a-z0-9][a-z0-9._-]{0,95}$/.test(c.objective));
  assert(Number.isSafeInteger(c.revision)&&c.revision>=1&&c.revision<=2147483647);
  assert(Number.isInteger(c.maxTicks)&&c.maxTicks>=1&&c.maxTicks<=64);
  assert.deepEqual(c.effects,[]);
  assert(Array.isArray(c.outputs)&&c.outputs.length===3);
  let count=0;
  function term(t,d,bool){
    if(d>32||++count>255)fail('term budget');
    if(!Array.isArray(t)){
      assert(!bool&&(t==='k'||(Number.isInteger(t)&&t>=0&&t<65536)));
      return;
    }
    const [op,a,b,z]=t;
    if(!bool&&op==='if'){
      assert.equal(t.length,4);term(a,d+1,true);term(b,d+1,false);term(z,d+1,false);
    }else{
      assert(t.length===3&&(bool?['le','lt','eq']:['add','sub','mul']).includes(op));
      term(a,d+1,false);term(b,d+1,false);
    }
  }
  for(const t of c.outputs)term(t,1,false);
}

// Input is an already decoded contract. Exact arithmetic is used by evaluate.
// The emitter may guess modular arithmetic. A wrong guess is always rejected.
function propose(c) {
  languageCheck(c);
  const code=[], roots=c.outputs;
  const shared=roots.every(x=>Array.isArray(x)&&x[0]==='if'&&
    expressionKey(x[1])===expressionKey(roots[0][1]));
  const env={next:1,values:new Map([['"k"',0],['0',15]])};
  function lower(t,reg){
    const key=expressionKey(t);
    if(reg.values.has(key))return reg.values.get(key);
    let args;
    if(typeof t==='number')args=['const',t];
    else{
      const [op,a,b]=t;
      if(!opcodes.has(op))fail('unsupported candidate shape');
      args=[opcodes.get(op),lower(a,reg),lower(b,reg)];
    }
    if(reg.next>14)fail('register budget');
    const dest=reg.next++;
    code.push([args[0],dest,...args.slice(1)]);
    reg.values.set(key,dest);return dest;
  }
  function finish(expressions){
    const reg={next:env.next,values:new Map(env.values)};
    const results=expressions.map(x=>lower(x,reg));
    code.push(['ret',...results]);
  }
  if(shared){
    const condition=lower(roots[0][1],env);
    const branch=['br0',condition,0];
    code.push(branch);
    finish(roots.map(x=>x[2]));
    branch[2]=code.length;
    finish(roots.map(x=>x[3]));
  }else finish(roots);
  if(code.length>64)fail('instruction budget');
  return decode(encode(code));
}
function check(c,code){
  const paths=new Map(),edges=new Set(),sites=new Set();
  for(let k=0;k<65536;k++){
    const expected=evaluate(c,k),t=run(code,k);
    if(t.ticks>c.maxTicks)fail('ticks.exceeded '+k);
    if(t.result.some((v,i)=>v!==expected[i]))fail('contract.result '+k);
    const key=expressionKey([t.path,t.branches]);
    paths.set(key,(paths.get(key)??0)+1);
    for(const pc of t.path)sites.add(pc);
    for(const branch of t.branches)edges.add(branch.join('/'));
  }
  for(const [pc,word] of code.entries()){
    if(!sites.has(pc))fail('coverage.dead site '+pc);
    if(word[0]==='br0')for(const arm of ['zero','nonzero'])
      if(!edges.has(pc+'/'+arm))fail('coverage.dead '+pc+'/'+arm);
  }
  return [...paths.values()];
}

const split=JSON.parse(readFileSync(new URL('../examples/split/contract.json',import.meta.url)));
const splitCode=propose(split);
assert.deepEqual(check(split,splitCode),[2049,63487]);
const cond=['lt','k',256];
const tuple=(test,lo,hi)=>lo.map((x,i)=>['if',test,x,hi[i]]);
const square={...split,objective:'public-square',outputs:tuple(cond,[['mul','k','k'],['sub',255,'k'],0],[65535,0,1])};
assert.deepEqual(check(square,propose(square)),[256,65280]);
const equal={...split,outputs:tuple(['eq','k',0],[10,20,30],[1,2,3])};
assert.deepEqual(check(equal,propose(equal)),[1,65535]);
const large={...split,outputs:[['sub',['add','k',65535],65535],0,'k']};
assert.deepEqual(check(large,propose(large)),[65536]);
// Signed mathematical comparisons cannot be compiled by assuming modular equality.
const wrap={...split,outputs:tuple(['lt',['add','k',1],2],[1,1,1],[0,0,0])};
assert.throws(()=>check(wrap,propose(wrap)),/contract.result 65535/);
const dead={...split,outputs:tuple(['le',0,'k'],[1,0,0],[0,1,0])};
assert.throws(()=>check(dead,propose(dead)),/coverage.dead/);
assert.throws(()=>check({...split,maxTicks:1},splitCode),/ticks.exceeded 0/);
const unsupported={...split,outputs:[square.outputs[0],0,1]};
assert.throws(()=>propose(unsupported),/unsupported candidate shape/);
let tree='k';
for(let n=1;n<12;n++)tree=['sub',tree,n];
assert.throws(()=>propose({...split,outputs:[tree,0,1]}),/register budget/);
console.log('Candidate design passed four complete domains, wide intermediates, wrapping comparison, dead arm, time and budget controls.');
