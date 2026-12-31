'use strict';
// Deterministic audit of the finite demo desk. No native compiler or model needed.
const assert = require('node:assert/strict');
const engine = require('../../generation-1/src/desk-engine.js');
const {table} = require('../../benchmark-lab/table.cjs');
const {profiles, plan, execute} = require('../planner.cjs');
const {confirm} = require('../build.cjs');

function statements(spec) {
  const rules = {
    terms: [['ChoiceIndex[5]', 'PositiveRevision'], 'One valid index per named field and a positive safe-integer revision',
      'Resolve terms in the fixed dictionary', 'Reject malformed input', 'Select the terms of the draft'],
    fee: [['Terms', 'FeeSchedule'], 'The selected percentage has a known dollar base',
      'Compute creator cents', 'Preserve unknown and mark the fee condition', 'Ask the buyer for the missing amount'],
    limits: [['Terms', 'AllowedIndices[4]'], 'Each selected term is in its allowed set',
      'No limit reasons', 'Collect every violated limit in order', 'Revise any term outside the limits'],
    review: [['AmountOrUnknown', 'Reasons', 'OptionalLocalDecision'], 'No reason bits are set',
      'Review until a yes or no matches the exact request and revision', 'Block even if a yes was supplied',
      'Accept or decline this exact sample draft. An edit requires fresh review.']
  };
  return spec.skills.map(({id,label,needs,returns,refs,effects}) => {
    const [inputs,predicate,onTrue,onFalse,human] = rules[id];
    return {id,label,needs,inputs,predicate,returns,onTrue,onFalse,human,refs,effects};
  });
}

function buildFailures(spec, compiled) {
  const injections = [];
  // The real synchronous planner dispatches instrumented providers. Only calls
  // are observed. No filesystem rollback or external transaction is simulated.
  let injectedCases = 0;
  for (const [profile,definition] of Object.entries(profiles)) {
    const p = plan(definition);
    const order = p.steps.flatMap(step => step.ops);
    for (const [i,at] of order.entries()) {
      const visited = [], fault = Error('Injected provider fault');
      const providers = Object.fromEntries(order.map(op => [op, () => {
        visited.push(op);
        if (op === at) throw fault;
        return true;
      }]));
      assert.throws(() => execute(p,providers), error => error === fault);
      assert.deepEqual(visited,order.slice(0,i+1));
      injectedCases++;
      if (profile === 'outcome') injections.push({at,visited,skipped:order.slice(i+1)});
    }
  }
  const d = profiles.outcome;
  const invalidPlans = {
    unregisteredProvider:{...d,decision:'unknown'},
    privilegeEscalation:{...d,externalEffects:['grant']},
    missingDependency:{...d,groups:d.groups.slice(1)},
    bypassReview:{...d,human:'skip'}
  };
  for (const v of Object.values(invalidPlans)) assert.throws(() => plan(v));
  const changed = Buffer.from(compiled.masks,'base64');
  changed[0] ^= 1;
  const corrupt = {...compiled,masks:changed.toString('base64')};
  const visited = [];
  const p = plan(d);
  const providers = Object.fromEntries(p.steps.flatMap(step => step.ops).map(op => [op,(...args) => {
    visited.push(op);
    if (op === 'lower') return {desk:spec};
    if (op === 'decide') return corrupt;
    if (op === 'confirm') return confirm(...args);
    return true;
  }]));
  assert.throws(() => execute(p,providers),/Decision provider changed meaning/);
  assert.deepEqual(visited,['read','lower','decide','confirm']);
  return {injections,injectedCases,profiles:Object.keys(profiles),laterOperationsRun:0,
    invalidPlansRejected:Object.keys(invalidPlans),corruptMaskStoppedAt:visited.at(-1)};
}

