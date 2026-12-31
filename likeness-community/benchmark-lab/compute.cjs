'use strict';
// node compute.cjs /path/to/generation-1
// One Node process and JS realm. No browser, disk I/O, compilation or assertions in timed loops.
const assert = require('node:assert/strict');
const {readFileSync} = require('node:fs');
const {resolve} = require('node:path');
const {createHash} = require('node:crypto');
const {specialize,table} = require('./table.cjs');
const plain = require('./plain.js').DeskEngine;
const engineHash = 'c1c0381d47bc1a4e0e1f0989e0226a8199f766197bec93604426681df0d156ae';
const offerHash = 'fbf06da29cffbacf79bf89cd79999f6f127f1f72f88c498d0cf864622b9179c0';
function pinned(file,hash) {
  const text = readFileSync(file,'utf8').replaceAll('\r\n','\n');
  assert.equal(createHash('sha256').update(text).digest('hex'),hash,'Unexpected Generation 1 input: '+file);
  return text;
}

function compute(root) {
  const file = resolve(root,'src/desk-engine.js');
  const source = pinned(file,engineHash);
  const offer = JSON.parse(pinned(resolve(root,'desk.json'),offerHash));
  const gen1 = require(file), spec = gen1.validateDesk(offer);
  const lookup = table(spec,gen1);
  // Only the reviewed, pinned engine and the offline specialization enter this build step.
  const compiled = {exports:{}};
  Function('module',specialize(source,lookup))(compiled);
  const engines = {gen1,table:compiled.exports,plain};
  const cases = [], counts = {choices:0,reviewable:0,blocked:0,current:0,stale:0};
  let matches = 0;
  for (let use=0;use<3;use++) for (let channel=0;channel<3;channel++)
  for (let days=0;days<4;days++) for (let training=0;training<3;training++)
  for (let basis=0;basis<3;basis++) {
    const choice = {use,channel,days,training,basis};
    const eligible = use===0 && channel===0 && days<2 && training===0 && basis<2;
    const request = JSON.stringify(gen1.evaluate(spec,choice,1).request);
    const yes = {source:request,answer:'yes'}, no = {source:request,answer:'no'};
    counts.choices++;
    if (eligible) counts.reviewable++;
    else counts.blocked++;
    // Revision 3 represents changing a term and then restoring its old value.
    for (const [revision,decision] of [[1,null],[1,yes],[1,no],[3,yes],[3,no]]) {
      if (decision) {
        if (revision===1) counts.current++;
        else counts.stale++;
      }
      const expected = gen1.evaluate(spec,choice,revision,decision);
      const state = !eligible ? 'blocked' : !decision || revision!==1 ? 'review'
        : decision.answer==='yes' ? 'accepted' : 'declined';
      assert.equal(expected.state,state);
      assert.equal(expected.request.fee.creatorCents,[80000,65000,null][basis]);
      for (const engine of [engines.table,plain]) {
        const actual = engine.evaluate(spec,choice,revision,decision);
        assert.deepEqual(actual,expected);
        assert.equal(JSON.stringify(actual),JSON.stringify(expected));
        matches++;
      }
      // Blocked offers cannot be approved in the UI. Some engines avoid serializing
      // blocked decisions, so time only actual offers and decisions on eligible ones.
      if (!decision || eligible) cases.push({choice,revision,decision});
    }
  }
  assert.deepEqual(counts,{choices:324,reviewable:4,blocked:320,current:648,stale:648});

  assert.equal(cases.length,340);
  const warmups = 3, rounds = 15, repeats = 80, calls = repeats * cases.length;
  const keys = Object.keys(engines), samples = {gen1:[],table:[],plain:[]};
  function batch(evaluate) {
    let checksum = 0;
    const start = process.hrtime.bigint();
    for (let r=0;r<repeats;r++) for (let i=0;i<cases.length;i++) {
      const c = cases[i];
      const result = evaluate(spec,c.choice,c.revision,c.decision);
      checksum += result.state.charCodeAt(0) + result.reasons.length + (result.request.fee.creatorCents ?? -1);
    }
    const elapsed = process.hrtime.bigint()-start;
    return {checksum,us:Number(elapsed)/(1000*calls)};
  }
  let checksum;
  for (let round=0;round<warmups+rounds;round++) {
    for (let i=0;i<keys.length;i++) {
      const key = keys[(i+round)%keys.length];
      const result = batch(engines[key].evaluate);
      checksum ??= result.checksum;
      assert.equal(result.checksum,checksum);
      if (round>=warmups) samples[key].push(Number(result.us.toFixed(5)));
    }
  }
  const median = Object.fromEntries(keys.map(key => [key,[...samples[key]].sort((a,b)=>a-b)[rounds>>1]]));
  return {node:process.version,counts,checks:{cases:counts.choices+counts.current+counts.stale,exactReceiptMatches:matches,mismatches:0,checksum},
    workload:'324 initial offers plus current and stale yes/no on each of 4 eligible offers. Blocked decision attempts checked outside timing.',
    unit:'microseconds per evaluate',order:'cyclic',warmups,rounds,timedCases:cases.length,callsPerRoundPerEngine:calls,median,raw:samples};
}
module.exports = compute;
if (require.main===module) console.log(JSON.stringify(compute(process.argv[2])));
