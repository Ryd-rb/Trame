// Private development fixtures. No production trust or admission authority.
import assert from 'node:assert/strict';
import {spawnSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {chmodSync,lstatSync,mkdirSync,readFileSync,writeFileSync} from 'node:fs';
import {join} from 'node:path';
import {fileURLToPath} from 'node:url';
import {encode,parse} from '../progress/provisional/wasm/module-02/work/tests/compact.mjs';

const root=fileURLToPath(new URL('../',import.meta.url));
const sha=raw=>createHash('sha256').update(raw).digest('hex');
const hash=p=>sha(readFileSync(p));
const trc=record=>Buffer.from(encode(record));
function folder(...parts){
  const dir=join(...parts);
  mkdirSync(dir,{mode:0o700});
  return dir;
}
function save(dir,name,data){
  const file=join(dir,name);
  writeFileSync(file,Buffer.isBuffer(data)||typeof data==='string'?data:trc(data),{flag:'wx'});
  chmodSync(file,0o400);
  return file;
}
function invoke([,exe,h],args,cwd,rc,env={}){
  assert.equal(lstatSync(exe).nlink,1);
  assert.equal(hash(exe),h);
  const p=spawnSync(exe,args,{cwd,env,windowsHide:true,stdio:['ignore','pipe','pipe'],
    timeout:450_000,maxBuffer:64<<10,encoding:'utf8'});
  if(p.error) throw p.error;
  assert.equal(p.status,rc,JSON.stringify([args,p.status,p.stdout,p.stderr]));
  assert.equal(p.stderr,'');
  assert.match(p.stdout,/^!1 [^\r\n]+\n?$/);
  const msg=parse(p.stdout);
  assert.deepEqual(Object.keys(msg).sort(),['code','detail','status']);
  assert.equal(msg.status,({0:'ok',4:'reject',5:'unresolved'})[rc]);
  assert.equal(typeof msg.detail,'string');
  return msg;
}

export {root,sha,hash,trc,folder,save,invoke,parse};
