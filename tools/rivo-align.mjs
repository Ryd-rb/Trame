// Test-only pretty-printer for the closed scalar seed. It may add whitespace,
// never rewrite tokens or provide machine encodings or branch destinations.
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {parse} from '../progress/provisional/wasm/module-02/work/tests/compact.mjs';

const symbols='ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz';
const nibbles='PABCDEFGHIJKLMNO';
function local(n){
  assert(Number.isInteger(n)&&n>=0&&n<240);
  return nibbles[(n+3)%16]+nibbles[Math.floor((n+3)/16)];
}
const spec=new Map();
const add=(op,result,...args)=>spec.set(op,[result,...args]);
for(const op of 'addw subw mulw div rem and or xor'.split(' '))add(op,'u128','u128','u128');
for(const op of ['eq','lt','le'])add(op,'bool','u128','u128');
for(const op of ['shl','lsr'])add(op,'u128','u128','u8');
for(const t of ['u8','i128','u32','u16'])add('cast '+t,t,'u128');
add('cast u128','u128','u32');
add('off','ptr','ptr','i128');
for(const t of ['u128','u32'])add('load '+t,t,'ptr');
for(const t of ['u128','u32','u16'])add('store '+t,null,'ptr',t);
const allowed=new Set(['u128','bool','u8','i128','u32','u16','ptr']);
function pad(s,k){
  assert(s.length<=k);
  return s.padEnd(k);
}
const line=(s,k)=>pad(s,k-1)+'\n';
const squeeze=s=>s.trim().replace(/\s+/g,' ').replaceAll('[ ','[').replaceAll(' ]',']');
function fields([label,args],i){
  assert(Array.isArray(args)&&args.length<=15);
  assert.equal(label,nibbles[args.length]+symbols[i]);
  return '['+label+' ['+args.map((pair,j)=>{
    assert.deepEqual(pair,[local(j),pair[1]]);
    assert(allowed.has(pair[1]));
    return '['+pair.join(' ')+']';
  }).join(' ')+'] [';
}

export function aligned(text){
  assert(text.length<128*1024&&text.startsWith('!s1 ')&&!/[^\x20-\x7e\n\r\t]/.test(text));
  const module=parse('!1 '+text.slice(4));
  const [fn]=module.decls;
  const blocks=fn[5];
  assert.deepEqual(fn.slice(0,5),['fn','f',['ptr','ptr'],[],'spec']);
  assert(Array.isArray(blocks)&&blocks.length>=1&&blocks.length<=symbols.length);
  const headers=blocks.map(fields);
  assert.deepEqual(blocks[0][1],[['CP','ptr'],['DP','ptr']]);
  const last=blocks.at(-1)[2];
  assert(last.length>=6&&['store u128','store u16'].includes(last.at(-1)[2].join(' ')));
  const out=[line('!s1 (name A entry f decls [[fn f [ptr ptr] [] spec ['+headers[0],96)];
  let sites=0;
  function site(tag){
    assert(sites<600);
    const i=sites++;
    return tag+symbols[Math.floor(i/52)]+symbols[i%52];
  }
  for(const [i,[,params,steps,end]] of blocks.entries()){
    const bound=new Map(params);
    const get=(name,t)=>{
      assert(allowed.has(t));
      assert.equal(bound.get(name),t);
      return name;
    };
    function edge([label,args]){
      const target=blocks.find(b=>b[0]===label);
      assert(target&&args.length===target[1].length);
      const values=args.map((v,j)=>get(v,target[1][j][1]));
      return pad(label+' [',16)+pad(values.join('  ')+']]',64);
    }
    for(const [id,dest,op,args] of steps){
      const name=op.join(' ');
      assert(spec.has(name),name);
      const [result,input,right]=spec.get(name);
      assert.equal(args.length,right?2:1);
      const imm=Array.isArray(args[1]);
      const next=local(bound.size);
      const label=site(imm?'c':right?'b':'a');
      assert.equal(id,result?label:label+'___'+next);
      assert.deepEqual(dest,result?[[next,result]]:[]);
      const lhs=get(args[0],input);
      const def=result?' [['+next+' '+result+']':' [';
      const row=pad(' ['+id+def,16)+pad('] ['+name+']',15)+'[';
      if(imm){
        const [type,n]=args[1];
        assert.equal(type,right);
        assert.equal(typeof n,'string');
        assert.match(n,/^(0|[1-9][0-9]{0,38})$/);
        const bits=Number(type.slice(1))-(type==='i128'?1:0);
        assert(BigInt(n)<1n<<BigInt(bits));
        const digits=("'"+n).padStart(1+16*Math.ceil(n.length/16));
        out.push(line(row+pad(lhs+'  ['+type,15)+digits+"']]]",112));
      }else{
        out.push(line(row+lhs+(right?'  '+get(args[1],right):'')+']]',112));
      }
      if(result)bound.set(next,result);
    }
    const prev=out.pop();
    assert(prev.endsWith(' \n'));
    out.push(prev.slice(0,-2)+']\n');
    const [id,kind,a,b,c]=end;
    if(i===blocks.length-1){
      assert.deepEqual(end,[site('h'),'ret',[]]);
      out.push(line(' ['+id+' ret []]]]]])',112));
    }else{
      let control;
      if(kind==='go'){
        assert.equal(id,site('g'));
        control=pad(' ['+id+' go [',48)+edge(a);
      }else{
        assert.equal(kind,'if');
        assert.equal(id,site('f'));
        control=pad(pad(' ['+id+' if ',32)+get(a,'bool')+' [',48)+edge(b)+pad(' [',16)+edge(c);
      }
      out.push(line(pad(control+']]',240)+headers[i+1],448));
    }
  }
  const aligned=out.join('');
  assert.equal(squeeze(aligned),squeeze(text),'token or declaration mismatch');
  return Buffer.from(aligned);
}

export function bundle(src){
  const digest=createHash('sha256').update(src).digest('hex');
  const manifest=Buffer.from(line("!1 (format rivo.systems/1 main A modules [[A a.trame '"+
    digest+"']] signatures [[spec [ptr ptr] []]])",176));
  const frame=Buffer.concat([manifest,src].flatMap(b=>{
    const len=Buffer.alloc(8);
    len.writeBigUInt64LE(BigInt(b.length));
    return [len,b];
  }));
  return {manifest,src,frame};
}
