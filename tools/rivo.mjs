// Local build and binding only. A deployment is a fresh, exclusive directory
// below an already private parent. No source program chooses its tools.
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {constants, copyFileSync, lstatSync, mkdirSync, readFileSync, realpathSync, writeFileSync} from 'node:fs';
import {dirname, join, resolve} from 'node:path';
import {fileURLToPath} from 'node:url';
import {encode} from '../progress/provisional/wasm/module-02/work/tests/compact.mjs';
import {testDriver} from './rivo-check.mjs';
import {testAudit} from './rivo-audit-check.mjs';
import {testSeed} from './rivo-seed.mjs';

const root=fileURLToPath(new URL('../',import.meta.url));
const sha=data=>createHash('sha256').update(data).digest('hex');
const suffix=process.platform==='win32'?'.exe':'';
const roles=['arm','front','opt','rv','scheck','sys','verify','x64'];
const flags=process.argv.slice(2);
const trusted=flags[0]==='--private';
if(trusted) flags.shift();
const verify=flags[0]==='--test';
if(verify) flags.shift();
assert(flags.length===1 && flags[0] && !flags[0].startsWith('-') && (!verify||trusted),
  'usage: node tools/rivo.mjs [--private [--test]] NEW');
const site=resolve(flags[0]);
for(let p=dirname(site);;p=dirname(p)){
  const s=lstatSync(p);
  assert(s.isDirectory()&&!s.isSymbolicLink(),'ordinary private parent required');
  if(dirname(p)===p) break;
}
mkdirSync(site,{mode:0o700});
const bin=join(realpathSync.native(site),'tools');
mkdirSync(bin,{mode:0o700});
const env={...process.env,CARGO_NET_OFFLINE:'true',CARGO_BUILD_JOBS:'1',CARGO_INCREMENTAL:'0'};
for(const k of Object.keys(env)) if(/^RIVO_/i.test(k)) delete env[k];

function compile(role){
  execFileSync('cargo',['build','--manifest-path','bootstrap/rivo/'+role+'/Cargo.toml',
    '--target-dir','.trame-build/rivo-'+role,'--locked','--offline','--release','--bins'],
    {cwd:root,env,stdio:'inherit',windowsHide:true});
}
function install(role,name='rivo-'+role,output='rivo-'+role){
  const filename=name+suffix;
  const from=join(root,'.trame-build',output,'release',filename);
  const target=join(bin,filename);
  const st=lstatSync(from);
  assert(st.isFile()&&!st.isSymbolicLink()&&st.size>0);
  const hash=sha(readFileSync(from));
  copyFileSync(from,target,constants.COPYFILE_EXCL);
  assert.equal(lstatSync(target).nlink,1);
  assert.equal(sha(readFileSync(target)),hash);
  return [role,target,hash];
}
const tools=[];
for(const role of roles){
  compile(role);
  const item=install(role);
  assert(lstatSync(item[1]).size<=4*1024*1024,'tool exceeds the driver limit');
  tools.push(item);
}
const observer=install('sys','rivo-observe');
const checker=install('scheck','rivo-scheck-audit');
const policy=join(bin,'policy.trc');
const spec=Buffer.from(encode({format:'rivo.install/1',inputs:trusted?'private-readonly-v1':'unsealed',tools}));
writeFileSync(policy,spec,{flag:'wx'});
env.RIVO_DRIVER_INSTALL_SHA256=sha(spec);
compile('driver');
const driver=install('driver','tramec-native');
const alias=install('driver');
// The last auditor is a consumer only. The driver is unable to choose
// its binary, checker or policy. It is installed outside any submission.
compile('audit');
const auditor=install('audit');
execFileSync('cargo',['build','--manifest-path',
  'progress/provisional/bootstrap-audit/audit-01/work/Cargo.toml',
  '--target-dir','.trame-build/audit-01','--locked','--offline','--release','--bins'],
  {cwd:root,env,stdio:'inherit',windowsHide:true});
const independent=install('um16','trame-bootstrap-audit','audit-01');
const entries=[...tools,observer,checker,driver,alias,auditor,independent];
function verifyInstallation(){
  for(const [,p,h] of entries) {
    const s=lstatSync(p);
    assert(s.isFile()&&!s.isSymbolicLink()&&s.nlink===1);
    assert.equal(sha(readFileSync(p)),h);
  }
  assert.deepEqual(readFileSync(policy),spec);
}
verifyInstallation();
const pins=encode({format:'rivo.deployment/1',policy:sha(spec),binaries:entries.map(([,p,h])=>[p,h])});
writeFileSync(join(site,'deployment.trc'),pins,{flag:'wx'});
console.log('Native development driver',driver[1],driver[2]);
console.log('RIVO_DRIVER_INSTALL',policy,sha(spec));
if(verify){
  testDriver(site);
  verifyInstallation();
  testAudit(site,auditor,independent,tools[roles.indexOf('sys')],observer,checker);
  verifyInstallation();
  testSeed(site,{driver,policy,observer,auditor,checker,
    ...Object.fromEntries(['front','sys','scheck'].map(role=>[role,tools[roles.indexOf(role)]]))});
  verifyInstallation();
}
