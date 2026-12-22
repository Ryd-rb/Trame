import {parse,encode} from './compact.mjs';
// Construct byte/time adversaries for a separate checker; this is a fixture producer.
export function negatives(item){
  const u=n=>{const out=[];do{const b=n&127;n>>>=7;out.push(b|(n?128:0));}while(n);return out;};
  const sec=(id,data)=>[id,...u(data.length),...data];
  function sections(bytes){const out=[];let p=8;while(p<bytes.length){const id=bytes[p++];let n=0,s=0,b;do{b=bytes[p++];n|=(b&127)<<s;s+=7;}while(b&128);out.push([id,bytes.slice(p,p+n)]);p+=n;}return out;}
  const base=item.binary,parts=sections(base),build=ps=>[...base.slice(0,8),...ps.flatMap(([id,b])=>sec(id,b))];
  const change=(id,fn)=>parts.map(([i,b])=>[i,i===id?fn(b.slice()):b]);
  const fixtures=[];
  fixtures.push({name:'forbidden-memory',reason:'W1 forbids memory section',binary:build([...parts.slice(0,2),[5,[1,0,1]],...parts.slice(2)])});
  let modified=change(7,b=>[2,...b.slice(1),5,101,120,116,114,97,0,0]);
  fixtures.push({name:'extra-export',reason:'W1 exports only run',binary:build(modified)});
  modified=change(7,b=>{b[b.length-1]=1;return b;});
  fixtures.push({name:'forbidden-import',reason:'W1 forbids imports',binary:build([...modified.slice(0,1),[2,[1,1,109,1,102,0,0]],...modified.slice(1)])});
  modified=change(1,b=>[2,...b.slice(1),0x60,0,0]).map(([id,b])=>id===3?[id,[2,0,1]]:id===10?[id,[2,...b.slice(1),2,0,0x0b]]:[id,b]);
  modified.splice(3,0,[8,[1]]);
  fixtures.push({name:'forbidden-start',reason:'W1 forbids start and extra function',binary:build(modified)});
  // Insert a data comparison before the normal tick return load. It changes only
  // the fourth output at k=2048; all result words remain identical over the domain.
  const map=parse(item.map),cut=map.cuts.find(c=>c.pc===5),insertAt=cut.binary_end-3;
  const extra=[0x20,0,0x41,0x80,0x10,0x46,0x20,16,0x6a,0x21,16];
  const codePart=parts.find(([id])=>id===10)[1];
  let p=1,len=0,shift=0,b;do{b=codePart[p++];len|=(b&127)<<shift;shift+=7;}while(b&128);
  const body=codePart.slice(p),bodyBase=base.length-body.length,pos=insertAt-bodyBase;
  const changedBody=[...body.slice(0,pos),...extra,...body.slice(pos)];
  fixtures.push({name:'tick-only-2048',reason:'fourth output differs only at input 2048',binary:build(parts.map(([id,data])=>[id,id===10?[1,...u(len+extra.length),...changedBody]:data]))});
  fixtures.push({name:'trailing-byte',reason:'all bytes must be accounted',binary:[...base,0]});
  return fixtures;
}
