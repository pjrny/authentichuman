'use strict';
// Reuse the round-2 Cartesian input and invalid grids, with both old and new runtimes.
const assert=require('node:assert/strict');
const {modules}=require('../../generation-1/community.ah.json');
const lang=require('../../generation-1/src/language.js');
const pinned=require(require('node:path').resolve(process.argv[2],'language.js'));
const plain=require('../../benchmark-lab/plain.js').Language;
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
function cases(m){
  let good=[{}];
  for(const [key,type] of m.fields)good=good.flatMap(x=>samples[type].map(v=>({...x,[key]:v})));
  const bad=[{...good[0],grant:true}];
  for(const [key,type] of m.fields){
    const x={...good[0]};
    delete x[key];bad.push(x);
    for(const value of invalid[type])bad.push({...good[0],[key]:value});
  }
  return {good,bad};
}

const outcome=fn=>{try{return {value:fn()}}catch(e){return {error:e.message}}};
const summary={programs:0,valid:0,invalid:0,rejectedPrograms:0};
const tasks=[];
for(const m of modules){
  const source=structuredClone(m), run=lang.prepare(source);
  const {good,bad}=cases(m), before=pinned.lower(m), now=lang.lower(m);
  assert.deepEqual(before,now);
  source.notes.length=0;source.steps.length=0; // no mutable captures
  for(const x of [...good,...bad]){
    const expected=outcome(()=>pinned.run(before,x));
    for(const test of [()=>plain.run(m,x),()=>lang.run(now,x),()=>run(x)])
      assert.deepEqual(outcome(test),expected);
    if(bad.includes(x)){assert(expected.error);summary.invalid++}
    else{assert(expected.value);summary.valid++}
  }
  for(const bad of [{effects:['send']},{steps:[['fake','execute']]},{revision:'2'},
    {steps:[['loop','not','loop']]}]){
    assert.throws(()=>lang.prepare({...m,...bad}));
    summary.rejectedPrograms++;
  }
  summary.programs++;
  tasks.push({m,good,run,reference:x=>pinned.run(before,x)});
}
let sink=0;
const timings={reference:[],prepared:[],prepareAndRun:[]};
for(let round=0;round<25;round++){
  const modes=Object.keys(timings);
  for(let k=0;k<3;k++){
    const mode=modes[(k+round)%3], count=mode==='prepareAndRun'?300:6000;
    const t=process.hrtime.bigint();
    for(let j=0;j<count;j++){
      const {m,run,reference,good}=tasks[j%tasks.length], x=good[Math.floor(j/tasks.length)%good.length];
      const fn=mode==='prepareAndRun'?lang.prepare(m):mode==='prepared'?run:reference;
      sink+=fn(x).notes.length;
    }
    const us=Number(process.hrtime.bigint()-t)/1000/count;
    if(round>=4)timings[mode].push(+us.toFixed(5));
  }
}
const stats=Object.fromEntries(Object.entries(timings).map(([k,times])=>{
  const s=times.slice().sort((a,b)=>a-b);
  return [k,{q1Us:s[5],medianUs:s[10],q3Us:s[15],samplesUs:times}];
}));
const {reference:r,prepared:p,prepareAndRun:b}=stats;
console.log(JSON.stringify({node:process.version,summary,stats,sink,
  speedup:r.medianUs/p.medianUs,
  estimatedBreakEvenCalls:r.medianUs>p.medianUs?Math.ceil((b.medianUs-p.medianUs)/(r.medianUs-p.medianUs)):null}));