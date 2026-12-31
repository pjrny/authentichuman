'use strict';
// One identical in-process procedure runs in Node and an offline, empty Chrome page.
// Both use V8. No DOM mutation, painting, startup, subprocess or model call is timed.
const fs=require('node:fs'),os=require('node:os'),path=require('node:path');
const assert=require('node:assert/strict'),{execFileSync}=require('node:child_process');
const {chromium}=require('playwright-core');
const engine=require('../../generation-1/src/desk-engine.js');
const spec=engine.validateDesk(require('../../generation-1/desk.json'));
const {table,specialize}=require('../../benchmark-lab/table.cjs');
const read=file=>fs.readFileSync(path.resolve(__dirname,file),'utf8').replaceAll('\r\n','\n');

function compile(){
  const source=read('native/matched.rs');
  const prefix=source.split('fn main() -> io::Result<()>')[0];
  assert(prefix.length<source.length,'Rust CLI changed');
  const lib=prefix.replace('use std::io::{self, Read};','')+
    '#[no_mangle]\npub extern "C" fn passes(count:u32, seed:u32)->u32 {\n'+
    'let mut acc=u64::from(seed); for _ in 0..count {acc=checksum(acc);} acc as u32\n}\n';
  const dir=fs.mkdtempSync(path.join(os.tmpdir(),'ah-wasm-'));
  try{
    const output=path.join(dir,'matched.wasm'),start=performance.now();
    execFileSync('rustc',['--edition=2021','--crate-type=cdylib','--target=wasm32-unknown-unknown',
      '-O','--crate-name=ah_matched','-o',output,'-'],{input:lib,timeout:60000});
    return {rustCompileMs:+(performance.now()-start).toFixed(3),wasm:fs.readFileSync(output)};
  }finally{fs.rmSync(dir,{recursive:true,force:true})}
}

async function trial({wasm,spec,original,compiled}){
  // Evaluate only the two fixed, trusted repository engines. No user scripts.
  const load=source=>Function('module',source+'\nreturn DeskEngine;')(undefined);
  const reference=load(original),lookup=load(compiled);
  const bytes=Uint8Array.from(atob(wasm),c=>c.charCodeAt(0));
  const start=performance.now();
  const built=await WebAssembly.instantiate(bytes,{});
  const compileAndInstantiateMs=+(performance.now()-start).toFixed(3);
  const rustWasm=built.instance.exports.passes;
  // Every intermediate integer fits exactly in a JS Number (< 2^53).
  function js(count,acc){
    const mod=1000000007;
    for(let pass=0;pass<count;pass++){
      for(let s=0;s<8;s++)for(let t=0;t<6;t++)
      for(let a=0;a<5;a++)for(let c=0;c<5;c++)
      for(let i=0;i<7;i++)for(let m=0;m<5;m++)
      for(let live=0;live<2;live++)for(let counter=0;counter<2;counter++){
        let score=s+2*t+3*a+5*c+7*i+11*m;
        if(s>=1&&s<=6&&t>=1&&t<=4&&a>=1&&a<=3&&c>=1&&c<=3&&i>=1&&i<=5&&m>=1&&m<=3)score+=100;
        if(i>=4||live===1||counter===1)score+=10;
        acc=(acc*31+score)%mod;
      }
      for(let tool=0;tool<2;tool++)for(let interactive=0;interactive<2;interactive++)
        acc=(acc*31+(interactive?3:tool?2:1))%mod;
      for(let i=0;i<7;i++)for(const date of [20261030,20261207,20261230,20270101])
        acc=(acc*31+(i*100000000+date)%mod)%mod;
      for(const value of [5,6,18])acc=(acc*31+value)%mod;
    }
    return acc;
  }
  function equal(x,y){if(x!==y)throw Error('parity failure '+x+' vs '+y)}
  for(const [n,seed,want] of [[0,42,42],[1,7,261877425],[2,89,26009162],[5,255,760370077]])
    for(const fn of [js,rustWasm])equal(fn(n,seed),want);
  const choices=[];
  function expand(row,k){
    if(k===spec.fields.length){choices.push(row);return}
    const f=spec.fields[k];
    f.values.forEach((_,i)=>expand({...row,[f.key]:i},k+1));
  }
  expand({},0);equal(choices.length,324);
  let blocked=0;
  for(const choice of choices){
    const a=reference.evaluate(spec,choice,1),b=lookup.evaluate(spec,choice,1);
    equal(JSON.stringify(a),JSON.stringify(b));
    if(a.state==='blocked')blocked++;
  }
  equal(blocked,320);
  const deskLoops=32;
  function desk(fn){
    let sum=0;
    for(let n=0;n<deskLoops;n++)for(const choice of choices){
      const v=fn(spec,choice,1);
      sum+=v.reasons.length+v.state.charCodeAt(0)+(v.request.fee.creatorCents??-1);
    }
    return sum;
  }
  // 24 chained calls validated against the fixed affine recurrence of the v1 checksum.
  const batch=24,deskCalls=deskLoops*choices.length;
  const deskSum=desk(reference.evaluate),target=386443278;
  function measure(tasks,want,scale){
    const keys=Object.keys(tasks),raw=Object.fromEntries(keys.map(k=>[k,[]]));
    for(let n=-3;n<31;n++){
      for(const key of n%2?[...keys].reverse():keys){
        const run=tasks[key],t=performance.now(),v=run(),ms=performance.now()-t;
        equal(v,want);
        if(n>=0)raw[key].push(+(ms*scale).toFixed(6));
      }
    }
    const summary={};
    for(const k of keys){
      const sorted=[...raw[k]].sort((a,b)=>a-b);
      summary[k]=[7,15,23].map(i=>sorted[i]);
    }
    return {summary,raw};
  }
  const kernelMs=measure({js:()=>js(batch,7),rustWasm:()=>rustWasm(batch,7)},target,1/batch);
  const deskUs=measure({reference:()=>desk(reference.evaluate),lookup:()=>desk(lookup.evaluate)},deskSum,1000/deskCalls);
  return {compileAndInstantiateMs,batch,checksumAfter24:target,kernelMs,deskCalls,blocked,deskSum,deskUs};
}

async function main(){
  const {rustCompileMs,wasm}=compile();
  const original=read('../../generation-1/src/desk-engine.js');
  const compiled=specialize(original,table(spec,engine));
  const input={wasm:wasm.toString('base64'),spec,original,compiled};
  const node=await trial(input);
  const browser=await chromium.launch({headless:true,...(process.env.AH_CHROME?
    {executablePath:process.env.AH_CHROME}:{channel:'chrome'})});
  try{
    const page=await browser.newPage();
    await page.context().setOffline(true);
    const chrome=await page.evaluate(trial,input);
    assert.equal(chrome.deskSum,node.deskSum);
    const result={run:process.env.GITHUB_RUN_ID,commit:process.env.GITHUB_SHA,
      nodeVersion:process.version,browserVersion:browser.version(),
      rustCompileMs,wasmBytes:wasm.length,rounds:31,warmups:3,summary:['q1','median','q3'],node,chrome};
    console.log('BROWSER_BEGIN');
    for(const entry of Object.entries(result))console.log(JSON.stringify(entry));
    console.log('BROWSER_END');
  }finally{await browser.close()}
}
main().catch(e=>{console.error(e);process.exitCode=1});
