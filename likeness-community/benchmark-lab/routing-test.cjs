'use strict';
// node routing-test.cjs  |  require('./routing-test.cjs')()
const assert = require('node:assert/strict');
const {gzipSync} = require('node:zlib');
const {rank, describe, symbols, parse, edges} = require('./routing.cjs');
const data = require('./traditional.json');

// Hand-written probes, with vocabulary and routes visible to the author.
// The router sees only the supplied tags. No NLP, traffic, or held-out labels.
// A multi-route label asks for a choice. An empty label asks for no referral.
const examples = [
  ['Check the account holder', 'account person', 'identify'],
  ['Document an impersonation', 'misuse report', 'protect'],
  ['Calculate my fee share', 'fees percentage', 'monetize'],
  ['Have an assistant prepare a draft', 'assistant prepare', 'likeness-agent'],
  ['Check a saved fingerprint', 'file fingerprint', 'assetid'],
  ['Test the scarcity premium', 'scarcity premium', 'bearer-bond'],
  ['Change a training clause', 'change training', 'desk'],
  ['Find a paper in the catalogue', 'search paper', 'observatory'],

  ['Verify the account behind a voice sample', 'account voice', 'identify'],
  ['Report misuse of a training sample', 'report misuse training', 'protect'],
  ['Compare what the buyer offered for a file', 'buyer offer file', 'monetize'],
  ['Prepare a comparison brief for me', 'prepare compare', 'likeness-agent'],
  ['Check if a portrait file changed versions', 'portrait file version', 'assetid'],
  ['Estimate the market value of a portrait', 'market portrait', 'bearer-bond'],
  ['Decide on an offer from a buyer', 'decision offer buyer', 'desk'],
  ['Find research on voice evidence', 'research voice evidence', 'observatory'],
  ['Work out my licensing royalty', 'licensing royalty', 'monetize'],
  ['Check whether my uploaded file is a duplicate', 'upload duplicate', 'assetid'],

  ['Review with no further detail', 'review', 'identify desk'],
  ['Ask about a voice recording', 'voice', 'protect desk'],
  ['Compare unspecified items', 'compare', 'monetize assetid'],
  ['Look into origin without context', 'origin', 'identify assetid bearer-bond'],
  ['Ask about an offer from a buyer', 'offer buyer', 'monetize desk'],
  ['Ask about the source of a portrait', 'source portrait', 'identify observatory'],

  ['Empty request', '', ''],
  ['Book a flight', 'travel flight', ''],
  ['Reset account password', 'account password reset', ''],
  ['Search for a hotel', 'search hotel', '']
];
const split = text => text ? text.split(' ') : [];
const size = text => ({bytes:Buffer.byteLength(text), gzipBytes:gzipSync(text,{level:9}).length});
const same = (a,b) => a.length===b.length && a.every(x=>b.includes(x));

module.exports = function testRouting() {
  const rows = describe(data);
  const header = '@AH/1 Likeness local ~effects=0';
  const wire = symbols(rows);
  // Keep the identical preamble and tuple order. Count bare JSON as a lower bound too.
  const json = JSON.stringify([header,...rows]);
  assert.deepEqual(JSON.parse(json), [header,...parse(wire)]);
  assert.equal(symbols(parse(wire)), wire);
  assert.equal(rows.length, 8);
  for (const service of data.services) {
    const row = rows.find(([id]) => id===service.key);
    assert.equal(row[1], '#'+service.id);
    assert.deepEqual(row[3], service.refs);
  }
  assert.throws(()=>parse(wire.replace('@AH/1','@AH/2')), /Unsupported header/);
  assert.throws(()=>parse(wire.replace('effects=0','effects=1')), /Unsupported header/);
  const reconstructed = Object.fromEntries(parse(wire).map(([id,,tags])=>[id,tags]));
  assert.deepEqual(reconstructed, edges);
  const metrics = () => ({single:0,ties:0,abstained:0,exact:0,correctSingle:0,tiedWithTarget:0,
    missedTarget:0,exactAmbiguous:0,correctAbstention:0,unsupportedReferral:0});
  const report = {
    scope:'Exploratory hand-labelled tags. No language model or user traffic.',
    rows:rows.length, roundTrip:true, invalidHeadersRejected:2,
    sizes:{jsonRows:size(JSON.stringify(rows)),jsonWithHeader:size(json),symbolicWithHeader:size(wire)},
    cases:examples.length, targets:{single:0,ambiguous:0,unsupported:0},
    flat:metrics(), degreeDiscount:metrics(), changedLeaders:0, gainedExact:0, lostExact:0
  };
  for (const [note,features,labels] of examples) {
    const tags = split(features), expected = split(labels);
    for (const target of expected) assert.ok(Object.hasOwn(edges,target),note);
    report.targets[expected.length===0?'unsupported':expected.length===1?'single':'ambiguous']++;
    const results = [false,true].map(weighted => {
      const leaders = rank(tags,edges,weighted);
      assert.deepEqual(rank(tags,reconstructed,weighted),leaders,note);
      assert.deepEqual(rank(tags.concat(tags),edges,weighted),leaders,note);
      const m = weighted ? report.degreeDiscount : report.flat;
      m[leaders.length===0?'abstained':leaders.length===1?'single':'ties']++;
      if (same(leaders,expected)) m.exact++;
      if (expected.length===1) {
        if (!leaders.includes(expected[0])) m.missedTarget++;
        else if (leaders.length===1) m.correctSingle++;
        else m.tiedWithTarget++;
      } else if (expected.length>1) {
        if (same(leaders,expected)) m.exactAmbiguous++;
      } else if (!leaders.length) m.correctAbstention++;
      else m.unsupportedReferral++;
      return leaders;
    });
    const [flat,discount] = results;
    if (!same(flat,discount)) {
      report.changedLeaders++;
      if (same(flat,expected)) report.lostExact++;
      if (same(discount,expected)) report.gainedExact++;
    }
  }
  for (const m of [report.flat,report.degreeDiscount]) {
    assert.equal(m.single+m.ties+m.abstained,report.cases);
    assert.equal(m.correctSingle+m.tiedWithTarget+m.missedTarget,report.targets.single);
    assert.equal(m.correctAbstention+m.unsupportedReferral,report.targets.unsupported);
    assert.equal(m.correctSingle+m.exactAmbiguous+m.correctAbstention,m.exact);
  }
  assert.equal(report.flat.exact+report.gainedExact-report.lostExact,report.degreeDiscount.exact);
  return report;
};
if (require.main===module) console.log(JSON.stringify(module.exports()));
