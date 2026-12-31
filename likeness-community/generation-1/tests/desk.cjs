'use strict';
const assert = require('node:assert/strict');
const {validateDesk, evaluate, applyEdit, initialChoice} = require('../src/desk-engine.js');
const raw = require('../desk.json');
const spec = validateDesk(raw);
assert.deepEqual(validateDesk({...raw,skills:[...raw.skills].reverse()}),spec);
assert.deepEqual(spec.skills.map(s=>s.id),['terms','fee','limits','review']);
const bad = [
  s=>s.profile='ah-demo/2', s=>s.extraGrant=true, s=>s.policy='unknown',
  s=>s.skills[0].effects.push('submit'), s=>s.skills[0].needs=['review'],
  s=>s.skills.pop(), s=>s.skills[3].needs=['fee'], s=>s.skills[1].returns='Grant',
  s=>s.skills[1].refs.push('W23'), s=>s.skills[1].id='terms',
  s=>s.fields[3].values.reverse(), s=>s.rules.pop(), s=>s.rules[0].allow.push(1),
  s=>s.economics[1].percent=110, s=>s.buyer='Different studio', s=>s.grossUSD=0
];
for (const mutate of bad) {
  const s = structuredClone(spec);
  mutate(s);
  assert.throws(()=>validateDesk(s));
}
const start = initialChoice(spec);
const invalid = [
  ['replace',spec.profile,0,'days','14 days'], ['replace',spec.profile,1,'days','14'],
  ['approve',spec.profile,1,'days','14 days'], ['replace',spec.profile,1,'owner','A'],
  ['replace','unknown',1,'use','Portrait + voice'], ['replace',spec.profile,1,'days','30 days'],
  ['replace',spec.profile,1,'days','14 days','yes'], {decision:'yes'}
];
for (const edit of invalid) assert.throws(()=>applyEdit(spec,start,1,edit));
assert.throws(()=>evaluate(spec,{...start,training:3},1));
const signedOff = r => ({source:JSON.stringify(r.request),answer:'yes'});
const base = signedOff(evaluate(spec,start,1));
let singleEdits = 0;
for (const f of spec.fields) for (const value of f.values.slice(1)) {
  const next = applyEdit(spec,start,1,['replace',spec.profile,1,f.key,value]);
  assert.equal(next.revision,2);
  assert.equal(next.review.request.terms[f.key],value);
  assert.notEqual(next.review.state,'accepted');
  assert.notEqual(evaluate(spec,next.choice,1,base).state,'accepted');
  assert.notEqual(evaluate(spec,next.choice,2,base).state,'accepted');
  const revert = applyEdit(spec,next.choice,2,['replace',spec.profile,2,f.key,f.values[0]]);
  assert.equal(evaluate(spec,revert.choice,3,base).state,'review');
  assert.deepEqual(start,initialChoice(spec));
  singleEdits++;
}
let total=0, eligible=0, blocked=0, unknown=0, missedWithoutTraining=0;
// This deliberately mutated, unvalidated fixture must yield different outcomes.
const mutant = structuredClone(spec);
mutant.rules = mutant.rules.filter(r=>r.key!=='training');
for (let use=0; use<3; use++) for (let channel=0; channel<3; channel++)
for (let days=0; days<4; days++) for (let training=0; training<3; training++)
for (let basis=0; basis<3; basis++) {
  const choice = {use,channel,days,training,basis};
  const result = evaluate(spec,choice,1);
  const expected = use===0 && channel===0 && days<2 && training===0 && basis<2;
  const yes = signedOff(result), no = {...yes,answer:'no'};
  assert.equal(result.state,expected?'review':'blocked');
  assert.equal(result.request.fee.creatorCents,[80000,65000,null][basis]);
  assert.equal(evaluate(spec,choice,1,yes).state,expected?'accepted':'blocked');
  assert.equal(evaluate(spec,choice,1,no).state,expected?'declined':'blocked');
  assert.equal(evaluate(spec,choice,2,yes).state,result.state);
  assert.equal(evaluate(spec,choice,2,no).state,result.state);
  assert.deepEqual(result.externalGrants,[]);
  assert.deepEqual(result.effects,[]);
  total++;
  if(expected) eligible++; else blocked++;
  if(basis===2) unknown++;
  if(!expected && evaluate(mutant,choice,1).state==='review') missedWithoutTraining++;
}
assert.deepEqual([total,eligible,blocked,unknown,singleEdits,missedWithoutTraining],[324,4,320,108,11,8]);
console.log(JSON.stringify({total,eligible,blocked,unknown,singleEdits,missedWithoutTraining,
  rejectedDefinitions:bad.length,rejectedEdits:invalid.length,mismatches:0,externalGrants:0}));
