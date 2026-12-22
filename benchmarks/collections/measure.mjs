// Run the previously built release executable. Keep stdout byte-exact on Windows.
import assert from 'node:assert/strict';
import {spawnSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {existsSync, readFileSync, writeFileSync} from 'node:fs';
import {fileURLToPath} from 'node:url';

assert.equal(process.argv.length,3,'Specify a fresh output .trc file');
const file=process.argv[2];
assert(file.endsWith('.trc')&&!existsSync(file),'Output must be a new .trc file');
const leaf='trame-collections-bench'+(process.platform==='win32'?'.exe':'');
const exe=fileURLToPath(new URL('../../.trame-build/collections-bench/release/'+leaf,import.meta.url));
const sha=createHash('sha256').update(readFileSync(exe)).digest('hex');
const r=spawnSync(exe,[],{windowsHide:true,timeout:300000,maxBuffer:4*1024*1024});
if(r.error) throw r.error;
assert.equal(r.status,0,r.stderr.toString('utf8'));
assert(r.stdout.subarray(0,4).equals(Buffer.from('!1 ('))&&r.stdout.includes(sha));
writeFileSync(file,r.stdout,{flag:'wx',flush:true});
