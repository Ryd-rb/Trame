// Produce portable-stage claims for public RV64I development controls.
// A separate executable derives the actual histories and checks every stage.
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {readFileSync as read, writeFileSync} from 'node:fs';
import {join} from 'node:path';
import {encode,parse} from '../progress/provisional/wasm/module-02/work/tests/compact.mjs';
const sha=b=>createHash('sha256').update(b).digest('hex');
const write=(file,b)=>writeFileSync(file,b,{flag:'wx'});
const model='trame.rv64i.register-model/1;isa=20260120;rv32i=2.1;rv64i=2.1;le;ialign=32;no-memory;no-traps;identity-loader';
const tags=['source','preopt','postopt','target','binary'];
const exclusions=['Pure register CPU region without circuit implementation','Healthy RV64I model without fault inputs'];

export function checkSelection({c,prefix,folder,out,optimized=false,candidate,identity,run,check,pins=[]}){
  const path=n=>join(folder,n);
  const get=n=>parse(read(path(n),'utf8').trimEnd());
  const bind=name=>{const b=read(path(name));return {name,bytes:b.length,sha256:sha(b)}};
  const text=(n,s)=>{write(path(n),s);return bind(n)};
  const put=(n,v)=>text(n,encode(v));
  assert(read(path('source.trame')).equals(candidate));
  const pkg=bind('package.trc');
  const image=bind('code.bin');
  const input=text('input.trame',c.source);
  const selected=bind('source.trame');
  const target=bind('selection.trc');
  const stages=[input,input,selected,target,pkg].map((artifact,i)=>({stage:tags[i],artifact,exclusion:null}));
  for(const [i,stage] of ['circuit','faults'].entries())stages.push({stage,artifact:null,exclusion:exclusions[i]});
  const contract=c.contract?text('contract.trc',c.contract):put('contract.trc',{format:'um.contract/1',profile:'UM16',input:'u16',revision:1,
    objective:c.name,maxTicks:c.maxTicks,effects:[],outputs:c.outputs});
  const abi=put('abi.trc',{format:'trame.rv64i-abi/1',input:10,outputs:[10,11,12],
    clobbers:[5,6,7,13,14,15,16,17,28,29,30,31]});
  const required=pins.map(({offset,bytes},i)=>{
    const content=text('pin-'+i,Buffer.from(bytes));
    const contract=put('pin-'+i+'.trc',{format:'trame.rv64i-byte-pin-contract/1',
      source:input,package:pkg,abi,asset:'code',offset,length:bytes.length});
    return {asset:'code',offset,bytes:content,contract};
  });
  const plan=put('plan.trc',{format:'trame.target-plan/1',source:input,profile:'rv64i/1',abi,
    environment:text('environment','trame.rv64i-pure-region-environment/1'),
    observations:text('observations','trame.um16-full-logical-observations/1'),
    features:text('features','trame.rv64i-base-register-features/1'),
    limits:put('limits.trc',{format:'trame.rv64i-limits/1',max_ticks:c.maxTicks}),pins:required,faults:null});
  const instructions=parse(c.source.toString()).code;
  // These are claims only. The checker derives both histories, terminal
  // register labels and all outcomes independently from their exact inputs.
  const sourceCuts=get('target-cuts.trc').map(([lo,hi,path])=>{
    const [op,...regs]=instructions[path.at(-1)[0]];
    assert.equal(op,'ret');
    return [lo,hi,path,path,regs.map(i=>'r'+i)];
  });
  const cuts=put('portable.trc',sourceCuts);
  const relations=[cuts,cuts,bind('target-cuts.trc'),bind('binary-cuts.trc')].map((cut,i)=>{
    const from=stages[i].artifact,to=stages[i+1].artifact;
    const pair=i===1&&optimized;
    const proof=put('proof-'+i+'.trc',{format:'trame.rv64i-finite-proof/'+(pair?2:1),from,to,cuts:cut,
      method:i>=2?'exhaustive-u16/1':pair?'full-state-u16/1':'identity-source/1'});
    return {from,to,cuts:cut,proof};
  });
  const placeholder=text('public-development','Public control. No admission or protected authority.');
  const request={format:'trame.target-request/1',run:prefix,objective:placeholder,history:placeholder,
    contract,review:placeholder,model:text('model',model),tools:text('tool.trc',identity),plan,package:pkg,
    maps:put('maps.trc',{format:'trame.target-maps/1',relations}),stages,evidence:[]};
  const requestFile=join(out,prefix+'.trc');
  write(requestFile,encode(request));
  const response=run(check,['--request',requestFile,folder]);
  write(join(out,prefix+'-checked.trc'),response);
  const report=parse(response.toString().trimEnd());
  assert.equal(report.status,'checked');
  assert.equal(report.image_sha256,image.sha256);
  assert.equal(report.request.sha256,sha(read(requestFile)));
  assert.equal(report.inputs,65536);
  assert.equal(report.stages.length,7);
  for(const [i,stage] of report.stages.entries()){
    if(i>=5){assert.equal(stage.exclusion,exclusions[i-5]);continue;}
    assert.equal(stage.stage,tags[i]);
    assert.equal(stage.artifact.sha256,stages[i].artifact.sha256);
    assert.equal(stage.inputs,65536);
    assert.equal(stage.missing.length,0);
    assert(stage.inventory.length&&stage.witnesses.length===stage.inventory.length);
  }
  for(const b of Object.values(report.bindings)){
    assert.equal(bind(b.name).sha256,b.sha256);
  }
  const counts=get('target-cuts.trc').reduce(([steps,ticks],[lo,hi,s,t])=>
    [steps+t.length*(hi-lo+1),ticks+s.length*(hi-lo+1)],[0,0]);
  return {bytes:image.bytes,code:image.sha256,steps:counts[0],ticks:counts[1],
    response:sha(response),request:sha(read(requestFile)),source:selected.sha256};
}
