'use strict';
// Compare two channels for expected input errors. Neither timed path evaluates
// skill statements, builds explanations or formats output for the browser.
const assert = require('node:assert/strict');
const {modules} = require('../../generation-1/community.ah.json');
const lang = require('../../generation-1/src/language.js');

// Keep the same case weights and order as skills.cjs. Each invalid row has
// one change to the first valid row. No NaN or Infinity goes through JSON.
function grids() {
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
  const rows = {valid:[],invalid:[]};
  for (const m of modules) {
    const mod = lang.lower(m);
    let good = [{}];
    for (const [key,kind] of mod.fields)
      good = good.flatMap(x=>samples[kind].map(v=>({...x,[key]:v})));
    const bad = [{...good[0],grant:true}];
    for (const [key,kind] of mod.fields) {
      const missing = {...good[0]};
      delete missing[key];
      bad.push(missing);
      for (const v of invalid[kind]) bad.push({...good[0],[key]:v});
    }
    for (const input of good) rows.valid.push({mod,input});
    for (const input of bad) rows.invalid.push({mod,input});
  }
  return rows;
}

function read(mod,input,reject) {
  if (Object.keys(input).length!==mod.fields.length || mod.effects.length)
    return reject('Unexpected inputs or effects');
  const value = [];
  for (const [key,kind] of mod.fields) {
    const v = input[key];
    if (kind==='check') {
      if (typeof v!=='boolean') return reject('Choose a valid option.');
      value.push(v);
    } else if (kind==='filehash'||kind==='digest') {
      if (typeof v!=='string' || !(kind==='digest'&&v==='' || /^[a-fA-F0-9]{64}$/.test(v)))
        return reject('Use a 64-character SHA-256 fingerprint.');
      value.push(v.toLowerCase());
    } else if (kind==='usd'||kind==='percent') {
      const pct = kind==='percent';
      if (!Number.isSafeInteger(v) || v<0 || v>(pct?100:1e8))
        return reject(pct?'Enter a whole percentage from 0 to 100.':'Enter whole dollars from 0 to 100,000,000.');
      value.push(pct?v:v*100);
    } else throw Error('Unknown field kind');
  }
  return {ok:true,value};
}
class InputRejection extends Error {}
const failure = reason=>({ok:false,reason});
const raise = reason=>{throw new InputRejection(reason);};
function typed(mod,input) { return read(mod,input,failure); }
function thrown(mod,input) {
  try { return read(mod,input,raise); }
  catch (e) {
    if (!(e instanceof InputRejection)) throw e;
    return failure(e.message);
  }
}

function verify(rows) {
  assert.deepEqual([modules.length,rows.valid.length,rows.invalid.length],[6,1118,138]);
  for (const {mod,input} of rows.valid) {
    lang.run(mod,input); // AH/1 oracle outside the timer
    const value = mod.fields.map(([k,t])=>t==='usd'?100*input[k]:
      typeof input[k]==='string'?input[k].toLowerCase():input[k]);
    for (const fn of [typed,thrown]) assert.deepEqual(fn(mod,input),{ok:true,value});
  }
  for (const {mod,input} of rows.invalid) {
    const result = typed(mod,input);
    assert.equal(result.ok,false);
    assert.throws(()=>lang.run(mod,input),{name:'Error',message:result.reason});
    assert.deepEqual(thrown(mod,input),result);
  }
  const {mod,input} = rows.valid[0], fault = Error('Reader fault');
  const broken = new Proxy(input,{get(){throw fault;}});
  for (const fn of [typed,thrown]) assert.throws(()=>fn(mod,broken),e=>e===fault);
}

function rejection() {
  const rows = grids();
  verify(rows);
  const trials = 21, warmup = 4;
  const result = {node:process.version,cpu:require('node:os').cpus()[0].model,units:'microseconds per call',trials,warmup,spread:['q1','median','q3']};
  const tasks = [];
  for (const [key,grid] of Object.entries(rows)) {
    const rounds = 32, callsPerTrial = grid.length*rounds;
    const out = result[key] = {cases:grid.length,callsPerTrial};
    let checksum;
    for (const fn of [typed,thrown]) {
      const raw = [];
      out[fn.name] = {raw};
      tasks.push(record=>{
        let sum = 0;
        const start = process.hrtime.bigint();
        for (let i=0;i<rounds;i++) for (const {mod,input} of grid) {
          const r = fn(mod,input);
          sum += r.ok?r.value.length:r.reason.length;
        }
        const us = Number(process.hrtime.bigint()-start)/1000/callsPerTrial;
        checksum ??= sum;
        assert.equal(sum,checksum);
        if (record) raw.push(+us.toFixed(5));
      });
    }
  }
  // Rotate the starting point and reverse direction every four trials.
  for (let r=0;r<warmup+trials;r++) {
    for (let i=0;i<4;i++) tasks[(r+(r&4?-i:i))&3](r>=warmup);
  }
  for (const grid of [result.valid,result.invalid]) for (const run of [grid.typed,grid.thrown]) {
    const sorted = [...run.raw].sort((a,b)=>a-b);
    run.summary = [sorted[5],sorted[10],sorted[15]];
  }
  return result;
}
module.exports = rejection;
if (require.main===module) console.log(JSON.stringify(rejection()));
