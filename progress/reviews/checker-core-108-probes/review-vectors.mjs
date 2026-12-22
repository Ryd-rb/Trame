import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {createHash} from 'node:crypto';
const h = p => createHash('sha256').update(readFileSync(p)).digest('hex');
const str = s => /^[A-Za-z_.$/@][A-Za-z0-9_.$/@:+-]*$/.test(s) ? s : "'" + [...s].map(c => ({'\\':'\\\\',"'":"\\'",'\n':'\\n','\r':'\\r','\t':'\\t'}[c] ?? ((c.codePointAt(0)<32 || c.codePointAt(0)===127) ? `\\u{${c.codePointAt(0).toString(16)}}` : c))).join('') + "'";
const val = v => v === null ? '~' : typeof v === 'string' ? str(v) : typeof v === 'number' ? String(v) : typeof v === 'boolean' ? (v ? '+' : '-') : Array.isArray(v) ? '[' + v.map(val).join(' ') + ']' : '(' + Object.keys(v).sort().map(k => str(k)+' '+val(v[k])).join(' ') + ')';
const pairs = [
 ['design/fixtures/isa.json','isa.trc'],
 ['design/fixtures/mutations.json','mutations.trc'],
 ['design/examples/split/contract.json','contract.trc'],
 ['design/examples/split/replay.json','replay.trc'],
 ['design/examples/exchange/independent.json','independent.trc'],
 ['design/examples/split/split.trame','program-rows.trc'],
];
for (const [source,local] of pairs) {
 let v=JSON.parse(readFileSync(source,'utf8'));
 if(local==='program-rows.trc') { delete v.format; delete v.profile; }
 const path='implementation/checker-core/testdata/'+local;
 assert.equal(readFileSync(path,'utf8'),'!1 '+val(v));
 console.log(`${source} ${h(source)} => ${local} ${h(path)} exact independent transcription comparison passed`);
}
const p=JSON.parse(readFileSync('design/examples/split/split.trame','utf8'));
assert.equal(readFileSync('implementation/checker-core/testdata/split.trame','utf8'),'!u1\n'+p.code.map(row=>row.join(' ')).join('\n')+'\n');
console.log('UM16 instruction-line transcription matches historical tuple data');
