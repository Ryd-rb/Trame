// Public, non-admission controls. Run only on an exclusive private tree
// with tools pinned by the caller. Never take policy from a submission.
import assert from 'node:assert/strict';
import {chmodSync,existsSync,lstatSync,readFileSync} from 'node:fs';
import {join} from 'node:path';
import {aligned,bundle} from './rivo-align.mjs';
import {root,sha,hash,trc,folder,save,invoke,parse} from './rivo-fixtures.mjs';

const seed=join(root,'bootstrap/rivo/seed');
const read=file=>parse(readFileSync(file,'utf8'));
const pinFile=join(seed,'pins.trc');
const fuel=62480,capacity=130000;
const job=(buffers,limit=fuel)=>({args:[['ptr',0,0],['ptr',1,0]],buffers,format:'rivo.job/1',fuel:limit});
const compile=frame=>job([[frame.length,frame.toString('hex'),frame.length,0],[capacity,'',capacity,capacity]]);
function freeze(dir,{src,manifest}){
  save(dir,'a.trame',src);
  save(dir,'manifest.trc',manifest);
  return dir;
}
function seal(p){
  const st=lstatSync(p);
  assert(st.isFile()&&!st.isSymbolicLink()&&st.nlink===1);
  chmodSync(p,0o400);
}
function supply(name){
  const file=join(seed,name==='seed'?'':'controls',name+'.trame');
  const raw=readFileSync(file);
  const text=raw.toString('ascii');
  assert.deepEqual(Buffer.from(text),raw);
  return {raw,...bundle(aligned(text))};
}

function testLayout(){
  const subject=supply('division').raw.toString();
  const tests=[
    ['entry f','entry q'],['spec [[BA','spec [[BB'],['CP ptr','AP ptr'],['aAA','bAA'],
    ['___FP','___GP'],['store u16','store u32'],['load u128','load u16'],
    ['[cast i128]','[bits i128]'],['[div] [EP GP]','[div] [EP KP]'],
    ["'42'","'65536'"],["'42'","'042'"],["'0'","'170141183460469231731687303715884105728'"],
    ['[hAK ret []]','[hAK ret [CP]]']
  ];
  for(const [a,b] of tests){
    assert(subject.includes(a));
    assert.throws(()=>aligned(subject.replace(a,b)));
  }
  const short=subject.slice(0,subject.indexOf('[cAB'))+subject.slice(subject.indexOf('[bAJ'))
    .replace('bAJ___MP','bAB___FP').replace('DP LP','DP EP').replace('hAK','hAC');
  assert.throws(()=>aligned(short));
  return tests.length+1;
}

// Check the compact source on its own merits. The aligned source has a
// distinct identity. Both must compile to the same executable and site map.
function compareSource(out,tools,input,image){
  const before=freeze(folder(out,'compact'),bundle(input.raw));
  assert.equal(invoke(tools.front,['validate',before,join(out,'unpacked')],out,0).code,'front.validated');
  const target=join(out,'comparison');
  assert.equal(invoke(tools.sys,['compile',before,target],out,0).code,'sys.compiled');
  assert(readFileSync(join(target,'code.bin')).equals(readFileSync(join(image,'code.bin'))));
  const map=read(join(target,'manifest.trc'));
  const other=read(join(image,'manifest.trc'));
  assert.equal(map.source,hash(join(before,'manifest.trc')));
  assert.equal(other.source,sha(input.manifest));
  assert.notEqual(map.source,other.source);
  assert.deepEqual({...map,source:other.source},{...other});
}

