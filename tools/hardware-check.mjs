// Public exercise of independent bundle and full request checking. Every
// output stays in a new private run directory. Timings are local observations.
import assert from 'node:assert/strict';
import {spawnSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {mkdirSync,readFileSync as read,readdirSync,lstatSync,writeFileSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {encode,parse} from '../progress/provisional/wasm/module-02/work/tests/compact.mjs';
import {checkSelection} from './rv-proof.mjs';

const args=process.argv.slice(2).map(p=>resolve(p));
assert.equal(args.length,3,'Expected HARDWARE CHECKER NEW_DIRECTORY');
const [select,check,out]=args;
const sha=b=>createHash('sha256').update(b).digest('hex');
const get=p=>parse(read(p,'utf8').trimEnd());
const write=(p,raw)=>writeFileSync(p,raw,{flag:'wx'});
const toolPins=[select,check].map(p=>{assert(lstatSync(p).isFile());return sha(read(p))});
const timing=[];
function run(exe,args,input,status=0){
  const before=process.hrtime.bigint();
  const r=spawnSync(exe,args,{input,windowsHide:true,maxBuffer:4<<20,timeout:180000});
  if(r.error)throw r.error;
  const nanos=process.hrtime.bigint()-before;
  assert.equal(r.status,status,r.stderr.toString().slice(-600));
  assert.equal((status?r.stdout:r.stderr).length,0);
  timing.push([exe===check?args[0]:'emit',status,Number(nanos)]);
  return status?r.stderr:r.stdout;
}
const item=(name,raw)=>({name,bytes:Buffer.byteLength(raw),sha256:sha(raw)});
const encodeFile=(dir,name,data)=>{
  const raw=Buffer.isBuffer(data)?data:encode(data);
  write(join(dir,name),raw);
  return item(name,raw);
};
const members=['binary-cuts.trc','bundle.trc','code.bin','cuts.trc','loader.trc','package.trc',
  'producer-replay.trc','selection.trc','source.trame','target-cuts.trc'];
const receipts={
  generic:'31c95a5ec9784c2a0aee10ce3cec3f47e953124e8b52ddefdc78be9b88da10b3',
  reference:'9bac16e484480cbd87e0b0b98574d67eaef93edb538a4052bada1f234d8e88d9',
  mask:'bbb1d35340a34a6c21eb3df239bf87083d22fda83ae2b87a268ed8f23c0808ed',
  'short-branch':'75a674d70a0c677dd931b4f03e358d508cdf961f95db01a9c9a35ec0419a8510',
  'short-mask':'0e3b1c0e0564edf0c4f245e272bbc3962d9904a83bcba7d101b8640378da2187',
  'changed-code':'2c91979fb7737cfd5f6cc71d83acefa6142739e611c517efbf64087e0a303336',
  'changed-history':'ed3d4592df30df65ebfe4f6315d09518d51f35611a989734c6e076db4fa5982e'
};
const split=read(new URL('../examples/split.trame',import.meta.url));
const contract=read(new URL('../examples/split.contract.trc',import.meta.url));
const identity=encode({format:'trame.public-hardware/1',source:sha(split),contract:sha(contract)});
const copy=(from,to,names,omit=[])=>{
  mkdirSync(to);
  for(const name of names){
    assert(/^[a-z0-9][a-z0-9._-]{0,95}$/.test(name));
    if(!omit.includes(name))write(join(to,name),read(join(from,name)));
  }
};
function bundle(dir,mode,bad=false){
  assert.deepEqual(readdirSync(dir).sort(),members);
  const bytes=run(check,['--bundle',dir],undefined,bad?4:0);
  const report=parse(bytes.toString().trimEnd());
  assert.equal(report.status,bad?'reject':'checked');
  assert.equal(sha(bytes),receipts[mode],mode+' changed');
  write(join(out,mode+'-check.trc'),bytes);
  if(!bad){
    assert.equal(report.inputs,65536);
    assert.equal(report.source_outcomes,9);
    assert.equal(report.image_sha256,sha(read(join(dir,'code.bin'))));
  }
}
function controls(from){
  const code=join(out,'changed-code'),history=join(out,'changed-history');
  copy(from,code,members,['code.bin']);
  const wrong=read(join(from,'code.bin'));
  wrong[0]^=1;
  write(join(code,'code.bin'),wrong);
  bundle(code,'changed-code',true);
  // Rebind both claimed histories after adding a false successful tick.
  const names=['cuts.trc','target-cuts.trc'];
  copy(from,history,members,[...names,'bundle.trc']);
  const bound=get(join(from,'bundle.trc'));
  for(const file of names){
    const cuts=get(join(from,file));
    assert.deepEqual(cuts[1][2],[[0,0],[1,0],[2,1],[6,0],[7,4]]);
    cuts[1][2].splice(3,0,[6,0]);
    bound.subjects[file]=encodeFile(history,file,cuts);
  }
  encodeFile(history,'bundle.trc',bound);
  bundle(history,'changed-history',true);
}
function rejectRequest(valid,mode){
  const dir=join(out,mode),request=get(valid+'.trc');
  const stale=mode==='stale';
  const skip=stale?['loader.trc']:['plan.trc',mode==='pin'?'pin-0':'features'];
  copy(valid,dir,readdirSync(valid),skip);
  if(stale){
    write(join(dir,'loader.trc'),Buffer.concat([read(join(valid,'loader.trc')),Buffer.from(' ')]));
  }else{
    const plan=get(join(valid,'plan.trc'));
    if(mode==='pin'){
      const changed=read(join(valid,'pin-0'));
      changed[0]^=1;
      plan.pins[0].bytes=encodeFile(dir,'pin-0',changed);
    }else{
      plan.features=encodeFile(dir,'features',Buffer.from('uninstalled-accelerator'));
    }
    request.plan=encodeFile(dir,'plan.trc',plan);
  }
  const input=dir+'.trc';
  write(input,encode(request));
  const result=run(check,['--request',input,dir],undefined,4);
  write(dir+'-refused.trc',result);
  const r=parse(result.toString().trimEnd());
  assert.equal(r.status,mode==='features'?'unresolved':'reject');
  assert.match(r.diagnostics.join(' '),mode==='pin'?/pin input.*offset Some\(0\)/:stale?/identity|mismatch|length|artifact/:/features/);
  return [mode,r.status,sha(result)];
}
const part=(limit,name)=>{
  const p=['le','k',limit],select=(a,b)=>['if',p,a,b];
  return {name,maxTicks:16,outputs:[select(0,1),select('k',0),select(['sub',limit,'k'],0)],
    source:Buffer.from('!u1\nmov 9 0\nconst 0 '+limit+'\nule 5 9 0\nbr0 5 6\nsubw 0 0 9\nret 6 9 0\nconst 15 1\nret 15 6 6\n')};
};
function choose(rows){
  const generic=rows.find(v=>v.name==='generic');
  const valid=rows.filter(v=>!generic||(v.bytes<=generic.bytes&&v.steps<=generic.steps));
  const order=(a,b)=>a.bytes-b.bytes||a.steps-b.steps;
  const size=valid.toSorted(order)[0],steps=valid.toSorted((a,b)=>a.steps-b.steps||order(a,b))[0];
  return {size:size?.name??null,steps:steps?.name??null};
}
function group(c,pins=[]){
  const root=join(out,c.name),src=root+'.trame';
  write(src,c.source);
  const args=[src,root];
  if(pins.length){write(root+'-pins.trc',encode(pins));args.push(root+'-pins.trc')}
  const reply=run(select,args);
  const proposed=parse(reply.toString());
  assert.equal(proposed.format,'trame.hardware-proposals/1');
  assert.equal(encode(proposed.pins),encode(pins));
  write(root+'-proposals.trc',reply);
  const rows=[],refused=[];
  if(c.name==='split')controls(join(root,'short-mask'));
  for(const [name,state,why] of proposed.rows){
    assert(Object.hasOwn(receipts,name)&&!name.startsWith('changed-'));
    const folder=join(root,name);
    if(state==='refused'){
      assert.match(why,/pin mismatch|unwitnessed/);
      refused.push(name);continue;
    }
    assert.equal(state,'proposed');
    const candidate=read(join(folder,'source.trame'));
    assert(candidate.equals(c.source));
    if(c.name==='split')bundle(folder,name);
    const prefix=c.name+'-'+name;
    // Give each checked candidate its own closure and bound request.
    const dest=join(out,prefix);
    copy(folder,dest,members);
    const evidence=checkSelection({c,prefix,folder:dest,out,candidate,identity,run,check,pins});
    rows.push({name,...evidence});
    assert.equal(evidence.ticks,rows[0].ticks);
    console.log(c.name,name,evidence.bytes,evidence.steps,evidence.ticks);
  }
  assert.deepEqual(readdirSync(root).sort(),rows.map(x=>x.name).sort());
  return {name:c.name,rows,refused,chosen:choose(rows)};
}
mkdirSync(out);
const first=group({name:'split',source:split,contract,maxTicks:16});
assert.deepEqual(first.rows.map(r=>[r.bytes,r.steps,r.ticks]),[
  [376,3706898,329729],[40,395265,329729],[32,524288,329729],[28,454654,329729],[28,458752,329729]
]);
assert.deepEqual(first.chosen,{size:'short-branch',steps:'reference'});
const pins=[{offset:0,bytes:[...read(join(out,'split','generic','code.bin')).subarray(0,4)]}];
const fixed=group({name:'fixed',source:split,contract,maxTicks:16},pins);
assert.equal(fixed.rows.length,1);assert.equal(fixed.chosen.size,'generic');assert.equal(fixed.refused.length,4);
const negatives=['pin','features','stale'].map(mode=>rejectRequest(join(out,'fixed-generic'),mode));
const wrong=structuredClone(pins);
wrong[0].bytes[0]^=1;
const blocked=group({name:'blocked',source:split,contract,maxTicks:16},wrong);
assert.equal(blocked.rows.length,0);assert.equal(blocked.chosen.size,null);assert.equal(blocked.refused.length,5);
const small=group(part(37,'small')),large=group(part(60000,'large'));
assert.equal(small.rows.length,5);assert.equal(large.rows.length,3);
const other=group({name:'other',source:Buffer.from('!u1\nret 0 0 0\n'),maxTicks:1,outputs:['k','k','k']});
assert.equal(other.rows.length,1);assert.equal(other.chosen.size,'generic');
const groups=[first,fixed,blocked,small,large,other];
const count=f=>groups.reduce((n,g)=>n+f(g),0);
const result={format:'trame.public-hardware-check/1',receipts,groups,negatives,
  attempted:count(g=>g.rows.length+g.refused.length),checked:count(g=>g.rows.length),
  replacements:count(g=>g.rows.filter(r=>r.name!=='generic').length),fallback:count(g=>Number(g.chosen.size==='generic'))};
assert.deepEqual(toolPins,[select,check].map(p=>sha(read(p))));
write(join(out,'timing.trc'),encode({format:'trame.hardware-timing/1',unit:'ns',toolPins,timing}));
write(join(out,'receipt.trc'),encode(result));
assert.equal(encode(result),read(new URL('../benchmarks/hardware/evidence/rv64.trc',import.meta.url),'utf8'),'changed hardware proof');
console.log('attempts',result.attempted,'checked',result.checked,'replacements',result.replacements,'fallbacks',result.fallback);
console.log('receipt',sha(encode(result)));
