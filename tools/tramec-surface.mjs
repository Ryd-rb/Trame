// Development build and semantic replay for a standalone Windows surface.
// Cargo sees an absolute source root. The application stays source-only.
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {constants,copyFileSync,existsSync,lstatSync,mkdirSync,readFileSync,readdirSync,realpathSync,writeFileSync} from 'node:fs';
import {homedir} from 'node:os';
import {dirname,join,resolve,sep} from 'node:path';
import {fileURLToPath} from 'node:url';

const [folder,output,...options]=process.argv.slice(2);
const usage='Usage: node tools/tramec-surface.mjs APP_DIRECTORY NEW.exe [--portable] [--tune NEW_DIRECTORY SEED CASE STEPS ...]';
const portable=options[0]==='--portable';
if(portable) options.shift();
const [mode,profile,...values]=options;
assert(folder&&output&&/\.exe$/i.test(output)&&(!options.length||
  (mode==='--tune'&&profile&&values.length>=3&&values.length<=48&&values.length%3===0)),usage);
assert.equal(process.platform,'win32','The Win32 surface needs a Windows build host');
const root=fileURLToPath(new URL('../',import.meta.url));
const app=realpathSync(folder);
const dest=resolve(output);
assert(!existsSync(dest),'Output must be new');
assert(lstatSync(dirname(dest)).isDirectory(),'Missing output directory');
assert(lstatSync(join(app,'main.trame')).isFile(),'Missing main.trame');
const outside=path=>{
  const dir=realpathSync(dirname(path)).toLowerCase();
  const src=app.toLowerCase();
  assert(dir!==src&&!dir.startsWith(src+sep),'Keep build products outside the source directory');
};
outside(dest);
function identity(){
  const hash=createHash('sha256');
  const files=readdirSync(app).filter(n=>/\.trame$/i.test(n)).sort();
  for(const name of files){
    const path=join(app,name);
    const stat=lstatSync(path);
    assert(stat.isFile()&&stat.size<=4194304,'Expected bounded regular Trame sources');
    hash.update(name).update('\0').update(String(stat.size)).update('\0').update(readFileSync(path));
  }
  return hash.digest('hex');
}
const source=identity();
const env={...process.env,TRAME_APP:app,TRAME_SOURCE_ID:source,CARGO_NET_OFFLINE:'true',CARGO_INCREMENTAL:'0'};
delete env.TRAME_DEVICE;
delete env.RUSTFLAGS;
delete env.LLVM_PROFILE_FILE;
const flags=portable?[]:['-C','target-cpu=native'];
// Keep absolute developer paths out of diagnostic strings in the player.
for(const [path,name] of [[homedir(),'home'],[env.CARGO_HOME,'cargo'],[resolve(root),'trame'],[app,'app']]){
  if(path) flags.push('--remap-path-prefix='+resolve(path)+'=/'+name);
}
const encode=more=>[...flags,...more].join('\x1f');
env.CARGO_ENCODED_RUSTFLAGS=encode([]);
const target=join(root,'.trame-build','surface-player');
const binary=join(target,'release','trame-player.exe');
const digest=path=>createHash('sha256').update(readFileSync(path)).digest('hex');
const common=['--manifest-path','bootstrap/surface/Cargo.toml','--bin','trame-player',
  '--release','--locked','--offline','--target-dir',target];
const run=(exe,args,vars=env)=>execFileSync(exe,args,{cwd:root,env:vars,windowsHide:true,stdio:'inherit'});
const capture=(exe,args,vars=env)=>execFileSync(exe,args,{cwd:root,env:vars,windowsHide:true,
  encoding:'utf8',stdio:['ignore','pipe','inherit']});
