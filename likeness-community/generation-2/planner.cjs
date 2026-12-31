'use strict';
const assert=require('node:assert/strict');
const profiles=require('./definitions.json');
// Trusted primitive catalog. A profile can group these operations, never supply code.
// Dependencies are typed by their producer. Grants cannot be inferred from names.
const ops={
  read:     {needs:[], returns:'PublicInputs/1',host:'node',effects:['read-snapshot']},
  lower:    {needs:['read'],returns:'Community/1',host:'ah/1',effects:[]},
  decide:   {needs:['lower'],returns:'ReasonMasks/1',host:'$engine',effects:[]},
  confirm:  {needs:['lower','decide'],returns:'CheckedMasks/1',host:'node',effects:[]},
  bind:     {needs:['confirm'],returns:'DeskRuntime/1',host:'node',effects:['read-snapshot']},
  render:   {needs:['lower','bind'],returns:'SiteFiles/1',host:'rust',effects:['write-build','read-snapshot']},
  delivery: {needs:['render'],returns:'LazySite/1',host:'node',effects:['read-build']}
};
const list=x=>[...new Set(x)];
function plan(d){
  const {groups,decision,...policy}=d;
  assert.deepEqual(policy,{schema:'ah-boundary/1',community:'likeness',language:'ah/1',
    generator:'rust',delivery:'lazy',externalEffects:[],human:'exact-revision',failure:'reject'});
  assert(['blood','reference'].includes(decision),'Unsupported provider');
  assert(Array.isArray(groups)&&groups.length<=7&&groups.length>0);
  const producer=new Map(),names=new Set();
  const steps=groups.map(g=>{
    assert.deepEqual(Object.keys(g).sort(),['name','ops']);
    const name=g.name==='$engine'?decision:g.name;
    assert(typeof name==='string'&&/^[a-z][a-z0-9-]{0,39}$/.test(name)&&!names.has(name),'Invalid skill');
    names.add(name);
    assert(Array.isArray(g.ops)&&g.ops.length>0);
    for(const op of g.ops){
      assert(typeof op==='string'&&Object.hasOwn(ops,op)&&!producer.has(op),'Duplicate or unknown operation');
      assert(ops[op].needs.every(n=>producer.has(n)),'Missing dependency or invalid order');
      producer.set(op,name);
    }
    return {name,ops:g.ops};
  });
  assert.equal(producer.size,Object.keys(ops).length,'Missing operation');
  const contracts=steps.map(({name,ops:work})=>{
    const inputs=list(work.flatMap(x=>ops[x].needs).filter(x=>producer.get(x)!==name))
      .map(x=>({from:producer.get(x),type:ops[x].returns}));
    const outputs=work.filter(x=>x==='delivery'||Object.keys(ops).some(y=>
      producer.get(y)!==name&&ops[y].needs.includes(x))).map(x=>ops[x].returns);
    const effects=list(work.flatMap(x=>ops[x].effects));
    return {name,version:1,inputs,outputs,effects,failure:'reject',externalEffects:[]};
  });
  return {decision,steps,contracts};
}
// Stop at the first failed step. Only an explicitly allowlisted host can implement it.
function execute(p,implementations,previous=null){
  // Reuse only the unchanged prefix during a provider-only swap in this experiment.
  // The caller owns the same immutable input. This cache never leaves the process.
  const values=new Map(),ms={};
  let replay=!!previous;
  for(const [i,step] of p.steps.entries()){
    if(step.ops.includes('decide'))replay=false;
    if(replay){
      assert.deepEqual(previous.steps[i],step);
      for(const op of step.ops)values.set(op,previous.values.get(op));
      continue;
    }
    for(const op of step.ops){
      const t=process.hrtime.bigint(), args=ops[op].needs.map(key=>values.get(key));
      const value=implementations[op](...args);
      assert(value!==undefined&&value!==null,'No '+ops[op].returns);
      values.set(op,value);
      ms[op]=Number(process.hrtime.bigint()-t)/1e6;
    }
  }
  return {ms,values,steps:p.steps,receipt:values.get('delivery')};
}
function inspect(d){
  const p=plan(d),replacement=plan({...d,decision:'reference'});
  const start=p.steps.findIndex(s=>s.ops.includes('decide'));
  const closure=p.steps.slice(start).flatMap(s=>s.ops);
  const churn=p.contracts.filter((c,i)=>JSON.stringify(c)!==JSON.stringify(replacement.contracts[i])).length;
  return {contracts:p.contracts,skills:p.steps.length,interfaceBytes:Buffer.byteLength(JSON.stringify(p.contracts)),
   links:p.contracts.reduce((n,x)=>n+x.inputs.length,0),changedInterfaces:churn,
   recomputeAtSkillGranularity:closure,grantRights:p.contracts.flatMap(c=>c.externalEffects)};
}
module.exports={profiles,ops,plan,execute,inspect};
