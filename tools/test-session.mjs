// Run the coordinator in a separate process at every step, in a disposable copy.
import { mkdtempSync, copyFileSync, mkdirSync, existsSync, readFileSync, writeFileSync, rmSync, realpathSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, dirname, basename } from 'node:path';
import { fileURLToPath } from 'node:url';
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import assert from 'node:assert/strict';
const src = fileURLToPath(new URL('../',import.meta.url));
const parent=realpathSync(tmpdir()), tmp=mkdtempSync(join(parent,'trame-session-'));
const inTest=f=>join(tmp,f);
const cmd=(args,fail=false)=>{
  const p=spawnSync(process.execPath,[inTest('session.mjs'),...args],{encoding:'utf8',windowsHide:true,timeout:20000,cwd:parent});
  if(p.error)throw p.error;
  assert.equal(p.signal,null);
  if(fail){assert.equal(p.status,1,args.join(' ')); return p.stderr;}
  assert.equal(p.status,0,p.stderr);
  return JSON.parse(p.stdout);
};
try{
  mkdirSync(inTest('design'));
  for(const f of ['session.mjs','design/tasks.json','design/acceptance.json'])copyFileSync(join(src,f),inTest(f));
  const hash=f=>createHash('sha256').update(readFileSync(inTest(f))).digest('hex');
  const manifest=['tasks.json','acceptance.json'].map(f=>hash('design/'+f)+'  '+f+'\n').join('');
  writeFileSync(inTest('design/SHA256SUMS'),manifest);
  writeFileSync(inTest('KIT-SHA256'),hash('design/SHA256SUMS')+'  design/SHA256SUMS\n');
  const baseline=cmd(['status']);
  assert.deepEqual(baseline.ready,['platform','wire','holdout','checker-core']);
  writeFileSync(inTest('design/extra'),'unlisted');
  assert.match(cmd(['status'],true),/Unexpected design file/);
  rmSync(inTest('design/extra'));
  writeFileSync(inTest('design/SHA256SUMS'),manifest+'\n');
  assert.match(cmd(['status'],true),/Design manifest/);
  writeFileSync(inTest('design/SHA256SUMS'),manifest);
  const original=readFileSync(inTest('design/acceptance.json'));
  writeFileSync(inTest('design/acceptance.json'),'{}');
  assert.match(cmd(['claim','platform','maker'],true),/changed or repeated design file/);
  writeFileSync(inTest('design/acceptance.json'),original);
  cmd(['claim','intake','maker'],true);
  cmd(['claim','platform','maker']);
  cmd(['claim','platform','duplicate'],true);
  cmd(['checkpoint','platform','synthetic change','resume competing writers test']);
  assert.equal(cmd(['status']).active[0].next,'resume competing writers test');
  cmd(['block','platform','missing test rig','restore fake fixture']);
  cmd(['transfer','platform','maker-two','retest']);
  assert.equal(cmd(['status']).blocked[0].owner,'maker-two');
  cmd(['unblock','platform','retest']);
  cmd(['submit','platform'],true);
  mkdirSync(inTest('progress/reviews'));
  function seed(id,owner,contributors=[]){
    const t=cmd(['brief',id]);
    mkdirSync(inTest(t.owns),{recursive:true});
    writeFileSync(inTest(t.owns+'probe.txt'),'synthetic test payload');
    writeFileSync(inTest(t.owns+'evidence.json'),JSON.stringify({
      task:id,owner,contributors,summary:'self-test only',checks:[{command:'synthetic',result:'passed'}],
      cases:Object.fromEntries(t.cases.map(c=>[c.id,'self-test only'])),limitations:['no completion claim']
    }));
    return cmd(['submit',id]).state;
  }
  const review=(task,submitted)=>({
    task,submission:submitted.submission,tree:submitted.tree,reviewer:'reviewer',decision:'accept',
    summary:'self-test only',checks:[{command:'synthetic',result:'passed'}],limitations:['no completion claim']
  });
  const p=seed('platform','maker-two',['helper']);
  const rp='progress/reviews/platform-1.json',rw='progress/reviews/wire-1.json';
  for(const reviewer of ['maker-two','Maker','Helper'])
    assert.match(cmd(['accept','platform',reviewer,rp],true),/independent of all contributors/);
  cmd(['accept','platform','reviewer',rp],true);
  for(const alteration of [{tree:'0'.repeat(64)},{submission:0},{decision:'reject'},{task:'wire'},{reviewer:'other'},{checks:[]}]){
    writeFileSync(inTest(rp),JSON.stringify({...review('platform',p),...alteration}));
    cmd(['accept','platform','reviewer',rp],true);
  }
  writeFileSync(inTest(rp),JSON.stringify(review('platform',p)));
  cmd(['accept','platform','reviewer',rp]);
  writeFileSync(inTest(rp),JSON.stringify(review('platform',p))+'\n');
  assert.deepEqual(cmd(['status']).changed,['platform']);
  cmd(['claim','wire','author'],true);
  writeFileSync(inTest(rp),JSON.stringify(review('platform',p)));
  cmd(['claim','wire','author']);
  const target=inTest('implementation/wire/target');
  mkdirSync(dirname(target),{recursive:true});
  writeFileSync(target,'included');
  const w=seed('wire','author');
  writeFileSync(inTest(rw),JSON.stringify(review('wire',w)));
  cmd(['accept','wire','reviewer',rw]);
  assert(cmd(['status']).ready.includes('intake'));
  cmd(['claim','intake','worker']);
  writeFileSync(target,'changed');
  assert.deepEqual(cmd(['status']).changed,['wire']);
  cmd(['claim','vm','maker'],true);
  const reopened=cmd(['reopen','wire','recheck changed payload']);
  assert(reopened.affected.includes('intake'));
  const next=cmd(['status']);
  assert.equal(next.active.length,0);
  assert(next.ready.includes('wire')&&!next.ready.includes('intake'));
  assert.deepEqual(next.accepted,['platform']);
  cmd(['claim','wire','author-two']);
  const again=seed('wire','author-two');
  assert.match(cmd(['accept','wire','Author',rw],true),/independent of all contributors/);
  assert.match(cmd(['accept','wire','reviewer',rw],true),/Review must match/);
  writeFileSync(inTest('progress/reviews/wire-2.json'),JSON.stringify(review('wire',again)));
  cmd(['accept','wire','reviewer','progress/reviews/wire-2.json']);
  const ready=cmd(['status']);
  assert(ready.ready.includes('intake'));
  const d=inTest('progress/events');
  writeFileSync(join(d,'interrupted.pending'),'interrupted');
  assert.deepEqual(cmd(['status']),ready);
  const f=join(d,'00000001','event.json');
  writeFileSync(f,readFileSync(f,'utf8').replace('"maker"','"forged"'));
  assert.match(cmd(['status'],true),/Corrupt event/);
  console.log('Coordinator self-test passed. Restart, blocking, design integrity, contributor history, review binding, tamper detection and dependent invalidation checked in a temporary project.');
}finally{
  if(existsSync(tmp)&&dirname(realpathSync(tmp))===parent&&basename(tmp).startsWith('trame-session-'))rmSync(tmp,{recursive:true});
}
