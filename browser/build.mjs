// Construct a single-file local fixture from a reviewed template and a Trame function.
// Preview only. There is no authority to deploy or certify a browser application.
import {readFileSync, writeFileSync} from "node:fs";
import assert from "node:assert/strict";
import {compile, parseProgram} from "./compiler.mjs";
const read=name=>readFileSync(new URL(name,import.meta.url));
const src=name=>read(name).toString("utf8").trimEnd();
const word=s=>typeof s==="string"&&/^[0-9A-F]{4}$/.test(s);
const label=s=>typeof s==="string"&&/^[A-Za-z][A-Za-z0-9 -]{0,22}$/.test(s);

export function render(settings=JSON.parse(src("colorfield.json"))){
  assert.deepEqual(Object.keys(settings).sort(),["format","initial","presets","source","title"]);
  assert.equal(settings.format,"trame.preview/rgb565-1");
  assert.equal(settings.source,"rgb565.trame");
  assert(label(settings.title)&&word(settings.initial));
  assert(Array.isArray(settings.presets)&&settings.presets.length===8);
  const keys=new Set(), names=new Set();
  for(const entry of settings.presets){
    assert(Array.isArray(entry)&&entry.length===2);
    const [name,value]=entry;
    assert(label(name)&&word(value)&&!keys.has(value)&&!names.has(name));
    keys.add(value);names.add(name);
  }
  const bytes=compile(parseProgram(read(settings.source)));
  const run=new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports.run;
  // A second arithmetic expression for the example's color law. No bitwise operators.
  for(let k=0;k<65536;k++){
    const r=Math.floor(k/2048),g=Math.floor(k/32)%64,b=k%32;
    const [x,y,z,t]=run(k);
    if(x!==r*8+Math.floor(r/4)||y!==g*4+Math.floor(g/16)||z!==b*8+Math.floor(b/4)||t!==16)
      throw Error("RGB565 disagreement at "+k);
  }
  const fields={TITLE:settings.title,DATA:JSON.stringify(settings),BYTES:Buffer.from(bytes).toString("base64"),
    ART:src("landscape.js"),HOST:src("host.js")};
  const page=src("shell.html.in").replace(/@@([A-Z]+)@@/g,(_,name)=>{
    assert(Object.hasOwn(fields,name));return fields[name];
  })+"\n";
  assert(!page.includes("@@"));
  return page;
}

if(import.meta.main){
  const [out,...extra]=process.argv.slice(2);
  assert(out&&!extra.length,"node browser/build.mjs NEWFILE.html");
  writeFileSync(out,render(),{flag:"wx"});
  console.log("Created a local demonstration page after all 65,536 RGB565 inputs passed.");
}
