const {spawnSync}=require('node:child_process');
const {createHash}=require('node:crypto');
const assert=require('node:assert/strict');
let checks=0;
const q=s=>"'"+s.replaceAll('\\','\\\\').replaceAll("'","\\'").replaceAll('\n','\\n').replaceAll('\r','\\r').replaceAll('\t','\\t')+"'";
const text='For every u16 k, return (k, 31, 0) within 60 logical ticks.';
const source=`!1 (format um.objective/1 id root origin example parent ~ text ${q(text)})`;
const digest=createHash('sha256').update(source).digest('hex');
const ref=`(bytes ${Buffer.byteLength(source)} name objective sha256 ${digest})`;
const runRaw=input=>spawnSync('build/debug/examples/synthetic.exe',[],{input,encoding:'utf8',windowsHide:true,maxBuffer:16*1024*1024});
const run=(completion,objective=text)=>{
  const p=runRaw(`!1 (objectiveText ${q(objective)} completion ${completion===null?'~':q(completion)})`);
  assert.equal(p.status,0,p.stderr); return p.stdout;
};
const proposed=`!1 (format trame.author-completion/1 state proposed contract (format um.contract/1 profile UM16 revision 1 objective root input u16 outputs [k 31 0] maxTicks 60 effects []) clauses [(objective ${ref} clauses [(start 0 end ${Buffer.byteLength(text)} claims [domain outputs.0 outputs.1 outputs.2 ticks effects])])] diagnostics [] ambiguity ~ conflict ~)`;
const unsupported='!1 (format trame.author-completion/1 state unsupported contract ~ clauses [] diagnostics [(code intent.unsupported detail unavailable input ~ witness ~)] ambiguity ~ conflict ~)';
function accepted(raw,objective){assert.match(run(raw,objective),/proposal \(/);checks++;}
function rejected(raw){const out=run(raw);assert.match(out,/error '/);assert.doesNotMatch(out,/proposal \(/);assert.ok(out.includes('rawCompletion '));checks++;}
assert.match(run(null),/^!1 \(/); checks++;
accepted(proposed); accepted(unsupported);
accepted(unsupported.replaceAll(' ', '\t').replace('!1\t','!1 '));
accepted("!1 (format trame.author-completion/1 state question contract ~ clauses [] diagnostics [(code intent.key detail ambiguous input ~ witness ~)] ambiguity (question 'Which key?' readings ['Sort by timestamp' 'Sort by name']) conflict ~)",'Sort records by unspecified key: timestamp or name.');
for(const [a,b] of [['7','7'],['8','7'],['-1','-2'],['-9223372036854775808','-9223372036854775808'],['9223372036854775807','9223372036854775806']]){
  accepted(`!1 (format trame.author-completion/1 state conflict contract ~ clauses [] diagnostics [(code conflict.interval detail inconsistent input ~ witness ~)] ambiguity ~ conflict (exclusiveLower ${q(a)} inclusiveUpper ${q(b)}))`,`Require integer x > ${a} and x <= ${b}.`);
}
for(const raw of [
  '{}', '\ufeff'+unsupported, unsupported+' []', unsupported.replace('!1 ','!2 '),
  unsupported.replace('state unsupported','state unsupported state failure'),
  unsupported.replace('state unsupported',"state unsupported '\\u{73}tate' failure"),
  unsupported.replace('input ~ witness ~','input ~'),
  unsupported.replace('diagnostics [','diagnostics ['+'['.repeat(129)),
  unsupported.replace('unavailable','18446744073709551616'),
  unsupported.replace('contract ~','contract ()'),
  unsupported.replace('clauses []','clauses ()'),
  unsupported.replace('state unsupported','state question'),
  unsupported.replace('state unsupported','state conflict'),
  unsupported.replace('~ clauses','~clauses'),
  unsupported.replace('input ~','input -1'),
  unsupported.replace('input ~','input 65536'),
  unsupported.replace('detail unavailable',"detail '\\u{d800}'"),
  unsupported.replace('detail unavailable',"detail '\\u{110000}'"),
  unsupported.replace('detail unavailable',"detail '\\q'"),
  proposed.replace(digest,'0'.repeat(64)),
  proposed.replace(`bytes ${Buffer.byteLength(source)}`,`bytes ${Buffer.byteLength(source)+1}`),
  proposed.replace('revision 1','revision 2'),
  proposed.replace('objective root','objective other'),
  proposed.replace('outputs [k 31 0]','outputs [[add k 1] 31 0]'),
  proposed.replace('maxTicks 60','maxTicks 65'),
  proposed.replace('start 0','start 1'),
  proposed.replace('claims [domain','claims [unknown'),
])rejected(raw);
for(const raw of ['{"objectiveText":"x","completion":null}', '!1 (objectiveText x)', '!1 (objectiveText x completion ~ extra 0)', '!s1 ()','!w1 ()','!u1\nret 0 0 0\n', Buffer.from([0xff])]){
  assert.notEqual(runRaw(raw).status,0);checks++;
}
console.log(`${checks} independent synthetic boundary probes passed: compact prompt/proposal, uncertainty, ambiguity, signed conflicts, exact refs, typed bounds, clauses, malformed/legacy refusals.`);
