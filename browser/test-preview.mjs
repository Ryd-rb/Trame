import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {runInNewContext} from 'node:vm';
import {preview} from './preview.mjs';

const source = readFileSync(new URL('../design/examples/split/split.trame', import.meta.url));
const html = preview(source);
assert.doesNotMatch(html, /\b(src|href)\s*=|https?:|innerHTML|fetch\(/i);
assert.equal(html.match(/<script>/g)?.length, 1);
const script = html.match(/<script>([\s\S]*?)<\/script>/)[1];

// Exercise the exact inline script with a small DOM double and the actual
// Wasm engine. This cannot establish visual rendering or browser conformance.
function launch({unsupported = false, trap = false} = {}) {
  const calls = [];
  const elements = {};
  for (const [, id] of html.matchAll(/\bid="([^"]+)"/g)) {
    assert(!Object.hasOwn(elements,id));
    elements[id] = {
      disabled:true, children:[], attrs:{},
      append(item) { this.children.push(item); },
      setAttribute(key, value) { this.attrs[key] = value; },
      addEventListener(key, callback) { this[key] = callback; },
    };
  }
  elements.k.value = html.match(/id="k"[^>]*value="(\d+)"/)[1];
  const document = {getElementById:id=>elements[id], createElement:()=>({})};
  const engine = {
    Module:WebAssembly.Module,
    Instance:class {
      constructor(module) {
        const run = new WebAssembly.Instance(module).exports.run;
        this.exports = {run(k) {
          calls.push(k);
          if (trap) throw new Error('forced host failure');
          return run(k);
        }};
      }
    },
  };
  runInNewContext(script, {document, atob, WebAssembly:unsupported ? undefined : engine}, {timeout:3000});
  return {elements, calls};
}

const {elements:e, calls} = launch();
const read = () => [e.out0, e.out1, e.out2, e.ticks].map(el => el.textContent);
assert.deepEqual(calls, [2048]);
assert.deepEqual(read(), ['0','2048','0','6']);
assert.equal(e.hex1.textContent, '0x0800');
assert.equal(e.bits1.children.length, 16);
assert.equal(e.bits1.children[4].className, 'on');
for (const value of ['0','2048','2049','65535']) {
  const button = e['k'+value];
  assert.equal(button.disabled,false);
  button.click();
  assert.equal(e.k.value, value);
  assert.equal(e.slider.value, value);
  assert.equal(calls.at(-1), Number(value));
  assert.equal(button.attrs['aria-pressed'], 'true');
  assert.deepEqual(read(), +value <= 2048 ? ['0',value,String(2048-value),'6'] : ['1','0','0','5']);
}
const count = calls.length;
for (const value of ['', ' ', ' 8', '-1', '+2', '02', '65536', '1e3', '1.0', '0x10', '42\n', '4294967296', '<img>']) {
  e.k.value = value;
  e.k.input();
  assert.equal(calls.length, count, 'invalid input reached Wasm');
  assert.equal(e.k.attrs['aria-invalid'], 'true');
  assert.match(e.error.textContent, /65535/);
  assert.deepEqual(read(), ['—','—','—','—']);
}
e.slider.value = '7';
e.slider.input();
assert.equal(e.k.value,'7');
assert.equal(e.error.textContent, '');
assert.deepEqual(read(), ['0','7','2041','6']);
e.k.value = '42';
e.k.input();
assert.equal(e.slider.value,'42');
assert.deepEqual(read(), ['0','42','2006','6']);
for (const failure of [{unsupported:true}, {trap:true}]) {
  const {elements} = launch(failure);
  assert.equal(elements.k.disabled, true);
  assert.equal(elements.ticks.textContent, '—');
  assert.match(elements.error.textContent, /could not run/);
}
assert.throws(() => preview(Buffer.from('{}')));
const dead = {...JSON.parse(source),code:[['br0',1,1],['ret',0,0,0]]};
assert.throws(() => preview(Buffer.from(JSON.stringify(dead))), /coverage.dead/);
console.log('UM16 preview passed inline Wasm, presets, input rejection, recovery and host failure controls.');
