// Regression oracle for chapter 12 micro-derivations. The goal list is fixed public
// test data. Never take production goals, transition graphs or rules from a prover.
import {readFileSync} from 'node:fs';
import assert from 'node:assert/strict';
const fixture=JSON.parse(readFileSync(new URL('../fixtures/proof.json',import.meta.url)));
assert.equal(fixture.format,'trame.proof-fixtures/1');
const requireThat=(p,msg)=>{if(!p)throw Error(msg)};
const vec=(x,n)=>Array.isArray(x)&&(n===undefined||x.length===n);
const same=(x,y)=>JSON.stringify(x)===JSON.stringify(y);
const index=(x,n)=>Number.isSafeInteger(x)&&x>=0&&x<n;
const nat=s=>{
  requireThat(typeof s==='string'&&/^(0|[1-9][0-9]*)$/.test(s),'natural');
  return BigInt(s);
};
function sort(t,d) {
  if(typeof t==='boolean')return 'Bool';
  requireThat(vec(t),'shape');
  const [op,x,y]=t;
  requireThat(t.length===(['lt','le','all'].includes(op)?3:2),'arity');
  switch(op) {
    case 'v':requireThat(index(x,d.length),'index');return d.at(-1-x);
    case 'z':requireThat(typeof x==='string'&&/^(0|-?[1-9][0-9]*)$/.test(x),'integer');return 'Int';
    case 'n':nat(x);return 'Nat';
    case 'succ':case 'toZ':
      requireThat(sort(x,d)==='Nat','type');return op==='succ'?'Nat':'Int';
    case 'lt':case 'le':
      requireThat(sort(x,d)==='Int'&&sort(y,d)==='Int','type');return 'Bool';
    case 'all':
      requireThat(x==='Nat'&&sort(y,d.concat(x))==='Bool','type');return 'Bool';
    default:throw Error('unsupported term');
  }
}
function sequent(q) {
  requireThat(vec(q,3),'sequent');
  const [d,h,b]=q;
  requireThat(vec(d)&&d.every(s=>['Int','Nat'].includes(s))&&vec(h),'context');
  for(const formula of [...h,b])requireThat(sort(formula,d)==='Bool','type');
}
// This miniature supports one all-Nat binder at the root of ind only.
function inst(t,replacement) {
  if(!Array.isArray(t))return t;
  const [op,...rest]=t;
  requireThat(op!=='all','unsupported nested binder');
  if(op==='v'){requireThat(rest[0]===0,'index');return replacement}
  return [op,...rest.map(p=>inst(p,replacement))];
}
// One coefficient per variable and a final constant. Sort checking occurs first.
function affine([op,x],d) {
  const a=Array(d.length+1).fill(0n);
  if(op==='v')a[x]=1n;
  else if(op==='z'||op==='n')a[d.length]=BigInt(x);
  else if(op==='toZ'||op==='succ'){
    const b=affine(x,d);
    if(op==='succ')b[d.length]++;
    return b;
  }else throw Error('unsupported arithmetic');
  return a;
}
function nonnegative(f,d){
  requireThat(vec(f,3)&&['le','lt'].includes(f[0]),'comparison');
  const x=affine(f[1],d),y=affine(f[2],d);
  if(f[0]==='lt')y[d.length]--;
  return y.map((v,i)=>v-x[i]);
}
function replay({nodes,roots},goals) {
  requireThat(vec(nodes)&&vec(roots)&&roots.length===goals.length,'goals');
  const proven=[];
  for(const node of nodes) {
    requireThat(vec(node,4),'node');
    const [rule,refs,args,q]=node;
    sequent(q);
    const [d,h,b]=q;
    requireThat(vec(refs)&&refs.every(i=>index(i,proven.length))&&vec(args),'reference');
    const premises=refs.map(i=>proven[i]);
    switch(rule) {
      case 'hyp':
        requireThat(!refs.length&&args.length===1&&index(args[0],h.length),'index');
        requireThat(same(h[args[0]],b),'hypothesis');
        break;
      case 'eval':
        requireThat(!refs.length&&!args.length&&!d.length&&!h.length,'evaluation context');
        requireThat(nonnegative(b,d)[0]>=0n,'evaluation');
        break;
      case 'lin': {
        requireThat(args.length===refs.length+1,'arity');
        const coeff=args.map(nat), sum=Array(d.length+1).fill(0n);
        sum[d.length]=coeff.at(-1);
        for(const [i,[pd,ph,pb]] of premises.entries()) {
          requireThat(same(pd,d)&&same(ph,h),'context');
          nonnegative(pb,d).forEach((v,j)=>sum[j]+=coeff[i]*v);
        }
        if(b===false)requireThat(sum.at(-1)<0n&&sum.slice(0,-1).every(v=>v===0n),'combination');
        else requireThat(nonnegative(b,d).every((v,i)=>v===sum[i]),'combination');
        break;
      }
      case 'ind': {
        requireThat(!d.length&&!h.length&&!args.length&&refs.length===2&&b[0]==='all'&&b[1]==='Nat','induction');
        const p=b[2];
        requireThat(same(premises[0],[[],[],inst(p,['n','0'])]),'induction');
        requireThat(same(premises[1],[['Nat'],[p],inst(p,['succ',['v',0]])]),'induction');
        break;
      }
      default:throw Error('unsupported rule');
    }
    proven.push(q);
  }
  for(const [i,root] of roots.entries()){
    requireThat(vec(root,2)&&root[0]===goals[i][0]&&index(root[1],nodes.length)&&same(proven[root[1]],goals[i][1]),'goal');
  }
  const used=new Set(roots.map(r=>r[1]));
  for(let i=nodes.length-1;i>=0;i--){
    requireThat(used.has(i),'orphan');
    for(const j of nodes[i][1])used.add(j);
  }
}
replay(fixture.body,fixture.goals);
for(const [name,path,value,reason] of fixture.invalid) {
  const candidate=structuredClone(fixture.body);
  const parent=path.slice(0,-1).reduce((obj,k)=>obj[k],candidate);
  assert(Object.hasOwn(parent,path.at(-1)),name);
  parent[path.at(-1)]=value;
  assert.throws(()=>replay(candidate,fixture.goals),new RegExp(reason),name);
}

