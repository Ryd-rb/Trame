import {readFileSync as read,readdirSync as ls} from 'node:fs';
import {createHash} from 'node:crypto';
import assert from 'node:assert/strict';
function compact(s){
 if(s.startsWith('!u1\n'))return {format:'um.program/1',profile:'UM16',code:s.slice(4).trimEnd().split('\n').map(l=>l.trim().split(/[ \t]+/).map((w,i)=>i?Number(w):w))};
 let header=s.startsWith('!1 ')?'!1 ':s.slice(0,4); assert(['!1 ','!s1 ','!w1 '].includes(header));let i=header.length;
 const space=()=>{while(' \t\r\n'.includes(s[i])&&i<s.length)i++};
 function val(){space();let c=s[i++];
  if(c==='('||c==='['){let out=c==='('?{}:[],end=c==='('?')':']';space();while(s[i]!==end){let a=val();if(c==='('){assert.equal(typeof a,'string');assert(!Object.hasOwn(out,a));out[a]=val()}else out.push(a);space()}i++;return out}
  if(c==="'"){let out='';while(s[i]!=="'"){let ch=s[i++];if(ch==='\\'){ch=s[i++];if(ch==='u'){assert.equal(s[i++],'{');let j=s.indexOf('}',i);ch=String.fromCodePoint(parseInt(s.slice(i,j),16));i=j+1}else ch={n:'\n',r:'\r',t:'\t',"'":"'",'\\':'\\'}[ch]}out+=ch}i++;return out}
  let start=i-1;while(i<s.length&&!/[\s)\]]/.test(s[i]))i++;let t=s.slice(start,i);return t==='+'?true:t==='-'?false:t==='~'?null:/^[0-9]+$/.test(t)?Number(t):t;
 }
 let out=val();space();assert.equal(i,s.length);if(header==='!s1 ')Object.assign(out,{format:'trame.systems/1',profile:'UM-S'});if(header==='!w1 ')Object.assign(out,{format:'trame.web-app/1',profile:'web-app/1'});return out;
}
const dir='implementation/wire/vectors',files=ls(dir),roles=new Map(files.map(f=>[f.replace(/\.[^.]+$/,''),`${dir}/${f}`]));for(const r of ['source','preopt','postopt','target'])roles.set(r,roles.get('split'));
function rebind(v){if(Array.isArray(v))return v.map(rebind);if(v&&typeof v==='object'){if(Object.keys(v).sort().join(',')==='bytes,name,sha256'&&roles.has(v.name)){const b=read(roles.get(v.name));return {name:v.name,bytes:b.length,sha256:createHash('sha256').update(b).digest('hex')}}return Object.fromEntries(Object.entries(v).map(([k,x])=>[k,rebind(x)]))}return v==='examples/split/program.json'?'examples/split.trame':v}
const sources=new Map();for(const n of ['objective','contract','expected','replay'])sources.set(n,`design/examples/split/${n}.json`);sources.set('split','design/examples/split/split.trame');sources.set('put','design/examples/systems/put.trame');for(const n of ['isa','mutations'])sources.set(n,`design/fixtures/${n}.json`);for(const f of ls('design/examples/exchange').filter(f=>f.endsWith('.json')))if(!sources.has(f.slice(0,-5)))sources.set(f.slice(0,-5),`design/examples/exchange/${f}`);
for(const f of files){let n=f.replace(/\.[^.]+$/,'');assert.deepEqual(compact(read(`${dir}/${f}`,'utf8')),rebind(JSON.parse(read(sources.get(n),'utf8'))),f);console.log(`equivalent with exact reference rebinding: ${f}`)}
assert.deepEqual(compact(read('implementation/wire/um1.schema.trc','utf8')),JSON.parse(read('design/interfaces/um1.schema.json','utf8')));console.log('schema: exact structural equivalence');

