// Nonvisual verification entry point. The delivered kit and its frozen tools
// remain byte-identical. Do not execute reference suites that inspect colors.
import assert from 'node:assert/strict';
import {execFileSync, spawn} from 'node:child_process';
import {availableParallelism, freemem} from 'node:os';
import {closeSync, existsSync, lstatSync, mkdirSync, mkdtempSync, openSync, readFileSync, writeSync} from 'node:fs';
import {resolve} from 'node:path';
import {fileURLToPath,pathToFileURL} from 'node:url';
import {checkShared} from './shared.mjs';
import {checkProduct} from './check-compact.mjs';
import {checkHistory} from './history.mjs';

const root=fileURLToPath(new URL('../',import.meta.url));
process.chdir(root);
const flags = process.argv.slice(2);
assert(flags.every(f=>['--baseline','--rust','--libraries','--native','--rebuild','--portable','--rv64','--hardware','--rivo','--all','--surface','--self-host'].includes(f)),
  'usage: node tools/verify.mjs [--baseline] [--rust] [--libraries] [--native] [--rebuild] [--portable] [--rv64] [--hardware] [--rivo] [--all] [--surface] [--self-host]');
console.log('Verified offline historical source archive:',checkHistory());
const run=(exe,args,quiet=false)=>execFileSync(exe,args,{
  cwd:root,windowsHide:true,stdio:quiet?'pipe':'inherit',encoding:'utf8',
  env:{...process.env,CARGO_NET_OFFLINE:'true'}
});
const state=(...args)=>JSON.parse(run(process.execPath,['session.mjs',...args],true));
const status=state('status');
const accepted=new Set(status.accepted);
const crates=new Set();
const products=new Set();
for(const id of accepted){
  const brief=state('brief',id);
  assert.deepEqual(brief.changedSubmissions,[]);
  const ev=JSON.parse(readFileSync(brief.owns+'evidence.json'));
  if(id!=='platform') assert(ev.successor,'Missing reviewed transport version for '+id);
  for(const [shared] of checkShared(ev)){
    crates.add(shared);
    products.add(shared);
  }
  products.add(id);
  if(existsSync(brief.owns+'Cargo.toml')) crates.add(id);
  if(id==='wire') crates.add('wire-text');
  if(id==='alignment') crates.add('alignment-pair');
  if(id==='adversary') crates.add('adversary-checker');
}
for(const [extra,deps] of [['exchange',['inventory','vm','encode']],['formalizer-demo',['author','critic']]]){
  const file='implementation/'+extra+'/evidence.json';
  if(deps.every(id=>accepted.has(id))){
    assert(existsSync(file),'Missing integration evidence for '+extra);
    const ev=JSON.parse(readFileSync(file));
    assert(ev.successor,'Missing compact revalidation for '+extra);
    checkShared(ev);
    products.add(extra);
    crates.add(extra);
  }
}
run(process.execPath,['tools/test-compact.mjs']);
console.log('Inspected accepted product files and examples:',checkProduct(products));
console.log('Verified accepted source and review bindings:',...accepted);
console.log('Active',status.active.length,'in review',status.review.length,
  'blocked',status.blocked.length,'ready',status.ready.length,'waiting',status.waiting);

async function scoped(file, edits) {
  let code=readFileSync(file,'utf8');
  for(const [from,to] of edits){
    assert.equal(code.split(from).length,2,'Unexpected baseline entry in '+file);
    code=code.replace(from,to);
  }
  code=code.replaceAll('import.meta.url',JSON.stringify(pathToFileURL(resolve(file)).href));
  await import('data:text/javascript;base64,'+Buffer.from(code).toString('base64'));
}

