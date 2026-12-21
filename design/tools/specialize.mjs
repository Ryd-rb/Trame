// Trame design experiment. All executable images remain private to this process.
// A guard is a host-side simulation. This tool cannot issue release certificates.
import assert from 'node:assert/strict';
import { readFileSync, statSync } from 'node:fs';
import { resolve } from 'node:path';
import { decode, encode, run } from './um16.mjs';
import { analyze } from './prune.mjs';
const help = [
  'node tools/specialize.mjs [--mode observe|batch|guarded]',
  '  (--arg K [--arg K ...] | --sqlite FILE [--table NAME] [--column NAME])',
  '  [--image FILE.um16] [--probe K]',
  'The default image is the public split example. --probe requires guarded mode.',
  'SQLite reads an ordinary table build_inputs, column k, unless overridden.',
  'Every mode is local. No executable or source change is published.'
].join('\n');

function requireThat(ok,msg) { if(!ok) throw new Error(msg); }
function u16(t) {
  requireThat(/^(0|[1-9][0-9]{0,4})$/.test(t) && Number(t)<=65535,'expected decimal 0..65535 without signs or leading zeroes');
  return Number(t);
}
function options(argv) {
  const opts={args:[]}, seen=new Set();
  for(let i=0;i<argv.length;i+=2){
    const flag=argv[i], v=argv[i+1];
    requireThat(['--mode','--arg','--sqlite','--table','--column','--image','--probe'].includes(flag),'unknown option');
    requireThat(v!==undefined && v!=='' && !v.startsWith('--'),'missing option value');
    requireThat(!seen.has(flag)||flag==='--arg','duplicate option');
    seen.add(flag);
    if(flag==='--arg')opts.args.push(u16(v));
    else opts[flag.slice(2)]=flag==='--probe'?u16(v):v;
  }
  opts.mode??='observe';
  requireThat(['observe','batch','guarded'].includes(opts.mode),'bad mode');
  requireThat(opts.probe===undefined||opts.mode==='guarded','probe requires guarded mode');
  requireThat(Boolean(opts.sqlite)!==(opts.args.length>0),'supply exactly one source: --arg or --sqlite');
  requireThat(opts.sqlite||!(opts.table||opts.column),'table and column require --sqlite');
  return opts;
}
async function loadK({sqlite,table='build_inputs',column='k',args}) {
  if(!sqlite)return args;
  const {DatabaseSync}=await import('node:sqlite');
  for(const name of [table,column])requireThat(/^[A-Za-z_][A-Za-z0-9_]{0,62}$/.test(name),'expected simple SQL identifiers');
  const db=new DatabaseSync(resolve(sqlite),{readOnly:true,enableDoubleQuotedStringLiterals:false,allowExtension:false});
  try {
    db.exec('PRAGMA trusted_schema=OFF; PRAGMA query_only=ON; BEGIN;');
    const t=db.prepare("SELECT type FROM pragma_table_list WHERE schema='main' AND name=? AND type='table'").get(table);
    requireThat(t&&!table.toLowerCase().startsWith('sqlite_'),'ordinary application table required');
    const fields=db.prepare('SELECT name,hidden FROM pragma_table_xinfo(?)').all(table);
    requireThat(fields.some(row=>row.name===column && row.hidden===0),'ordinary column required');
    const statement=db.prepare('SELECT "'+column+'" AS n, typeof("'+column+'") AS kind FROM main."'+table+'"');
    statement.setReadBigInts(true);
    const values=[];
    for(const row of statement.iterate()){
      requireThat(row.kind==='integer'&&row.n>=0n&&row.n<=65535n,'all rows must be SQLite INTEGER values in 0..65535');
      requireThat(values.length<1000000,'snapshot exceeds the demo limit of 1,000,000 rows');
      values.push(Number(row.n));
    }
    requireThat(values.length!==0,'empty table supplies no reachability evidence');
    db.exec('COMMIT;');
    return values;
  } finally {db.close();}
}
function loadCode(file) {
  if(!file) return JSON.parse(readFileSync(new URL('../examples/split/program.json',import.meta.url),'utf8')).code;
  requireThat(statSync(file).size<=264,'image exceeds UM16 limits');
  return decode(readFileSync(file));
}

