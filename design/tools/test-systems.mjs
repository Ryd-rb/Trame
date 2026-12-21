// Public fixture only. This narrow decoder handles already parsed put-shaped
// records. It cannot certify arbitrary UM-S transport, proofs or targets.
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';

const read = file => JSON.parse(readFileSync(new URL('../examples/systems/'+file,import.meta.url),'utf8'));
const program = read('put.trame'), contract = read('contract.json'), trace = read('traces.json');
const same = assert.deepEqual;
const types = ['ptr','u64','u8','i128','u16','bool'];
const max = (1n<<64n)-1n;
const name = s => assert(typeof s==='string' && /^[A-Za-z_][A-Za-z_0-9]*$/.test(s),'identifier');
function tuple(xs,n){
  assert(Array.isArray(xs) && xs.length===n,'tuple arity');
}
function numeral(s,limit){
  assert(typeof s==='string' && /^(0|[1-9][0-9]*)$/.test(s) && BigInt(s)<=limit,'decimal text');
  return BigInt(s);
}
function decode(m){
  same(Object.keys(m).sort(),['decls','entry','format','name','profile']);
  same([m.format,m.profile,m.name,m.entry],['trame.systems/1','UM-S','Buffer','put']);
  tuple(m.decls,1);
  const fn=m.decls[0];
  tuple(fn,6);
  same(fn.slice(0,5),['fn','put',['ptr','u64','u8'],['u16'],'put_contract']);
  const blocks=new Map(), sites=new Set();
  for(const block of fn[5]){
    tuple(block,4);name(block[0]);
    assert(!blocks.has(block[0]),'duplicate block');
    blocks.set(block[0],block);
  }
  same(fn[5][0][1].map(x=>x[1]),fn[2]);
  const site=id=>{name(id);assert(!sites.has(id),'duplicate site');sites.add(id)};
  for(const [,params,steps,end] of blocks.values()){
    const bound=new Map();
    function bind(pair){
      tuple(pair,2);
      const [id,t]=pair;name(id);
      assert(!bound.has(id),'duplicate local');
      assert(types.includes(t),'unknown type');
      bound.set(id,t);
    }
    function type(v){
      if(typeof v==='string'){
        assert(bound.has(v),'out of scope');
        return bound.get(v);
      }
      tuple(v,2);
      const [t,s]=v;
      assert(['u8','u16','u64'].includes(t),'fixture literal');
      numeral(s,(1n<<BigInt(t.slice(1)))-1n);
      return t;
    }
    function edge(e){
      tuple(e,2);
      const dest=blocks.get(e[0]);
      assert(dest,'unknown successor');
      same(e[1].map(type),dest[1].map(x=>x[1]),'edge signature');
    }
    params.forEach(bind);
    for(const step of steps){
      tuple(step,4);
      const [id,result,opcode,args]=step;site(id);
      const sig=new Map([
        ['lt',[['u64','u64'],['bool']]],['le',[['u64','u64'],['bool']]],
        ['cast,i128',[['u64'],['i128']]],['off',[['ptr','i128'],['ptr']]],
        ['store,u8',[['ptr','u8'],[]]]
      ]);
      assert(Array.isArray(opcode)&&opcode.every(x=>typeof x==='string'&&!x.includes(',')));
      const rule=sig.get(opcode.join(','));
      assert(rule,'unsupported fixture operation');
      same([args.map(type),result.map(x=>x[1])],rule,'step signature');
      result.forEach(bind);
    }
    site(end[0]);
    if(end[1]==='if'){
      tuple(end,5);
      assert.equal(type(end[2]),'bool');
      edge(end[3]);edge(end[4]);
    }else{
      tuple(end,3);assert.equal(end[1],'ret');
      same(end[2].map(type),fn[3],'return signature');
    }
  }
  return {entry:fn[5][0],blocks,sites};
}
same(contract,{
  format:'trame.put-contract/1',name:'put_contract',profile:'UM-S',module:'Buffer',entry:'put',
  inputs:['ptr','u64','u8'],outputs:['u16'],
  buffer:{bytes:'2048',base:'0',shareIn:['1','0'],shareOut:['1','0'],initial:'arbitrary-initialized'},
  cases:[['i-below-length','0','exactly-one-store-at-i','5','6'],['i-at-or-above-length','1','no-store',null,'3']],
  services:[],externalEvents:[]
});
same([trace.format,trace.actor,trace.allocation,trace.initialByte],['trame.put-vectors/1','0','A','a5']);
const N=BigInt(contract.buffer.bytes);
const seen=new Set(), branches=new Set();
function replay(code,i,x,{live=true,exclusive=true,record=false}={}){
  assert(typeof i==='bigint'&&i>=0n&&i<=max);
  assert(typeof x==='bigint'&&x>=0n&&x<=255n);
  const mem=Buffer.alloc(Number(N),parseInt(trace.initialByte,16));
  const path=[],events=[];
  let block=code.entry, actual=[{id:'A',offset:0n},i,x], tick=0;
  function clock(id){
    assert(++tick<=6,'tick limit');
    path.push(id);
  }
  for(;;){
    const [,params,steps,end]=block;
    const frame=new Map(params.map(([v],j)=>[v,actual[j]]));
    const get=v=>typeof v==='string'?frame.get(v):BigInt(v[1]);
    for(const [id,outputs,[op],args] of steps){
      clock(id);
      const [a,b]=args.map(get);
      let result;
      switch(op){
        case 'lt':result=a<b;break;
        case 'le':result=a<=b;break;
        case 'cast':result=a;break; // all u64 fit i128
        case 'off':
          assert(live&&a.id==='A','dead identity');
          assert(a.offset+b>=0n&&a.offset+b<=N,'bad pointer offset');
          result={id:a.id,offset:a.offset+b};break;
        case 'store':
          assert(live&&a.id==='A','dead identity');
          assert(exclusive,'incomplete write permission');
          assert(a.offset>=0n&&a.offset+1n<=N,'store bounds');
          mem[Number(a.offset)]=Number(b);
          events.push([String(tick),'store',a.id,String(a.offset),'1',Number(b).toString(16).padStart(2,'0')]);
          break;
        default:throw Error('operation outside public fixture');
      }
      if(outputs.length)frame.set(outputs[0][0],result);
    }
    clock(end[0]);
    if(end[1]==='if'){
      const take=get(end[2]),[next,values]=take?end[3]:end[4];
      events.push([String(tick),'if',take]);
      if(record)branches.add(take);
      actual=values.map(get);
      block=code.blocks.get(next);
      continue;
    }
    const status=get(end[2][0]);
    events.push([String(tick),'exit',String(status)]);
    // Independent predicate. Count even writes that leave the same byte.
    const expected=Buffer.alloc(2048,0xa5);
    if(i<2048n)expected[Number(i)]=Number(x);
    const stores=events.filter(e=>e[1]==='store');
    same(stores,i<2048n?[['5','store','A',String(i),'1',Number(x).toString(16).padStart(2,'0')]]:[],'forbidden or missing effect');
    assert(mem.equals(expected),'frame violation');
    assert.equal(status,i<2048n?0n:1n,'wrong status');
    assert.equal(tick,i<2048n?6:3,'wrong completion tick');
    same(path,i<2048n?trace.successSites:trace.invalidSites,'unexpected site sequence');
    if(record)for(const id of path)seen.add(id);
    return events;
  }
}
const code=decode(program);
same(trace.vectors.map(v=>v[0]),['0','7','2047','2048','2049','4097','9007199254740993','18446744073709551615']);
for(const [i,x,events] of trace.vectors){
  same(replay(code,numeral(i,max),numeral(x,255n),{record:true}),events);
}
same(seen,code.sites);same(branches,new Set([true,false]));
for(let i=0n;i<2048n;i++)replay(code,i,i%256n);
for(let x=0n;x<256n;x++)for(const i of [0n,2047n,2048n,max])replay(code,i,x);
function mutate(f){
  const copy=structuredClone(program);
  f(...copy.decls[0][5]);
  return decode(copy);
}
assert.throws(()=>mutate(a=>a[2][0][3][1][1]=2048),/decimal text/);
assert.throws(()=>mutate(a=>a[2][0][3][1][1]='18446744073709551616'),/decimal text/);
assert.throws(()=>mutate(a=>a[3][3][1].reverse()),/edge signature/);
assert.throws(()=>mutate(a=>a[3][4][0]='lost'),/unknown successor/);
assert.throws(()=>mutate((a,b)=>b[2][1][3][1]='d_later'),/out of scope/);
assert.throws(()=>mutate((a,b)=>b[2][1][0]='check'),/duplicate site/);
assert.throws(()=>mutate((a,b)=>b[2][1][1][0][0]='p'),/duplicate local/);
assert.throws(()=>mutate((a,b,c)=>c[3][2][0][0]='u8'),/return signature/);
assert.throws(()=>mutate((a,b)=>b[2][2][3][1]='i'),/step signature/);
const inclusive=mutate(a=>a[2][0][2][0]='le');
assert.throws(()=>replay(inclusive,2048n,23n),/store bounds/);
const wrong=mutate((a,b,c)=>c[3][2][0][1]='0');
assert.throws(()=>replay(wrong,max,12n),/wrong status/);
const sameByte=mutate((a,b,c)=>{
  a[3][4][1].push('p');c[1].push(['p','ptr']);
  c[2].push(['spurious',[],['store','u8'],['p',['u8','165']]]);
});
assert.throws(()=>replay(sameByte,2048n,0n),/forbidden or missing effect/);
assert.throws(()=>replay(code,10n,32n,{live:false}),/dead identity/);
assert.throws(()=>replay(code,10n,32n,{exclusive:false}),/incomplete write permission/);
console.log('UM-S put fixture passed. Both branch outcomes, all 2,048 valid offsets, 256 values at four boundaries, '+trace.vectors.length+' traces and 14 negative controls.');
