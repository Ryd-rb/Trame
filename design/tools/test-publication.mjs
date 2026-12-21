// Finite state model for one destination. Inputs below represent trusted findings in a
// synthetic model. This cannot authenticate anyone, touch a filesystem or release code.
import assert from 'node:assert/strict';
const all=['private','sealed','eligible','replayed','scored','admitted','visible','closed'];
const start=trial=>({phase:'private',trial,publicId:null,prepared:null,candidate:'p',events:0});
function next(s,op){
  const out={...s,events:s.events+1};
  assert(all.includes(s.phase));
  if(op==='recover'){
    if(s.publicId!==null){
      assert.equal(s.publicId,s.prepared,'conflicting installation');
      out.phase='visible';
    }
    return out;
  }
  if(op==='cancel'||op==='invalidate'){
    if(s.publicId!==null)throw Error('withdrawal required');
    out.phase='closed';return out;
  }
  const expect=p=>assert.equal(s.phase,p,'unexpected phase for '+op);
  if(op==='seal'){expect('private');out.phase='sealed'}
  else if(op==='verify'){expect('sealed');out.phase='eligible'}
  else if(op==='replay'){expect('eligible');out.phase='replayed'}
  else if(op==='score'){
    expect('replayed');assert(s.trial);out.phase='scored';
  } else if(op==='admit'){
    expect(s.trial?'scored':'replayed');out.phase='admitted';out.prepared=s.candidate;
  } else if(op==='commit'){
    expect('admitted');assert.equal(s.publicId,null);
    assert.equal(s.prepared,s.candidate,'changed after check');
    out.publicId=s.prepared;out.phase='visible';
  } else throw Error('unsupported event');
  return out;
}
const denied=(s,reason)=>{
  assert.equal(s.publicId,null);return {...s,phase:'closed',reason};
};
const routes=[
  {trial:false,path:['seal','verify','replay','admit','commit']},
  {trial:true,path:['seal','verify','replay','score','admit','commit']}
];
let checks=0;
for(const {trial,path} of routes){
  let s=start(trial);
  for(const [index,op] of path.entries()){
    assert.equal(s.publicId,null);
    // Reopening a private prepared attempt must not make it public.
    assert.equal(next(s,'recover').publicId,null);
    for(const cancel of ['cancel','invalidate']){
      const stopped=next(s,cancel);
      assert.throws(()=>next(stopped,'commit'));
      assert.equal(next(stopped,'recover').publicId,null);checks++;
    }
    for(const later of path.slice(index+1)){
      assert.throws(()=>next(s,later));checks++;
    }
    if(!trial)assert.throws(()=>next(s,'score'));
    if(op==='verify'){
      for(const reason of ['public-example','missing-witness','checker-unavailable','wrong-subject','stale-review']){
        const failed=denied(s,reason);assert.throws(()=>next(failed,'admit'));checks++;
      }
    }
    if(op==='score'){
      for(const reason of ['wrong-answer','isolation-lost','ambiguity-control','contradiction-control']){
        const disputed=denied(s,reason);
        assert.throws(()=>next(disputed,'admit'));assert.throws(()=>next(disputed,'seal'));checks++;
      }
    }
    if(op==='commit'){
      assert.throws(()=>next({...s,candidate:'q'},op),/changed/);
      assert.throws(()=>next({...s,publicId:'other'},'recover'),/conflicting/);
      assert.throws(()=>next({...s,publicId:'other'},op));
    }
    s=next(s,op);
  }
  assert.equal(s.publicId,'p');
  const recovered=next({...s,phase:'admitted'},'recover');
  assert.equal(recovered.phase,'visible');
  assert.equal(recovered.publicId,'p');
  assert.throws(()=>next(recovered,'commit'));
  assert.throws(()=>next(recovered,'cancel'),/withdrawal/);
}
console.log('Publication model passed ordinary and blind routes, '+checks+' order and denial controls, conflict and lost acknowledgement.');
