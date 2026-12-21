// Tiny offline interpreters for the split fixtures. Never execute these bytes on the host.
// The deliberately restricted decoders model only the listed instruction forms.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createHash } from 'node:crypto';
import { run, evaluate } from './um16.mjs';

const read = f => readFileSync(new URL('../'+f,import.meta.url));
const file = JSON.parse(read('fixtures/lowering.json'));
assert.equal(file.format,'trame.lowering-fixture/1');
assert.equal(file.purpose,'fixture-only');
function artifact(ref) {
  const b=read('examples/split/'+ref.name);
  assert.equal(b.length,ref.bytes);
  assert.equal(createHash('sha256').update(b).digest('hex'),ref.sha256);
  return JSON.parse(b);
}
const code=artifact(file.program).code, contract=artifact(file.contract);
const reference=Array.from({length:65536},(_,k)=>{
  const t=run(code,k), r=evaluate(contract,k);
  assert.deepEqual(t.result,r);
  const index=file.logical.findIndex(c=>c.first<=k && k<=c.last);
  const {steps}=file.logical[index];
  const branch=t.branches[0];
  assert.deepEqual(steps,t.path.map(pc=>[pc,pc===branch[0]?(branch[1]==='zero'?1:2):pc===t.path.at(-1)?4:0]));
  assert.equal(steps.length,t.ticks);
  return {r:r.map(BigInt),index,ticks:t.ticks};
});
assert.equal(file.logical[0].last+1,file.logical[1].first);
const requireThat=(cond,error)=>{if(!cond) throw new Error(error)};
const hex=s=>{assert.match(s,/^(?:[0-9a-f]{2})+$/);return Buffer.from(s,'hex')};
const signed=(bits,len)=>bits<<(32-len)>>(32-len);
const abi={
  'rv64i/1': {input:10,out:[10,11,12],write:[5,6,7,10,11,12,13,14,15,16,17,28,29,30,31],width:64,decode:rv},
  'x86-64/1': {input:7,out:[0,2,1],write:[0,1,2,6,7],width:32,decode:x86},
  'aarch64/1': {input:0,out:[0,1,2],write:Array.from({length:16},(_,i)=>i),width:32,decode:arm}
};
function rv(buf,pc) {
  const w=buf.readUInt32LE(pc),op=w&127,d=w>>>7&31,x=w>>>15&31,y=w>>>20&31, f=w>>>12&7;
  if(op===0x13 && f===0)return ['addi',4,d,x,BigInt(w>>20)];
  if(op===0x13 && f===1 && !(w>>>26))return ['shl',4,d,x,BigInt(w>>>20&63)];
  if(op===0x33){
    const kind=(w>>>25)*8+f;
    if(kind===256)return ['sub',4,d,x,y];
    if(kind===3)return ['less',4,d,x,y];
    if(kind===7)return ['and',4,d,x,y];
  }
  if(op===0x63 && f===6){
    const off=(w>>>31)<<12 | (d&1)<<11 | (w>>>25&63)<<5 | (d&30);
    return ['lt',4,pc+signed(off,13),x,y];
  }
  if(op===0x6f && d===0){
    const off=(w>>>31)<<20 | (w&0xff000) | (w>>>20&1)<<11 | (w>>>21&1023)<<1;
    return ['jump',4,pc+signed(off,21)];
  }
  throw new Error('encoding');
}
function x86(buf,pc){
  const b=buf[pc], m=buf[pc+1], lo=m&7, hi=m>>>3&7;
  if(b===0x81 && m>=248)return ['compareI',6,null,lo,BigInt(buf.readUInt32LE(pc+2))];
  if(b===0x77 || b===0xeb)return [b===0x77?'above':'jump',2,pc+2+buf.readInt8(pc+1)];
  if(b>=0xb8 && b<=0xbf)return ['li',5,b-184,BigInt(buf.readUInt32LE(pc+1))];
  if(m>=192 && b===0x29)return ['subflags',2,lo,lo,hi];
  if(m>=192 && b===0x89)return ['move',2,lo,hi];
  if(m>=192 && b===0x8b)return ['move',2,hi,lo];
  throw new Error('encoding');
}
function arm(buf,pc){
  const w=buf.readUInt32LE(pc), d=w&31,x=w>>>5&31,y=w>>>16&31;
  if(w>>>21===0x52800000>>>21 && d!==31)return ['li',4,d,BigInt(w>>>5&65535)];
  if((w&0xffe0fc1f)===0x6b00001f && x!==31 && y!==31)return ['compare',4,null,x,y];
  if((w&0xff00001f)===0x54000008)return ['above',4,pc+4*signed(w>>>5&0x7ffff,19)];
  if((w&0xffe0fc00)===0x4b000000 && ![x,y,d].includes(31))return ['sub',4,d,x,y];
  if((w&0xffe0ffe0)===0x2a0003e0 && d!==31 && y!==31)return ['move',4,d,y];
  if(w>>>26===5)return ['jump',4,pc+4*signed(w&0x3ffffff,26)];
  throw new Error('encoding');
}

