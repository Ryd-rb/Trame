import assert from 'node:assert/strict';
import {readFileSync,readdirSync,lstatSync} from 'node:fs';
import {join,relative} from 'node:path';
import {createHash} from 'node:crypto';
const hash = bytes => createHash('sha256').update(bytes).digest('hex');
function tree(base) {
 const rows=[];
 function walk(dir) { for(const name of readdirSync(dir).sort()) {
  const p=join(dir,name), s=lstatSync(p); assert(!s.isSymbolicLink());
  if(s.isDirectory()) walk(p); else {assert(s.isFile()); rows.push([relative(base,p).replaceAll('\\','/'),hash(readFileSync(p))]);}
 }}
 walk(base); return hash(JSON.stringify(rows));
}
const expected='7866195f0d27d0b08e2a99ec5a48182e015e3ea1a934737acf79fb15cabf034a';
assert.equal(tree('implementation/checker-core'),expected);
assert.equal(tree('../../implementation/checker-core'),expected);
assert.equal(hash(readFileSync('../../progress/0001-compact.md')),'4ca630fe600c2543ed437689db212d243686cb76acf19101bc750610cd58cadf');
const lock=readFileSync('implementation/checker-core/Cargo.lock','utf8');
const probe=readFileSync('review-harness/Cargo.lock','utf8');
for(const p of lock.split('[[package]]').slice(1)) assert(probe.includes(p.trim()),p);
console.log('Final original/copy tree, compact specification and auxiliary locked dependency identities all match');
