// Black-box tests. All database writes are confined to a fresh temporary fixture.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { existsSync, mkdtempSync, readFileSync, rmdirSync, unlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { DatabaseSync } from 'node:sqlite';
import { fileURLToPath } from 'node:url';

import { encode } from './um16.mjs';
import { analyze } from './prune.mjs';
const cli = fileURLToPath(new URL('./specialize.mjs', import.meta.url));
let successes = 0, rejections = 0;
function call(args, shouldPass = true) {
  const p = spawnSync(process.execPath, [cli, ...args], {
    encoding: 'utf8', windowsHide: true, timeout: 30000
  });
  if (p.error) throw p.error;
  assert.equal(p.signal, null);
  if (!shouldPass) {
    assert.notEqual(p.status, 0, 'Should reject ' + JSON.stringify(args));
    rejections++;
    return;
  }
  assert.equal(p.status, 0, p.stderr);
  const report = JSON.parse(p.stdout);
  assert.equal(report.originalBytes, 40);
  assert.deepEqual(report.globalDeadPcs, []);
  successes++;
  return report;
}

const low = ['--arg','0','--arg','2048','--arg','2048'];
const seen = call(low);
assert.equal(seen.mode, 'observe');
assert.equal(seen.rows, 3);
assert.equal(seen.distinct, 2);
assert.equal(seen.primaryBytes, 40);
assert.deepEqual(seen.omitted, [6, 7]);

assert.equal(seen.dispatchChecks,0);
assert(seen.suggestions.every(s=>s.scope==='supplied-only' && s.firstOutsideWitness===2049));
assert.equal(seen.certified,false);
const high = call(['--mode','batch','--arg','2049','--arg','65535']);
assert.equal(high.mode, 'batch');
assert.equal(high.primaryBytes, 28);
assert.deepEqual(high.omitted, [3, 4, 5]);
assert.equal(high.folded.length, 1);

for (const [k, route, result, ticks] of [
  [2048, 'specialized', [0, 2048, 0], 6],
  [2049, 'fallback', [1, 0, 0], 5]
]) {
  const report = call(['--mode','guarded', ...low, '--probe',String(k)]);
  assert.equal(report.mode, 'guarded');
  assert.equal(report.primaryBytes, 32);
  assert.equal(report.dispatchChecks, 65536);
  assert.equal(report.combinedImageBytes,72);
  assert.deepEqual(report.routes,{specialized:2,fallback:65534,generic:0});
  assert.equal(report.probe.route, route);
  assert.deepEqual(report.probe.result, result);
  assert.equal(report.probe.ticks, ticks);
}

const mixedProfile=call(['--mode','guarded','--arg','0','--arg','2049','--probe','42']);
assert.equal(mixedProfile.status,'generic-no-reduction');
assert.equal(mixedProfile.combinedImageBytes,40);
assert.equal(mixedProfile.probe.route,'generic');
assert.deepEqual(mixedProfile.probe.result,[0,42,2006]);

for (const args of [
  ['--arg','1','--mode','batch','--probe','2049'],
  ['--mode','guarded','--mode','batch','--arg','0'],
  ['--arg','01'], [],
  ['--arg','65536'], ['--arg','-1'], ['--arg','1.25'],
  ['--arg','1junk'], ['--arg','0','--unknown','1']
]) call(args, false);

