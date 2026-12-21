// Trame work coordinator. Local scheduling and recovery only. No release authority.
import { readFileSync, readdirSync, lstatSync, existsSync, mkdirSync, openSync, writeFileSync,
         fsyncSync, closeSync, renameSync } from 'node:fs';
import { join, relative } from 'node:path';
import { fileURLToPath } from 'node:url';
import { createHash, randomUUID } from 'node:crypto';
import { execFileSync } from 'node:child_process';
const root = fileURLToPath(new URL('.',import.meta.url));
const dir=join(root,'progress','events');
const digest=b=>createHash('sha256').update(b).digest('hex');
const read=f=>readFileSync(join(root,f));
const json=f=>JSON.parse(read(f));
let jobs,cases,catalog,release,states;
const valid=(ok,s)=>{ if(!ok)throw new Error(s); };
const job=id=>{valid(catalog.has(id),'Unknown task '+id);return catalog.get(id);};
const state=id=>states.get(job(id).id);
const label=a=>typeof a==='string'&&/^[a-zA-Z0-9][a-zA-Z0-9-]{0,62}$/.test(a);
const text=x=>typeof x==='string'&&x.trim().length>0;
const deps=id=>job(id).needs.filter(n=>state(n).status!=='accepted');
// All build products belong in the top-level scratch directory. Names within
// a task or the design are never treated as implicit snapshot exclusions.
function snapshot(base){
  const rows=[];
  const walk=d=>{
    valid(!lstatSync(d).isSymbolicLink(),'No symbolic links in a snapshot');
    for(const f of readdirSync(d).sort()){
      valid(!f.includes('\\'),'Nonportable filename '+f);
      const path=join(d,f), st=lstatSync(path);
      valid(!st.isSymbolicLink(),'Unexpected link '+f);
      if(st.isDirectory())walk(path);
      else {
        valid(st.isFile(),'Unexpected non-file '+f);
        rows.push([relative(base,path).replaceAll('\\','/'),digest(readFileSync(path))]);
      }
    }
  };
  walk(base);
  return rows;
}
function initialize(){
  const design=new Map(snapshot(join(root,'design')));
  const manifest=read('design/SHA256SUMS');
  const pin=read('KIT-SHA256').toString('utf8').split(/\r?\n/).filter(s=>s.endsWith('  design/SHA256SUMS'));
  valid(pin.length===1 && pin[0]===digest(manifest)+'  design/SHA256SUMS','Design manifest differs from the original kit');
  valid(design.delete('SHA256SUMS'),'Missing design manifest');
  for(const entry of manifest.toString('utf8').trimEnd().split(/\r?\n/)){
    const m=/^([a-f0-9]{64})  (.+)$/.exec(entry);
    valid(m&&design.get(m[2])===m[1],'Missing, changed or repeated design file '+(m?.[2]??entry));
    design.delete(m[2]);
  }
  valid(design.size===0,'Unexpected design file '+design.keys().next().value);
  jobs=json('design/tasks.json').tasks;
  cases=json('design/acceptance.json').cases;
  catalog=new Map(jobs.map(x=>[x.id,x]));
  release=digest(Buffer.concat([manifest,read('design/tasks.json')]));
  states=new Map(jobs.map(x=>[x.id,{status:'pending'}]));
  head=release;
}
const hashFiles=task=>{
  valid(!lstatSync(join(root,'implementation')).isSymbolicLink(),'Implementation directory may not be a link');
  const rows=snapshot(join(root,task.owns));
  valid(rows.some(([f])=>f!=='evidence.json'),'Task has no deliverable');
  return digest(JSON.stringify(rows));
};
function evidence(id){
  const task=job(id), rec=json(task.owns+'evidence.json');
  valid(rec.task===id && rec.owner===state(id).owner,'Evidence task or owner mismatch');
  valid(text(rec.summary)&&Array.isArray(rec.limitations),'Provide summary and limitations array');
  valid(Array.isArray(rec.checks)&&rec.checks.length>0&&rec.checks.every(c=>text(c.command)&&text(c.result)),'Record executed checks and results');
  valid(task.cases.every(c=>text(rec.cases?.[c])),'Account for every assigned case in evidence.json');
  valid(rec.contributors===undefined||(Array.isArray(rec.contributors)&&rec.contributors.every(label)),'Invalid contributor IDs');
  return rec;
}
const actors=new Map(),reports=new Set();
function register(id,person){
  if(!actors.has(id))actors.set(id,new Set());
  actors.get(id).add(person.toLowerCase());
}
function checkReviewer(id,reviewer){
  valid(label(reviewer)&&!actors.get(id)?.has(reviewer.toLowerCase()),'Reviewer must be independent of all contributors to '+id);
}
function reviewDigest(id,reviewer,ref){
  valid(/^progress\/reviews\/[a-zA-Z0-9][a-zA-Z0-9_-]{0,95}\.json$/.test(ref),'Expected progress/reviews/REPORT.json');
  for(const path of ['progress','progress/reviews',ref])
    valid(!lstatSync(join(root,path)).isSymbolicLink(),'Review paths may not be links');
  valid(lstatSync(join(root,ref)).isFile(),'Expected a regular review file');
  const bytes=read(ref), rec=JSON.parse(bytes), submitted=state(id);
  valid(rec.task===id&&rec.reviewer===reviewer&&rec.tree===submitted.tree&&rec.submission===submitted.submission,
    'Review must match task, reviewer, submitted tree and submission event');
  valid(rec.decision==='accept'&&text(rec.summary)&&Array.isArray(rec.limitations)&&rec.limitations.every(text),
    'Require a successful review with summary and limitations');
  valid(Array.isArray(rec.checks)&&rec.checks.length>0&&rec.checks.every(c=>text(c.command)&&text(c.result)),
    'Record independent review commands and results');
  return digest(bytes);
}
function affected(id){
  const result=new Set([id]);
  for(const t of jobs)if(t.needs.some(n=>result.has(n)))result.add(t.id);
  return [...result];
}
let seq=0, head;
const names=n=>String(n).padStart(8,'0');
function apply(e){
  const {id,op,args}=e, before=state(id);
  valid(e.seq===seq+1&&e.parent===head&&e.kit===release,'Unexpected event sequence or project identity');
  valid(Array.isArray(args)&&args.every(text),'Missing event data');
  const arity={claim:1,checkpoint:2,block:2,unblock:1,submit:0,accept:2,reopen:1,transfer:2};
  valid(Object.hasOwn(arity,op)&&args.length===arity[op],'Wrong arguments for '+op+' (see node session.mjs help)');
  const need=(...ss)=>valid(ss.includes(before.status),'Cannot '+op+' '+id+' while '+before.status);
  if(op!=='reopen')valid(!deps(id).length,'Pending prerequisites for '+id+': '+deps(id).join(', '));
  const next={...before,sequence:e.seq};
  if(op==='claim'){
    need('pending'); valid(label(args[0]),'Invalid owner ID');
    register(id,args[0]);
    Object.assign(next,{status:'active',owner:args[0],next:job(id).scope});
  }else if(op==='checkpoint'||op==='block'){
    need('active');Object.assign(next,{status:op==='block'?'blocked':'active',note:args[0],next:args[1]});
  }else if(op==='unblock'){
    need('blocked');Object.assign(next,{status:'active',next:args[0]});
  }else if(op==='transfer'){
    need('active','blocked');valid(label(args[0]),'Invalid owner ID');
    register(id,args[0]);
    Object.assign(next,{owner:args[0],next:args[1]});
  }else if(op==='submit'){
    need('active');valid(/^[a-f0-9]{64}$/.test(e.tree),'Invalid tree digest');
    valid(Array.isArray(e.contributors)&&e.contributors.every(label),'Invalid contributor list');
    for(const contributor of e.contributors)register(id,contributor);
    Object.assign(next,{status:'review',tree:e.tree,submission:e.seq,next:'Independent review of '+job(id).owns+'evidence.json'});
  }else if(op==='accept'){
    need('review');checkReviewer(id,args[0]);
    valid(/^[a-f0-9]{64}$/.test(e.report),'Invalid review digest');
    valid(!reports.has(args[1].toLowerCase()),'Use a fresh review filename for each acceptance');
    reports.add(args[1].toLowerCase());
    Object.assign(next,{status:'accepted',reviewer:args[0],review:args[1],report:e.report,next:null});
  }else if(op==='reopen'){
    need('active','blocked','review','accepted');
    for(const n of affected(id))if(n!==id&&state(n).status!=='pending')
      states.set(n,{status:'pending',note:'Recheck after change to '+id,sequence:e.seq});
    states.set(id,{status:'pending',note:args[0],sequence:e.seq});
    return;
  }
  states.set(id,next);
}
function ledger(){
  if(!existsSync(dir))return;
  const files=readdirSync(dir).filter(f=>!f.endsWith('.pending')).sort();
  for(const f of files){
    valid(names(seq+1)===f,'Progress gap or extra file at '+f);
    const b=readFileSync(join(dir,f,'event.json')), e=JSON.parse(b);
    const {checksum,...body}=e;
    valid(digest(JSON.stringify(body))===checksum,'Corrupt event '+f);
    apply(body);seq++;head=checksum;
  }
}
function changed(){
  return jobs.filter(t=>{
    const s=state(t.id);
    if(!['review','accepted'].includes(s.status))return false;
    try{return s.tree!==hashFiles(t)||(s.status==='accepted'&&s.report!==reviewDigest(t.id,s.reviewer,s.review));}catch{return true;}
  }).map(t=>t.id);
}
function commit(op,id,args){
  job(id);
  const stale=changed();
  valid(op==='reopen'||!stale.length,'Changed submissions. Reopen or restore: '+stale.join(', '));
  const ev={seq:seq+1,kit:release,parent:head,time:new Date().toISOString(),op,id,args};
  if(op==='submit'){
    valid(state(id).status==='active','Submit only an active task');
    ev.tree=hashFiles(job(id));ev.contributors=evidence(id).contributors??[];
  }
  if(op==='accept'){
    valid(state(id).status==='review','Accept only a submitted task');
    checkReviewer(id,args[0]);
    ev.report=reviewDigest(id,args[0],args[1]);
  }
  apply(ev);
  const body=JSON.stringify({...ev,checksum:digest(JSON.stringify(ev))})+'\n';
  mkdirSync(dir,{recursive:true});
  // Write to a private name, sync it and atomically add a numbered entry without
  // replacing another writer's checkpoint. A losing writer must reload state.
  const tmp=join(dir,randomUUID()+'.pending'), final=join(dir,names(ev.seq));
  mkdirSync(tmp);
  const fd=openSync(join(tmp,'event.json'),'wx');
  try{writeFileSync(fd,body);fsyncSync(fd);}finally{closeSync(fd);}
  renameSync(tmp,final);
  console.log(JSON.stringify({event:ev.seq,op,id,affected:op==='reopen'?affected(id):[id],state:state(id)},null,2));
}
function summary(){
  const report={project:'Trame',events:seq,accepted:[],active:[],review:[],blocked:[],ready:[],waiting:0};
  const bad=changed();
  if(bad.length){
    report.changed=bad;
    report.recovery='Inspect each changed submission, restore the reviewed copy or reopen it before dispatch.';
  }
  for(const {id,phase} of jobs){
    const s=state(id);
    if(s.status==='accepted')report.accepted.push(id);
    else if(s.status==='pending'){
      if(!deps(id).length&&!bad.length)report.ready.push(id); else report.waiting++;
    }else report[s.status].push({id,phase,...s});
  }
  report.next=bad.length?report.recovery:report.active.length?'Continue '+report.active[0].id+' at its recorded next step.':
    report.ready.length?'Run node session.mjs brief '+report.ready[0]+'. Claim it and begin implementation.':
    report.review.length?'Arrange independent review.':report.blocked.length?'Resolve documented blockers.':'All work orders accepted. Check the milestone evidence separately.';
  return report;
}
const usage=`node session.mjs start                     verify design fixtures and show actual queue
node session.mjs status                    reload durable progress
node session.mjs brief ID                  show owner, inputs, tests, scope and handoff
node session.mjs claim ID OWNER            take one ready work order
node session.mjs checkpoint ID NOTE NEXT   persist what changed and where to resume
node session.mjs block ID REASON NEXT      pause this task with a specific recovery action
node session.mjs unblock ID NEXT           continue after resolving the blocker
node session.mjs transfer ID OWNER NEXT    hand off active or blocked work
node session.mjs submit ID                  bind task files and evidence.json for review
node session.mjs accept ID REVIEWER REF     bind a progress/reviews/REPORT.json file
node session.mjs reopen ID REASON           invalidate the task and downstream acceptances
node session.mjs history [ID]              read all events or one task's events
Use quotes around multiword arguments. This is coordination state, never a certificate.`;
function main(){
  const [cmd='status',id,...args]=process.argv.slice(2);
  if(cmd==='help'||cmd==='--help'){console.log(usage);return;}
  initialize();
  if(cmd==='start')execFileSync(process.execPath,[join(root,'tools','check-kit.mjs')],{cwd:root,stdio:'inherit'});
  ledger();
  if(cmd==='status'||cmd==='start')return console.log(JSON.stringify(summary(),null,2));
  if(cmd==='brief'){
    const task=job(id);
    const report={...task,read:task.read.map(f=>'design/'+f),state:state(id),contributors:[...(actors.get(id)??[])],needsOutstanding:deps(id),
      consumers:jobs.filter(t=>t.needs.includes(id)).map(t=>t.id),
      cases:cases.filter(c=>task.cases.includes(c.id)),changedSubmissions:changed()};
    return console.log(JSON.stringify(report,null,2));
  }
  if(cmd==='history'){
    if(id)job(id);
    for(let i=1;i<=seq;i++){
      const e=json('progress/events/'+names(i)+'/event.json');
      if(!id||e.id===id||(e.op==='reopen'&&affected(e.id).includes(id)))console.log(JSON.stringify(e));
    }
    return;
  }
  commit(cmd,id,args);
}
try{main();}catch(err){console.error('Trame coordinator: '+err.message);process.exitCode=1;}
