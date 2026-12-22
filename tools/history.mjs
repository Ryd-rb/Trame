// Immutable historical inputs. No archive member becomes a live module.
// Git produced the POSIX tar. Verify its complete identity before parsing it.
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {chmodSync, existsSync, lstatSync, mkdirSync, readFileSync, readdirSync, realpathSync, writeFileSync} from 'node:fs';
import {basename, dirname, isAbsolute, join, relative, resolve, sep} from 'node:path';
import {fileURLToPath} from 'node:url';
import {brotliDecompressSync} from 'node:zlib';

const root=fileURLToPath(new URL('../',import.meta.url));
const file=join(root,'progress','closed-01.tar.br');
const sha=b=>createHash('sha256').update(b).digest('hex');
const inside=(base,path)=>{const r=relative(base,path);return !r||r!=='..'&&!r.startsWith('..'+sep)&&!isAbsolute(r);};
const safe=path=>path.split('/').every(p=>/^[a-zA-Z0-9._-]+$/.test(p)&&!p.endsWith('.')&&
  !/^(?:con|prn|aux|nul|com[0-9]|lpt[0-9])(?:\.|$)/i.test(p));
export const retainedBase='c77b70571fe0645120ca7ef65b09e8eef4db9742';
export function retained(bytes) {
  if(bytes===undefined) {
    const stat=lstatSync(file);
    assert(stat.isFile() && stat.size===221612,'Missing or altered historical archive');
    bytes=readFileSync(file);
  }
  assert.equal(sha(bytes),'c4ae1b063fa61204a4a29579699431175cfa1ed141c10c70abbcfd7d6bbd6bc1','Archive identity');
  const tar=brotliDecompressSync(bytes,{maxOutputLength:1587200});
  assert.equal(sha(tar),'1b44f1fc9a847506cce6d95f056ecff25b543f83135b97f1f4dc3ffef14ff9b9','Tar identity');
  const attempts=new Map(), seen=new Set();
  for(let offset=0;offset<tar.length;) {
    const h=tar.subarray(offset,offset+512);
    assert.equal(h.length,512);
    if(!h[0]) { assert(tar.subarray(offset).every(b=>b===0)); break; }
    const field=(i,n)=>h.toString('ascii',i,i+n).split('\0')[0];
    const path=field(0,100),len=Number.parseInt(field(124,12),8),kind=field(156,1);
    assert(Number.isSafeInteger(len)&&len>=0);
    assert.equal(Number.parseInt(field(148,8),8),h.reduce((sum,b,i)=>sum+(i>=148&&i<156?32:b),0),'Tar checksum');
    assert.equal(field(257,6),'ustar');
    assert(!field(157,100) && !field(345,155));
    const data=tar.subarray(offset+512,offset+512+len);
    assert.equal(data.length,len);
    offset+=512+512*Math.ceil(len/512);
    if(kind==='g'){
      assert.equal(path,'pax_global_header');
      assert.equal(data.toString(),'52 comment='+retainedBase+'\n');
      continue;
    }
    if(kind==='5'){assert.equal(len,0);continue;}
    assert.equal(kind,'0');
    assert.equal(field(100,8),'0000664');
    const [,key,leaf]=path.match(/^progress\/provisional\/([a-z0-9-]+\/[a-z0-9-]+)\/([a-zA-Z0-9._/-]+)$/)??[];
    assert(key && leaf && safe(leaf));
    assert(!seen.has(path.toLowerCase()),'Duplicate member');
    seen.add(path.toLowerCase());
    if(!attempts.has(key)) attempts.set(key,new Map());
    attempts.get(key).set(leaf,data);
  }
  assert.equal(seen.size,244);
  assert.equal(attempts.size,18);
  for(const [key,files] of attempts) {
    const claim=JSON.parse(files.get('claim.json'));
    assert.equal(key,claim.task+'/'+claim.attempt);
    const checks=[...files.keys()].filter(n=>n!=='claim.json'&&!n.startsWith('work/')).sort();
    assert(checks.length>0);
    for(const [i,n] of checks.entries()){
      assert.equal(n,'checkpoint-'+String(i+1).padStart(4,'0')+'.json');
      const cp=JSON.parse(files.get(n));
      assert(cp.task===claim.task && cp.owner===claim.owner && cp.attempt===claim.attempt &&
        cp.number===i+1 && cp.closed===(i===checks.length-1),'Expected a completed reservation');
    }
  }
  return attempts;
}