function trace() {
  const spec = engine.validateDesk(require('../../generation-1/desk.json'));
  const {fields,profile,policy} = spec;
  const compiled = confirm({desk:spec},table(spec,engine));
  const masks = Array.from(Buffer.from(compiled.masks,'base64'));
  const conditions = fields.map(({key,label},i) => {
    const allow = key === 'basis' ? spec.economics.flatMap((e,j)=>e.base==='unknown'?[]:[j]) : spec.rules[i].allow;
    return {key,label,bit:1<<i,allow,reason:compiled.reasons[i],hits:0,misses:0,sole:0,overlap:0};
  });
  const cooccurrence = conditions.map(()=>conditions.map(()=>0));
  const histogram = Array(conditions.length+1).fill(0);
  const summary = {cases:0,blocked:0,review:0,accepted:0,declined:0,expired:0,blockedYesRejected:0,externalGrants:0};
  function evaluate(choice,revision,decision) {
    const out = engine.evaluate(spec,choice,revision,decision);
    assert.equal(out.simulation,true);
    assert.deepEqual(out.externalGrants,[]);
    assert.deepEqual(out.effects,[]);
    return out;
  }
  const answer = (result,yesNo) => ({source:JSON.stringify(result.request),answer:yesNo});
  assert.equal(masks.length,324);
  // The last field varies fastest. A hit means a blocking condition applies.
  for (const [index,mask] of masks.entries()) {
    let n = index;
    const choice = {};
    for (let j=fields.length-1;j>=0;j--) {
      const f = fields[j];
      choice[f.key]=n%f.values.length;
      n=Math.floor(n/f.values.length);
    }
    const hits = conditions.filter(c=>!c.allow.includes(choice[c.key]));
    assert.equal(mask,hits.reduce((m,c)=>m|c.bit,0));
    histogram[hits.length]++;
    for (const [i,c] of conditions.entries()) {
      if (!(mask & c.bit)) { c.misses++; continue; }
      c.hits++;
      if (mask===c.bit) c.sole++; else c.overlap++;
      for (const [j,other] of conditions.entries()) if (mask & other.bit) cooccurrence[i][j]++;
    }
    const result = evaluate(choice,1);
    assert.equal(result.state,mask?'blocked':'review');
    assert.deepEqual(result.reasons,hits.map(c=>c.reason));
    assert.equal(result.request.fee.creatorCents,[80000,65000,null][choice.basis]);
    summary.cases++;
    summary[result.state]++;
    for (const [a,expected] of [['yes','accepted'],['no','declined']]) {
      const decision = answer(result,a);
      assert.equal(evaluate(choice,1,decision).state,mask?'blocked':expected);
      assert.equal(evaluate(choice,2,decision).state,result.state);
      if (!mask) { summary[expected]++; summary.expired++; }
      else if (a==='yes') summary.blockedYesRejected++;
    }
  }
  assert.equal(summary.review,4);
  assert.equal(summary.blocked,320);
  assert.deepEqual(conditions.map(c=>c.sole),[8,8,4,8,2]);

  const initial=engine.initialChoice(spec);
  const review=evaluate(initial,1);
  const yes=answer(review,'yes');
  const changed=engine.applyEdit(spec,initial,1,['replace',profile,1,'days','14 days']);
  const revised=evaluate(changed.choice,changed.revision,yes);
  assert.deepEqual(revised,changed.review);
  const lifecycle = [
    ['newDraft',review],
    ['exactYes',evaluate(initial,1,yes)],
    ['shorterTermOldYes',revised],
    ['freshNo',evaluate(changed.choice,2,answer(revised,'no'))],
    ['trainingIncluded',engine.applyEdit(spec,changed.choice,2,['replace',profile,2,'training','Included']).review]
  ].map(([event,{request,state,reasons}])=>({event,revision:request.revision,state,reasons}));
  assert.deepEqual(lifecycle.map(x=>x.state),['review','accepted','review','declined','blocked']);
  assert.throws(()=>engine.applyEdit(spec,changed.choice,2,['replace',profile,1,'days','30 days']),/revision has changed/);
  assert.throws(()=>evaluate({...initial,basis:3},1),/Unknown request/);
  assert.throws(()=>engine.applyEdit(spec,initial,1,['approve',profile,1,'days','14 days']),/Only replace/);
  const failures={...buildFailures(spec,compiled),rejectedInputs:['staleEdit','outOfRangeChoice','approveAsEdit']};
  const economics=spec.economics.map(({base,percent})=>({base,percent,baseUSD:base==='unknown'?null:spec[base]}));
  return {profile,policy,fields,economics,conditions,cooccurrence,histogram,masks,
    statements:statements(spec),summary,lifecycle,failures};
}
module.exports=trace;
if (require.main===module) console.log(JSON.stringify(trace()));
