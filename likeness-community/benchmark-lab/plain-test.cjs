'use strict';
// node plain-test.cjs /path/to/generation-1 [path/to/traditional.json]
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const {Language:hand, DeskEngine:desk} = require('./plain.js');
const root = path.resolve(process.argv[2] || path.join(__dirname,'../control/likeness-community/generation-1'));
const program = require(path.join(root,'src/language.js'));
const control = require(path.join(root,'src/desk-engine.js'));
const data = JSON.parse(fs.readFileSync(process.argv[3] || path.join(__dirname,'traditional.json'),'utf8'));
const original = require(path.join(root,'community.ah.json'));
const spec = control.validateDesk(require(path.join(root,'desk.json')));

// Check both value and serialization order. The desk compares JSON strings.
function equal(actual,expected) {
  assert.deepEqual(actual,expected);
  assert.equal(JSON.stringify(actual),JSON.stringify(expected));
}
function sameError(a,b) {
  let message;
  assert.throws(a,e=>{message=e.message;return !!message});
  assert.throws(b,e=>e.message===message);
}
equal(data.desk,spec);
equal(desk.validateDesk(data.desk),spec);
equal(desk.validateDesk({...spec,skills:[...spec.skills].reverse()}),spec);
equal(desk.initialChoice(spec),control.initialChoice(spec));
assert.equal(data.services.length,6);
for (const src of original.modules) {
  const {id,title,status,...info} = data.services.find(m=>m.key===src.key);
  assert.equal(id,'service/'+src.key);
  assert.equal(status,'paper');
  assert.ok(title);
  equal(info,program.lower(src));
}
const stats = {
  deskCases:0,reviewable:0,blocked:0,unknownFee:0,deskDecisions:0,singleFieldEdits:0,
  expiredDecisions:0,invalidRequests:0,invalidEdits:0,invalidDefinitions:0,
  toolCases:{},toolReceipts:0,invalidToolInputs:0,effectRejections:0
};
function decide(request,answer) {return {source:JSON.stringify(request),answer}}

for (let use=0;use<3;use++) for (let channel=0;channel<3;channel++)
for (let days=0;days<4;days++) for (let training=0;training<3;training++)
for (let basis=0;basis<3;basis++) {
  const c = {use,channel,days,training,basis};
  const originalChoice = {...c};
  const result = desk.evaluate(data.desk,c,1);
  equal(result,control.evaluate(spec,c,1));
  assert.equal(result.state,use===0 && channel===0 && days<2 && training===0 && basis<2?'review':'blocked');
  assert.equal(result.request.fee.creatorCents,[80000,65000,null][basis]);
  assert.deepEqual(result.externalGrants,[]);
  assert.deepEqual(result.effects,[]);
  stats.deskCases++;
  if (result.state==='review') stats.reviewable++;
  else stats.blocked++;
  if (result.request.fee.creatorCents===null) stats.unknownFee++;
  for (const answer of ['yes','no']) {
    const signed = decide(result.request,answer);
    equal(desk.evaluate(data.desk,c,1,signed),control.evaluate(spec,c,1,signed));
    const stale = desk.evaluate(data.desk,c,2,signed);
    equal(stale,control.evaluate(spec,c,2,signed));
    assert.equal(stale.state,result.state);
    stats.deskDecisions++;
  }
  for (const f of spec.fields) for (const value of f.values) {
    if (value===result.request.terms[f.key]) continue;
    const edit = ['replace',spec.profile,1,f.key,value];
    const next = desk.applyEdit(data.desk,c,1,edit);
    equal(next,control.applyEdit(spec,c,1,edit));
    assert.equal(next.review.request.terms[f.key],value);
    stats.singleFieldEdits++;
    if (result.state==='review') {
      for (const answer of ['yes','no']) {
        const former = decide(result.request,answer);
        // Also try keeping the old revision number but altering the terms.
        for (const rev of [1,2]) {
          const changed = desk.evaluate(data.desk,next.choice,rev,former);
          equal(changed,control.evaluate(spec,next.choice,rev,former));
          assert.equal(changed.state,next.review.state);
          stats.expiredDecisions++;
        }
      }
    }
  }
  equal(c,originalChoice);
}
assert.deepEqual([stats.deskCases,stats.reviewable,stats.blocked,stats.unknownFee,stats.singleFieldEdits],
  [324,4,320,108,3564]);

