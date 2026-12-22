// Public, non-admission controls for an independently installed auditor.
// Neither a submission nor the compiler gets to supply the audit policy.
import assert from 'node:assert/strict';
import {spawnSync} from 'node:child_process';
import {createHash,randomBytes} from 'node:crypto';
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
    timeout:200_000,maxBuffer:64<<10,encoding:'utf8'});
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

export function testAudit(site,auditor,independent,sys,observer,checker){
  const runs=join(site,'runs'),out=folder(site,'audit');
  const temp=folder(out,'tmp');
  const base={TEMP:temp,TMP:temp,TMPDIR:temp};
  const policy={...base,RIVO_UM16_CHECKER:independent[1],RIVO_UM16_CHECKER_SHA256:independent[2]};
  const unit=join(runs,'rv','unit'),source=join(unit,'source.trame'),image=join(unit,'source.um16');
  const invalid=join(runs,'invalid.trame');
  const changed=readFileSync(image);
  assert.equal(changed.length,40);
  assert.equal(changed[12],5);
  changed[12]=13;
  const wrong=save(out,'wrong.um16',changed);
  const beyond=save(out,'unsupported.trame','!s1 ()');
  const tests=[];
  for(const [src,product,expected,rc,env] of [
    [source,image,'um16.translation',0],
    [source,wrong,'um16.incorrect',4],
    [source,'--rejected','um16.incorrect',4],
    [invalid,'--rejected','um16.refusal',0],
    [invalid,image,'um16.incorrect',4],
    [beyond,'--rejected','um16.unresolved',5],
    [source,image,'trust.missing',5,base],
    [source,image,'tool.pin',4,{...policy,RIVO_UM16_CHECKER_SHA256:'0'.repeat(64)}]
  ]){
    const m=invoke(auditor,['um16',src,product],out,rc,env??policy);
    assert.equal(m.code,expected,m.detail);
    tests.push([m.code,rc]);
  }
  const negative=challenge(out,auditor,sys,observer,checker,base);
  const receipt={format:'rivo.audit-tests/1',scope:'development',tests,
    um16:hash(image),incorrect:hash(wrong),negative};
  const file=save(out,'receipt.trc',receipt);
  const reference=join(root,'bootstrap/rivo/driver/evidence/audit.trc');
  assert.deepEqual(readFileSync(file),readFileSync(reference));
  console.log('Independent UM16 controls',tests.length,'and authentic audit rejection twice',hash(file));
}

