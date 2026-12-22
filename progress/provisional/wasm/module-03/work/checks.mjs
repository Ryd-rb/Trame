// Public numeric development checks. Only the two explicit executables are
// invoked. The checker receives files and never links to the producer.
import assert from 'node:assert/strict';
import {spawnSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {readFileSync as read, writeFileSync, mkdirSync, statSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {fileURLToPath} from 'node:url';
import {encode,parse} from '../../module-02/work/tests/compact.mjs';

const [lower,decoder,dest,...rest]=process.argv.slice(2).map(p=>resolve(p));
assert(dest && !rest.length,'expected LOWER CHECKER NEW_OUTPUT_DIRECTORY');
for(const f of [lower,decoder])assert(statSync(f).isFile());
const old=fileURLToPath(new URL('../../module-02/work/fixtures/',import.meta.url));
const sha=b=>createHash('sha256').update(b).digest('hex');
const write=(p,b)=>writeFileSync(p,b,{flag:'wx'});
const run=(file,args,status=0)=>{
  const x=spawnSync(file,args,{windowsHide:true,maxBuffer:4<<20});
  if(x.error) throw x.error;
  assert.equal(x.status,status,[...args.slice(0,1),x.stderr.toString().slice(0,500),x.stdout.toString().slice(0,500)].join(' '));
  return x.stdout;
};
mkdirSync(dest);
write(join(dest,'tools.tsv'),['lower','checker'].map((n,i)=>n+'\t'+sha(read([lower,decoder][i]))+'\n').join(''));
const stages=['source','preopt','postopt','target','binary'];
const files=['source.trame','preopt.trame','postopt.trame','target.trc','binary.wasm','maps.trc'];
const bind=folder=>files.map(f=>join(folder,f));
function check(label,args,ok=true){
  const witnesses=join(dest,label+'-witnesses');
  const log=run(decoder,['bound-witnesses',...args,witnesses],ok?0:4);
  write(join(dest,label+'-generation.trc'),log);
  if(!ok){
    const failure=parse(log.toString().trimEnd());
    const reason={cut:'binding.interval',counter:'refinement.state',trailing:'wasm.trailing',
      dead:'coverage.site',missing:'coverage.outcome'}[label];
    assert.equal(failure.status,'reject');
    assert.equal(failure.diagnostics[0].code,reason);
    return;
  }
  const streams=stages.map(s=>join(witnesses,s+'-stream'));
  const replay=run(decoder,['bound-replay',...args,...streams]);
  write(join(dest,label+'-replay.trc'),replay);
  assert(replay.equals(log));
  const report=parse(log.toString().trimEnd());
  assert.equal(report.status,'replayed');
  assert.equal(report.value.stages.length,5);
  for(const [i,entry] of report.value.stages.entries()){
    assert.equal(entry.inputs,65536);
    assert.equal(entry.stage,stages[i]);
    assert.equal(entry.subject_sha256,sha(read(args[i+1])));
    assert.equal(entry.stream_bytes,statSync(streams[i]).size);
    assert.equal(entry.stream_sha256,sha(read(streams[i])));
  }
  for(const s of streams.slice(1,3))assert(read(s).equals(read(streams[0])));
  console.log([label,statSync(args[4]).size,statSync(args[5]).size,...streams.map(f=>statSync(f).size),sha(replay)].join('\t'));
  return streams;
}
const exact=bind(old);
exact[5]=join(old,'lowering-map.trc');
const contract=join(old,'contract.trc');
const before=check('previous',[contract,...exact]);
const out=join(dest,'split');
run(lower,[exact[0],out]);
const after=check('split',[contract,...bind(out)]);
for(let i=0;i<3;i++)assert(read(before[i]).equals(read(after[i])));
for(let i=3;i<5;i++)assert(statSync(before[i]).size>statSync(after[i]).size);
for(let i=0;i<5;i++){
  const bytes=read(after[i]);bytes[bytes.length-1]^=1;
  const bad=join(dest,'bad-'+stages[i]);
  write(bad,bytes);
  const a=after.slice();a[i]=bad;
  const refused=run(decoder,['bound-replay',contract,...bind(out),...a],4);
  const failure=parse(refused.toString().trimEnd());
  assert.equal(failure.status,'reject');
  assert.equal(failure.diagnostics[0].code,'witness.record');
  assert.equal(failure.diagnostics[0].input,65535);
  assert(failure.diagnostics[0].detail.startsWith(stages[i]+' witness '));
  write(join(dest,stages[i]+'-rejection.trc'),refused);
}
const names=bind(out);
for(const fault of ['cut','counter','trailing']){
  const args=names.slice();
  const map=parse(read(names[5],'utf8'));
  if(fault==='cut')map.cuts[1].binary_start++;
  else{
    let b=read(names[4]);
    if(fault==='counter'){
      const t=parse(read(names[3],'utf8')), start=map.cuts[0];
      assert.deepEqual(t.ops[start.target_start].Const,1);
      assert.equal(b[start.binary_start],0x41);
      assert.equal(b[start.binary_start+1],1);
      t.ops[start.target_start].Const=2;
      b[start.binary_start+1]=2;
      const data=Buffer.from(encode(t));
      args[3]=join(dest,'bad-clock-target.trc');write(args[3],data);
      map.target.bytes=data.length;map.target.sha256=sha(data);
    }else b=Buffer.concat([b,Buffer.of(0)]);
    map.binary.bytes=b.length;map.binary.sha256=sha(b);
    args[4]=join(dest,fault+'.wasm');write(args[4],b);
  }
  args[5]=join(dest,fault+'.trc');write(args[5],encode(map));
  check(fault,[contract,...args],false);
}

const rows=[
  ['same','br0 0 1\nret 0 0 0','k k k'],
  ['unequal','br0 0 2\nmov 1 0\nret 0 1 0','k k k'],
  ['equal','br0 0 2\njmp 3\nmov 1 0\nret 0 1 0','k 0 k'],
  ['shared','br0 0 4\nconst 1 1\nsubw 2 0 1\nbr0 2 4\nret 0 0 0','k k k'],
  ['crossing','br0 0 5\nconst 1 1\nsubw 2 0 1\nbr0 2 6\nmov 3 0\nmov 4 0\nret 0 0 0','k k k'],
  ['maximum','mov 15 0\n'.repeat(63)+'ret 15 0 15','k k k'],
  ['dead','jmp 2\nmov 1 0\nret 0 0 0','k k k',false],
  ['missing','br0 1 1\nret 0 0 0','k k k',false]
];
for(const [id,body,result,ok=true] of rows){
  const s=join(dest,id+'.trame'),c=join(dest,id+'-contract.trc'),folder=join(dest,id);
  write(s,'!u1\n'+body+'\n');
  write(c,'!1 (effects [] format um.contract/1 input u16 maxTicks 64 objective numeric-v1 outputs ['+result+'] profile UM16 revision 1)');
  run(lower,[s,folder]);
  check(id,[c,...bind(folder)],ok);
}
console.log('all public numeric checks passed');