function investigate(code,values,mode,probe) {
  const domain=new Set(values);
  const scope=analyze(code,values);
  const pcWitness = new Map(), labelWitness=new Map();
  const complement=[];
  // This pass checks the whole allowed input domain, independent of the snapshot.
  for(let k=0;k<65536;k++){
    if(!domain.has(k))complement.push(k);
    const t=run(code,k);
    for(const pc of t.path) if(!pcWitness.has(pc))pcWitness.set(pc,k);
    for(const [pc,label] of t.branches){
      const key=pc+'-'+label;
      if(!labelWitness.has(key))labelWitness.set(key,k);
    }
  }
  const globalDeadPcs=[],globalDeadEdges=[];
  for(const [pc,[op]] of code.entries()){
    if(!pcWitness.has(pc))globalDeadPcs.push(pc);
    else if(op==='br0') for(const label of ['zero','nonzero'])
      if(!labelWitness.has(pc+'-'+label))globalDeadEdges.push({pc,label});
  }
  const hasDead=globalDeadPcs.length>0 || globalDeadEdges.length>0;
  const suggestions=[];
  for(const pc of scope.omitted){
    const witness=pcWitness.get(pc);
    suggestions.push({pc,kind:'instruction',scope:witness===undefined?'all-inputs':'supplied-only',
      firstOutsideWitness:witness??null,
      action:witness===undefined?'Remove from source and recheck all obligations.':'Keep general source. Omit only in a checked variant for the supplied set.'});
  }
  for(const edge of scope.folded){
    const witness=labelWitness.get(edge.pc+'-'+edge.removed);
    suggestions.push({pc:edge.pc,kind:'outcome',label:edge.removed,scope:witness===undefined?'all-inputs':'supplied-only',
      firstOutsideWitness:witness??null,
      action:witness===undefined?'Replace this impossible choice in the source while preserving its tick.':'Retain general behavior. Fold the decision only within the restricted variant.'});
  }
  for(const {pc,label} of globalDeadEdges){
    if(!suggestions.some(s=>s.kind==='outcome'&&s.pc===pc&&s.label===label))
      suggestions.push({pc,kind:'outcome',label,scope:'all-inputs',firstOutsideWitness:null,
        action:'Replace this impossible choice in the source while preserving its tick.'});
  }
  const result={format:'um.scope-demo/1',mode,rows:values.length,distinct:domain.size,
    originalBytes:scope.originalBytes,primaryBytes:scope.originalBytes,
    omitted:scope.omitted,folded:scope.folded,globalDeadPcs,globalDeadEdges,suggestions,
    checkedSourceInputs:65536,dispatchChecks:0,probe:null,certified:false,
    status:hasDead?'source-repair-required':'observations-only'};
  if(mode==='observe'||hasDead)return result;
  result.primaryBytes=scope.residualBytes;
  result.primaryMap=scope.pcMap;
  result.primaryChecks=scope.checked;
  if(mode==='batch'){
    // This is a private batch. There is deliberately no post-capture input port.
    for(const k of values){
      const t=run(scope.code,k), original=run(code,k);
      assert.deepEqual(t.result,original.result);
      assert.equal(t.ticks,original.ticks);
    }
    result.status='captured-batch-only';
    result.batchExecutions=values.length;
    return result;
  }
  // An external dispatch guard checks the very same immutable number it passes.
  // Complement specialization avoids impossible outcomes in the fallback.
  const eliminated=scope.folded.length>0 || scope.omitted.length>0;
  const alternate=eliminated&&complement.length ? analyze(code,complement) : null;
  const route=k=>{
    const fast=alternate?domain.has(k):false;
    const c=fast?scope.code:alternate?alternate.code:code;
    const t=run(c,k);
    return {route:alternate?(fast?'specialized':'fallback'):'generic',result:t.result,ticks:t.ticks};
  };
  let hits=0,misses=0;
  for(let k=0;k<65536;k++){
    const actual=route(k), source=run(code,k);
    assert.deepEqual(actual.result,source.result);
    assert.equal(actual.ticks,source.ticks);
    result.dispatchChecks++;
    if(actual.route==='specialized')hits++;
    if(actual.route==='fallback')misses++;
  }
  if(alternate)assert(hits===domain.size&&misses===complement.length&&hits>0&&misses>0);
  result.status=alternate?'guarded-pair':'generic-no-reduction';
  result.routes={specialized:hits,fallback:misses,generic:65536-hits-misses};
  result.fallbackBytes=alternate?.residualBytes??0;
  result.combinedImageBytes=result.primaryBytes+result.fallbackBytes;
  result.accounting='UM16 image bytes only. Host guard, domain storage, input adapter and proof cost excluded.';
  if(probe!==undefined)result.probe=route(probe);
  return result;
}
async function main(){
  const argv=process.argv.slice(2);
  if(argv.length===1 && argv[0]==='--help'){console.log(help);return;}
  const opts=options(argv);
  const code=loadCode(opts.image);
  const values=await loadK(opts);
  const result=investigate(code,values,opts.mode,opts.probe);
  result.source=opts.sqlite?'sqlite-snapshot':'argument-list';
  console.log(JSON.stringify(result,null,2));
  if(result.status==='source-repair-required'&&opts.mode!=='observe')process.exitCode=4;
}
main().catch(e=>{console.error('No result: '+e.message);process.exitCode=2;});