// Optional surviving originals must match the complete retained file set.
// Missing originals are allowed only because the mandatory archive was checked.
export function checkMaterialized(key,files) {
  const base=join(root,'progress','provisional',key);
  if(!lstatSync(base,{throwIfNoEntry:false}))return;
  assert.equal(realpathSync.native(base),resolve(base),'Historical directory was redirected');
  let count=0;
  function walk(dir){
    assert(lstatSync(dir).isDirectory()&&!lstatSync(dir).isSymbolicLink(),dir);
    for(const name of readdirSync(dir)){
      const path=join(dir,name),stat=lstatSync(path);
      const rel=relative(base,path).split(sep).join('/');
      assert(!stat.isSymbolicLink(),'Historical link '+path);
      if(stat.isDirectory()){
        assert(rel==='work'||[...files.keys()].some(n=>n.startsWith(rel+'/')),'Unknown historical directory '+path);
        walk(path);
      }else{
        assert(stat.isFile()&&files.has(rel),'Unknown historical file '+path);
        assert(readFileSync(path).equals(files.get(rel)),'Changed historical file '+path);
        count++;
      }
    }
  }
  walk(base);
  assert.equal(count,files.size,'Incomplete historical reservation '+key);
}

// Read-only cross-check against the immutable Git snapshot, including modes,
// names, content, and Git's commit-bound tar metadata. Not needed offline.
export function checkGit(attempts=retained()) {
  const original=execFileSync('git',['archive','--format=tar',retainedBase,
    ...[...attempts.keys()].map(k=>'progress/provisional/'+k)],{cwd:root,windowsHide:true,maxBuffer:2_000_000});
  assert.equal(sha(original),'1b44f1fc9a847506cce6d95f056ecff25b543f83135b97f1f4dc3ffef14ff9b9','Historical Git bytes or modes changed');
}

export function checkHistory() {
  const entries=retained();
  let files=0,bytes=0;
  for(const [key,items] of entries){
    checkMaterialized(key,items);
    for(const data of items.values()){files++;bytes+=data.length;}
  }
  // Corruption, invalid destinations and unknown identities fail before writes.
  const bad=Buffer.from(readFileSync(file));bad[0]^=1;
  assert.throws(()=>retained(bad),/Archive identity/);
  assert.throws(()=>retained(Buffer.alloc(0)),/Archive identity/);
  assert.throws(()=>restore(entries,root,[entries.keys().next().value]),/outside this checkout/);
  assert.throws(()=>restore(entries,root,['unknown/attempt']),/Unknown historical attempt/);
  assert.throws(()=>restore(entries,root,[]));
  return {attempts:entries.size,files,bytes,archiveBytes:readFileSync(file).length};
}

// Only materialize selected attempts under a fresh, external directory.
// Pin the parent, reject redirections, and never replace a file.
export function restore(attempts, destination, selection) {
  assert(selection.length && selection.length===new Set(selection).size);
  for(const key of selection)assert(/^[a-z0-9-]+\/[a-z0-9-]+$/.test(key)&&attempts.has(key),'Unknown historical attempt '+key);
  const target=resolve(destination), parent=dirname(target);
  assert(!inside(root,target),'Use a fresh directory outside this checkout');
  assert.equal(realpathSync.native(parent),parent,'Use a canonical parent without links');
  assert(lstatSync(parent).isDirectory());
  for(let ancestor=parent;;ancestor=dirname(ancestor)){
    assert(!existsSync(join(ancestor,'.git')),'Use a directory outside every Git checkout');
    if(dirname(ancestor)===ancestor)break;
  }
  assert(/^[a-zA-Z0-9_-]+$/.test(basename(target)),'Use a simple destination name');
  mkdirSync(target,{mode:0o700});
  for(const key of selection){
    const base=join(target,'progress','provisional',key);
    mkdirSync(join(base,'work'),{recursive:true});
    for(const [name,bytes] of attempts.get(key)){
      assert(safe(name));
      const path=join(base,name);
      assert(path.startsWith(base+sep));
      mkdirSync(dirname(path),{recursive:true});
      assert.equal(realpathSync.native(dirname(path)),dirname(path),'Restore directory was redirected');
      writeFileSync(path,bytes,{flag:'wx',mode:0o644});
      chmodSync(path,0o644);
      assert(readFileSync(path).equals(bytes));
    }
  }
}

if(import.meta.main) {
  const [op,to,...keys]=process.argv.slice(2);
  const entries=retained();
  if(op==='list' && !to) {
    for(const [id,files] of entries)console.log(id,files.size);
  }else if(op==='check' && (!to || to==='--git') && !keys.length){
    const result=checkHistory();
    if(to)checkGit(entries);
    console.log('Verified historical archive:',JSON.stringify(result));
  }else if(op==='restore' && to && keys.length){
    restore(entries,to,keys);
    console.log('Restored and checked',keys.length,'closed reservations');
  }else throw new Error('node tools/history.mjs list | check [--git] | restore NEW-EXTERNAL-DIRECTORY TASK/ATTEMPT ...');
}