function bootstrap(out,tools,pins,input){
  const {driver,policy,observer,auditor,checker,front}=tools;
  const source=freeze(folder(out,'program'),input);
  const job=save(out,'job.trc',compile(input.frame));
  const chain=join(out,'chain');
  const temp=folder(out,'tmp');
  const base={TEMP:temp,TMP:temp,TMPDIR:temp};
  assert.equal(sha(input.frame),pins.source);
  assert.equal(hash(job),pins.job);
  assert.equal(sha(input.manifest),pins.manifest);
  assert.equal(pins.host,sha(trc({format:'rivo.deps/1',files:[]})));
  const grammar=['progress/0001-compact.md','design/spec/13-systems-format.md','design/spec/15-lowering.md'];
  assert.deepEqual(pins.grammar,grammar.map(p=>[p,hash(join(root,p))]));
  const row=[pins.image,pins.job,pins.host];
  const audit=save(out,'policy.trc',{
    format:'rivo.audit/1',abi:'rivo.sys-x64/1',class:'frozen-recompile/1',
    source:pins.source,grammar:pins.grammar.map(([,h])=>h),
    generations:[row,row,row],runner:observer.slice(1),checker:checker.slice(1),
    limits:[capacity+input.frame.length,fuel,120000]
  });
  const auditPolicy={...base,RIVO_AUDIT_POLICY:audit,RIVO_AUDIT_POLICY_SHA256:hash(audit)};
  const validate=invoke(front,['validate',source,join(out,'validated')],out,0);
  assert.equal(validate.code,'front.validated');
  const response=invoke(driver,['bootstrap',source,'--job',job,'--out',chain],out,0,
    {...base,RIVO_DRIVER_INSTALL:policy});
  assert.equal(response.code,'driver.chain');
  assert.equal(response.detail,pins.chain);
  assert.equal(hash(join(chain,'manifest.trc')),pins.chain);
  const report=invoke(auditor,['check',chain],out,0,auditPolicy);
  save(out,'audit.trc',report);
  assert.equal(report.code,'replay.match');
  const header='class=frozen-recompile/1 chain='+pins.chain+' frozen='+pins.source+
    ' policy='+hash(audit)+' runner='+observer[2]+' checker='+checker[2]+
    ' recordedFixedPoint=equal theorem=unresolved hostClosure=unresolved services=OS,loader,runner,checker';
  let detail=header;
  const rows=[];
  for(let i=0;i<3;i++){
    const dir=join(chain,'gen'+i),image=join(dir,'compiler');
    const code=readFileSync(join(image,'code.bin')),result=join(dir,'result.trc');
    assert.equal(sha(code),pins.code);
    assert.equal(hash(join(image,'manifest.trc')),pins.image);
    assert.equal(hash(join(dir,'dependencies.trc')),pins.host);
    assert.equal(hash(join(dir,'job.trc')),pins.job);
    assert.equal(hash(result),pins.result);
    const rec=read(result);
    assert.equal(rec.status,'ok');
    assert.equal(rec.ticks,62268);
    assert.equal(rec.trace.length,rec.ticks);
    assert.equal(code.length,41766);
    assert.equal(rec.buffers[1][1],code.toString('hex'));
    detail+=' gen'+i+' image='+pins.image+' job='+pins.job+' host='+pins.host+
      ' result='+pins.result+' replay=equal translation=checked';
    rows.push([i,code.length,rec.ticks]);
  }
  assert.equal(report.detail,detail+' replayFixedPoint=equal partialBootstrap=yes');
  const bad=invoke(auditor,['check',chain],out,4,{...auditPolicy,RIVO_AUDIT_POLICY_SHA256:'0'.repeat(64)});
  assert.equal(bad.code,'policy.pin');
  const compiler=folder(out,'successor');
  for(const name of ['code.bin','manifest.trc'])
    save(compiler,name,readFileSync(join(chain,'gen2/compiler',name)));
  return {source,compiler,rows};
}

