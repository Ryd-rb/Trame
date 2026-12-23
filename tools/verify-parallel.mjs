// Run independent verification groups. Each child retains the normal
// verifier's ordering, internal resource limits and final replay checks.
import assert from 'node:assert/strict';
import {availableParallelism} from 'node:os';
import {spawn} from 'node:child_process';
import {closeSync, lstatSync, mkdirSync, mkdtempSync, openSync, writeSync} from 'node:fs';
import {join} from 'node:path';
import {fileURLToPath} from 'node:url';

const targets = new Map([
  ['--native', 'native-bootstrap'],
  ['--rivo', 'rivo-front'],
  ['--rebuild', 'compiler-rebuild'],
  ['--portable', 'compiler-portable'],
  ['--self-host', 'self-host'],
]);

export async function verify(root, flags) {
  assert(flags.length >= 2 && flags.every(f => targets.has(f)) &&
    new Set(flags).size === flags.length,
    'Choose two or more distinct groups from --native --rivo --rebuild --portable --self-host');
  const parent = join(root, 'private');
  mkdirSync(parent, {recursive:true, mode:0o700});
  assert(lstatSync(parent).isDirectory(), 'Expected an ordinary private directory');
  const dir = mkdtempSync(join(parent, 'verification-'));
  console.log('Verification logs', dir);
  const pending = [...flags];
  const budget = Math.max(1, Math.min(4, Math.floor(availableParallelism()/2)));
  const limit = Number(process.env.CARGO_BUILD_JOBS);
  const jobs = String(Number.isInteger(limit) && limit > 0 ? Math.min(limit, budget) : budget);
  async function lane() {
    const failed = [];
    while (pending.length) {
      const flag = pending.shift();
      const log = openSync(join(dir, flag.slice(2)+'.log'), 'wx', 0o600);
      const start = performance.now();
      const env = {...process.env};
      // A shared override can otherwise lock every group behind one Cargo job.
      for (const key of Object.keys(env)) {
        if (/^CARGO_BUILD_(BUILD_DIR|JOBS)$/i.test(key)) delete env[key];
      }
      env.CARGO_BUILD_BUILD_DIR = join(root, '.trame-build', targets.get(flag));
      env.CARGO_BUILD_JOBS = flag === '--rivo' ? '1' : jobs;
      const record = message => {
        const line = new Date().toISOString()+' '+flag+' '+message;
        writeSync(log, line+'\n');
        console.log(line);
      };
      try {
        record('starting node tools/verify.mjs '+flag+' jobs='+env.CARGO_BUILD_JOBS+
          ' build='+env.CARGO_BUILD_BUILD_DIR);
        const status = await new Promise((done, reject) => {
          const child = spawn(process.execPath, ['tools/verify.mjs', flag],
            {cwd:root, env, windowsHide:true, stdio:['ignore',log,log]});
          child.once('error', reject);
          child.once('close', (code, signal) => done(code ?? signal ?? 'unknown'));
        });
        record('exit='+status+' elapsed_ms='+Math.round(performance.now()-start));
        if (status !== 0) failed.push(flag);
      } catch (error) {
        record('launch failed '+error.message);
        failed.push(flag);
      } finally {
        closeSync(log);
      }
    }
    return failed;
  }
  // Even an I/O failure in one lane must not leave the other unobserved.
  const results = await Promise.allSettled([lane(), lane()]);
  const failures = results.flatMap(r => r.status === 'fulfilled' ? r.value : [r.reason]);
  assert(!failures.length, 'Verification failed in '+failures.join(', ')+' (see '+dir+')');
  return dir;
}

if (import.meta.main) {
  await verify(fileURLToPath(new URL('../', import.meta.url)), process.argv.slice(2));
}
