// Repository regression guard. Actual syntax and semantics remain the job of
// the two independent Rust readers, including the process-level refusal tests.
import assert from 'node:assert/strict';
import {lstatSync, readFileSync, readdirSync} from 'node:fs';
import {join, relative} from 'node:path';
import {fileURLToPath} from 'node:url';

const root=fileURLToPath(new URL('../',import.meta.url));
const decoder=new TextDecoder('utf-8',{fatal:true,ignoreBOM:true});

export function checkProductFile(path,bytes){
  if(/\.(json[l5]?|ndjson)$/i.test(path)){
    // Fixed development coordinator records. These are never Trame payloads.
    assert.match(path,/^implementation\/[a-z0-9-]+\/(?:checker\/)?(?:contributor-)?evidence\.json$/,'Legacy product payload: '+path);
  }else if(/\/Cargo\.(lock|toml)$/.test(path)){
    assert.doesNotMatch(decoder.decode(bytes),/json/i,'Legacy dependency: '+path);
  }else if(/\.[cm]?js$/i.test(path)){
    assert.doesNotMatch(decoder.decode(bytes),/\bJSON\s*\.\s*(parse|stringify)\b|\.json[l5]?\b|application\/json\b/i,
      'Legacy JavaScript transport: '+path);
  }else if(path.endsWith('.rs')){
    let source=decoder.decode(bytes);
    assert.doesNotMatch(source,/serde_json|json5?::|simd_json|application\/(?:[a-z0-9.+-]+\+)?json\b/i,'Legacy codec or media type: '+path);
    if(/^implementation\/(?:author|critic|alignment|synthesis|adversary)\/(?:examples|src|tests\/support)\//.test(path)){
      assert.doesNotMatch(source,/include_(?:bytes|str)!\(\s*"[^"]*02-um16\.md"/,
        'The complete machine chapter contains public answers. Grant the installed compact semantics instead: '+path);
    }
    // Historical rejection controls may read the frozen negative inputs.
    if(!/(?:\/tests\/|\/tests\.rs$)/.test(path)){
      if(path==='implementation/holdout/src/lib.rs'){
        source=source.replace(/registry\.deny_public\(include_bytes!\(\s*"\.\.\/\.\.\/\.\.\/design\/examples\/split\/objective\.json"\s*\)\);/,'');
      }
      assert.doesNotMatch(source,/\.json[l5]?\b/i,'Legacy runtime filename: '+path);
    }
  }else if(path.endsWith('.trc')){
    assert.match(decoder.decode(bytes),/^!1 /,'Missing compact record header: '+path);
  }else if(path.endsWith('.trame')){
    if(/^bootstrap\/(kernel|gpu|surface)\//.test(path) && /^![kga]2 /.test(decoder.decode(bytes)))return;
    if(/^bootstrap\/surface\/compute\//.test(path) && /^![cd]2 /.test(decoder.decode(bytes)))return;
    if(path==='bootstrap/surface/sample/README.trame' && /^!b2 /.test(decoder.decode(bytes)))return;
    assert.match(decoder.decode(bytes),/^!(?:u1\r?\n|[sw]1 )/,'Missing compact source header: '+path);
  }
}

export function checkProduct(ids){
  let count=0;
  function walk(dir){
    assert(lstatSync(dir).isDirectory(),dir);
    for(const entry of readdirSync(dir,{withFileTypes:true})){
      const path=join(dir,entry.name);
      if(entry.isDirectory()) walk(path);
      else {
        assert(entry.isFile(),path);
        checkProductFile(relative(root,path).replaceAll('\\','/'),readFileSync(path));
        ++count;
      }
    }
  }
  for(const area of ['examples','stdlib','bootstrap','benchmarks'])walk(join(root,area));
  if(ids===undefined)walk(join(root,'implementation'));
  else for(const id of new Set(ids)){
    assert.match(id,/^[a-z0-9-]+$/);
    walk(join(root,'implementation',id));
  }
  return count;
}

if(import.meta.main){
  assert.equal(process.argv.length,2,'Usage: node tools/check-compact.mjs');
  console.log('Compact product inventory passed for',checkProduct(),'files.');
}
