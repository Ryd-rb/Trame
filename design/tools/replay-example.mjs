// Regenerate the sample StageResult stream digests from the split fixture.
// One evaluator is reused here, so this is not an independent release checker.
import { readFileSync } from 'node:fs';
import { createHash } from 'node:crypto';
import assert from 'node:assert/strict';
import { decode, encode, evaluate, run } from './um16.mjs';
const get=name=>JSON.parse(readFileSync(new URL('../examples/split/'+name+'.json',import.meta.url),'utf8'));
const program=get('program'), contract=get('contract'), example=get('expected');
const stages=example.stages;
assert.deepEqual(stages,['source','preopt','postopt','target','binary']);
const names=['next','zero','nonzero','jump','return'];
const summaries=[];
for (const stage of stages) {
  const subject=stage==='binary'?decode(Buffer.from(example.binaryHex,'hex')):structuredClone(program.code);
  assert.equal(encode(subject).toString('hex'),example.binaryHex);
  const h=createHash('sha256'), hist=new Map(), paths=new Set(), visited=new Set();
  let bytes=0,maxTicks=0;
  for(let k=0;k<65536;k++){
    const t=run(subject,k);
    assert.deepEqual(t.result,evaluate(contract,k));
    assert(t.ticks<=contract.maxTicks);
    const row=Buffer.alloc(9+2*t.ticks);
    row.writeUInt16LE(k,0);
    t.result.forEach((v,i)=>row.writeUInt16LE(v,2+i*2));
    row[8]=t.ticks;
    maxTicks=Math.max(t.ticks,maxTicks);
    const taken=new Map(t.branches);
    for(const [i,pc] of t.path.entries()){
      visited.add(pc);
      const op=subject[pc][0];
      const tag=op==='ret'?4:op==='jmp'?3:op==='br0'?(taken.get(pc)==='zero'?1:2):0;
      row[9+2*i]=pc; row[10+2*i]=tag;
      if(tag===4){assert.equal(i+1,t.ticks);continue;}
      const id=pc*5+tag;
      if(!hist.has(id))hist.set(id,{pc,to:t.path[i+1],kind:names[tag],count:0,first:k});
      const hit=hist.get(id);hit.count++;
      assert.equal(hit.to,t.path[i+1]);
    }
    paths.add(row.subarray(9).toString('hex'));
    h.update(row);bytes+=row.length;
  }
  assert.equal(visited.size,subject.length);
  for(const [pc,[op]] of subject.entries())if(op==='br0')assert(hist.has(5*pc+1)&&hist.has(5*pc+2));
  const edges=[...hist].sort(([a],[b])=>a-b).map(([,v])=>v);
  summaries.push({stage,inputs:65536,instructions:subject.length,paths:paths.size,maxTicks,edges,
    replay:{name:stage+'-stream',bytes,sha256:h.digest('hex')}});
}
assert.equal(new Set(summaries.map(s=>s.replay.sha256)).size,1);
console.log(JSON.stringify({scope:'example-only',stages:summaries},null,2));
