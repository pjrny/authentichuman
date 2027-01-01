'use strict';
// node providers.cjs > providers.json. No network, user data or deployment.
const assert = require('node:assert/strict');
const fs = require('node:fs'), os = require('node:os'), {join} = require('node:path');
const {execFileSync} = require('node:child_process');
const {createHash} = require('node:crypto');
const engine = require('../../generation-1/src/desk-engine.js');
const {table} = require('../../benchmark-lab/table.cjs');
const {compute} = require('../decision/bridge.cjs');
const desk = engine.validateDesk(require('../../generation-1/desk.json'));
const sha = bytes => createHash('sha256').update(bytes).digest('hex');
const key = s => sha(JSON.stringify(s));
const now = process.hrtime.bigint;
const us = t => Number(now() - t) / 1000;
// Baseline and the two test-only variations from decision/test.cjs in order.
const pins = [
  '0299dc2d4989405d8fbd7891721ebd3957149f53ac490479c8e44529c2b116bf',
  'feb6b74291dcf245fc6e37707e36d4b0e1f10f8b3a51c4323e4c43dece37b835',
  'cd4abeaa44c9c0b9c8dff3011d619516cee0388f166159aecb916362a655800a'
];

// All providers return a canonical mask table. No human decision is inferred.
function scalar(s) {
  const out = Buffer.alloc(324);
  let i = 0;
  const [a,b,c,d] = s.rules.map(r => r.allow);
  for(let u=0;u<3;u++) for(let p=0;p<3;p++) for(let t=0;t<4;t++)
    for(let l=0;l<3;l++) for(const fee of s.economics)
      out[i++] = +!a.includes(u) | !b.includes(p)<<1 | !c.includes(t)<<2 |
        !d.includes(l)<<3 | (fee.base==='unknown')<<4;
  return out;
}
const decode = result => Buffer.from(result.masks,'base64');
const compile = s => ({policy:key(s), bytes:decode(table(s,engine))});
function readCache(cache, policy) {
  assert.equal(cache.policy, policy, 'Stale policy');
  return Buffer.from(cache.bytes);
}
function confirm(bytes, expected) {
  assert(Buffer.isBuffer(bytes) && bytes.length === 324 && bytes.equals(expected), 'Wrong masks');
}
// Match the existing Blood binary contract including rejection of malformed input.
const kernel = `
use std::io::{self, Read, Write};
fn main() {
    let mut d = Vec::new();
    io::stdin().take(18).read_to_end(&mut d).unwrap();
    if d.len()!=17 || d[0]!=1 || d[1..14].iter().any(|&x| x>1)
        || d[14..].iter().any(|&x| x>2) { std::process::exit(1); }
    let mut out = [0u8;324];
    for (i, mask) in out.iter_mut().enumerate() {
        let indexes = [1+i/108, 4+i/36%3, 7+i/9%4, 11+i/3%3, 14+i%3];
        for (bit, j) in indexes.into_iter().enumerate() {
            *mask |= ((d[j]==0) as u8) << bit;
        }
    }
    io::stdout().write_all(&out).unwrap();
}`;

