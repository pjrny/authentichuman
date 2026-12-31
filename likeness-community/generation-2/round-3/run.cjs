'use strict';
const fs=require('node:fs'),os=require('node:os'),assert=require('node:assert/strict');
const {Worker,isMainThread,parentPort,workerData}=require('node:worker_threads');
const {publish,executor,variants,plan,hypergraph,hash}=require('./discovery.cjs');
const {Language:fixed}=require('../../benchmark-lab/plain.js');
const read=name=>fs.readFileSync(__dirname+'/'+name);
const practice=require('./eval/open.json');
const seal='6d4c24088ff8b104277d37ce761ffcb64c3377c285d979f242438dd9ae048a97';
const qtile=x=>{const a=x.slice().sort((x,y)=>x-y);return [.25,.5,.75].map(f=>+a[Math.floor(f*a.length)].toFixed(3))};
const sumUsage=(a,b)=>Object.fromEntries(Object.entries(a).map(([k,v])=>[k,v+b[k]]));
const bare=({id,text,op,revision,values})=>({id,text,op,revision,values});
function local(mode,store){
 let client;
 return (batch,reset)=>{
  if(reset)client=executor(mode,store,practice);
  const results=batch.map(client.dispatch);
  return {results,usage:{...client.usage}};
 };
}
if(!isMainThread){
 for(const blob of Object.values(workerData))blob.bytes=Buffer.from(blob.bytes);
 const run=local('C',workerData);
 parentPort.on('message',({batch,reset})=>parentPort.postMessage(run(batch,reset)));
 parentPort.postMessage(true);
}
async function parallel(store,workers){
 const pool=await Promise.all([0,1].map(()=>new Promise((resolve,reject)=>{
  const t=new Worker(__filename,{workerData:store});
  workers.push(t);t.once('error',reject);t.once('message',()=>resolve(t));
 })));
 return async (batch,reset)=>{
  const reply=await Promise.all(pool.map((t,i)=>new Promise((resolve,reject)=>{
   const fail=e=>reject(e);t.once('error',fail);
   t.once('message',v=>{t.removeListener('error',fail);resolve(v)});
   t.postMessage({batch:batch.filter((_,n)=>n%2===i),reset});
  })));
  return {results:batch.map((_,i)=>reply[i%2].results[i>>1]),usage:sumUsage(reply[0].usage,reply[1].usage)};
 };
}
function verifyControls(store){
 const d=JSON.parse(store.directory.bytes);
 const select=hypergraph([...d.skills,d.skills[0]]);
 assert.equal(select(d.skills[0].fields.map(f=>f[0])).length,2);
 let rejected=0,edges=0;
 for(const s of d.skills){
  const c=JSON.parse(store[s.id+'.card'].bytes),waves=plan(c,s);
  const rev=structuredClone(c);rev.edges.reverse();assert.deepEqual(plan(rev,s),waves);
  const ids=new Set(c.edges.map(e=>e[0]));
  edges+=c.edges.flatMap(e=>e[2]).filter(x=>ids.has(x)).length;
  for(const mutate of [a=>a.language='ah/2',a=>a.effects=['grant'],a=>a.revision=2,
     a=>a.edges[0][2].push('missing'),a=>a.edges[0][2].push(a.edges[0][0]),
     a=>a.externalProviders.push('new-tool'),a=>a.edges[0][1]='unknown']){
   const t=structuredClone(c);mutate(t);
   assert.throws(()=>plan(t,s));rejected++;
  }
  const fake=card=>{
   const bytes=Buffer.from(JSON.stringify(card));
   return executor('D',{...store,[s.id+'.card']:{...store[s.id+'.card'],bytes,sha:hash(bytes)}},practice);
  };
  const query={op:'run',revision:1,values:Object.fromEntries(s.fields.map(([k,t])=>
   [k,t==='check'?false:t==='filehash'?'a'.repeat(64):t==='digest'?'':0]))};
  const reversedResult=fake(rev).dispatch(query);
  assert.equal(reversedResult.state,'ok');
  assert.deepEqual(reversedResult,executor('D',store,practice).dispatch(query));
  assert.throws(()=>fake({...c,outputs:[]}).dispatch(query),/different outputs/);
  const bad=Buffer.from(store[s.id].bytes);bad[bad.length-1]^=1;
  const client=executor('C',{...store,[s.id]:{...store[s.id],bytes:bad}},practice);
  assert.throws(()=>client.dispatch({op:'run',values:Object.fromEntries(s.fields.map(f=>[f[0],0])),revision:1}),/changed artifact/);
 }
 assert.equal(edges,25);return {edges,rejected,tampered:6,reorderedLoaded:6,mismatchedOutputsRejected:6,ambiguousCandidates:2};
}
function oracle(q){
 const {state,skill}=q.expected;
 let output;
 if(state==='ok'||state==='invalid'){
  const mod=require('../../generation-1/community.ah.json').modules.find(m=>m.key===skill);
  if(state==='ok')output=fixed.run(mod,q.values);
  else assert.throws(()=>fixed.run(mod,q.values));
 }
 return {state,skill,output};
}
function check(task,v){
 const {state,skill,output}=v;
 assert.deepEqual({state,skill,output},task.answer,task.id);
 if(output)assert.deepEqual(output.effects,[]);
 if(state==='info')assert(v.goal&&v.estimatedBoundUs>0&&v.payloadBytes>0);
}
async function main(){
 const hold=read('eval/sealed.json');
 assert.equal(hash(hold),seal,'changed holdout');
 const all=[...practice,...JSON.parse(hold)];
 assert.equal(new Set(all.map(q=>q.id)).size,40);
 const requests=all.map(bare),tasks=all.map(q=>({id:q.id,answer:oracle(q)}));
 const store=publish(),modes=Object.keys(variants),workers=[];
 const checks=verifyControls(store);
 const rows={},trace=[];
 const raw={};
 const trainingNames=new Set(practice.map(q=>q.id));
 const cold={},steady={};
 let seed=34891;
 function shuffle(xs){
  const order=xs.slice();
  for(let i=order.length-1;i>0;i--){
   seed=(Math.imul(seed,1664525)+1013904223)>>>0;
   const j=seed%(i+1);[order[i],order[j]]=[order[j],order[i]];
  }
  return order;
 }
 const start=performance.now();
 try{
  const pool=await parallel(store,workers);
  const poolSetupMs=+(performance.now()-start).toFixed(3);
  const runners=Object.fromEntries(modes.map(m=>[m,m==='E'?pool:local(m,store)]));
  for(const mode of modes){
   const response=await runners[mode](requests,true);
   response.results.forEach((v,i)=>check(tasks[i],v));
   rows[mode]={title:variants[mode],correct:40,held:20,externalEffects:0,session:response.usage};
   raw[mode]={cold:[],warm:[]};
   if(mode==='H')for(const [i,v] of response.results.entries()){
    const req=all[i];
    trace.push({id:req.id,part:trainingNames.has(req.id)?'practice':'held',category:req.category,op:req.op,
      state:v.state,skill:v.skill,proposed:v.proposal??null,expectedWarmUs:v.estimatedBoundUs??null});
   }
  }
  // All modes see the same order for each block. Pair the two-worker
  // scheduling lane by position and reassemble in caller order.
  const rounds=21,loops=6;
  for(let iter=-4;iter<rounds;iter++){
   const order=shuffle(requests.map((_,i)=>i)),batch=order.map(i=>requests[i]);
   for(const mode of shuffle(modes)){
    const run=runners[mode];
    const t0=performance.now(),first=await run(batch,true),t1=performance.now();
    let last;
    const t2=performance.now();
    for(let i=0;i<loops;i++)last=await run(batch,false);
    const t3=performance.now();
    for(const [j,idx] of order.entries()){
     check(tasks[idx],first.results[j]);check(tasks[idx],last.results[j]);
    }
    if(iter>=0){
     raw[mode].cold.push(+((t1-t0)*1000/40).toFixed(4));
     raw[mode].warm.push(+((t3-t2)*1000/(40*loops)).toFixed(4));
    }
   }
  }
  for(const mode of modes){
   rows[mode].cold=qtile(raw[mode].cold);rows[mode].warm=qtile(raw[mode].warm);
  }
  const model={};
  for(const part of ['practice','held']){
   const eligible=trace.filter(r=>r.part===part&&r.skill!==null);
   model[part]={eligible:eligible.length,top1:eligible.filter(r=>r.skill===r.proposed).length,
    abstain:eligible.filter(r=>!r.proposed).length};
  }
  // Fresh client per request. The workers implement C with sharding
  // inside a session. A single query is sent to a single worker.
  const snapshots=[];
  for(const q of requests){
   const snapshot={id:q.id};
   for(const mode of ['A','C','G']){
    const c=executor(mode,store,practice);const result=c.dispatch(q);
    if(['denied','stale'].includes(result.state))assert.equal(c.usage.raw,0);
    if(mode!=='A'&&['info','clarify'].includes(result.state))assert.equal(c.usage.packets,0);
    snapshot[mode]={gzip:c.usage.gzip,packets:c.usage.packets};
   }
   snapshots.push(snapshot);
  }
  const standalone={};
  for(const k of ['A','C','G'])standalone[k]={
    gzip:snapshots.reduce((a,r)=>a+r[k].gzip,0),packets:snapshots.reduce((a,r)=>a+r[k].packets,0)
  };
  const cases=Object.fromEntries([...new Set(trace.map(v=>v.state))].map(k=>[k,trace.filter(v=>v.state===k).length]));
  const report={schema:'ah/2.3-discovery',node:process.version,cpu:os.cpus()[0].model,
    commitment:seal,rounds,warmup:4,loops,seed:34891,poolSetupMs,run:process.env.GITHUB_RUN_ID||null,
    commit:process.env.GITHUB_SHA||null,units:'microseconds per request, batch means Q1/median/Q3',cases,
    checks,standalone,rows,model,trace,snapshots,raw,
    files:Object.fromEntries(['discovery.cjs','run.cjs','eval/open.json','eval/sealed.json'].map(f=>[f,hash(read(f))]))};
  console.log(JSON.stringify(report));
 }finally{await Promise.all(workers.map(w=>w.terminate()))}
}
if(isMainThread)main().catch(e=>{console.error(e);process.exitCode=1});
