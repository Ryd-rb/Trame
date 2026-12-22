// Lead-only, append-only development reservations under handbook/SESSION.md.
// Has no way to promote, submit or accept a work order.
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {existsSync, lstatSync, readFileSync, readdirSync, mkdirSync, writeFileSync} from 'node:fs';
import {join} from 'node:path';
import {fileURLToPath} from 'node:url';
import {retained,checkMaterialized} from './history.mjs';

const root=fileURLToPath(new URL('../',import.meta.url));
process.chdir(root);
const text=s=>typeof s==='string' && s.trim().length>0;
const id=s=>text(s) && /^[a-z0-9][a-z0-9-]{0,62}$/.test(s);
const hash=b=>createHash('sha256').update(b).digest('hex');
const read=f=>{assert(lstatSync(f).isFile(),f);return readFileSync(f);};
const json=f=>JSON.parse(read(f));
const dir=f=>{assert(lstatSync(f).isDirectory(),f);return f;};
const make=f=>{if(!existsSync(f))mkdirSync(f);return dir(f);};
const call=(...args)=>JSON.parse(execFileSync(process.execPath,['session.mjs',...args],{windowsHide:true}));
const write=(f,v)=>writeFileSync(f,JSON.stringify(v,null,2)+'\n',{flag:'wx',flush:true});
const now=()=>new Date().toISOString();
const manifest=read('design/SHA256SUMS');
const design=hash(manifest);
const files=new Map(manifest.toString().trimEnd().split(/\r?\n/).map(s=>s.split('  ').reverse()));
const base=join(dir('progress'),'provisional');
const historical=retained(); // Mandatory even in a source archive without Git.
function reservations(){
  const keys=new Set(historical.keys());
  if(existsSync(base))for(const task of readdirSync(dir(base)))
    for(const attempt of readdirSync(dir(join(base,task))))keys.add(task+'/'+attempt);
  return [...keys].sort();
}
function inspect(task,attempt){
  assert(id(task)&&id(attempt));
  const folder=join(base,task,attempt), snapshot=historical.get(task+'/'+attempt);
  if(snapshot)checkMaterialized(task+'/'+attempt,snapshot);
  else dir(folder);
  const get=name=>snapshot?JSON.parse(snapshot.get(name)):json(join(folder,name));
  const claim=get('claim.json');
  assert(claim.task===task&&claim.attempt===attempt&&id(claim.owner)&&claim.design===design);
  for(const [name,digest] of Object.entries(claim.fixtures))assert.equal(files.get(name),digest);
  if(!snapshot)dir(join(folder,'work'));
  const keys=(snapshot?[...snapshot.keys()].filter(n=>!n.startsWith('work/')):readdirSync(folder))
    .filter(n=>n!=='claim.json'&&n!=='work').sort();
  const checkpoints=keys.map((name,i)=>{
    assert.equal(name,'checkpoint-'+String(i+1).padStart(4,'0')+'.json');
    const item=get(name);
    assert(item.owner===claim.owner && item.task===task && item.attempt===attempt && item.number===i+1);
    return item;
  });
  return {folder,claim,checkpoints};
}
const [op,task,attempt,owner,...rest]=process.argv.slice(2);
if(op==='list' && !task){
  const state=call('status');
  const list=[];
  for(const key of reservations()){
      const [t,a]=key.split('/');
      const {claim,checkpoints}=inspect(t,a);
      list.push({task:t,attempt:a,owner:claim.owner,scope:claim.scope,checkpoints:checkpoints.length,
        accepted:state.accepted.includes(t),closed:checkpoints.at(-1)?.closed??false,
        historical:historical.has(key),next:checkpoints.at(-1)?.next??claim.scope});
  }
  console.log(JSON.stringify(list,null,2));
}else{
  assert(id(task)&&id(attempt)&&id(owner),'Expected task, attempt and owner');
  assert(!historical.has(task+'/'+attempt),'Historical reservation is immutable; use a fresh attempt');
  const job=call('brief',task);
  assert(!job.changedSubmissions.length);
  if(op==='reserve'){
    const [scope,...names]=rest;
    assert.equal(job.state.status,'pending');
    assert(job.needsOutstanding.length && text(scope) && names.length && names.length===new Set(names).size);
    const fixtures=Object.fromEntries(names.map(name=>{
      assert(files.has(name),name);
      assert.equal(hash(read(join('design',name))),files.get(name));
      return [name,files.get(name)];
    }));
    const group=make(join(make(base),task));
    const previous=reservations().filter(key=>key.startsWith(task+'/')).map(key=>key.split('/')[1]);
    for(const a of previous){
      const {claim,checkpoints}=inspect(task,a);
      assert(checkpoints.at(-1)?.closed,'Unfinished reservation '+claim.attempt);
    }
    const folder=join(group,attempt);
    mkdirSync(folder);
    const claim={task,owner,attempt,created:now(),blocked:job.needsOutstanding,
      base:execFileSync('git',['rev-parse','HEAD'],{encoding:'utf8',windowsHide:true}).trim(),
      fixtures,design,scope,authority:'Development only. Transfer requires a normal claim, dependency revalidation and independent review.'};
    write(join(folder,'claim.json'),claim);
    mkdirSync(join(folder,'work'));
    console.log(JSON.stringify(claim));
  }else if(op==='checkpoint'||op==='close'){
    const {folder,claim,checkpoints}=inspect(task,attempt);
    assert(!checkpoints.at(-1)?.closed && claim.owner===owner);
    assert(rest.length===6 && rest.every(text),'Expected changes, commands and results, evidence, limitations, blockers and next action');
    const [changes,checks,evidence,limitations,blockers,next]=rest;
    const number=checkpoints.length+1;
    const name=join(folder,'checkpoint-'+String(number).padStart(4,'0')+'.json');
    write(name,{task,owner,attempt,number,created:now(),changes,checks,evidence,limitations,blockers,next,closed:op==='close'});
    console.log(name);
  }else throw new Error('Expected list, reserve, checkpoint or close');
}