// Execute the actual code and require an independent check of the whole
// translation and this invocation, including fault prefixes and rollback.
const sealed={RIVO_SCHECK_INPUTS:'private-readonly-v1'};
function observe(dir,{sys,scheck},source,image,request,expected){
  const job=save(dir,'job.trc',request),result=join(dir,'answer.trc');
  const msg=invoke(sys,['run',source,image,job,result],dir,0);
  assert.equal(msg.code,'sys.observed');
  seal(result);
  assert.equal(msg.detail,hash(result));
  const reply=invoke(scheck,['check',source,image,job,result],dir,0,sealed);
  assert.equal(reply.code,'correspondence');
  const rec=read(result);
  assert.equal(rec.format,'rivo.result/1');
  assert.equal(rec.status,expected);
  assert.equal(rec.ticks,rec.trace.length);
  assert(reply.detail.startsWith('one run '+expected+' ticks '+rec.ticks+' effects '));
  assert.deepEqual(rec.returns,[]);
  assert.deepEqual(rec.buffers[0],request.buffers[0]);
  if(expected!=='ok')assert.deepEqual(rec.buffers,request.buffers);
  return {rec,job,result,digest:msg.detail};
}
function negative(dir,tools,s,image,run){
  // The chosen invocation never visits cAE. Change its literal 1 to 0
  // without changing the instruction length. Even a rehashed image and
  // a result correct for this path must be rejected.
  const {job,result,rec}=run;
  assert(rec.trace.every(row=>row[2]!=='cAE'));
  const manifest=read(join(image,'manifest.trc'));
  const code=readFileSync(join(image,'code.bin'));
  const [, , ,lo,hi]=manifest.sites.find(row=>row[2]==='cAE');
  assert.equal(hi-lo,98);
  assert.equal(code.subarray(lo+39,lo+49).toString('hex'),'48b80100000000000000');
  code[lo+41]^=1;
  const changed=folder(dir,'changed');
  save(changed,'manifest.trc',{...manifest,code:sha(code)});
  save(changed,'code.bin',code);
  const target=join(dir,'invalid.trc');
  const rejected=invoke(tools.sys,['run',s,changed,job,target],dir,4);
  assert.equal(rejected.code,'sys.manifest');
  assert(!existsSync(target));
  const check=(im,j)=>invoke(tools.scheck,['check',s,im,j,result],dir,4,sealed).code;
  assert.equal(check(changed,job),'immediate');
  const stale=save(dir,'changed-job.trc',{...read(job),fuel:rec.ticks-1});
  assert.equal(check(image,stale),'status');
}
const mask=(1n<<128n)-1n;
function le(value,bytes){
  assert(value>=0n&&value<1n<<BigInt(8*bytes));
  return Buffer.from(value.toString(16).padStart(bytes*2,'0'),'hex').reverse().toString('hex');
}
function answer(name,x){
  switch(name){
    case 'arithmetic': {
      const shift=x&15n;
      const clipped=x&((1n<<(128n-shift))-1n);
      const n=(mask^clipped)|10n**16n;
      const q=((n+10n**32n-1n)*10n**32n)&mask;
      return le((q/101n-(x&255n))&mask,16);
    }
    case 'loop': {
      const k=x&15n;
      const a=((k<=5n?x:3n*k)+k*(k+1n)/2n)&mask;
      return le(((a+(a%32n)**2n/2n)&mask)^4711n,16);
    }
    case 'division': return le((x/(x%64n)-x%8n)&mask,16);
    case 'edges': {
      const b=x<7n?x:x+1n;
      return le((b-x+b*b+x+b)&65535n,2);
    }
    default:assert.fail('unknown input');
  }
}
function generate(dir,tools,{source,compiler},input){
  const s=freeze(folder(dir,'program'),input);
  const reference=join(dir,'host');
  const valid=invoke(tools.front,['validate',s,join(dir,'validated')],dir,0);
  assert.equal(valid.code,'front.validated');
  const compiled=invoke(tools.sys,['compile',s,reference],dir,0);
  assert.equal(compiled.code,'sys.compiled');
  compareSource(dir,tools,input,reference);
  const run=observe(dir,tools,source,compiler,compile(input.frame),'ok');
  const bytes=Buffer.from(run.rec.buffers[1][1],'hex');
  assert(bytes.length>0&&bytes.equals(readFileSync(join(reference,'code.bin'))));
  const metadata=readFileSync(join(reference,'manifest.trc'));
  assert.equal(sha(metadata),compiled.detail);
  // Only the site map and manifest come from the host linker. Execute
  // the bytes returned by gen2, never its independently compiled control.
  const image=folder(dir,'guest');
  save(image,'manifest.trc',metadata);
  save(image,'code.bin',bytes);
  return {s,image,run,bytes};
}