// The first image writes exactly two bytes. A dishonest submission labels it
// as a different source, updates every digest and repeats a two-byte "compiler".
// The real checker must refuse the initial translation AFTER runner replay.
// Those invented later generations are adversarial data, never executed.
function challenge(out,auditor,sys,observer,checker,base){
  const abi='rivo.sys-x64/1';
  const deps=trc({files:[],format:'rivo.deps/1'});
  function subject(value){
    const src=Buffer.from('!s1 (name Probe entry emit decls [[fn emit [ptr ptr] [] spec '+
      '[[start [[src ptr] [out ptr]] [[write [] [store u16] [out [u16 \''+value+'\']]]] [done ret []]]]]])');
    const manifest=trc({format:'rivo.systems/1',main:'Probe',modules:[['Probe','unit.trame',sha(src)]],
      signatures:[['spec',['ptr','ptr'],[]]]});
    const frame=Buffer.concat([manifest,src].flatMap(b=>{
      const n=Buffer.alloc(8);
      n.writeBigUInt64LE(BigInt(b.length));
      return [n,b];
    }));
    const job=trc({args:[['ptr',0,0],['ptr',1,0]],
      buffers:[[frame.length,frame.toString('hex'),frame.length,0],[2,'',2,2]],format:'rivo.job/1',fuel:2});
    const freeze=dir=>{
      save(dir,'manifest.trc',manifest);
      save(dir,'unit.trame',src);
      return dir;
    };
    return {freeze,frame,job,source:sha(manifest)};
  }
  const actual=subject(37008),wrong=subject(37009);
  const target=join(out,'image');
  invoke(sys,['compile',actual.freeze(folder(out,'program')),target],out,0);
  const code=readFileSync(join(target,'code.bin'));
  const manifest=readFileSync(join(target,'manifest.trc'));
  const image=parse(manifest.toString());
  assert.equal(image.source,actual.source);
  assert.equal(image.code,sha(code));
  const mislabeled=trc({...image,source:wrong.source});
  const forged=Buffer.from([0x90,0x90]);
  function stage(dir,job,im,bytes,result){
    folder(dir,'host');
    const compiler=folder(dir,'compiler');
    save(compiler,'code.bin',bytes);
    save(compiler,'manifest.trc',im);
    save(dir,'dependencies.trc',deps);
    save(dir,'job.trc',job);
    if(result) save(dir,'result.trc',result);
  }
  function probe(label,input,im,rc){
    const policy=sha(input.frame);
    let result;
    for(const operation of ['run','check']){
      const dir=folder(out,label+'-'+operation);
      stage(dir,input.job,im,code,result);
      const binding=randomBytes(32).toString('hex');
      save(dir,'request.trc',{binding,format:'rivo.replay/1',generation:0,operation,policy});
      const args=[join(dir,'compiler'),join(dir,'job.trc')];
      if(operation==='run'){
        const file=join(dir,'actual.trc');
        const reply=invoke(observer,['run',...args,file],dir,0);
        assert.equal(reply.code,'run.observed');
        assert.equal(reply.detail,binding);
        result=readFileSync(file);
        const record=parse(result.toString());
        assert.equal(record.status,'ok');
        assert.equal(record.ticks,2);
        assert.deepEqual(record.buffers[1],[2,forged.toString('hex'),2,2]);
      }else{
        const frozen=input.freeze(folder(dir,'frozen'));
        const m=invoke(checker,['check',frozen,...args,join(dir,'result.trc')],dir,rc);
        assert.equal(m.code,rc?'immediate':'translation.checked');
        assert.equal(m.detail,rc?binding+' inconsistent or malformed input':binding);
      }
    }
    return result;
  }
  probe('authentic',actual,manifest,0);
  const recorded=probe('mislabeled',wrong,mislabeled,4);
  const bogus=trc({abi,base:image.base,code:sha(forged),entry:0,format:'rivo.sys-image/1',
    sites:[['Probe','emit','write',0,1],['Probe','emit','done',1,2]],source:wrong.source});
  const chain=folder(out,'false-claim');
  wrong.freeze(folder(chain,'frozen'));
  const rows=[mislabeled,bogus,bogus].map((im,i)=>{
    stage(folder(chain,'gen'+i),wrong.job,im,i?forged:code,recorded);
    return [sha(im),sha(wrong.job),sha(recorded),sha(deps)];
  });
  save(chain,'manifest.trc',{format:'rivo.chain/1',generations:rows,source:wrong.source});
  // Settings come exclusively from this fixed local control and installed
  // binaries. This code never turns a submitted chain into a policy.
  const policy=save(out,'negative.trc',{abi,checker:checker.slice(1),class:'frozen-recompile/1',
    format:'rivo.audit/1',generations:[mislabeled,bogus,bogus].map(im=>[sha(im),sha(wrong.job),sha(deps)]),
    grammar:['progress/0001-compact.md','design/spec/13-systems-format.md','design/spec/15-lowering.md']
      .map(p=>hash(join(root,p))),limits:[wrong.frame.length+2,2,60_000],
    runner:observer.slice(1),source:sha(wrong.frame)});
  const env={...base,RIVO_AUDIT_POLICY:policy,RIVO_AUDIT_POLICY_SHA256:hash(policy)};
  invoke(auditor,['check',chain],out,5,base);
  for(let i=0;i<2;++i){
    const m=invoke(auditor,['check',chain],out,4,env);
    assert.equal(m.code,'peer.verdict',m.detail);
    assert(m.detail.includes('gen0 image='+sha(mislabeled)),m.detail);
    assert(m.detail.includes('check immediate inconsistent or malformed input'),m.detail);
    assert(!m.detail.includes('gen1 image='),m.detail);
  }
  return {attempts:2,code:sha(code),failure:'immediate',observed:sha(recorded),stage:0};
}
