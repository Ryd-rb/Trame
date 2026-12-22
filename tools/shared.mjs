// Byte pins for coordinator libraries outside the historical work-order graph.
// Any dependent task records { "shared": { "jobs": "<digest>" } } in its evidence.
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {lstatSync, readFileSync, readdirSync} from 'node:fs';
import {join, relative} from 'node:path';
import {fileURLToPath} from 'node:url';

const allowed = new Set(['jobs','process','data','checker-data','profile']);
const root = fileURLToPath(new URL('../', import.meta.url));
const hash = data => createHash('sha256').update(data).digest('hex');

export function sharedPath(id) {
  assert(allowed.has(id), 'Undeclared shared component ' + id);
  return 'implementation/' + id;
}

export function sharedDigest(id) {
  const base = join(root,sharedPath(id));
  const rows = [];
  function walk(dir) {
    assert(lstatSync(dir).isDirectory(), dir);
    for(const entry of readdirSync(dir).sort()) {
      const file = join(dir,entry);
      const stat = lstatSync(file);
      if(stat.isDirectory()) walk(file);
      else {
        assert(stat.isFile(),file);
        rows.push([relative(base,file).replaceAll('\\','/'), hash(readFileSync(file))]);
      }
    }
  }
  walk(base);
  assert(rows.some(([name])=>name==='Cargo.lock') && rows.some(([name])=>name==='evidence.json'),
    'Shared dependencies must be locked and tested');
  return hash(JSON.stringify(rows));
}

export function checkShared(evidence) {
  if(evidence.successor){
    const note='progress/0001-compact.md';
    assert.equal(evidence.successor.spec,note);
    assert.equal(evidence.successor.sha256,hash(readFileSync(join(root,note))),
      'Reviewed successor specification changed. Reopen dependent task.');
  }
  const shared = evidence.shared ?? {};
  assert(shared && typeof shared === 'object' && !Array.isArray(shared));
  for (const [id,digest] of Object.entries(shared)) {
    assert.equal(digest,sharedDigest(id),'Shared source changed. Reopen dependent task for ' + id);
  }
  return Object.entries(shared);
}

if(import.meta.main) {
  const ids = process.argv.slice(2);
  assert(ids.length, 'usage: node tools/shared.mjs jobs');
  console.log(JSON.stringify({shared: Object.fromEntries(ids.map(id=>[id,sharedDigest(id)]))}));
}
