// Read-only scheduling aid. "Done" means accepted by the coordinator, not merely started.
import { readFileSync } from 'node:fs';
const get=f=>JSON.parse(readFileSync(new URL('../'+f,import.meta.url),'utf8'));
const jobs=get('tasks.json').tasks;
const byId=new Map(jobs.map(x=>[x.id,x]));
const [cmd='ready',...args]=process.argv.slice(2);
const requireId=x=>{if(!byId.has(x))throw Error('Unknown work order: '+x);return byId.get(x);};
if(cmd==='ready'){
  const approved=new Set(args);
  for(const id of approved)for(const d of requireId(id).needs)
    if(!approved.has(d))throw Error(id+' requires approved '+d);
  const ready=jobs.filter(t=>!approved.has(t.id)&&t.needs.every(d=>approved.has(d)));
  console.log(JSON.stringify(ready.map(({id,team,phase,owns})=>({id,team,phase,owns})),null,2));
}else if(cmd==='brief' && args.length===1){
  const job=requireId(args[0]);
  const cases=get('acceptance.json').cases.filter(c=>job.cases.includes(c.id));
  const consumers=jobs.filter(t=>t.needs.includes(job.id)).map(t=>t.id);
  console.log(JSON.stringify({policy:'Read the root AGENTS.md first. Verify actual prerequisites and isolation before starting.',job,consumers,cases},null,2));
}else if(cmd==='waves' && !args.length){
  const completed=new Set(), waves=[];
  while(completed.size<jobs.length){
    const ids=jobs.filter(t=>!completed.has(t.id)&&t.needs.every(d=>completed.has(d))).map(t=>t.id);
    if(!ids.length)throw Error('Unsatisfied dependencies');
    waves.push(ids);
    for(const id of ids)completed.add(id);
  }
  console.log(JSON.stringify(waves,null,2));
}else{
  console.error('Usage: node tools/dispatch.mjs ready [approved IDs ...] | brief ID | waves');
  process.exitCode=2;
}
