// Public, deterministic development controls. No generated code is executed
// on a physical ISA. Only these three local tools run, each in its own process.
import assert from 'node:assert/strict';
import {spawnSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {mkdirSync,readFileSync as read,statSync,writeFileSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {encode,parse} from '../progress/provisional/wasm/module-02/work/tests/compact.mjs';

import {checkSelection} from './rv-proof.mjs';

const local=process.argv[2]==='--candidates';
const args=process.argv.slice(local?3:2).map(p=>resolve(p));
assert.equal(args.length,local?1:4,'--candidates POWERS or POWERS SELECTOR CHECKER NEW_DIRECTORY');
const [pass,select,check,out]=args;
const executables=local?[pass]:[pass,select,check];
for(const exe of executables)assert(statSync(exe).isFile());
const sha=b=>createHash('sha256').update(b).digest('hex');
const write=(file,b)=>writeFileSync(file,b,{flag:'wx'});
const run=(exe,args,input,status=0)=>{
  const p=spawnSync(exe,args,{input,windowsHide:true,maxBuffer:4<<20,timeout:180000});
  if(p.error)throw p.error;
  assert.equal(p.status,status,p.stderr.toString().slice(-600));
  assert.equal((status?p.stdout:p.stderr).length,0);
  return status?p.stderr:p.stdout;
};
const doubled=['if',['le','k',32767],['mul','k',2],['sub',['mul','k',2],['mul',256,256]]];
const small=['le','k',8191];
const pick=(a,b)=>['if',small,a,b];
const cases=[
  {
    name:'double',maxTicks:3,outputs:[doubled,'k',2],
    source:'!u1\nconst 1 2\nmulw 2 0 1\nret 2 0 1\n',
    expected:'!u1\nconst 1 2\nshl 2 0 1\nret 2 0 1\n',
  },
  {
    name:'scale',maxTicks:7,outputs:[pick(['mul',8,'k'],0),pick(1,0),pick(8,0)],
    source:'!u1\nconst 1 8191\nule 2 0 1\nbr0 2 7\nconst 3 8\nmulw 0 0 3\nmov 4 2\nret 0 4 3\nret 6 2 6\n',
    expected:'!u1\nconst 1 8191\nule 2 0 1\nbr0 2 7\nconst 3 8\nshl 0 0 3\nmov 4 2\nret 0 4 3\nret 6 2 6\n',
  },
  {
    // At PC 6, r1 can be either 8 or 2. Only the first multiply may change.
    name:'join',maxTicks:8,outputs:[doubled,pick(['mul',8,'k'],doubled),pick(8,2)],
    source:'!u1\nconst 1 2\nmulw 2 1 0\nconst 3 8191\nule 4 0 3\nbr0 4 6\nconst 1 8\nmulw 0 0 1\nret 2 0 1\n',
    expected:'!u1\nconst 1 2\nshl 2 0 1\nconst 3 8191\nule 4 0 3\nbr0 4 6\nconst 1 8\nmulw 0 0 1\nret 2 0 1\n',
  },
];
const tools=executables.map(f=>sha(read(f)));
const identity=run(pass,['--identity']);
const subject=parse(identity.toString());
assert.equal(subject.format,'trame.power-tool/1');
const parts=['stdlib/bytes/scan.trame','progress/provisional/self-host/encoder-01/work/encoder.trame',
  'progress/provisional/self-host/encoder-01/work/powers.trame'].map(p=>read(new URL('../'+p,import.meta.url)));
assert.equal(sha(Buffer.concat(parts)),subject.sources);
const lens=Buffer.alloc(24);
parts.forEach((v,i)=>lens.writeBigUInt64LE(BigInt(v.length),8*i));
assert.equal(sha(lens),subject.lengths);
const retained=read(new URL('../bootstrap/portable/evidence/powers.trc',import.meta.url));
const saved=parse(retained.toString());
assert.equal(saved.format,'trame.public-powers/1');
assert.equal(saved.rows.length,cases.length);
assert.deepEqual(saved.tool,subject);
assert.equal(encode(saved),retained.toString());
const late=run(pass,[],Buffer.from('!u1\nret 0 0 0\njmp 0\n'),4);
const refusal=parse(late.toString().trimEnd());
assert.equal(refusal.status,'reject');
assert.equal(refusal.code,6);
assert.equal(refusal.position,1);
assert.equal(sha(late),saved.late);
const candidates=cases.map((c,i)=>{
  const raw=run(pass,[],Buffer.from(c.source));
  const row=saved.rows[i];
  assert.equal(row.name,c.name);
  assert.equal(row.before.source,sha(c.source));
  assert.equal(row.after.source,sha(raw));
  assert(raw.equals(Buffer.from(c.expected)),c.name);
  return raw;
});
if(local){
  assert.deepEqual(tools,executables.map(f=>sha(read(f))));
  console.log('Rebuilt Trame optimizer, matched all three pinned candidates and late rejection.');
  process.exit(0);
}
mkdirSync(out);
write(join(out,'tools.trc'),encode({format:'trame.public-tools/1',tools}));
function evaluate(c,optimized,candidate){
  const prefix=c.name+(optimized?'-optimized':'-original');
  const folder=join(out,prefix);
  const post=join(out,prefix+'.trame');
  write(post,candidate);
  run(select,[post,folder,'0000000000010000']);
  return checkSelection({c,prefix,folder,out,optimized,candidate,identity,run,check});
}
const rows=[];
for(const [i,c] of cases.entries()){
  const source=Buffer.from(c.source);
  const candidate=candidates[i];
  const before=evaluate(c,false,source);
  const after=evaluate(c,true,candidate);
  assert.equal(after.ticks,before.ticks);
  assert(after.bytes<before.bytes);
  assert(after.steps<before.steps);
  rows.push({name:c.name,before,after,inputs:65536});
  console.log(c.name,before.bytes,after.bytes,before.steps,after.steps,before.ticks);
}
// Rebind the actual emitted join to a false universal shift. It changes
// outputs starting at k=8192. The checker must fail before native checking.
const joinCase=cases.find(v=>v.name==='join');
const valid=join(out,'join-optimized');
const dir=join(out,'bad-join');
mkdirSync(dir);
const verified=parse(read(valid+'-checked.trc','utf8').trimEnd());
for(const b of Object.values(verified.bindings)){
  assert(/^[a-z0-9][a-z0-9._-]{0,95}$/.test(b.name));
  const raw=read(join(valid,b.name));
  assert.equal(sha(raw),b.sha256);
  write(join(dir,b.name),raw);
}
const request=parse(read(valid+'.trc','utf8'));
const get=name=>parse(read(join(dir,name),'utf8').trimEnd());
const put=(name,data)=>{
  const raw=Buffer.from(data);
  write(join(dir,name),raw);
  return {name,bytes:raw.length,sha256:sha(raw)};
};
const badSource=put('wrong.trame',joinCase.expected.replace('mulw 0 0 1','shl 0 0 3'));
const maps=get('maps.trc');
request.stages[2].artifact=badSource;
for(const i of [1,2]){
  const field=i===1?'to':'from';
  const proof=get('proof-'+i+'.trc');
  proof[field]=badSource;
  maps.relations[i][field]=badSource;
  maps.relations[i].proof=put('wrong-proof-'+i+'.trc',encode(proof));
}
request.maps=put('wrong-maps.trc',encode(maps));
const negative=join(out,'bad-join.trc');
write(negative,encode(request));
const failure=run(check,['--request',negative,dir],undefined,4);
const reject=parse(failure.toString().trimEnd());
assert.equal(reject.status,'reject');
assert.match(reject.diagnostics[0],/replay\.result.*8192/);
write(join(out,'bad-join-rejected.trc'),failure);
write(join(out,'late-refused.trc'),late);
assert.deepEqual(tools,executables.map(f=>sha(read(f))));
const evidence=encode({format:'trame.public-powers/1',tool:subject,rows,badJoin:sha(failure),late:sha(late)});
write(join(out,'powers.trc'),evidence);
assert.equal(evidence,retained.toString(),'Changed complete RV64I replay');
console.log('powers.trc',sha(evidence));
