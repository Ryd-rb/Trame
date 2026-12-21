// Verify bundled materials without modifying the project ledger or the design.
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { existsSync, readFileSync, lstatSync } from 'node:fs';
import { dirname, join, relative, resolve, sep } from 'node:path';
import { fileURLToPath } from 'node:url';
import { execFileSync } from 'node:child_process';
const root=fileURLToPath(new URL('../',import.meta.url));
const args=process.argv.slice(2);
assert(args.every(x=>['--pristine','--rust','--release','--restart'].includes(x)),'Unexpected verification option');
const pristine=args.includes('--pristine');
const paths=new Set();
let verified=0;
for(const line of readFileSync(join(root,'KIT-SHA256'),'utf8').trimEnd().split(/\r?\n/)){
  const [hex,file]=line.split('  ');
  assert(/^[a-f0-9]{64}$/.test(hex)&&file&&/^[a-zA-Z0-9_./-]+$/.test(file)&&!file.includes('..')&&!file.startsWith('/')&&!paths.has(file),'Invalid kit manifest');
  paths.add(file);
  if(!pristine&&file.startsWith('implementation/'))continue;
  const name=join(root,file);
  assert(lstatSync(name).isFile(),file);
  assert.equal(createHash('sha256').update(readFileSync(name)).digest('hex'),hex,file+' differs from delivered bytes');
  verified++;
}
for(const f of ['session.mjs','START_HERE.md','AGENTS.md','design/SHA256SUMS','design/examples/split/split.trame','tools/test-session.mjs'])assert(paths.has(f),f);
console.log('Trame handoff files verified:',verified,'of',paths.size,pristine?'including all starting sources.':'(mutable implementation excluded).');
for(const f of paths){
  if(!f.endsWith('.md')||f.startsWith('design/')||(!pristine&&f.startsWith('implementation/')))continue;
  const md=readFileSync(join(root,f),'utf8');
  assert(!md.includes('\ufffd')&&md.split('\n').filter(l=>l.startsWith('```')).length%2===0,f);
  for(const [,link] of md.matchAll(/\]\(([^)#]+)(?:#[^)]*)?\)/g)){
    if(link.startsWith('https://'))continue;
    const dest=relative(root,resolve(root,dirname(f),link)).split(sep).join('/');
    assert(paths.has(dest),f+' unresolved handoff link '+link);
  }
}
function call(file,argv){
  execFileSync(file,argv,{cwd:root,windowsHide:true,stdio:'inherit',env:{...process.env,CARGO_NET_OFFLINE:'true'}});
}
call(process.execPath,['design/tools/check.mjs']);
for(const name of ['test-compiler','test-app','test-preview'])call(process.execPath,['browser/'+name+'.mjs']);
if(args.includes('--restart'))call(process.execPath,['tools/test-session.mjs']);
if(args.includes('--rust')||args.includes('--release')){
  call('rustc',['--version']);call('cargo',['--version']);
  for(const id of ['platform','wire','holdout','checker-core']){
    const manifest=join('implementation',id,'Cargo.toml');
    assert(existsSync(join(root,manifest)),manifest);
    const base=['test','--offline','--locked','--manifest-path',manifest,'--target-dir',join('.trame-build',id)];
    call('cargo',base);
    if(args.includes('--release'))call('cargo',[...base,'--release']);
  }
}
console.log('Requested baseline checks complete. This command never accepts work orders or approves binaries.');
