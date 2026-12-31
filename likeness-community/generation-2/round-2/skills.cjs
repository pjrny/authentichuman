'use strict';
const assert=require('node:assert/strict');
const {gzipSync}=require('node:zlib');
const {createHash}=require('node:crypto');
const os=require('node:os');
const {modules}=require('../../generation-1/community.ah.json');
const lang=require('../../generation-1/src/language.js');
const direct=require('../../benchmark-lab/plain.js').Language;
const bind=require('./bind.cjs');
const {formats,encode,decode}=require('./formats.cjs');
const trace=require('./trace.cjs');
// Keep the original Generation 1 grids. These are tests, not traffic frequencies.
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
const hash=b=>createHash('sha256').update(b).digest('hex');
const gzip=b=>gzipSync(b,{level:9}).length;
const trials=21, warmup=4, encN=128, execN=3600, badN=160;
const tasks=[], data={}, runs={};
const stats={programs:0,valid:0,invalid:0,parity:0,rejected:0,roundTrips:0,versions:0,
  truncations:0,changedBytes:0,invalidPrograms:0,boundParity:0,boundRejected:0};
let sink=0, seed=720348;
function schedule(k,n,fn){
  runs[k]=[];
  tasks.push(record=>{
    let sum=0;
    const t=process.hrtime.bigint();
    for(let j=0;j<n;j++)sum+=fn(j);
    const us=Number(process.hrtime.bigint()-t)/1000/n;
    sink=(sink+sum)>>>0;
    if(record)runs[k].push(+us.toFixed(5));
  });
}
function errorOf(fn){
  try{fn();}catch(e){return e.message;}
  assert.fail('bad input accepted');
}
function benchSkill(m){
  const {good,bad}=cases(m), p=lang.lower(m);
  const fns={plain:x=>direct.run(m,x),ah1:x=>lang.run(p,x),bound:bind(m)};
  const valid=good.map(fns.plain), errors=bad.map(x=>errorOf(()=>fns.plain(x)));
  stats.programs++;stats.valid+=good.length;stats.invalid+=bad.length;
  good.forEach((x,i)=>{assert.deepEqual(fns.bound(x),valid[i]);stats.boundParity++;});
  bad.forEach((x,i)=>{assert.equal(errorOf(()=>fns.bound(x)),errors[i]);stats.boundRejected++;});
  // Probe only during validation. Timed programs contain no extra note rules.
  const bools=p.steps.map(a=>a[0]).filter(k=>p.types[k]==='bool');
  const probe={...p,notes:bools.map(k=>[true,k,k])};
  const observed=good.map(x=>lang.run(probe,x).notes);
  const counts=Object.fromEntries(bools.map(k=>[k,observed.filter(v=>v.includes(k)).length]));
  const info=data[m.key]={valid:good.length,invalid:bad.length,executionOrder:p.steps.map(s=>s[0]),
    statementTrue:counts,noteHits:m.notes.map(n=>valid.filter(v=>v.notes.includes(n[2])).length),formats:{}};
  assert(info.noteHits.every(n=>n>0));
  for(const kind of formats){
    const {bytes,logic}=encode(m,kind), digest=hash(bytes);
    const q=decode(bytes,kind);
    assert.deepEqual(q,m);assert.deepEqual(encode(q,kind).bytes,bytes);
    stats.roundTrips++;
    const program=lang.lower(q);
    for(const [i,x] of good.entries()){
      assert.deepEqual(lang.run(program,x),valid[i]);stats.parity++;
    }
    bad.forEach((x,i)=>{assert.equal(errorOf(()=>lang.run(program,x)),errors[i]);stats.rejected++;});
    assert.throws(()=>decode(bytes.subarray(0,-1),kind));stats.truncations++;
    const v=Buffer.from(bytes);v[4]=255;
    assert.throws(()=>decode(v,kind));stats.versions++;
    // Independently pinned digest is required. The plain format is not a signature.
    const changed=Buffer.from(bytes);changed[changed.length-1]^=1;
    assert.notEqual(hash(changed),digest);stats.changedBytes++;
    info.formats[kind]={bytes:bytes.length,logic:logic.length,gzip:gzip(bytes),hash:digest};
    const id=m.key+'/'+kind;
    schedule(id+'/write',encN,()=>encode(m,kind).bytes.length);
    schedule(id+'/load',encN,()=>lang.lower(decode(bytes,kind)).steps.length);
  }
  for(const change of [
    t=>t.effects.push('grant'),t=>t.steps[0][1]='unknown-op',
    t=>t.steps[0][2]='missing', t=>t.steps[0][2]=t.steps[0][0],
    t=>t.steps.push(t.steps[0]), t=>t.notes[0][1]='undefined-output'
  ]){
    const t=structuredClone(m);change(t);
    assert.throws(()=>lang.lower(t));assert.throws(()=>bind(t));stats.invalidPrograms++;
  }
  for(const [name,fn] of Object.entries(fns)){
    schedule(m.key+'/'+name+'/ok',Math.ceil(execN/good.length)*good.length,i=>{
      const v=fn(good[i%good.length]);
      return v.notes.length+v.amounts.length+(v.amounts[0]?.[1]||0)+v.effects.length;
    });
    schedule(m.key+'/'+name+'/bad',Math.ceil(badN/bad.length)*bad.length,i=>{
      try{fn(bad[i%bad.length]);}catch(e){return e.message.length;}
      throw Error('invalid accepted');
    });
  }
  schedule(m.key+'/bind',encN,()=>bind(m).length);
  schedule(m.key+'/lower',encN,()=>lang.lower(m).steps.length);
}
function main(){
  for(const m of modules)benchSkill(m);
  assert.deepEqual([stats.programs,stats.valid,stats.invalid,stats.parity,stats.rejected],
    [6,1118,138,7826,966]);
  const desk=trace();
  for(let r=-warmup;r<trials;r++){
    for(let i=tasks.length-1;i>0;i--){
      seed=(Math.imul(1664525,seed)+1013904223)>>>0;
      const j=Math.floor((seed/2**32)*(i+1));
      [tasks[i],tasks[j]]=[tasks[j],tasks[i]];
    }
    for(const task of tasks)task(r>=0);
  }
  const summary={};
  for(const [k,series] of Object.entries(runs)){
    const sorted=[...series].sort((a,b)=>a-b);
    summary[k]=[sorted[5],sorted[10],sorted[15]];
  }
  const env={commit:process.env.GITHUB_SHA,run:process.env.GITHUB_RUN_ID,node:process.version,
    cpu:os.cpus()[0].model,units:'microseconds per call',spread:['q1','median','q3'],
    trials,warmup,encN,minimumValid:execN,minimumInvalid:badN,shuffleSeed:720348,sink};
  console.log('SKILLS_BEGIN');
  for(const entry of Object.entries({env,stats,desk,...data}))console.log(JSON.stringify(entry));
  for(const k of Object.keys(summary))console.log(JSON.stringify(['time/'+k,[summary[k],runs[k]]]));
  console.log('SKILLS_END');
}
if (require.main===module)main();