// The last scalar step can start at any odd address modulo 16. Use
// exactly six steps and a penultimate lookup of the first descriptor.
// Vary source operations, then inspect the independent map for coverage.
function testSuffix(out,tools,boot){
  const cases=[],offsets=[new Set(),new Set()];
  for(const pattern of ['aaa','aac','acc','ccc','aab','abc','abb','bbc']){
    const middle=Array.from(pattern,(k,i)=>{
      const [type,op,args]={
        a:['i128','cast i128','EP'],
        b:['u128','and','EP EP'],
        c:['u128','and',"EP [u128 '340282366920938463463374607431768211455']"]
      }[k];
      return '['+k+'A'+'BCD'[i]+' [['+'FGH'[i]+'P '+type+']] ['+op+'] ['+args+']]';
    });
    for(const literal of [0,1]){
      const raw=Buffer.from([
        '!s1 (name A entry f decls [[fn f [ptr ptr] [] spec [[BA [[CP ptr] [DP ptr]] [',
        '[aAA [[EP u128]] [load u128] [CP]]',...middle,
        '[aAE [[IP i128]] [cast i128] [EP]]',
        literal?"[cAF___JP [] [store u16] [DP [u16 '65535']]]]":'[bAF___JP [] [store u128] [DP EP]]]',
        '[hAG ret []]]]]])'
      ].join('\n'));
      const input={raw,...bundle(aligned(raw.toString()))};
      const d=folder(out,'tail-'+pattern+literal);
      const {s,image,run,bytes}=generate(d,tools,boot,input);
      const sites=read(join(image,'manifest.trc')).sites;
      assert.equal(sites.length,9);
      assert.equal(sites[5][4]-sites[5][3],64);
      assert.equal(sites[6][4]-sites[6][3],literal?98:92);
      const pos=sites[6][3]%16;
      offsets[literal].add(pos);
      const req=job([[16,le(1n,16),16,0],[16,'',16,16]],7);
      const result=observe(folder(d,'call'),tools,s,image,req,'ok');
      assert.equal(result.rec.ticks,7);
      assert.equal(result.rec.buffers[1][1],literal?'ffff':le(1n,16));
      cases.push([pattern,literal,pos,bytes.length,run.digest,result.digest]);
    }
  }
  for(const seen of offsets)assert.deepEqual(seen,new Set([1,3,5,7,9,11,13,15]));
  assert.equal(cases[0][3],468);
  save(out,'tails.trc',cases);
  return [cases.length,sha(trc(cases))];
}

function exercise(out,tools,boot){
  const rows=[];
  const samples={
    arithmetic:[0n,1n,39n,(1n<<125n)+15n,mask],
    loop:[0n,1n,5n,6n,15n,mask-12n],
    division:[1n,37n,mask,0n,64n],
    edges:[0n,6n,7n,mask]
  };
  for(const [name,inputs] of Object.entries(samples)){
    const dir=folder(out,name);
    const input=supply(name);
    const {s,image,run,bytes}=generate(dir,tools,boot,input);
    const runs=[];
    function check(x,status,access=16,limit=200,read=16){
      const initial=job([[16,le(x,16),read,0],[16,'',16,access]],limit);
      const value=observe(folder(dir,'case'+runs.length),tools,s,image,initial,status);
      const {rec,digest}=value;
      if(status==='ok')assert.deepEqual(rec.buffers[1],[16,answer(name,x),16,access]);
      runs.push([status,rec.ticks,digest]);
      return value;
    }
    for(const x of inputs){
      const zero=name==='division'&&x%64n===0n;
      const value=check(x,zero?'division-by-zero':'ok');
      if(name==='edges'&&x===0n)negative(dir,tools,s,image,value);
    }
    check(1n,'grant',0);
    check(1n,'grant',16,200,0);
    check(1n,'fuel',16,2);
    if(name==='division')check(37n,'grant',2); // first store succeeds
    rows.push([name,sha(input.frame),run.digest,run.rec.ticks,sha(bytes),bytes.length,runs]);
  }
  return rows;
}

export function testSeed(site,tools){
  const out=folder(site,'seed');
  const layout=testLayout();
  const pins=read(pinFile);
  assert.equal(pins.format,'rivo.seed-pins/1');
  const input=supply('seed');
  const boot=bootstrap(out,tools,pins,input);
  compareSource(out,tools,input,boot.compiler);
  const once=compile(input.frame);
  once.fuel=boot.rows[0][2]-1;
  const short=observe(folder(out,'short'),tools,boot.source,boot.compiler,once,'fuel');
  assert.equal(short.rec.ticks,once.fuel);
  const subjects=exercise(out,tools,boot);
  const tails=testSuffix(out,tools,boot);
  const receipt={format:'rivo.seed-tests/1',scope:'development',layout,tails,pins:hash(pinFile),
    sourceBytes:input.raw.length,alignedBytes:input.src.length,frameBytes:input.frame.length,
    generations:boot.rows,replay:'replay.match',hostClosure:'unresolved',theorem:'unresolved',
    partialBootstrap:true,short:[short.rec.ticks,short.digest],subjects};
  const reference=join(seed,'evidence/chain.trc');
  const result=save(out,'receipt.trc',receipt);
  assert.deepEqual(readFileSync(result),readFileSync(reference));
  const executions=subjects.reduce((n,row)=>n+row[6].length,0);
  console.log('Scalar compiler, three generations, independently checked programs',
    subjects.length,'invocations',executions,hash(result));
}
