// Private development build for an all-device !d2 application. The installed
// executable contains the exact checked modules. No CPU benchmark is linked.
import assert from 'node:assert/strict';
import {spawnSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {constants,copyFileSync,existsSync,lstatSync,readFileSync,readdirSync,realpathSync} from 'node:fs';
import {dirname,join,resolve,sep} from 'node:path';
import {fileURLToPath} from 'node:url';

const [folder,dest,entry='main',...rest]=process.argv.slice(2);
const feedback=rest.length===2&&rest[0]==='--feedback'?realpathSync(rest[1]):null;
if(feedback){
  const s=lstatSync(feedback);
  assert(s.isFile()&&s.size>0&&s.size<=2*1024*1024&&/\.exe$/i.test(feedback)&&!/[\r\n]/.test(feedback),
         'Expected a bounded, trusted feedback editor executable');
  rest.length=0;
}
assert(folder && dest && /\.exe$/i.test(dest) && /^[A-Za-z_][A-Za-z_0-9]{0,63}$/.test(entry) && !rest.length,
       'node tools/tramec-device.mjs APP_DIRECTORY NEW.exe [UNIT [--feedback TRUSTED_EDITOR.exe]]');
assert.equal(process.platform,'win32','This device profile requires Win32');
const app=realpathSync(folder);
const root=fileURLToPath(new URL('../',import.meta.url));
const parent=realpathSync(dirname(resolve(dest))).toLowerCase();
assert(!existsSync(dest) && parent!==app.toLowerCase() && !parent.startsWith(app.toLowerCase()+sep),'Use an unused output outside the application');
function identity(){
  const hash=createHash('sha256');
  for(const name of readdirSync(app).filter(n=>/\.trame$/i.test(n)).sort()){
    const f=join(app,name),s=lstatSync(f);
    assert(s.isFile() && s.size<=4194304,'Expected bounded regular Trame sources');
    hash.update(name).update('\0').update(String(s.size)).update('\0').update(readFileSync(f));
  }
  return hash.digest('hex');
}
const source=identity();
const target=join(root,'.trame-build','device-player');
const env={...process.env,TRAME_APP:app,TRAME_SOURCE_ID:source,TRAME_DEVICE:entry,CARGO_INCREMENTAL:'0',CARGO_NET_OFFLINE:'true'};
for(const k of ['RUSTFLAGS','CARGO_ENCODED_RUSTFLAGS','LLVM_PROFILE_FILE'])delete env[k];
delete env.TRAME_FEEDBACK;
if(feedback)env.TRAME_FEEDBACK=feedback;
const result=spawnSync('cargo',['build','--manifest-path','bootstrap/surface/Cargo.toml','--bin','trame-player',
  '--release','--locked','--offline','--target-dir',target,'--message-format=json-render-diagnostics'],
  {cwd:root,env,encoding:'utf8',windowsHide:true,stdio:['ignore','pipe','inherit'],maxBuffer:16777216});
if(result.error)throw result.error;
assert.equal(result.status,0,'Device build failed. See Cargo diagnostics above.');
const build=result.stdout.trim().split('\n').map(line=>JSON.parse(line));
const out=build.filter(row=>row.reason==='build-script-executed' && row.package_id.includes('trame-surface')).map(row=>row.out_dir);
assert.equal(out.length,1,'Missing or ambiguous surface compilation');
const bin=join(target,'release','trame-player.exe');
const bytes=readFileSync(bin);
if(feedback)assert(bytes.includes(readFileSync(feedback)),'Feedback editor binding changed');
const plan=readFileSync(join(out[0],'plan.rs'),'utf8');
const modules=['program.spv',...Array.from(plan.matchAll(/\/(compute-[0-9]+\.spv)/g),m=>m[1])];
assert(modules.length>=2 && new Set(modules).size===modules.length,'Missing or duplicate compute modules');
for(const name of modules){
  const payload=readFileSync(join(out[0],name));
  assert(payload.length>=20 && bytes.includes(payload),'Missing checked module '+name);
}
assert.equal(identity(),source,'Source changed during build');
copyFileSync(bin,dest,constants.COPYFILE_EXCL);
assert(bytes.equals(readFileSync(dest)),'Installed executable differs');
console.log('Device source',source,'compute entries',modules.length-1,'installed SHA-256',createHash('sha256').update(bytes).digest('hex'));
console.log('Development artifact. Run device checks separately. No end-to-end certification.');
