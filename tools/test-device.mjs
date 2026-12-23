// Non-image contracts executed by the real compute + graphics queue.
import assert from 'node:assert/strict';
import {spawnSync} from 'node:child_process';
import {resolve} from 'node:path';
const [exe,...rest]=process.argv.slice(2);
assert(exe && !rest.length,'node tools/test-device.mjs Scan.exe');
function probe(n,id,flags=[]){
  const r=spawnSync(resolve(exe),['--probe',String(n),'--validation','--workload','--case',String(id),...flags],
    {encoding:'utf8',windowsHide:true,timeout:60000});
  if(r.error)throw r.error;
  process.stdout.write(r.stdout);process.stderr.write(r.stderr);
  return r;
}
for(const n of [1,2,7,24,31]){
  const r=probe(n,0,['--samples',...(n===31?['--compute-only','--frame-times']:[])]);
  assert.equal(r.status,0);
  assert.match(r.stderr,/^Vulkan created prefix us=\d+\r?$/m);
  const report=r.stdout.match(/^device report ([-\d ]+)\r?$/m);
  assert(report,'Missing retired report');
  const words=report[1].split(' ').map(Number);
  assert.deepEqual(words,[0,0,1,101,n,Math.ceil(n/2)*64,-1,n%2,1920,1080,2080,1]);
  assert(r.stdout.includes('submitted='+n+' retries='));
  const all=Array.from(r.stdout.matchAll(/^retired (\d+) ([-\d ]+)\r?$/gm));
  assert.equal(all.length,n);
  for(const [i,[,index,row]] of all.entries()){
    const k=i+1;
    assert.equal(Number(index),i);
    assert.deepEqual(row.split(' ').map(Number),[0,0,1,101,k,Math.ceil(k/2)*64,-1,k%2,1920,1080,2080,1]);
  }
  assert.match(r.stdout,/^host run through drain us=\d+\r?$/m);
  if(n===31)assert.doesNotMatch(r.stdout,/^GPU prefix /m);
}
for(const [id,mask] of [[1,8],[2,2],[3,1],[4,4],[5,16]]){
  const over=probe(1,id);
  assert.notEqual(over.status,0);
  assert(over.stderr.includes('device compute fault mask 0x'+mask.toString(16).padStart(8,'0')),over.stderr);
}
console.log('Persistent scan, contention, zero-work dispatch, storage visibility, retirement and overflow checks passed.');
