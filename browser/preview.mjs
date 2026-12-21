// Standalone example page for a UM16 function. The only program-dependent
// text inserted into HTML is base64 for the compiler's WebAssembly bytes.
import assert from 'node:assert/strict';
import {readFileSync, writeFileSync} from 'node:fs';
import {compile, parseProgram} from './compiler.mjs';

export function preview(sourceBytes) {
  const module = compile(parseProgram(sourceBytes));
  const encoded = Buffer.from(module).toString('base64');
  return String.raw`<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Function preview · Trame</title>
<style>
*{box-sizing:border-box}
:root{color-scheme:light;--text:#171922;--dim:#5b606d;--rule:#dedfe4;--blue:#354cdd;--mono:ui-monospace,"SFMono-Regular",Consolas,monospace}
body{margin:auto;width:min(910px,90vw);background:#f8f8f6;color:var(--text);font:15px/1.45 Inter,"Segoe UI",Arial,sans-serif}
header,footer,.row,.brand{display:flex;align-items:center;justify-content:space-between}
header{height:92px;border-bottom:1px solid var(--rule)}
.brand{gap:9px;font-size:23px;letter-spacing:-.95px;font-weight:680}
svg{fill:currentColor;width:32px}
h1{font-size:18px;font-weight:500;letter-spacing:-.55px;color:var(--dim);margin:0 0 0 9px;border-left:1px solid #cacbd1;padding-left:19px}
main{display:grid;grid-template-columns:1fr 1fr;gap:clamp(28px,6vw,80px);margin:clamp(38px,9vh,112px) 0}
section{min-width:0}
h2{font-size:clamp(24px,2.4vw,32px);line-height:1.16;font-weight:600;letter-spacing:-1px;margin:0}
small,.help,footer{font-size:13px;color:var(--dim)}
header small,.bounds,output,input,button,.hex{font-family:var(--mono)}
.field{padding:18px 19px;margin:26px 0 18px;border:1px solid #ccced7;background:white;border-radius:14px;gap:12px}
.field:focus-within{outline:2px solid var(--blue);outline-offset:2px}
.field label{font:500 24px var(--mono);color:var(--dim)}
#k{width:100%;min-width:0;text-align:right;font-size:clamp(31px,4vw,42px);border:0;outline:none;background:none;color:var(--text)}
#k[aria-invalid=true]{color:#a52a30}
#slider{margin:0;display:block;width:100%;height:30px;accent-color:var(--blue);cursor:pointer}
.bounds,.hex{color:var(--dim);font-size:13px}
.presets{display:grid;grid-template-columns:repeat(4,1fr);gap:8px;margin:25px 0 12px}
button{cursor:pointer;background:white;color:var(--text);border:1px solid #d6d7dc;font-size:14px;border-radius:9px;padding:12px 0}
button:hover{background:#e8e9ed}
button[aria-pressed=true]{color:white;background:#20212a;border-color:#20212a}
button:focus-visible,#slider:focus-visible{outline:3px solid var(--blue);outline-offset:3px}
.help{margin:0}
.result{border-top:1px solid var(--rule);margin-top:20px;padding-top:18px}
.result label{font-weight:550;display:flex;align-items:center;gap:9px}
.result label::before{content:"";width:10px;height:10px;border-radius:50%;background:var(--ink)}
.result output{font-size:25px;font-weight:550}
.bits{display:grid;grid-template-columns:repeat(16,1fr);gap:3px;flex:1}
.bits i{height:14px;border-radius:3px;background:#dfe0e5}
.bits i:nth-child(4n):not(:last-child){margin-right:4px}
.bits i.on{background:var(--ink)}
.word{margin-top:8px;gap:14px}
footer{padding:20px 0 30px;border-top:1px solid var(--rule);gap:12px;flex-wrap:wrap}
#error{color:#973028}
#ticks{font-size:16px;font-weight:600;color:var(--text)}
@media(max-width:730px){body{width:min(92vw,460px)}header{height:74px}.brand{font-size:20px;gap:6px}.brand svg{width:26px}h1{font-size:16px;padding-left:11px;margin-left:5px}main{grid-template-columns:100%;gap:38px;margin:28px 0}.field{margin:18px 0 10px;padding:12px}.presets{margin:13px 0 10px;gap:5px}.result{margin-top:14px;padding-top:12px}.result output{font-size:22px}}
@media(max-width:365px){header small{display:none}button{font-size:13px}}
</style>
</head>
<body>
<header>
<div class="brand"><svg viewBox="0 0 34 32" aria-hidden="true"><path d="M1 4h31l-4 7H1zM7 14h18l-4 7H7zm6 10h7l-4 7h-3z"/></svg>Trame<h1>Function preview</h1></div>
<small>UM16</small>
</header>
<main>
<section aria-labelledby="input-title">
<h2 id="input-title">Input word</h2>
<div class="row field"><label for="k">k</label><input id="k" type="text" inputmode="numeric" value="2048" aria-describedby="hint error" autocomplete="off" spellcheck="false" disabled></div>
<input id="slider" type="range" min="0" max="65535" step="1" value="2048" aria-label="Input word k" disabled>
<div class="row bounds"><span>0</span><span>65535</span></div>
<div class="presets" role="group" aria-label="Try a value">
<button id="k0" disabled>0</button>
<button id="k2048" disabled>2048</button>
<button id="k2049" disabled>2049</button>
<button id="k65535" disabled>65535</button>
</div>
<p id="hint" class="help">Type a decimal value, drag the slider or try a preset.</p>
<p id="error" role="alert">Open this file with JavaScript and WebAssembly enabled.</p>
</section>
<section aria-labelledby="results-title" aria-live="polite" aria-atomic="true">
<div class="row"><h2 id="results-title">Return values</h2><small><output id="ticks" aria-label="Logical ticks">—</output> logical ticks</small></div>
${['#354cdd','#0c8363','#bd4a32'].map((color, i) => `<div class="result" style="--ink:${color}">
<div class="row"><label for="out${i}">Output ${i+1}</label><output id="out${i}">—</output></div>
<div class="row word"><div class="bits" aria-hidden="true" id="bits${i}"></div><span class="hex" id="hex${i}">0x----</span></div>
</div>`).join('\n')}
</section>
</main>
<footer><span>Local WebAssembly preview</span><span>Example only · No release certificate</span></footer>
<script>
"use strict";
const element = id => document.getElementById(id);
const k = element("k"), slider = element("slider"), error = element("error");
const presets = ["0","2048","2049","65535"];
const controls = [k,slider,...presets.map(value => element("k"+value))];
const bits = [0,1,2].map(i => Array.from({length:16}, () => {
  const bar = document.createElement("i");
  element("bits"+i).append(bar);
  return bar;
}));
function display(words) {
  for (let i=0; i<3; i++) {
    element("out"+i).textContent = words ? String(words[i]) : "—";
    element("hex"+i).textContent = words ? "0x"+words[i].toString(16).padStart(4,"0").toUpperCase() : "0x----";
    bits[i].forEach((bar, j) => { bar.className = words && (words[i] & (1 << (15-j))) ? "on" : ""; });
  }
  element("ticks").textContent = words ? String(words[3]) : "—";
}
function fail() {
  display(null);
  for (const control of controls) control.disabled = true;
  error.textContent = "The embedded WebAssembly program could not run. Open the original file in a compatible browser.";
}
try {
  const bytes = Uint8Array.from(atob("${encoded}"), c => c.charCodeAt(0));
  const run = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports.run;
  function update(raw) {
    k.value = raw;
    for (const value of presets) element("k"+value).setAttribute("aria-pressed", String(value === raw));
    if (!/^(0|[1-9][0-9]{0,4})$/.test(raw) || Number(raw) > 65535) {
      display(null);
      k.setAttribute("aria-invalid","true");
      error.textContent = "Enter a whole number from 0 to 65535 without leading zeros.";
      return;
    }
    k.setAttribute("aria-invalid","false");
    error.textContent = "";
    slider.value = raw;
    try { display(run(Number(raw))); }
    catch { fail(); }
  }
  k.addEventListener("input", () => update(k.value));
  slider.addEventListener("input", () => update(slider.value));
  for (const value of presets) element("k"+value).addEventListener("click", () => update(value));
  for (const control of controls) control.disabled = false;
  update(k.value);
} catch { fail(); }
</script>
</body>
</html>
`;
}

if (import.meta.main) {
  const [input, output, ...extra] = process.argv.slice(2);
  assert(input && output && !extra.length, 'node browser/preview.mjs SOURCE.trame NEWFILE.html');
  const html = preview(readFileSync(input));
  writeFileSync(output, html, {flag:'wx'});
  console.log('Wrote a standalone UM16 preview. Open the HTML file locally. No release certificate.');
}