function check(region){
  const cpu=abi[region.profile],buf=hex(region.image),end=buf.length;
  for(const [off,value] of region.pins){
    requireThat(buf.subarray(off,off+value.length/2).equals(hex(value)),'pin '+off);
  }
  const ops=new Map(),edges=new Map();
  for(let pc=0;pc<end;){
    const op=cpu.decode(buf,pc);
    ops.set(pc,op);
    pc+=op[1];
  }
  for(const [pc,[op,,d]] of ops){
    if(['lt','above','jump'].includes(op)){
      requireThat(d>pc && (d===end || ops.has(d)),'destination');
      if(op!=='jump') edges.set(pc,0);
    }else if(d!==null)requireThat(cpu.write.includes(d),'clobber');
  }
  const hit=new Set(),r=Array(32);
  const get=i=>{requireThat(r[i]!==undefined,'undefined read');return r[i]};
  for(let k=0;k<65536;k++){
    r.fill(undefined);r[cpu.input]=BigInt(k);
    if(cpu.width===64)r[0]=0n; // Only the RV decoder admits x0 here.
    const expected=reference[k],path=region.paths[expected.index];
    let flag,pc=0,count=0;
    while(pc!==end){
      requireThat(pc===path[count++],'path '+k);
      hit.add(pc);
      const [op,n,d,x,y]=ops.get(pc);
      let value,next=pc+n;
      switch(op){
        case 'li': value=x; break;
        case 'addi': value=get(x)+y;break;
        case 'move': value=get(x);break;
        case 'shl': value=get(x)<<y;break;
        case 'subflags': flag=get(x)>get(y);value=get(x)-get(y);break;
        case 'sub': value=get(x)-get(y);break;
        case 'and': value=get(x)&get(y);break;
        case 'less': value=BigInt(get(x)<get(y));break;
        case 'compare': flag=get(x)>get(y);break;
        case 'compareI': flag=get(x)>y;break;
        case 'jump':next=d;break;
        case 'above':
        case 'lt': {
          const taken=op==='above'?flag:get(x)<get(y);
          requireThat(taken!==undefined,'undefined flags');
          edges.set(pc,edges.get(pc)|(taken?1:2));
          if(taken)next=d;
          break;
        }
        default: throw new Error('unmodeled instruction');
      }
      if(value!==undefined)r[d]=BigInt.asUintN(cpu.width,value);
      pc=next;
    }
    requireThat(count===path.length,'path '+k);
    requireThat(expected.ticks===region.ticks[expected.index],'ticks '+k);
    requireThat(cpu.out.every((id,i)=>get(id)===expected.r[i]),'result '+k);
  }
  assert.equal(hit.size,ops.size);
  assert([...edges.values()].every(bitmask=>bitmask===3));
}
const regions=new Map(file.regions.map(r=>[r.id,r]));
assert.deepEqual([...regions.keys()],['rv-split','rv-mask','x86-split','arm-split']);
for(const region of regions.values())check(region);
for(const mutant of file.mutants){
  const region=structuredClone(regions.get(mutant.region));
  if(mutant.ticks)region.ticks=mutant.ticks;
  else {
    const [off,patch]=mutant.patch;
    region.image=region.image.slice(0,2*off)+patch+region.image.slice(2*off+patch.length);
  }
  assert.throws(()=>check(region),e=>e.message===mutant.expect,mutant.id);
  if(mutant.id==='x86-equal-move') check({...region,pins:[]}); // Equivalent under a different, unpinned test contract.
}
console.log('Native fixtures passed: four bounded CPU models x 65,536 inputs and '+file.mutants.length+' negative controls. Model replay only.');
