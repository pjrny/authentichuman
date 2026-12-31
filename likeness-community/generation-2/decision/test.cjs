'use strict';
// node decision/test.cjs /absolute/path/to/decide
const assert = require('node:assert/strict');
const {spawnSync} = require('node:child_process');
const {resolve} = require('node:path');
const {compute} = require('./bridge.cjs');
const {table} = require('../../benchmark-lab/table.cjs');
const engine = require('../../generation-1/src/desk-engine.js');
const baseline = engine.validateDesk(require('../../generation-1/desk.json'));
const exe = resolve(process.argv[2]);

function verify(spec, reviewable) {
  const actual = compute(spec,exe);
  assert.deepEqual(actual,table(spec,engine));
  const entries = Buffer.from(actual.masks,'base64');
  assert.equal(entries.filter(n => n === 0).length,reviewable);
  return entries;
}
const original = verify(baseline,4);
// Test-only changes in memory, never installed as an active profile.
const wider = structuredClone(baseline);
wider.rules[0].allow.push(1);
assert.notDeepEqual(verify(wider,8),original);
const known = structuredClone(baseline);
known.economics[2].base = 'poolUSD';
assert.notDeepEqual(verify(known,6),original);

const sample = Buffer.of(1, 1,0,0, 1,0,0, 1,1,0,0, 1,0,0, 1,2,0);
for (const input of [sample.subarray(1), Buffer.concat([sample,Buffer.of(0)]),
    ...[[0,2],[3,2],[16,3]].map(([i,n]) => { const b=Buffer.from(sample); b[i]=n; return b; })]) {
  const run = spawnSync(exe,[],{input,timeout:10000,windowsHide:true});
  assert.ifError(run.error);
  assert(run.status > 0 && run.stdout.length === 0);
}
console.log('Blood desk passed 972 mask comparisons and 5 malformed inputs.');