const dir = mkdtempSync(join(tmpdir(), 'um16-profile-'));
const db = join(dir, 'inputs.sqlite');
const absent = join(dir, 'absent.sqlite');
const image=join(dir,'dead-edge-test.um16');
function writeFixture(sql) {
  const writer = new DatabaseSync(db);
  try { writer.exec(sql); } finally { writer.close(); }
}
try {
  const sample=new URL('../examples/split/program.json',import.meta.url);
  const {code}=JSON.parse(readFileSync(sample,'utf8'));
  code[4]=['br0',6,5];
  code[5]=['ret',6,0,3];
  writeFileSync(image,encode(code));
  const dead=call(['--image',image,'--arg','1']);
  assert.equal(dead.status,'source-repair-required');
  assert.deepEqual(dead.globalDeadEdges,[{pc:4,label:'nonzero'}]);
  assert(dead.suggestions.some(s=>s.pc===4&&s.scope==='all-inputs'));
  call(['--image',image,'--mode','batch','--arg','1'],false);
  // A shared target does not prove that both outcome labels ran.
  const equalTarget=[['br0',0,1],['ret',0,0,0]];
  assert.equal(analyze(equalTarget,[0,1]).folded.length,0);
  assert.equal(analyze(equalTarget,[1]).folded[0].removed,'zero');
  assert.throws(()=>analyze(equalTarget,[]));
  const jumps=[['br0',0,3],['jmp',4],['ret',0,1,2],['ret',0,1,2],['ret',0,0,0]];
  assert.deepEqual(analyze(jumps,[7]).pcMap,[0,1,4]);
  assert.deepEqual(analyze(jumps,[7]).code,[['jmp',1],['jmp',2],['ret',0,0,0]]);
  // No column affinity. A text value that looks numeric must remain text.
  writeFixture(`
    CREATE TABLE build_inputs(k);
    INSERT INTO build_inputs VALUES (0), (1024), (1024), (2048);
    CREATE TABLE alternate(offset_value);
    INSERT INTO alternate VALUES (65535);
    CREATE TABLE empty_set(k);
    CREATE TABLE with_null(k);
    INSERT INTO with_null VALUES (0), (NULL);
    CREATE TABLE negative(k);
    INSERT INTO negative VALUES (-1);
    CREATE TABLE fractional(k);
    INSERT INTO fractional VALUES (2.5);
    CREATE TABLE too_large(k);
    INSERT INTO too_large VALUES (65536);
    CREATE TABLE as_text(k);
    INSERT INTO as_text VALUES ('12');
  `);
  const src = ['--sqlite',db];
  const before = readFileSync(db);
  const batch = call(['--mode','batch', ...src]);
  assert.equal(batch.rows, 4);
  assert.equal(batch.distinct, 3);
  assert.equal(batch.primaryBytes, 32);
  assert.deepEqual(batch.omitted, [6, 7]);
  assert.equal(batch.folded.length, 1);
  const other = call([...src, '--table','alternate','--column','offset_value']);
  assert.deepEqual(other.omitted, [3, 4, 5]);
  for (const t of ['empty_set','with_null','negative','fractional','too_large','as_text','bad name'])
    call([...src, '--table',t], false);
  call([...src, '--arg','1'], false);
  call(['--sqlite',absent], false);
  assert(!existsSync(absent), 'Read-only analysis created a missing database');
  assert.deepEqual(readFileSync(db), before, 'Analysis mutated the database');

  // Same path, new snapshot. The error branch now has a witness.
  writeFixture('INSERT INTO build_inputs VALUES (2049)');
  const updated = readFileSync(db);
  const mixed = call(['--mode','batch', ...src]);
  assert.equal(mixed.rows, 5);
  assert.equal(mixed.distinct, 4);
  assert.equal(mixed.primaryBytes, 40);
  assert.deepEqual(mixed.omitted, []);
  assert.deepEqual(mixed.folded, []);
  assert.deepEqual(readFileSync(db), updated);
} finally {
  for (const f of [db, absent, image]) if (existsSync(f)) unlinkSync(f);
  rmdirSync(dir);
}
const fixture=fileURLToPath(new URL('../examples/external/offsets.sqlite',import.meta.url));
for(const m of ['observe','batch','guarded']){
  const args=['--mode',m,'--sqlite',fixture];
  if(m==='guarded') args.push('--probe','2049');
  const expected=JSON.parse(readFileSync(new URL('../examples/external/'+m+'.json',import.meta.url),'utf8'));
  assert.deepEqual(call(args),expected);
}
console.log('Specialization CLI:', successes, 'successful scenarios,', rejections, 'invalid inputs rejected.');
