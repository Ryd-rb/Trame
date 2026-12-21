// Create a bounded, submission-bound source copy for an independent reviewer.
// Never accepts a task or executes the copied code.
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {mkdirSync, lstatSync, readFileSync, readdirSync, writeFileSync} from 'node:fs';
import {join, relative} from 'node:path';
import {fileURLToPath} from 'node:url';
import {checkShared,sharedPath} from './shared.mjs';
const root = fileURLToPath(new URL('../', import.meta.url));
const [task,reviewer,...rest] = process.argv.slice(2);
assert(!rest.length && [task,reviewer].every(x=>typeof x==='string' && /^[a-z0-9][a-z0-9-]{0,62}$/.test(x)),
  'usage: node tools/review-copy.mjs TASK REVIEWER');
const brief = id => JSON.parse(execFileSync(process.execPath,['session.mjs','brief',id],{cwd:root,windowsHide:true}));
const job = brief(task);
assert.equal(job.state.status,'review');
assert.equal(job.changedSubmissions.length,0);
assert(!job.contributors.includes(reviewer));
const build = join(root,'.trame-build');
mkdirSync(build,{recursive:true});
assert(lstatSync(build).isDirectory());
const dest = join(build,`review-${task}-${job.state.submission}-${reviewer}`);
mkdirSync(dest);
const hash = data => createHash('sha256').update(data).digest('hex');
function copy(path) {
  const src = join(root,path), base=join(dest,path), rows=[];
  function walk(dir,to) {
    assert(lstatSync(dir).isDirectory());
    mkdirSync(to,{recursive:true});
    for(const name of readdirSync(dir).sort()){
      const p=join(dir,name), q=join(to,name), stat=lstatSync(p);
      if(stat.isDirectory()) walk(p,q);
      else {
        assert(stat.isFile(),p);
        writeFileSync(q,readFileSync(p),{flag:'wx'});
        rows.push([relative(base,q).replaceAll('\\','/'),hash(readFileSync(q))]);
      }
    }
  }
  walk(src,base);
  return hash(JSON.stringify(rows));
}
const copied=new Set();
function include(t){
  if(copied.has(t.id))return;
  assert.equal(t.changedSubmissions.length,0);
  assert.equal(copy(t.owns),t.state.tree,t.id);
  copied.add(t.id);
  const record=JSON.parse(readFileSync(join(dest,t.owns,'evidence.json')));
  for(const [name,digest] of checkShared(record)){
    if(!copied.has(name)) assert.equal(copy(sharedPath(name)),digest,name);
    copied.add(name);
  }
  for(const id of t.needs){
    const upstream=brief(id);
    assert.equal(upstream.state.status,'accepted');
    include(upstream);
  }
}
include(job);
copy('design');
const again=brief(task);
assert.equal(again.state.tree,job.state.tree);
assert.equal(again.state.submission,job.state.submission);
assert.equal(again.changedSubmissions.length,0);
console.log(JSON.stringify({task,reviewer,path:relative(root,dest),tree:job.state.tree,
  submission:job.state.submission,components:[...copied]}));