if(flags.includes('--baseline')||flags.includes('--all')){
  console.log('Excluding reference test-web and test-app under the owner image test rule.');
  process.argv=[process.execPath,'tools/check-kit.mjs','--restart'];
  await scoped('design/tools/check.mjs',[
    ["'systems','web','lowering'","'systems','lowering'"],
    ["from './um16.mjs'","from '"+pathToFileURL(resolve("design/tools/um16.mjs")).href+"'"]
  ]);
  await scoped('tools/check-kit.mjs',[
    ["call(process.execPath,['design/tools/check.mjs']);",""],
    ["'test-compiler','test-app','test-preview'","'test-compiler','test-preview'"]
  ]);
}
const failedProfiles = [];
function checkProfile(id, exe, args) {
  const start = performance.now();
  const label = id+' '+JSON.stringify([exe,...args]);
  console.log(new Date().toISOString(),label,'starting');
  let exit=0;
  try { run(exe,args); }
  catch(error) {
    exit=error.status??error.signal??'launch';
    failedProfiles.push(label);
    console.error(error.message);
  }
  console.log(new Date().toISOString(),label,'exit='+exit,'elapsed_ms='+Math.round(performance.now()-start));
}
function testCrate(id,path,...additionalFeatures) {
  console.log('Testing',id);
  const manifest=['--manifest-path',path+'/Cargo.toml'];
  checkProfile(id,'cargo',['fmt',...manifest,'--','--check']);
  for(const features of [null,...additionalFeatures]){
    const args=[...manifest,'--locked','--offline','--target-dir','.trame-build/'+id,'--quiet'];
    if(features){
      console.log('Testing',id,'with',features);
      args.push('--features',features);
    }
    // Collect independent failures in this freeze. A replay still has
    // to build its own inputs and every failed check rejects the group.
    const test=['test','--no-fail-fast',...args];
    checkProfile(id,'cargo',test);
    checkProfile(id,'cargo',[...test,'--release']);
    checkProfile(id,'cargo',['clippy',...args,'--all-targets','--','-D','warnings']);
  }
}
const libraries=flags.includes('--libraries')||flags.includes('--all');
const labs=['avl','robin_map','bplus','red_black','indexed_heap','patricia','rollback_dsu','adjacency','rank_select','interval_tree','monotone_queue'];
if(libraries){
  for(const id of ['collections','numbers','hash','trees','graphs','indexes','paths',...labs]){
    testCrate('stdlib-'+id,'stdlib/'+id+'/checks');
  }
  testCrate('encoder-01','progress/provisional/self-host/encoder-01/work');
}
if(libraries||flags.includes('--native')){
  testCrate('native-bootstrap','bootstrap/native');
  for(const id of labs){
    run(process.execPath,['tools/start-collection.mjs',id,'--check']);
    testCrate('lab-'+id,'stdlib/'+id+'/lab');
  }
  testCrate('collections-bench','benchmarks/collections');
}
if(flags.includes('--rebuild')||flags.includes('--all')){
  // Include files and the first-generation build driver are outside the
  // final crate's module tree. Do not edit the staged lowering output.
  run('rustfmt',['--edition','2024','--check','--config','skip_children=true',
    ...['audit','corpus','export','make','seed'].map(s=>'bootstrap/rebuild/'+s+'.rs')]);
  testCrate('compiler-rebuild','bootstrap/rebuild','borrowed-words');
  testCrate('compiler-recheck','bootstrap/rebuild/check','borrowed-words');
}
if(flags.includes('--portable')||flags.includes('--all')){
  run('rustfmt',['--edition','2024','--check','--config','skip_children=true',
    'bootstrap/portable/seed/build.rs','bootstrap/portable/seed/emit.rs']);
  testCrate('compiler-portable','bootstrap/portable');
  const raw=run('cargo',['run','--quiet','--offline','--locked','--release',
    '--manifest-path','bootstrap/portable/Cargo.toml','--target-dir','.trame-build/compiler-portable'],true);
  assert.equal(raw,readFileSync('bootstrap/portable/evidence/rebuild.trc','utf8'),
    'Changed portable compiler rebuild');
  const sites=run('cargo',['run','--quiet','--offline','--locked','--release','--example','sites',
    '--manifest-path','bootstrap/portable/Cargo.toml','--target-dir','.trame-build/compiler-portable'],true);
  assert.equal(sites,readFileSync('bootstrap/portable/evidence/sites.trc','utf8'),
    'Changed guest compiler code or source locations');
}
if(flags.includes('--rv64')||flags.includes('--all')){
  for(const [task,id] of [['isa-models','rvmodel-02'],['rv64i','select-02'],['refinement','cuts-02']]){
    testCrate(id,'progress/provisional/'+task+'/'+id+'/work');
  }
  run('cargo',['build','--quiet','--offline','--locked','--release','--example','powers',
    '--manifest-path','bootstrap/portable/Cargo.toml','--target-dir','.trame-build/compiler-portable']);
  const suffix=process.platform==='win32'?'.exe':'';
  run(process.execPath,['tools/power-check.mjs','--candidates',
    '.trame-build/compiler-portable/release/examples/powers'+suffix]);
}
if(flags.includes('--hardware')||flags.includes('--all')){
  testCrate('hardware-lab','benchmarks/hardware');
  for(const [id,path] of [['hardware-lab','benchmarks/hardware'],
    ['cuts-02','progress/provisional/refinement/cuts-02/work']]){
    run('cargo',['build','--quiet','--offline','--locked','--release','--bins',
      '--manifest-path',path+'/Cargo.toml','--target-dir','.trame-build/'+id]);
  }
  const suffix=process.platform==='win32'?'.exe':'';
  if(!existsSync('private'))mkdirSync('private');
  assert(lstatSync('private').isDirectory());
  const path=mkdtempSync('private/rv64-hardware-')+'/run';
  console.log('Private RV64I evidence:',path);
  run(process.execPath,['tools/hardware-check.mjs',
    '.trame-build/hardware-lab/release/trame-hardware-lab'+suffix,
    '.trame-build/cuts-02/release/trame-refinement'+suffix,path]);
}
if(flags.includes('--rivo')||flags.includes('--all')){
  // Ordinary checks have no ambient installation or authority. The
  // end-to-end harness builds and pins its own private development tools.
  for(const key of Object.keys(process.env))if(/^RIVO_/i.test(key))delete process.env[key];
  process.env.CARGO_BUILD_JOBS='1';
  process.env.CARGO_INCREMENTAL='0';
  process.env.RUST_TEST_THREADS='1';
  for(const name of ['front','rv','x64','arm','verify','opt','sys','scheck','driver','audit']){
    testCrate('rivo-'+name,'bootstrap/rivo/'+name);
  }
  if(!existsSync('private'))mkdirSync('private',{mode:0o700});
  assert(lstatSync('private').isDirectory());
  const site=mkdtempSync('private/rivo-check-')+'/site';
  console.log('Private driver, peer and checker evidence:',site);
  run(process.execPath,['tools/rivo.mjs','--private','--test',site]);
}
if(flags.includes('--rust')||flags.includes('--all')){
  for(const id of crates){
    const component=({'wire-text':'wire/text','alignment-pair':'alignment/checker','adversary-checker':'adversary/checker'})[id]??id;
    if(id==='release'){
      for(const name of ['package','approval'])testCrate('release/'+name+'-target','implementation/release/'+name);
    }
    testCrate(id,'implementation/'+component);
  }
}
// Opt in separately on hosts with the Windows and Vulkan SDKs.
if(flags.includes('--surface')){
  process.env.CARGO_INCREMENTAL='0';
  delete process.env.TRAME_APP;
  delete process.env.TRAME_DEVICE;
  delete process.env.TRAME_SOURCE_ID;
  delete process.env.TRAME_VERIFY_CANDIDATE;
  testCrate('surface-kernel','bootstrap/source');
  for(const name of ['kernel','finite','gpu']){
    testCrate('surface-'+name,'bootstrap/'+name);
  }
  run('cargo',['test','--manifest-path','bootstrap/finite/Cargo.toml','--locked','--offline',
    '--target-dir','.trame-build/surface-finite','--example','surface-replay','--release']);
  const surface=['--manifest-path','bootstrap/surface/Cargo.toml','--locked','--offline',
    '--target-dir','.trame-build/surface-player','--bin','trame-player'];
  testCrate('surface-player','bootstrap/surface');
  run('cargo',['test',...surface,'--release','--features','reference','--','--test-threads=1','--nocapture']);
  run('cargo',['clippy',...surface,'--tests','--features','reference','--','-D','warnings']);
}
// Transitional control only. Keep both source bootstrap routes separate.
// The standalone campaign and its clean processes never invoke this file.
if(flags.includes('--self-host')){
  assert.equal(process.platform,'win32');
  mkdirSync('private',{recursive:true});
  assert(lstatSync('private').isDirectory());
  const logs=mkdtempSync('private/host-');
  const session=logs.slice('private/'.length);
  const failures=[];
  // Each heavy lane is single-job. Leave at least 2.5 GiB beyond two 1 GiB working sets.
  const parallel=availableParallelism()>=6 && freemem()>=4608*1024**2;
  const overlap=parallel && availableParallelism()>=8 && freemem()>=7*1024**3;
  const env={...process.env,CARGO_NET_OFFLINE:'true',CARGO_INCREMENTAL:'0',CARGO_BUILD_JOBS:'1',
    CARGO_BUILD_BUILD_DIR:resolve('.trame-build/self-host'),RUST_TEST_THREADS:'1'};
  console.log('Self-host session',session,'logs',logs,'dual lanes',parallel,'overlap bridge checks',overlap);
  async function stage(name,program,args){
    const fd=openSync(logs+'/'+name+'.log','wx',0o600);
    const start=performance.now();
    const record = detail => {
      const line=new Date().toISOString()+' '+name+' '+detail;
      writeSync(fd,line+'\n');
      console.log(line);
    };
    try {
      const tmp=resolve(logs,name+'-tmp');
      mkdirSync(tmp);
      record(JSON.stringify([program,...args])+' jobs=1 threads=1 temp='+tmp);
      const code=await new Promise((done,reject)=>{
        const child=spawn(program,args,{cwd:root,env:{...env,TMP:tmp,TEMP:tmp},windowsHide:true,stdio:['ignore',fd,fd]});
        child.once('error',reject);
        child.once('close',(code,signal)=>done(code??signal??'unknown'));
      });
      record('exit='+code+' elapsed_ms='+Math.round(performance.now()-start));
      if(code===0)return true;
    } catch(error) {
      record('launch failed '+error.message);
    } finally { closeSync(fd); }
    failures.push(name);
    return false;
  }
  const campaign=(mode,...extra)=>stage(mode,'pwsh',['-NoProfile','-NonInteractive','-File',
    'tools/Verify-SelfHost.ps1','-Session',session,'-Mode',mode,...extra]);
  const manifest=['--manifest-path','bootstrap/portable/Cargo.toml'];
  const options=[...manifest,'--offline','--locked','--target-dir','.trame-build/self-host','--features','self-host'];
  async function historical(){
    const built=await stage('bridge-build','cargo',['build',...options,'--release','--example','stage0']);
    await stage('bridge-fmt','cargo',['fmt',...manifest,'--','--check']);
    await stage('bridge-test','cargo',['test','--no-fail-fast',...options]);
    await stage('bridge-release','cargo',['test','--no-fail-fast',...options,'--release']);
    await stage('bridge-clippy','cargo',['clippy',...options,'--all-targets','--','-D','warnings']);
    return built;
  }
  async function both(a,b){
    if(!parallel)return [await a(),await b()];
    const rows=await Promise.allSettled([a(),b()]);
    for(const row of rows)if(row.status==='rejected')failures.push(row.reason);
    return rows.map(row=>row.status==='fulfilled' && row.value);
  }
  // Keep the clean recovery path off the Cargo critical path. On a
  // single worker run it first. On two workers the second can build the
  // bridge during Prepare and Recovery. Controls needs no stage zero.
  const prior=parallel ? historical().catch(e=>{failures.push(e);return false;}) : null;
  try {
    const ready=await campaign('Prepare');
    if(ready){
      let controls,programs=false;
      const check=()=>controls??=campaign('Controls');
      const [recovered,bridged]=await both(async()=>{
        const ok=await campaign('Recovery');
        if(ok)programs=await campaign('Programs');
        else await check();
        return ok;
      },async()=>{
        if(overlap)await check();
        const seed=await (prior??historical());
        await check();
        if(seed)return campaign('Bridge','-Stage0',resolve('.trame-build/self-host/release/examples/stage0.exe'));
        return false;
      });
      if(recovered && bridged && await campaign('Compare') && await controls && programs){
        await campaign('Install');
      }
    } else if(!prior)await historical();
  } finally { if(prior)await prior; }
  assert(!failures.length,'Self-host failures '+failures.join(', ')+' in '+logs);
}
assert(!failedProfiles.length,'Failed profiles:\n'+failedProfiles.join('\n'));
console.log('Requested checks passed. No work-order or release status changed.');