const providers = {js:{status:'ready'}, ah1:{status:'ready'}};
const run = new Map([
  ['js', f => scalar(f.spec)],
  ['ah1', (f, mode) => readCache(mode==='cold' ? compile(f.spec) : f.cache, f.policy)]
]);
function native(parent, id) {
  const dir = join(parent,id);
  fs.mkdirSync(dir);
  const blood = id==='blood', tool = blood ? 'blood' : 'rustc';
  const opt = {cwd:dir,timeout:120000,windowsHide:true,env:{...process.env,
    BLOOD_TOOLCHAIN:'local',BLOOD_TOOLCHAIN_AUTO:'0',BLOOD_OFFLINE:'1'}};
  let version;
  try { version = execFileSync(tool,['--version'],opt).toString().trim(); }
  catch(e) {
    if(e.code!=='ENOENT') throw e;
    providers[id] = {status:'unavailable'};
    return;
  }
  if(blood && !/\b0\.0\.28\b/.test(version)) {
    providers[id] = {status:'untrusted-version',version};
    return;
  }
  const exe = join(dir,'desk-'+id+(process.platform==='win32'?'.exe':''));
  if(blood) {
    for(const file of ['package.blood','main.blood'])
      fs.copyFileSync(join(__dirname,'../decision',file),join(dir,file));
  } else fs.writeFileSync(join(dir,'desk.rs'),kernel);
  const start = now();
  execFileSync(tool,blood ? ['build','-o',exe] : ['--edition=2021','-O','desk.rs','-o',exe],opt);
  providers[id] = {status:'ready',version,compileUs:us(start),binarySha256:sha(fs.readFileSync(exe))};
  run.set(id, f => decode(compute(f.spec,exe)));
}
function fixture(spec) {
  const expected = scalar(spec), cache = compile(spec);
  confirm(cache.bytes,expected);
  return {spec,policy:key(spec),expected,cache,checksum:sha(expected)};
}
function requireReady(id) {
  assert(run.has(id) && providers[id].status==='ready','Unavailable or untrusted provider');
  return run.get(id);
}
function summary(samplesUs) {
  const values = [...samplesUs].sort((a,b)=>a-b);
  const middle = i => (values[i-1]+values[i])/2;
  return {medianUs:middle(10),q1Us:middle(5),q3Us:middle(15),samplesUs};
}
// Rotate the starting provider every trial. Reverse after a full rotation.
function measure(mode, fixtures, count) {
  const ids = [...run.keys()], times = Object.fromEntries(ids.map(id=>[id,[]]));
  for(let i=0;i<count;i++) {
    const f = fixtures[i%fixtures.length];
    const n = i%ids.length, order = ids.slice(n).concat(ids.slice(0,n));
    if(Math.floor(i/ids.length)%2) order.reverse();
    for(const id of order) {
      const fn = requireReady(id), start = now();
      const bytes = fn(f,mode), elapsed = us(start);
      confirm(bytes,f.expected);
      times[id].push(elapsed);
    }
  }
  return times;
}
function round(mode, base) {
  const ids = [...run.keys()];
  const fastest = stats => ids.reduce((a,b)=>stats[a].medianUs<=stats[b].medianUs?a:b);
  const sample = fixtures => {
    const times = measure(mode,fixtures,20);
    return Object.fromEntries(ids.map(id=>[id,summary(times[id])]));
  };
  measure(mode,[base],8);
  const train = sample([base]), selected = fastest(train);
  // Same synthetic mutations as decision/test.cjs. Never install them as policies.
  const wider = structuredClone(desk), known = structuredClone(desk);
  wider.rules[0].allow.push(1);
  known.economics[2].base = 'poolUSD';
  const unseen = [fixture(wider),fixture(known)];
  assert.deepEqual([base,...unseen].map(f=>f.checksum),pins);
  assert.throws(()=>readCache(base.cache,unseen[0].policy),/Stale policy/);
  const holdout = sample(unseen), holdoutBest = fastest(holdout);
  return {selected,holdoutBest,regretUs:holdout[selected].medianUs-holdout[holdoutBest].medianUs,
    holdoutChecksums:unseen.map(f=>f.checksum),
    byProvider:Object.fromEntries(ids.map(id=>[id,{train:train[id],holdout:holdout[id]}]))};
}
function main(dir) {
  native(dir,'rust');
  native(dir,'blood');
  const base = fixture(desk);
  assert.equal(base.checksum,pins[0]);
  assert.equal(base.expected.filter(v=>v===0).length,4);
  const edited = Buffer.from(base.expected);
  edited[0] ^= 1;
  assert.throws(()=>confirm(edited,base.expected),/Wrong masks/);
  assert.throws(()=>confirm(edited.subarray(1),base.expected),/Wrong masks/);
  assert.throws(()=>requireReady('external'),/untrusted/);
  for(const id of Object.keys(providers)) if(!run.has(id)) assert.throws(()=>requireReady(id));
  const profiles = {cold:round('cold',base),reuse:round('reuse',base)};
  return {schema:'ah1/providers/1',environment:{node:process.version,os:os.platform(),
    arch:os.arch(),cpu:os.cpus()[0]?.model},rows:324,checksum:base.checksum,policy:base.policy,
    checks:{allMasks:true,corruptionRejected:true,truncationRejected:true,
      unknownRejected:true,staleCacheRejected:true},
    method:'Microseconds per 324-mask batch. Fastest training median after 8 warmups. '+
      '20 training trials, 20 held-out trials alternating expanded media and known fee. '+
      'JS computes masks directly. AH/1 cold includes full table creation. Reuse copies a prepared '+
      'table for a preidentified policy. Native includes bridge and launch. Exact verification '+
      'outside timers. No compiler cost in trial times. This measures delivery paths, not language speed.',
    providers,profiles};
}
const dir = fs.mkdtempSync(join(os.tmpdir(),'ah4-providers-'));
try { console.log(JSON.stringify(main(dir))); }
finally { fs.rmSync(dir,{recursive:true,force:true}); }
