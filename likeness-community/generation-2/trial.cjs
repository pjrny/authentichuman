'use strict';
// Compare the four definitions with the same rules, browser and workload.
const assert=require('node:assert/strict'),fs=require('node:fs'),os=require('node:os');
const {resolve,join}=require('node:path');
const {execFileSync}=require('node:child_process');
const {gzipSync}=require('node:zlib');
const {root,hash,build,confirm}=require('./build.cjs');
const {profiles,plan,inspect}=require('./planner.cjs');
const {modes:oldModes,twoFiles:oldSplit}=require('../benchmark-lab/generate.cjs');
// A control must continue to use its historical site sources. Verify both
// rendered digests against run-03 even when supplied an explicit checkout.
const controlRoot=process.env.AH_CONTROL_ROOT?resolve(process.env.AH_CONTROL_ROOT):root;
const controls=['split','rustlazy'],defs=Object.keys(profiles),keys=[...controls,...defs];
const g1=require('../benchmark-lab/results/run-03.json');
const engine=require('../generation-1/src/desk-engine.js');
const {table}=require('../benchmark-lab/table.cjs');
const cmd=(file,args)=>execFileSync(file,args,{encoding:'utf8',timeout:60000,windowsHide:true});
const fields=['homeMs','paintMs','catalogMs','repeatMs','filterMs'];
const nn=x=>Number(x.toFixed(5));
function stats(a){
  const s=[...a].sort((x,y)=>x-y);
  return [s[5],s[10],s[15]].map(nn);
}
// The original driver captures its mode list at require time. Provide the six
// split sites in this test process and put the original exports back immediately.
function browserDriver(){
  const mod=require('../benchmark-lab/generate.cjs');
  try{
    mod.modes=keys;
    mod.twoFiles=k=>keys.includes(k);
    return require('../benchmark-lab/browser.cjs');
  }finally{mod.modes=oldModes;mod.twoFiles=oldSplit}
}
function artifact(dir,name,web){
  const result={};
  for(const file of ['index.html','catalog.json']){
    const bytes=fs.readFileSync(join(dir,file)),zip=gzipSync(bytes,{level:9});
    result[file]={raw:bytes.length,gzip:zip.length,sha256:hash(bytes)};
    if(web)web['/'+name+'/'+file]=zip;
  }
  return result;
}
function checks(){
  const base=profiles.outcome;
  const invalid=[{...base,decision:'agent'},{...base,externalEffects:['grant']},
    {...base,human:'skip'},{...base,schema:'ah-boundary/2'},
    {...base,groups:base.groups.slice(1)},{...base,groups:[...base.groups].reverse()},
    {...base,groups:[...base.groups,...base.groups]},{...base,groups:base.groups.slice(0,-1)}];
  invalid.forEach(x=>assert.throws(()=>plan(x)));
  const spec=engine.validateDesk(require('../generation-1/desk.json'));
  const good=table(spec,engine);
  const bytes=Buffer.from(good.masks,'base64');bytes[1]^=8;
  assert.throws(()=>confirm({desk:spec},{...good,masks:bytes.toString('base64')}));
  return {negativePlanTests:invalid.length,changedMaskRejected:true};
}
function orderOf(round,items){
  const shift=round%items.length,sign=Math.floor(round/items.length)%2===0?1:-1;
  return items.map((_,j)=>items[(shift+sign*j+items.length)%items.length]);
}
function planning(){
  const info={},samples={},texts={};
  for(const id of defs){
    const d=profiles[id];texts[id]=JSON.stringify(d);
    info[id]={...inspect(d),definitionBytes:Buffer.byteLength(texts[id])};
    samples[id]=[];
  }
  let guard=0;
  for(let n=-3;n<21;n++)for(const id of orderOf(n+defs.length,defs)){
    const t=process.hrtime.bigint();
    for(let i=0;i<1000;i++)guard+=plan(JSON.parse(texts[id])).contracts.length;
    const per=Number(process.hrtime.bigint()-t)/1e6;
    if(n>=0)samples[id].push(nn(per)); // ns / (1,000 calls x 1,000 ns per us)
  }
  assert(guard>0);
  for(const id of defs)Object.assign(info[id],{resolveUs:stats(samples[id]),resolveSamplesUs:samples[id]});
  return info;
}
async function run(temp){
  const web=Object.create(null),results={},shapes=planning(),tests=checks();
  const order=Array.from({length:21},(_,i)=>orderOf(i,keys));
  const env={node:process.version,os:os.platform(),cpu:os.cpus()[0].model,
    blood:cmd('blood',['--version']).trim(),rust:cmd('rustc',['--version']).trim(),
    compileMs:JSON.parse(process.env.AH_COMPILE||'{}'),commit:process.env.GITHUB_SHA,run:process.env.GITHUB_RUN_ID};
  const emit=(id,out)=>{
    const t=process.hrtime.bigint();
    let trace;
    if(id==='split')cmd(process.execPath,[resolve(__dirname,'../benchmark-lab/generate.cjs'),'split',controlRoot,out]);
    else if(id==='rustlazy')cmd(process.env.AH_RUST_G1,[controlRoot,out,'--lazy']);
    else trace=JSON.parse(cmd(process.execPath,[join(__dirname,'build.cjs'),id,out]));
    return {ms:nn(Number(process.hrtime.bigint()-t)/1e6),trace};
  };
  for(const id of keys){
    const out=join(temp,id);
    const warm=emit(id,out);
    const files=artifact(out,id,web);
    results[id]={files,wall:[],parts:[],rendererInputBytes:warm.trace?.wireBytes??null};
    if(controls.includes(id)){
      for(const f of Object.keys(files))assert.equal(files[f].sha256,g1.variants[id].files[f].sha256,'holdover drift');
    }else{
      assert.deepEqual(files,results.outcome.files,'Grouping changed the website');
      assert.deepEqual(files['catalog.json'],results.split.files['catalog.json']);
      const first=await build(profiles[id],join(temp,'blood-'+id));
      const swap=await build({...profiles[id],decision:'reference'},join(temp,'js-'+id),first);
      assert.deepEqual(first.receipt,swap.receipt,'Replacing Blood changed output');
      assert.deepEqual(Object.keys(swap.ms),shapes[id].recomputeAtSkillGranularity);
      shapes[id].swapMatched=true;
    }
  }
  for(const [n,round] of order.entries())for(const id of round){
    const out=join(temp,String(n),id);
    const {ms,trace}=emit(id,out);
    const v=results[id];v.wall.push(ms);
    if(trace)v.parts.push([trace.resolveMs,...Object.values(trace.ms)].map(nn));
    for(const f of ['index.html','catalog.json']){
      assert.equal(hash(fs.readFileSync(join(out,f))),v.files[f].sha256,'output drift');
    }
  }
  const browser=await browserDriver()(root,temp,web,order);
  env.browser=browser.version;
  for(const id of keys){
    const v=results[id];
    v.browser=browser.samples[id];
    v.buildMs=stats(v.wall);
    for(const [i,key] of fields.entries())v[key]=stats(v.browser.map(x=>x[i]));
  }
  const receipt={env,controls,definitions:shapes,tests,order,fields,
    partMs:['resolve','read','lower','decide','confirm','bind','render','delivery'],
    summaryFormat:['q1','median','q3'],results};
  console.log('GEN2_BEGIN');
  console.log(JSON.stringify(receipt,null,2).replace(/\[\s+(-?[\d.]+(?:,\s+-?[\d.]+)*)\s+\]/g,(_,s)=>'['+s.replace(/\s+/g,'')+']'));
  console.log('GEN2_END');
  if(process.env.AH_RECEIPT)fs.writeFileSync(process.env.AH_RECEIPT,JSON.stringify(receipt,null,2)+'\n',{flag:'wx'});
}
const tmp=fs.mkdtempSync(join(os.tmpdir(),'gen2-lab-'));
run(tmp).catch(e=>{console.error(e);process.exitCode=1}).finally(()=>fs.rmSync(tmp,{recursive:true,force:true}));