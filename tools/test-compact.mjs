import assert from 'node:assert/strict';
import {checkProductFile} from './check-compact.mjs';

const path='implementation/probe/';
for(const header of ['!c2 ','!d2 ']){
  checkProductFile('bootstrap/surface/compute/main.trame',Buffer.from(header+'(name demo)'));
  assert.throws(()=>checkProductFile('bootstrap/surface/sample/test.trame',Buffer.from(header+'(name demo)')));
  assert.throws(()=>checkProductFile('bootstrap/surface/compute/main.trame',Buffer.from(header.replace('2','1')+'(name demo)')));
}
checkProductFile('bootstrap/surface/sample/test.trame',Buffer.from('!k2 (name demo)'));
checkProductFile('bootstrap/surface/sample/test.trame',Buffer.from('!g2 (name optics)'));
checkProductFile('bootstrap/surface/sample/test.trame',Buffer.from('!a2 (name program)'));
checkProductFile('bootstrap/surface/sample/README.trame',Buffer.from('!b2 (name demo)'));
assert.throws(()=>checkProductFile('bootstrap/surface/sample/test.trame',Buffer.from('!b2 (name demo)')));
assert.throws(()=>checkProductFile('bootstrap/surface/sample/test.trame',Buffer.from('!k1 (name demo)')));
const check=(file,raw)=>checkProductFile(path+file,Buffer.from(raw));
for(const [file,text] of [
  ['Cargo.lock','name = "serde_json"'],
  ['Cargo.toml','alias = { package="simd-json", optional=true }'],
  ['transfer.mjs','JSON.parse(bytes)'],
  ['sender.js','JSON . stringify (message)'],
  ['legacy.cjs','writeFileSync("result.json",b)'],
  ['src/port.rs','read("manifest.json")'],
  ['src/port.rs','serde_json::from_slice(data)'],
  ['src/port.rs','"application/json"'],
  ['reply.json','!1 ()'],
  ['fixtures/legacy.jsonl','{}'],
  ['payload.trc','{}'],
  ['payload.trc','\uFEFF!1 ()'],
  ['payload.trc',new Uint8Array([33,49,32,255])],
  ['source.trame','!1 (format um.program/1)'],
  ['source.trame','!k2 (name demo)'],
  ['source.trame','!g1 (name demo)'],
  ['source.trame','!a1 (name demo)'],
  ['source.trame','!u1 ret 0 0 0']
])assert.throws(()=>check(file,text),file);
for(const [file,text] of [
  ['source.trame','!u1\nret 0 0 0\n'],
  ['source.trame','!s1 (name store)'],
  ['source.trame','!w1 (name palette)'],
  ['data.trc','!1 (value 1)'],
  ['evidence.json','{}'],
  ['tests/negative.rs','include_bytes!("bad.json");']
])check(file,text);
for(const role of ['author','critic','alignment','synthesis','adversary']){
  for(const port of ['examples/support/mod.rs','src/agent.rs','tests/support/mod.rs']){
    const file='implementation/'+role+'/'+port;
    assert.throws(()=>checkProductFile(file,Buffer.from('include_bytes!("../../../design/spec/02-um16.md")')),/public answers/);
    checkProductFile(file,Buffer.from('trame_profile::UM16'));
  }
}
console.log('Compact inventory controls passed.');
