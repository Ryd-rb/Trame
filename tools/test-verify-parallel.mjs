// Exercise the real child process boundary without compiling a second checkout.
import assert from 'node:assert/strict';
import {mkdirSync, mkdtempSync, readFileSync, readdirSync, rmdirSync, unlinkSync, writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {verify} from './verify-parallel.mjs';

const root = mkdtempSync(join(tmpdir(), 'trame-verify-'));
const tools = join(root, 'tools');
const driver = join(tools, 'verify.mjs');
mkdirSync(tools);
writeFileSync(driver, `
  import {existsSync, writeFileSync} from 'node:fs';
  import {basename} from 'node:path';
  const flag = process.argv[2];
  console.log('cache', basename(process.env.CARGO_BUILD_BUILD_DIR));
  console.error('jobs', process.env.CARGO_BUILD_JOBS);
  if (flag === '--native' || flag === '--rivo') {
    // Both must be live. A sequential scheduler fails the probe.
    writeFileSync(flag, '', {flag:'wx'});
    const until = Date.now()+15000;
    while (!existsSync('--rivo') || !existsSync('--native')) {
      if (Date.now() > until) throw Error('missing peer');
      await new Promise(done => setTimeout(done, 10));
    }
    writeFileSync('ready'+flag, '');
    if (flag === '--native') process.exitCode = 7;
  } else if (flag === '--rebuild') {
    if (!existsSync('ready--native') && !existsSync('ready--rivo')) throw Error('too early');
  }
`);
for (const flags of [['--native'], ['--native','--native'], ['--rivo','--all']]) {
  await assert.rejects(verify(root, flags), /distinct groups/);
}
const groups = ['--native','--rivo','--rebuild','--portable','--self-host'];
await assert.rejects(verify(root, groups), /failed in --native \(see /);
const parent = join(root,'private');
const [attempt] = readdirSync(parent);
const dir = join(parent,attempt);
const log = (path, group) => readFileSync(join(path, group+'.log'),'utf8');
assert.match(log(dir, 'native'), /cache native-bootstrap[\s\S]*exit=7 elapsed_ms=/);
assert.match(log(dir, 'rivo'), /cache rivo-front[\s\S]*jobs 1[\s\S]*exit=0/);
assert.match(log(dir, 'self-host'), /cache self-host[\s\S]*exit=0/);
for (const group of ['rebuild','portable']) {
  assert.match(log(dir, group), new RegExp('cache compiler-'+group+'[\\s\\S]*exit=0'));
}
const next = await verify(root, groups.slice(2));
assert.notEqual(next, dir);
assert.match(log(dir, 'native'), /exit=7/);
for (const [path, names] of [[dir, groups], [next, groups.slice(2)]]) {
  for (const name of names) unlinkSync(join(path,name.slice(2)+'.log'));
  rmdirSync(path);
}
for (const flag of groups.slice(0,2)) {
  unlinkSync(join(root,flag));
  unlinkSync(join(root,'ready'+flag));
}
unlinkSync(driver);
rmdirSync(tools);
rmdirSync(parent);
rmdirSync(root);
console.log('Parallel verification controls passed.');
