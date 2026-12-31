'use strict';
const assert = require('node:assert/strict');
const {execFileSync} = require('node:child_process');
const {isAbsolute} = require('node:path');

// Accept the already-validated AH/1 desk. Preserve the policy's display
// strings on the host. Only ordinal membership and fee codes go to Blood.
const fields = [['use',3],['channel',3],['days',4],['training',3],['basis',3]];
const feeCodes = ['unknown','grossUSD','poolUSD'];

function compute(spec, exe) {
  assert(isAbsolute(exe), 'Expected the absolute path of a trusted desk binary');
  assert.equal(spec.profile, 'ah-demo/1');
  assert.equal(spec.policy, 'creator-review/1');
  assert.deepEqual(spec.fields.map(f => [f.key,f.values.length]), fields);
  assert.equal(spec.rules.length, 4);
  assert.equal(spec.economics.length, 3);
  const bytes = [1];
  const reasons = spec.rules.map(({key,allow,reason}, i) => {
    const [field,count] = fields[i];
    assert.equal(key,field);
    assert(Array.isArray(allow) && allow.every(n => Number.isInteger(n) && n >= 0 && n < count));
    for (let j=0; j<count; j++) bytes.push(Number(allow.includes(j)));
    return reason;
  });
  const bases = spec.economics.map(e => feeCodes.indexOf(e.base));
  assert(!bases.includes(-1), 'Unexpected fee base');
  if (bases.includes(0)) reasons.push('Ask for the dollar value of the talent pool.');
  assert(reasons.every(r => typeof r === 'string' && r.trim()) && new Set(reasons).size === reasons.length);
  const output = execFileSync(exe, [], {
    input: Buffer.from([...bytes,...bases]), timeout: 10000, maxBuffer: 4096, windowsHide: true
  });
  assert.equal(output.length, 324, 'Incomplete desk mask table');
  assert(output.every(n => n < 2 ** reasons.length), 'Unrecognized reason flags');
  return {reasons, masks: output.toString('base64')};
}

module.exports = {compute};
