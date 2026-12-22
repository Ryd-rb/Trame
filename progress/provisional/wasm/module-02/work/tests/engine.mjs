import {parse,encode} from './compact.mjs';
// Producer regression harness. No release authority and no reference-oracle imports.
import assert from 'node:assert/strict';
import {negatives} from './negative-fixtures.mjs';
import {run} from '../host.mjs';
let raw=''; for await (const chunk of process.stdin) raw+=chunk;
const cases=parse(raw);
function replay(code,k) {
  const r=Array(16).fill(0); r[0]=k; let pc=0,t=0; const trace=[];
  for (;;) {
    const [op,a,b,c]=code[pc]; const x=r[b],y=r[c]; let q=pc+1,label='next'; ++t;
    switch(op) {
      case 'const': r[a]=b; break; case 'mov': r[a]=x; break;
      case 'addw': r[a]=(x+y)&65535; break; case 'subw': r[a]=(x-y)&65535; break;
      case 'mulw': r[a]=Math.imul(x,y)&65535; break;
      case 'ule': r[a]=+(x<=y); break; case 'ult': r[a]=+(x<y); break; case 'eq': r[a]=+(x===y); break;
      case 'and': r[a]=x&y; break; case 'or': r[a]=x|y; break; case 'xor': r[a]=x^y; break;
      case 'shr': r[a]=x>>>c; break; case 'shl': r[a]=(x<<c)&65535; break;
      case 'br0': label=r[a]===0?'zero':'nonzero'; if(r[a]===0)q=b; break;
      case 'jmp': q=a; label='jump'; break;
      case 'ret': trace.push([pc,'return',r.slice(),t]); return {out:[r[a],r[b],r[c],t],trace};
      default: throw Error(op);
    }
    trace.push([pc,label,r.slice(),t]); pc=q;
    if(t>64)throw Error('unbounded source');
  }
}
// Replay the explicit symbolic stage and check register/time cuts; binary execution
// separately uses the unmodified Node engine module, never an instrumented sibling.
function targetRun(ops,cuts,k,sourceTrace) {
  const r=Array(17).fill(0); r[0]=k; const stack=[]; let p=0,steps=0;
  const ends=new Map(),blocks=[];
  for(let i=0;i<ops.length;i++){if(ops[i]==='Block')blocks.push(i);if(ops[i]==='End'&&blocks.length)ends.set(blocks.pop(),i);}
  const active=[]; const byEnd=new Map(cuts.map(c=>[c.target_end,c]));
  while(p<ops.length){
    const op=ops[p],name=typeof op==='string'?op:Object.keys(op)[0],v=typeof op==='string'?null:op[name];
    let dest=p+1,a,b;
    switch(name){
      case 'Block':active.push(ends.get(p));break; case 'End':active.pop();break;
      case 'Const':stack.push(v|0);break; case 'Get':stack.push(r[v]);break;case 'Set':r[v]=stack.pop();break;
      case 'Eqz':stack.push(+(stack.pop()===0));break;
      case 'Br':case 'BrIf':if(name==='Br'||stack.pop()!==0){dest=active[active.length-1-v]+1;active.splice(active.length-1-v);}break;
      case 'Return': {
        const out=stack.slice(-4); const cut=byEnd.get(p+1); const expected=sourceTrace[steps++];
        assert.equal(cut.pc,expected[0]); assert.deepEqual(r.slice(0,16),expected[2]); assert.equal(r[16],expected[3]);
        return {out,steps};
      }
      default:
        b=stack.pop();a=stack.pop();
        stack.push(({Add:()=>a+b,Sub:()=>a-b,Mul:()=>Math.imul(a,b),Eq:()=>+(a===b),LtU:()=>+((a>>>0)<(b>>>0)),LeU:()=>+((a>>>0)<=(b>>>0)),And:()=>a&b,Or:()=>a|b,Xor:()=>a^b,Shl:()=>a<<b,ShrU:()=>a>>>b}[name])()|0);
    }
    const cut=byEnd.get(p+1);
    if(cut){const expected=sourceTrace[steps++];assert.equal(cut.pc,expected[0]);assert.deepEqual(r.slice(0,16),expected[2]);assert.equal(r[16],expected[3]);}
    p=dest;
  }
  throw Error('target fell through');
}
let runs=0;
for(const item of cases){
  const bytes=Uint8Array.from(item.binary),module=new WebAssembly.Module(bytes),instance=new WebAssembly.Instance(module);
  assert.deepEqual(WebAssembly.Module.imports(module),[]);assert.deepEqual(WebAssembly.Module.exports(module),[{name:'run',kind:'function'}]);
  const source=parse(item.source),target=parse(item.target),map=parse(item.map);
  assert.equal(item.source,item.preopt);assert.equal(item.source,item.postopt);
  if(item.name==='split'){
    for(const invalid of [-1,65536,1.5,NaN,Infinity,'1',new Number(1),1n,null,undefined])assert.throws(()=>run(instance,invalid),TypeError);
    for(const fixture of negatives(item)){
      if(fixture.name==='trailing-byte'){assert.equal(WebAssembly.validate(Uint8Array.from(fixture.binary)),false);continue;}
      assert.equal(WebAssembly.validate(Uint8Array.from(fixture.binary)),true,fixture.name);
      if(fixture.name==='tick-only-2048'){
        const mutant=new WebAssembly.Instance(new WebAssembly.Module(Uint8Array.from(fixture.binary)));
        let differences=0;for(let k=0;k<65536;k++){const a=instance.exports.run(k),b=mutant.exports.run(k);assert.deepEqual(a.slice(0,3),b.slice(0,3));if(a[3]!==b[3]){assert.equal(k,2048);assert.equal(b[3],7);differences++;}}
        assert.equal(differences,1);
      }else{
        const mutant=new WebAssembly.Instance(new WebAssembly.Module(Uint8Array.from(fixture.binary)),{m:{f:()=>{throw Error('unused forbidden import invoked');}}});
        for(let k=0;k<65536;k++)assert.deepEqual(mutant.exports.run(k),instance.exports.run(k),fixture.name);
      }
    }
  }
  const ks=item.exhaustive?Array.from({length:65536},(_,k)=>k):[0,1,2,15,16,31,255,256,2048,2049,32767,32768,65534,65535];
  const hits=new Map();
  for(const k of ks){
    const s=replay(source.code,k),out=instance.exports.run(k);
    for(const identity of [item.preopt,item.postopt])assert.deepEqual(replay(parse(identity).code,k),s);
    assert.deepEqual(out,s.out,`${item.name}/${k}`);
    assert.deepEqual(targetRun(target.ops,map.cuts,k,s.trace).out,s.out);
    if(item.name==='split')assert.deepEqual(out,k<=2048?[0,k,2048-k,6]:[1,0,0,5]);
    if(item.name==='quadratic')assert.deepEqual(out,[(Math.imul(k,k)+k)&65535,(65535-k)&65535,k>>>7,7]);
    for(const [pc,label]of s.trace)hits.set(`${pc}/${label}`,(hits.get(`${pc}/${label}`)||0)+1);
    runs++;
  }
  if(item.name==='split'){assert.equal(hits.get('2/nonzero'),2049);assert.equal(hits.get('2/zero'),63487);}
  if(item.exhaustive)console.log(encode({name:item.name,inputs:ks.length,engine:'Node '+process.version,identityStagesReplayed:['source','preopt','postopt'],sourceTargetCuts:true,binaryEngine:true,outcomes:[...hits.keys()]}));
}
console.log(encode({totalRuns:runs,authority:'producer-regression-only'}));
