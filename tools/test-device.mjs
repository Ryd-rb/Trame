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
for(const n of [1,2,7,24,29,30,31,33]){
  const r=probe(n,0,['--samples',...(n===30?['--lifecycle']:[]),...(n===24?['--kernel-totals']:[]),...(n===33?['--fast-compile']:[]),...(n===31?['--compute-only']:[]),...(n>=29?['--frame-times']:[])]);
  assert.equal(r.status,0);
  assert.match(r.stderr,new RegExp('^Vulkan pipeline workers=[1-3] disable_optimization='+(n===33)+'\\r?$','m'));
  assert.match(r.stderr,/^Vulkan created prefix us=\d+\r?$/m);
  if(n===30){
    assert.match(r.stdout,/^lifecycle rejected missing features, insufficient limits and unavailable memory\r?$/m);
    assert.match(r.stdout,/^Vulkan presentation rebuilt for 1919x1080\r?$/m);
    assert.match(r.stdout,/^Vulkan presentation rebuilt for 1920x1080\r?$/m);
  }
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
  assert.match(r.stdout,new RegExp('^host command recording n='+n+' ','m'));
  if(n<29){
    if(n===24&&/^GPU frame execution /m.test(r.stdout)){
      assert.match(r.stdout,/^GPU kernel total init n=1 /m);
      assert.match(r.stdout,/^GPU kernel total prefix n=24 /m);
      assert.doesNotMatch(r.stdout,/^GPU prefix /m);
      assert.match(r.stdout,/^kernel_us prefix 0(?: \d+){24}\r?$/m);
      assert.doesNotMatch(r.stdout,/^kernel_us init /m);
    }
    if(/^GPU prefix /m.test(r.stdout)){
      assert.match(r.stdout,/^GPU pass 00 triangle \/ plot target=image-0 n=/m);
      assert.match(r.stdout,/^GPU pass 01 triangle \/ composite target=display n=/m);
      assert.match(r.stdout,/^GPU pass 02 triangle \/ plot target=display n=/m);
    }
    assert.doesNotMatch(r.stdout,/^frame_time /m);
  }else{
    assert.doesNotMatch(r.stdout,/^GPU (prefix|pass \d+) /m);
    const rows=Array.from(r.stdout.matchAll(/^frame_time (.+)$/gm));
    assert.equal(rows.length,n);
    for(const [i,[,fields]] of rows.entries()){
      const row=Object.fromEntries(fields.trim().split(' ').map(item=>{
        const [name,value]=item.split('=');
        assert.match(value,/^\d+$/);
        return [name,Number(value)];
      }));
      assert.equal(row.index,i);
      const visible=n!==31&&!(n===30&&(i===1||i===4));
      assert.equal(row.rendered,Number(visible));
      assert.equal(row.host_submit_interval_valid,Number(i>0));
      assert.equal(row.host_present_return_interval_valid,Number(i>0&&visible));
      assert.equal(row.host_fence_observed_interval_valid,Number(i>0));
      assert.equal(row.gpu_end_interval_valid,Number(row.gpu_available&&i>0));
      if(!visible)assert.equal(row.gpu_graphics_us,0);
      assert(row.gpu_frame_us>=row.gpu_graphics_us);
      assert(row.host_attempt_us>=row.host_submit_us);
    }
    assert(r.stdout.includes('frame_time_summary retained='+n+' dropped=0'));
  }
}
for(const [n,flags] of [[5,[]],[6,['--compute-only']]]){
  const invalid=probe(n,0,['--lifecycle',...flags]);
  assert.notEqual(invalid.status,0);
  assert.match(invalid.stderr,/--lifecycle requires/);
}
const conflict=probe(1,0,['--frame-times','--kernel-totals']);
assert.notEqual(conflict.status,0);
assert.match(conflict.stderr,/--kernel-totals and --frame-times/);
for(const [id,mask] of [[1,8],[2,2],[3,1],[4,4],[5,16],[6,4]]){
  const over=probe(1,id);
  assert.notEqual(over.status,0);
  assert(over.stderr.includes('device compute fault mask 0x'+mask.toString(16).padStart(8,'0')),over.stderr);
}
console.log('Persistent scan, contention, zero-work dispatch, storage visibility, retirement and overflow checks passed.');
