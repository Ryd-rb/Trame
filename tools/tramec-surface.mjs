// Development build and semantic replay for a standalone Windows surface.
// Cargo sees an absolute source root. The application stays source-only.
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {constants,copyFileSync,existsSync,lstatSync,readFileSync,readdirSync,realpathSync} from 'node:fs';
import {dirname,join,resolve} from 'node:path';
import {fileURLToPath} from 'node:url';

const [folder,output,option,...extra]=process.argv.slice(2);
assert(folder&&output&&/\.exe$/i.test(output)&&(!option||option==='--portable')&&!extra.length,
  'Usage: node tools/tramec-surface.mjs APP_DIRECTORY NEW.exe [--portable]');
assert.equal(process.platform,'win32','The Win32 surface needs a Windows build host');
const root=fileURLToPath(new URL('../',import.meta.url));
const app=realpathSync(folder);
const dest=resolve(output);
assert(!existsSync(dest),'Output must be new');
assert(lstatSync(dirname(dest)).isDirectory(),'Missing output directory');
assert(lstatSync(join(app,'main.trame')).isFile(),'Missing main.trame');
assert(realpathSync(dirname(dest)).toLowerCase()!==app.toLowerCase(),'Keep the executable outside the source directory');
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
delete env.CARGO_ENCODED_RUSTFLAGS;
delete env.RUSTFLAGS;
if(!option) env.RUSTFLAGS='-C target-cpu=native';
const target=join(root,'.trame-build','surface-player');
const binary=join(target,'release','trame-player.exe');
const digest=path=>createHash('sha256').update(readFileSync(path)).digest('hex');
const common=['--manifest-path','bootstrap/surface/Cargo.toml','--bin','trame-player',
  '--release','--locked','--offline','--target-dir',target];
const run=(exe,args)=>execFileSync(exe,args,{cwd:root,env,windowsHide:true,stdio:'inherit'});
run('cargo',['build',...common]);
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
assert(proof.includes('Candidate executable contains and reports the verified '),'Missing installed shader comparison');
assert.equal(digest(binary),machine,'Executable changed during replay');
assert.equal(identity(),source,'Source changed during replay');
copyFileSync(binary,dest,constants.COPYFILE_EXCL);
assert.equal(digest(dest),machine,'Copy differs from the checked binary');
console.log('Development executable',dest);
console.log('Source inventory SHA-256',source);
console.log('Executable SHA-256',machine);
console.log('Development checks passed. Full target certification remains unresolved.');
