// Create only the two standalone Cargo manifests and their matching lockfiles.
// The agent supplies the actual module, contracts, tests, workloads and notes.
import assert from 'node:assert/strict';
import { lstatSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

const [id, mode, ...extra] = process.argv.slice(2);
assert(id && /^[a-z][a-z_]{0,40}$/.test(id) && !/^(?:con|prn|aux|nul)$/.test(id) &&
  !extra.length && (mode === undefined || mode === '--check'),
  'node tools/start-collection.mjs module_name [--check]');
const lib = fileURLToPath(new URL('../stdlib/', import.meta.url));
const dest = join(lib, id);
const folder = p => assert(lstatSync(p).isDirectory(), 'Expected a plain directory ' + p);
const file = p => {
  assert(lstatSync(p).isFile(), 'Expected a plain file ' + p);
  return readFileSync(p, 'utf8');
};
folder(lib);
const manifests = [];
for (const part of ['checks','lab']) {
  const src = join(lib,'avl',part);
  folder(src);
  for (const leaf of ['Cargo.toml','Cargo.lock']) {
    const template = file(join(src,leaf));
    assert.equal(template.split('trame-avl-checks').length,part==='lab'?3:2);
    manifests.push([join(dest,part,leaf),template.replaceAll('trame-avl-checks','trame-'+id+'-checks')]);
  }
}
if (!mode) {
  mkdirSync(dest);
  for (const part of ['checks','lab','checks/src']) mkdirSync(join(dest,part));
  for (const [path, content] of manifests) writeFileSync(path,content,{flag:'wx'});
} else {
  for (const part of ['','checks','lab','checks/src']) folder(join(dest,part));
  for (const [path, content] of manifests) assert.equal(file(path),content,'Unexpected manifest '+path);
  for (const path of ['README.md','CHECKS.md','checks/src/lib.rs','benchmark.rs']) {
    assert(file(join(dest,path)).trim().length>0,'Missing '+path);
  }
  assert(file(join(dest,id+'.trame')).startsWith('!s1 '),'Expected compact UM-S');
}
console.log(mode?'Checked collection file layout':'Created collection manifests',id);
