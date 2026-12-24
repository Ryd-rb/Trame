// End-to-end development tests. Only the trusted build launcher calls this
// helper, immediately after validating its private, single-link installation.
import assert from 'node:assert/strict';
import {spawnSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {existsSync, lstatSync, mkdirSync, readFileSync, readdirSync, writeFileSync} from 'node:fs';
import {join} from 'node:path';
import {fileURLToPath} from 'node:url';
import {encode,parse} from '../progress/provisional/wasm/module-02/work/tests/compact.mjs';

const root=fileURLToPath(new URL('../',import.meta.url));
const sha=raw=>createHash('sha256').update(raw).digest('hex');
const hash=p=>sha(readFileSync(p));
function put(p,data){
  writeFileSync(p,typeof data==='string'||Buffer.isBuffer(data)?data:encode(data),{flag:'wx'});
  return p;
}
const load=p=>parse(readFileSync(p,'utf8'));
const record=p=>load(join(p,'manifest.trc'));
function frame(dir){
  const files=['manifest.trc',...record(dir).modules.map(row=>row[1])];
  return Buffer.concat(files.flatMap(name=>{
    const v=readFileSync(join(dir,name)),sz=Buffer.alloc(8);
    sz.writeBigUInt64LE(BigInt(v.length));
    return [sz,v];
  }));
}

export function testDriver(site){
  const runs=join(site,'runs'),tools=join(site,'tools');
  mkdirSync(runs,{mode:0o700});
  const tool=name=>join(tools,name+(process.platform==='win32'?'.exe':''));
  const policy=join(tools,'policy.trc');
  const exe=tool('tramec-native');
  const baseline=hash(exe);
  const local=name=>join(runs,name);
  const results=[];
  function run(args,code,rc=0,config=policy,binary=exe){
    const env=config?{RIVO_DRIVER_INSTALL:config}:{};
    const p=spawnSync(binary,args,{cwd:runs,env,windowsHide:true,stdio:['ignore','pipe','pipe'],
      timeout:1200000,maxBuffer:4<<20,encoding:'utf8'});
    if(p.error) throw p.error;
    assert.equal(p.status,rc,JSON.stringify([args,p.pid,p.status,p.stdout,p.stderr]));
    assert.equal(p.stderr,'');
    assert.match(p.stdout,/^!1 [^\r\n]+\n?$/);
    const v=parse(p.stdout);
    assert.deepEqual(Object.keys(v).sort(),['code','detail','status']);
    assert.equal(v.code,code,p.stdout);
    assert.equal(v.status,({0:'ok',4:'reject',5:'unresolved',6:'io'})[rc]);
    results.push([args[0],code,rc]);
    return v.detail;
  }
  const split=join(root,'examples','split.trame');
  const build=(source,target,out,extra=[])=>['build',source,'--target',target,'--out',out,...extra];
  const sys='rivo.sys-x64/1';
  const echo=put(local('echo.trame'),'!s1 (name Echo entry run decls [[fn run [u8] [u8] echo_contract [[start [[x u8]] [] [done ret [x]]]]]])');
  const call={format:'rivo.job/1',args:[['int','37']],buffers:[],fuel:1};
  const job=put(local('echo.trc'),call);
  const product=local('echo'),args=build(echo,sys,product,['--job',job]);
  const check=(out,h)=>['check',out,'--expect',h];
  run(args,'driver.host',5,null);
  const stale=put(local('wrong.trc'),{...load(policy),inputs:'unsealed'});
  run(args,'driver.identity',4,stale);
  run(build(split,'other/1',product),'driver.profile',5);
  assert(!existsSync(product));
  const eh=run(args,'driver.built');
  assert.equal(eh,hash(join(product,'manifest.trc')));
  const result=load(join(product,'result.trc'));
  assert.equal(result.status,'ok');
  assert.deepEqual(result.returns,[['int','37']]);
  assert.equal(result.ticks,1);
  assert.equal(run(check(product,eh),'driver.checked',0,policy,tool('rivo-driver')),eh);
  run(check(product,'0'.repeat(64)),'driver.product',4);
  run(args,'output.exists',4);
  const replica=local('replay');
  assert.equal(run(['replay',product,'--expect',eh,'--out',replica],'driver.replayed'),eh);
  assert.deepEqual(record(replica),record(product));
  // Alter an observation, then also rebind all matching untrusted claims.
  // A fresh run and check must catch the forgery even without an external pin.
  const altered=join(replica,'result.trc');
  writeFileSync(altered,encode({...result,returns:[['int','38']]}));
  run(['check',replica],'driver.product',4);
  const fake=record(replica);
  fake.claim.invocation.result=hash(altered);
  fake.assets.find(([k])=>k==='result.trc')[1]=hash(altered);
  writeFileSync(join(replica,'manifest.trc'),encode(fake));
  run(['check',replica],'driver.product',4);
  assert.equal(hash(join(product,'manifest.trc')),eh);
  const limited=put(local('limited.trc'),{...call,fuel:0});
  const stopped=local('stopped');
  run(build(join(product,'input'),sys,stopped,['--job',limited]),'driver.built');
  assert.equal(load(join(stopped,'result.trc')).status,'fuel');
  assert.equal(load(join(stopped,'result.trc')).ticks,0);
  const before=readdirSync(tools).sort();
  run(build(echo,sys,join(tools,'new')),'driver.install',4);
  assert.deepEqual(readdirSync(tools).sort(),before);

  // The actual scanner and encoder are two separate, linked UM-S modules.
  const source=local('compiler');
  mkdirSync(source);
  const registry=new Map();
  const modules=[];
  for(const [name,file,input] of [
    ['Scan','scan.trame','stdlib/bytes/scan.trame'],
    ['Um16Encoder','encoder.trame','progress/provisional/self-host/encoder-01/work/encoder.trame']
  ]){
    const raw=readFileSync(join(root,input));
    const text=raw.toString('utf8');
    assert(text.startsWith('!s1 '));
    const module=parse('!1 '+text.slice(4));
    assert.equal(module.name,name);
    for(const [kind,,ins,outs,key] of module.decls){
      if(kind!=='fn') continue;
      const row=[key,ins,outs];
      if(registry.has(key)) assert.deepEqual(registry.get(key),row);
      registry.set(key,row);
    }
    put(join(source,file),raw);
    modules.push([name,file,sha(raw)]);
  }
  put(join(source,'manifest.trc'),{format:'rivo.systems/1',main:'Um16Encoder',modules,
    signatures:[...registry.keys()].sort().map(k=>registry.get(k))});
  const data=readFileSync(split),compiled=local('compiled');
  const encJob=put(local('encoder.trc'),{format:'rivo.job/1',fuel:10000,
    args:[['ptr',0,0],['int',String(data.length)],['ptr',1,0],['int','40']],
    buffers:[[data.length,data.toString('hex'),data.length,0],[40,'',40,40]]});
  run(build(source,sys,compiled,['--job',encJob]),'driver.built');
  const encoded=load(join(compiled,'result.trc'));
  assert.equal(encoded.status,'ok');
  assert.deepEqual(encoded.returns,[['int','0'],['int','40']]);
  const original=Buffer.from(encoded.buffers[1][1],'hex');
  assert.equal(sha(original),'431fea184b7db20a3a9935b4a901002a85718d95fd76f519afb0000243774d34');

  const invalid=put(local('invalid.trame'),'!u1\nret 0 0 0\nconst 42 0\n');
  run(build(invalid,'rv64i/1',local('invalid')),'driver.source',4);
  assert(!existsSync(local('invalid')));
  const unknown=put(local('unseen.trame'),'!u1\nconst 2 9\nsubw 1 2 0\nret 1 0 2\n');
  const summary=[];
  for(const [name,profile] of [['rv','rv64i/1'],['x64','x86-64/1'],['arm','aarch64/1']]){
    const target=local(name);
    const digest=run(build(split,profile,target),'driver.built');
    const {claim}=record(target);
    assert.equal(claim.inputs,65536);
    assert.equal(claim.um16,sha(original));
    assert.deepEqual(readFileSync(join(target,'unit','source.um16')),original);
    assert.equal(claim.code,hash(join(target,'target','code.bin')));
    assert.equal(claim.plan,hash(join(target,'unit','plan.trc')));
    assert.equal(claim.source,sha(data));
    assert.equal(claim.count,6);
    assert(claim.selected.every((n,i)=>n<=claim.baseline[i]));
    assert(claim.index===0||claim.selected.some((n,i)=>n<claim.baseline[i]));
    assert.equal(run(check(target,digest),'driver.checked'),digest);
    const other=local(name+'-new');
    run(build(unknown,profile,other),'driver.built');
    assert.equal(record(other).claim.inputs,65536);
    assert.equal(record(other).claim.source,hash(unknown));
    const code=join(target,'target','code.bin');
    const [start,,hex]=load(join(target,'target','target.trc')).rows[0];
    assert.equal(start,0);
    const changed=Buffer.from(hex,'hex');
    assert(changed.length>0);
    assert.deepEqual(readFileSync(code).subarray(0,changed.length),changed);
    const base=load(join(target,'unit','plan.trc'));
    const fixed=put(local(name+'-fixed.trc'),{...base,pins:[[0,hex]]});
    const bound=local(name+'-bound');
    run(build(split,profile,bound,['--plan',fixed]),'driver.built');
    assert.equal(record(bound).claim.plan,hash(fixed));
    assert.deepEqual(readFileSync(join(bound,'target','code.bin')).subarray(0,changed.length),changed);
    changed[0]^=1;
    const plan=put(local(name+'-pin.trc'),{...base,pins:[[0,changed.toString('hex')]]});
    const denied=local(name+'-denied');
    run(build(split,profile,denied,['--plan',plan]),'driver.peer',4);
    assert(!existsSync(denied));
    summary.push([profile,claim.baseline,claim.selected,claim.index,claim.code]);
    console.log('Verified',profile,claim.baseline,claim.selected);
  }

  const fragments=local('fragments');
  const fixed=run(['fragments','--out',fragments],'driver.fragments');
  assert.equal(hash(join(fragments,'evidence.trc')),fixed);
  const forms=['gen0','gen1','gen2','confirmation'].map(g=>hash(join(fragments,g,'code.bin')));
  assert.equal(new Set(forms).size,1);
  assert.equal(forms[0],'acad0941b53e2f3cfc8009834ee2dc8b6e57225c470135a878fd97cc027ffa64');
  // A real invocation of Echo cannot issue a complete compiler successor.
  const input=join(product,'input'),bytes=frame(input);
  const spec=b=>({...call,buffers:[[b.length,b.toString('hex'),b.length,0],[128,'',128,128]]});
  const chain=local('chain');
  const bootstrap=j=>['bootstrap',input,'--job',j,'--out',chain];
  const noCompiler=put(local('noncompiler.trc'),spec(bytes));
  run(bootstrap(noCompiler),'bootstrap.output',5);
  bytes[bytes.length-1]^=1;
  run(bootstrap(put(local('stale.trc'),spec(bytes))),'bootstrap.frame',4);
  assert(!existsSync(chain));
  assert.equal(hash(exe),baseline);
  assert(lstatSync(exe).isFile());
  const report={format:'rivo.driver-tests/1',targets:summary,tests:results,templates:forms[0],
    compilerTicks:encoded.ticks,um16:sha(original),scope:'development'};
  const proof=put(join(runs,'receipt.trc'),report);
  assert.deepEqual(readFileSync(proof),readFileSync(join(root,'bootstrap/rivo/driver/evidence/driver.trc')));
  console.log('Driver checks',results.length,hash(proof));
}