// Finite product examples use dense state numbers, start state 0, no terminal
// states and explicit fair EDGE sets. All paths are possible environment choices.
function classify({edges,fair,accept}) {
  const n=1+Math.max(0,...edges.flat());
  const states=Array.from({length:n},(_,i)=>i);
  assert(edges.every(e=>vec(e,2)&&e.every(s=>index(s,n))));
  assert(fair.every(set=>set.every(e=>index(e,edges.length))));
  assert(accept.every(s=>index(s,n)));
  const reach=states.map(i=>states.map(j=>i===j));
  for(const [i,j] of edges)reach[i][j]=true;
  for(const m of states)for(const i of states)for(const j of states)
    if(reach[i][m]&&reach[m][j])reach[i][j]=true;
  const active=states.filter(i=>reach[0][i]);
  if(active.some(i=>!edges.some(([src])=>src===i)))return 'deadlock';
  const fairCycle=active.filter(i=>{
    const inside=([u,v])=>reach[i][u]&&reach[v][i];
    return edges.some(inside)&&fair.every(group=>group.some(e=>inside(edges[e])));
  });
  if(active.some(s=>!fairCycle.some(i=>reach[s][i])))return 'vacuous';
  return fairCycle.some(i=>accept.includes(i))?'violation':'closed';
}
for(const product of fixture.products)assert.equal(classify(product),product.expect,product.name);
console.log('Proof fixtures:',fixture.goals.length,'roots,',fixture.invalid.length,'invalid variants and',fixture.products.length,'finite fairness products passed.');