function train(){
  const dir=resolve(profile);
  outside(dir);
  assert(!existsSync(dir)&&!dir.includes('%'),'Use an unused profile directory without %');
  const workloads=[];
  let total=0;
  for(let i=0;i<values.length;i+=3){
    const row=values.slice(i,i+3);
    assert(row.every(s=>/^(?:0|-?[1-9][0-9]*)$/.test(s)&&Number(s)>=-2147483648&&Number(s)<=2147483647),usage);
    const [seed,id,count]=row;
    total+=Number(count);
    assert(Number(count)>=1&&Number(count)<=4096&&total<=8192,'Training budget exceeded');
    workloads.push(['--profile',count,'--case',id,'--seed',seed]);
  }
  const sysroot=capture('rustc',['--print','sysroot']).trim();
  const tool=join(sysroot,'lib','rustlib','x86_64-pc-windows-msvc','bin','llvm-profdata.exe');
  assert(existsSync(tool),'Optional tuning needs llvm-tools-preview from the active Rust MSVC toolchain');
  mkdirSync(dir);
  const generate={...env,CARGO_ENCODED_RUSTFLAGS:encode(['-Cprofile-generate='+dir])};
  run('cargo',['build',...common],generate);
  assert.equal(identity(),source,'Source changed during instrumentation');
  const raw=[];
  const samples=[];
  const sum=text=>{
    const m=/^sum=(-?[0-9]+)\r?$/m.exec(text);
    assert(m,'Missing workload result');
    return m[1];
  };
  for(const [i,args] of workloads.entries()){
    const name='workload-'+i;
    const log=capture(binary,args,{...generate,LLVM_PROFILE_FILE:join(dir,name+'-%m-%p.profraw')});
    const files=readdirSync(dir).filter(n=>n.startsWith(name+'-')&&n.endsWith('.profraw'));
    assert.equal(files.length,1,'Missing or ambiguous profile');
    const file=join(dir,files[0]);
    assert(lstatSync(file).isFile()&&lstatSync(file).size>0,'Expected a regular profile');
    writeFileSync(join(dir,name+'.log'),args.join(' ')+'\n'+log,{flag:'wx'});
    raw.push(file);
    samples.push(sum(log));
  }
  const data=join(dir,'training.profdata');
  run(tool,['merge',...raw,'-o',data]);
  writeFileSync(join(dir,'training.txt'),[
    'Source '+source,'Instrumented executable '+digest(binary),'Profile '+digest(data),
    capture('rustc',['--version','--verbose']),capture(tool,['show','--topn=40',data])
  ].join('\n'),{flag:'wx'});
  const hash=digest(data);
  console.log('Training profile SHA-256',hash);
  run('cargo',['build',...common],{...env,CARGO_ENCODED_RUSTFLAGS:encode(['-Cprofile-use='+data])});
  assert.equal(digest(data),hash,'Profile changed during compilation');
  for(const [i,args] of workloads.entries()){
    assert.equal(sum(capture(binary,args)),samples[i],'Tuning changed a workload result');
  }
}
if(mode==='--tune') train();
else run('cargo',['build',...common]);
assert.equal(identity(),source,'Source changed during build');
const machine=digest(binary);
process.stdout.write(execFileSync(binary,['--check'],{cwd:root,env,windowsHide:true}));
env.TRAME_VERIFY_CANDIDATE='1';
let proof;
try{
  proof=execFileSync('cargo',['test',...common,'--features','reference','--','--test-threads=1','--nocapture'],
    {cwd:root,env,windowsHide:true,encoding:'utf8',stdio:['ignore','pipe','inherit'],maxBuffer:4*1024*1024});
}catch(error){
  if(error.stdout) process.stdout.write(error.stdout);
  throw new Error('Reference verification failed. No executable was exported.',{cause:error.message});
}
console.log(proof);
assert(proof.includes('Candidate executable matched all twelve gameplay observations'),'Missing executable comparison');
assert(proof.includes('Candidate executable checked project workloads='),'Missing project workload comparison');
if(existsSync(join(app,'README.trame'))){
  assert(/Candidate executable checked project workloads=[1-9]/.test(proof),'Project checks were skipped');
}
assert(proof.includes('Candidate executable contains and reports the verified '),'Missing installed shader comparison');
assert.equal(digest(binary),machine,'Executable changed during replay');
assert.equal(identity(),source,'Source changed during replay');
copyFileSync(binary,dest,constants.COPYFILE_EXCL);
assert.equal(digest(dest),machine,'Copy differs from the checked binary');
console.log('Development executable',dest);
console.log('Source inventory SHA-256',source);
console.log('Executable SHA-256',machine);
console.log('Development checks passed. Full target certification remains unresolved.');