const start = desk.initialChoice(data.desk);
for (const [choice,revision] of [
  [{},1],[{...start,days:4},1],[{...start,basis:-1},1],[{...start,training:true},1],
  [{...start,approve:true},1],[start,0],[start,1.5],[start,Number.MAX_SAFE_INTEGER+1]
]) {
  sameError(()=>desk.evaluate(data.desk,choice,revision),()=>control.evaluate(spec,choice,revision));
  stats.invalidRequests++;
}
for (const edit of [
  ['replace',spec.profile,0,'days','14 days'], ['replace',spec.profile,1,'days','14'],
  ['approve',spec.profile,1,'days','14 days'], ['replace',spec.profile,1,'owner','A'],
  ['replace','unknown',1,'use','Portrait + voice'], ['replace',spec.profile,1,'days','30 days'],
  ['replace',spec.profile,1,'days','14 days','yes'], {decision:'yes'}
]) {
  sameError(()=>desk.applyEdit(data.desk,start,1,edit),()=>control.applyEdit(spec,start,1,edit));
  stats.invalidEdits++;
}
for (const mutate of [
  s=>s.profile='ah-demo/2', s=>s.extraGrant=true, s=>s.policy='unknown',
  s=>s.skills[0].effects.push('submit'), s=>s.skills[0].needs=['review'],
  s=>s.skills.pop(), s=>s.skills[3].needs=['fee'], s=>s.skills[1].returns='Grant',
  s=>s.skills[1].refs.push('W23'), s=>s.skills[1].id='terms',
  s=>s.fields[3].values.reverse(), s=>s.rules.pop(), s=>s.rules[0].allow.push(1),
  s=>s.economics[1].percent=110, s=>s.buyer='Different studio', s=>s.grossUSD=0
]) {
  const s = structuredClone(spec);
  mutate(s);
  assert.throws(()=>desk.validateDesk(s));
  assert.throws(()=>control.validateDesk(s));
  stats.invalidDefinitions++;
}

// The tool UI hands this object to its JSON download helper.
function receipt(engine,mod,values) {
  return {profile:data.profile,source:data.base,mode:'local illustration',skill:mod.id,
    inputs:{...values},amountUnit:'USD cents',output:engine.run(mod,values),
    limitations:mod.limit,sourceIds:mod.refs};
}
const samples = {
  check:[false,true],usd:[0,1,15,650,1000,100000000],percent:[0,1,33,80,100],
  filehash:['a'.repeat(64),'AB12'.repeat(16)],
  digest:['','a'.repeat(64),'A'.repeat(64),'ab12'.repeat(16),'0'.repeat(64)]
};
const invalid = {
  check:[0,1,'yes',null],usd:[-1,100000001,0.5,'1',null,NaN,Infinity],
  percent:[-1,101,0.1,'80',null,NaN,Infinity],
  filehash:['','abc','x'.repeat(64),null],digest:['abc','x'.repeat(64),null]
};
for (const mod of data.services) {
  let inputs = [{}];
  for (const [key,type] of mod.fields) {
    inputs = inputs.flatMap(base=>samples[type].map(value=>({...base,[key]:value})));
  }
  stats.toolCases[mod.key] = inputs.length;
  for (const values of inputs) {
    const snapshot = {...values};
    const actual = receipt(hand,mod,values);
    equal(values,snapshot);
    equal(actual,receipt(program,mod,values));
    assert.deepEqual(actual.output.effects,[]);
    stats.toolReceipts++;
  }
  const reject = values => {
    sameError(()=>hand.run(mod,values),()=>program.run(mod,values));
    stats.invalidToolInputs++;
  };
  reject({...inputs[0],grant:true});
  for (const [key,type] of mod.fields) {
    const missing = {...inputs[0]};
    delete missing[key];
    reject(missing);
    for (const bad of invalid[type]) reject({...inputs[0],[key]:bad});
  }
  const external = {...mod,effects:['send']};
  sameError(()=>hand.run(external,inputs[0]),()=>program.run(external,inputs[0]));
  stats.effectRejections++;
}

// Sensitivity check outside the fixed baseline. Reverse a subtraction in a copy
// of the service program. Only the interpreter should change its calculation.
const money = data.services.find(s=>s.key==='monetize');
const example = {gross:1000,share:80,pool:650,rate:100};
const altered = structuredClone(money);
altered.steps.find(node=>node[0]==='gain').splice(2,2,'second','first');
const gain = (engine,mod) => engine.run(mod,example).amounts[2][1];
stats.graphMutationCents = {
  original:gain(program,money),handwritten:gain(hand,altered),interpreted:gain(program,altered)
};
assert.deepEqual(stats.graphMutationCents,{original:15000,handwritten:15000,interpreted:-15000});
console.log(JSON.stringify({...stats,baselineMismatches:0}));
