'use strict';
const assert=require('node:assert/strict'),fs=require('node:fs'),os=require('node:os');
const {join,resolve}=require('node:path'),{gzipSync,gunzipSync}=require('node:zlib');
const {execFileSync}=require('node:child_process');
const {modes,twoFiles,hash}=require('./generate.cjs');
const root=resolve(process.argv[2]||join(__dirname,'../generation-1'));
const dir=fs.mkdtempSync(join(os.tmpdir(),'ah-lab-'));
const bin=join(dir,'site-rust'),js=process.execPath;
const command=(file,args)=>execFileSync(file,args,{cwd:__dirname,encoding:'utf8',timeout:120000});
const ms=f=>{const start=process.hrtime.bigint();f();return +(Number(process.hrtime.bigint()-start)/1e6).toFixed(3)};
const median=arr=>[...arr].sort((a,b)=>a-b)[arr.length>>1];
function contents(mode){
 const html=fs.readFileSync(join(dir,mode,'index.html'),'utf8');
 const data=JSON.parse(html.match(/<script id="payload" type="application\/json">([^<]+)</)[1]);
 if(mode==='svg'){
   Object.assign(data,JSON.parse(html.match(/<metadata id="programs">([^<]+)</)[1]));
   data.logo=html.match(/<image id="source-logo"[^>]+href="([^"]+)"/)[1];
 }
 if(data.total){
   const catalog=twoFiles(mode)?fs.readFileSync(join(dir,mode,'catalog.json')):
     gunzipSync(Buffer.from(html.match(/id="capsule-data">([^<]+)</)[1],'base64'));
   assert(html.includes(hash(catalog)));
   assert.equal(data.total,350);delete data.total;
   Object.assign(data,JSON.parse(catalog));
 }
 return data;
}
function measure(k){
 const out=join(dir,k);
 return k.startsWith('rust')?ms(()=>command(bin,[root,out,...(k==='rustlazy'?['--lazy']:[])])):ms(()=>command(js,['generate.cjs',k,root,out]));
}
function record(k,files){
 const output={};
 for(const name of twoFiles(k)?['index.html','catalog.json']:['index.html']){
   const b=fs.readFileSync(join(dir,k,name));
   const zip=gzipSync(b,{level:9});
   output[name]={raw:b.length,gzip:zip.length,sha256:hash(b)};
   files['/'+k+'/'+name]=zip;
 }
 return output;
}
async function run(){
 const local=process.argv.includes('--local-check');
 const keys=modes.filter(k=>!local||(!k.startsWith('rust')&&k!=='blood'));
 // All three strides are coprime to nine, so every round includes all sites.
 const order=Array.from({length:local?1:21},(_,i)=>keys.map((_,j)=>keys[(i+j*[1,4,7][Math.floor(i/keys.length)])%keys.length]));
 assert(order.every(round=>new Set(round).size===keys.length));
 const env={node:process.version,zlib:process.versions.zlib,os:os.platform(),arch:os.arch(),cpu:os.cpus()[0].model,commit:process.env.GITHUB_SHA||'local',run:process.env.GITHUB_RUN_ID||null};
 if(!local){
   env.blood=command('blood',['--version']).trim();
   env.bloodGateCompileMs=Number(process.env.AH_GATE_BUILD_MS)||null;
   env.rust=command('rustc',['--version']).trim();
   env.rustCompileMs=ms(()=>command('rustc',['--edition=2021','-O','rust.rs','-o',bin]));
 }
 const variants={},files=Object.create(null);
 for(const k of keys){
   console.log('Build',k);measure(k);
   variants[k]={files:record(k,files),build:[]};
   if(k==='gen1')assert.equal(variants[k].files['index.html'].sha256,'b5aa563460f9cea8c6d7482beed55d9bd3055c780053ba8dabfb8abb7d05cc5c');
   if(k==='blood')assert.deepEqual(variants.blood.files,variants.gen1.files);
   if(k==='rustlazy')assert.deepEqual(variants.rustlazy.files,variants.lazy.files);
   if(k==='rust')assert.deepEqual(variants[k].files,variants.plain.files);
   assert.deepEqual(contents(k),contents('gen1'),k+' payload changed');
 }
 for(const round of order)for(const k of round)variants[k].build.push(measure(k));
 for(const k of keys){
   assert.deepEqual(record(k,files),variants[k].files);
   const v=variants[k];v.buildMs=median(v.build);v.gzipHome=v.files['index.html'].gzip;
   v.gzipFull=v.gzipHome+(v.files['catalog.json']?.gzip||0);
   v.rawFull=Object.values(v.files).reduce((s,f)=>s+f.raw,0);
 }
 const parity=JSON.parse(command(js,['plain-test.cjs',root]));
 const routing=require('./routing-test.cjs')(),compute=require('./compute.cjs')(root);
 const metrics=['homeMs','firstContentfulPaintMs','catalogMs','reopenMs','filterMs'];
 if(!local){
   const {version,samples}=await require('./browser.cjs')(root,dir,files,order);
   env.browser=version;
   for(const k of keys){
     variants[k].samples=samples[k];
     metrics.forEach((name,i)=>variants[k][name]=median(samples[k].map(r=>r[i])));
   }
 }
 const output={env,control:'917b5c6624887934c878c769c413a74eef03bc0b',rounds:order.length,
   sampleColumns:metrics,order:order.map(r=>r.join(' ')),parity,routing,compute,variants};
 console.log('BEGIN_RESULTS');
 console.log(JSON.stringify(output,null,2).replace(/\[\s+(-?[\d.]+(?:,\s+-?[\d.]+)*)\s+\]/g,(_,s)=>'['+s.replace(/\s+/g,'')+']'));
 console.log('END_RESULTS');
 if(process.env.AH_RESULTS)fs.writeFileSync(process.env.AH_RESULTS,JSON.stringify(output,null,2)+'\n',{flag:'wx'});
}
run().catch(e=>{console.error(e);process.exitCode=1}).finally(()=>fs.rmSync(dir,{recursive:true,force:true}));
