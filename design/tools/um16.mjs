// Fixture oracle only. Production synthesis and verification need separate evaluators.
import assert from 'node:assert/strict';
const names = [null, 'const', 'mov', 'addw', 'subw', 'ule', 'eq', 'and', 'xor',
  'or','shr','shl','mulw','ult',null,null,'br0','jmp','ret'];
const reg = v => assert(Number.isInteger(v) && 0 <= v && v < 16, 'register or shift');
const u16 = v => assert(Number.isInteger(v) && 0 <= v && v <= 65535, 'u16');
export function decode(raw) {
  assert(Buffer.isBuffer(raw) && raw.length>=8,'short header');
  assert.equal(raw.subarray(0,6).toString('hex'),'554d31360100','header');
  const n=raw.readUInt16LE(6), code=[];
  assert(n>=1 && n<=64 && raw.length === 8+4*n,'length');
  for(let i=0;i<n;i++) {
    const [op,a,b,c] = raw.subarray(8+i*4,12+i*4);
    const name=names[op], w=b+256*c;
    assert(name,'unknown opcode');
    if(op!==17 && op!==18) assert(i+1<n,'fallthrough');
    if(op===16 || op===17) assert(i<w && w<n,'target');
    if(op===17) { assert.equal(a,0,'reserved A'); code.push([name,w]); continue; }
    reg(a);
    if(op===1 || op===16) { code.push([name,a,w]); continue; }
    reg(b);
    if(op===2) { assert.equal(c,0,'reserved C'); code.push([name,a,b]); continue; }
    reg(c);
    code.push([name,a,b,c]);
  }
  return code;
}
export function encode(code) {
  assert(Array.isArray(code) && code.length>=1 && code.length<=64);
  const bytes=Buffer.from([85,77,49,54,1,0,code.length,0]);
  const words=code.map(([mn,a,b,c])=>{
    const op=names.indexOf(mn);
    assert(op>0 && mn);
    if(op===17) { b=a; a=0; }
    if(op===1 || op===16 || op===17) { u16(b); c=b>>>8; b=b&255; }
    if(op===2) c=0;
    for(const x of [a,b,c]) assert(Number.isInteger(x)&&0<=x&&x<=255);
    return Buffer.from([op,a,b,c]);
  });
  const image=Buffer.concat([bytes,...words]);
  assert.deepEqual(decode(image),code);
  return image;
}
export function run(code,k) {
  u16(k);
  const r=new Uint16Array(16), path=[], branches=[];
  r[0]=k;
  let pc=0;
  while(path.length<64) {
    const [op,a,b,c]=code[pc];
    path.push(pc);
    switch(op) {
      case 'const': r[a]=b; break;
      case 'mov': r[a]=r[b]; break;
      case 'addw': r[a]=r[b]+r[c]; break;
      case 'subw': r[a]=r[b]-r[c]; break;
      case 'mulw': r[a]=r[b]*r[c]; break;
      case 'ule': r[a]=Number(r[b]<=r[c]); break;
      case 'ult': r[a]=Number(r[b]<r[c]); break;
      case 'eq': r[a]=Number(r[b]===r[c]); break;
      case 'and': r[a]=r[b]&r[c]; break;
      case 'or': r[a]=r[b]|r[c]; break;
      case 'xor': r[a]=r[b]^r[c]; break;
      case 'shr': r[a]=r[b]>>>c; break;
      case 'shl': r[a]=r[b]<<c; break;
      case 'br0': branches.push([pc,r[a]===0?'zero':'nonzero']); pc=r[a]===0?b:pc+1; continue;
      case 'jmp': pc=a; continue;
      case 'ret': return {result:[r[a],r[b],r[c]],ticks:path.length,path,branches};
      default: throw new Error('unknown instruction');
    }
    pc++;
  }
  throw new Error('no return');
}
export function evaluate(contract,k) {
  u16(k);
  function ev(e) {
    if(e==='k') return BigInt(k);
    if(Number.isInteger(e)) {u16(e); return BigInt(e);}
    const [op,x,y,z]=e;
    if(op==='if') return ev(x)?ev(y):ev(z);
    const a=ev(x),b=ev(y);
    switch(op){
      case 'add': return a+b;
      case 'sub': return a-b;
      case 'mul': return a*b;
      case 'eq': return a===b;
      case 'lt': return a<b;
      case 'le': return a<=b;
      default: throw new Error('unknown contract primitive');
    }
  }
  return contract.outputs.map(e=>{ const x=ev(e); assert(typeof x==='bigint' && x>=0n && x<=65535n); return Number(x); });
}
