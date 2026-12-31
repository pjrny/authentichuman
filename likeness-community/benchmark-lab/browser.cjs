'use strict';
const assert=require('node:assert/strict'),{pathToFileURL}=require('node:url'),{join}=require('node:path');
const {modes,twoFiles}=require('./generate.cjs');
const {chromium}=require('playwright-core');
const launch=()=>chromium.launch({headless:true,...(process.env.AH_CHROME?{executablePath:process.env.AH_CHROME}:{channel:'chrome'})});
async function check(browser,root,dir,url,mode){
 const online=twoFiles(mode),errors=[],requests=[];
 const p=await browser.newPage({viewport:{width:1360,height:900}});
 p.setDefaultTimeout(7000);
 const target=online?url:pathToFileURL(join(dir,mode,'index.html')).href;
 p.on('pageerror',e=>errors.push(String(e)));
 p.on('console',m=>{if(m.type()==='error')errors.push(m.text())});
 p.on('request',r=>{if(/^https?:/.test(r.url()))requests.push(r.url())});
 async function go(hash){
   await p.evaluate(hash=>{location.hash=hash},hash);
   await p.waitForFunction(hash=>document.getElementById('root').dataset.route===hash,hash);
 }
 try{
   await p.context().setOffline(!online);await p.goto(target);
   await p.locator('.ah-copy').waitFor();assert.equal(await p.locator('.ah-card').count(),3);
   assert(await p.locator('#brandmark').evaluate(n=>n.naturalWidth>0));
   if(mode==='svg'){
     await p.fill('#intent','fees compare');assert.equal(await p.locator('#intent').count(),1);
     assert.equal(await p.locator('.ah-panel .ah-next a').getAttribute('href'),'#service/monetize');
     await p.fill('#intent','voice');assert.equal(await p.locator('.ah-panel .ah-next a').count(),2);
     await p.fill('#intent','search');assert.equal(await p.locator('.ah-panel .ah-next a').getAttribute('href'),'#observatory');
     await p.getByText('Play the map’s audio cue').click();await p.getByText('Play the cue again').waitFor();
     const box=await p.locator('svg[aria-label="Likeness skill map"]').boundingBox();
     await p.mouse.click(box.x+box.width*392/480,box.y+box.height/2);
     await p.waitForFunction(()=>location.hash==='#service/identify');
     await go('home');
   }
   await require(join(root,'tests/desk-browser.cjs'))(p);
   await require(join(root,'tests/observatory.cjs'))(p);
   await go('tools');assert.equal(await p.locator('.ah-card').count(),6);
   await go('service/monetize');assert.match(await p.locator('.ah-answer').innerText(),/\$800/);
   await p.fill('#input-share','120');assert(await p.locator('.ah-result button').isDisabled());
   await p.click('.ah-panel .text');assert.match(await p.locator('.ah-answer').innerText(),/\$650/);
   await go('service/assetid');
   await p.setInputFiles('#input-current',{name:'demo.txt',mimeType:'text/plain',buffer:Buffer.from('abc')});
   await p.locator('.ah-hash').waitFor();const hex=await p.locator('.ah-hash').textContent();
   assert.equal(hex,'ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad');
   await p.fill('#input-previous',hex);assert.match(await p.locator('.ah-answer').innerText(),/fingerprints match/);
   await go('service/protect');await p.check('#input-link');
   await go('service/likeness-agent');await p.check('#input-sign');assert.match(await p.locator('.ah-answer').innerText(),/Withheld/);
   for(const route of ['home','tools','desk','about','skills','observatory','observatory/W160','service/monetize','service/assetid','service/identify','service/bearer-bond','service/likeness-agent','service/protect']){
     await go(route);assert.equal(await p.locator('main h1').count(),1);
     for(const width of [320,390,768,1024,1360]){
       await p.setViewportSize({width,height:900});
       assert(await p.evaluate(()=>document.documentElement.scrollWidth<=innerWidth),mode+' '+route+' overflows at '+width);
     }
   }
   assert.deepEqual(errors,[]);
   assert.deepEqual(requests,online?[target,new URL('catalog.json',target).href]:[]);
   if(online){
     await p.route('**/catalog.json',r=>r.fulfill({status:200,body:'{}'}));
     await p.goto(target+'?mismatch#observatory/W160');
     await p.locator('main[data-route="error"]').waitFor();
     assert.equal(await p.locator('.obs-row').count(),0);
   }
 }catch(e){console.error(mode,errors,requests,(await p.locator('body').innerText()).slice(0,300));throw e}
 finally{await p.close()}
 console.log(mode,'browser passed',online?'HTTP + mismatched file rejected':'offline');
}
async function trial(browser,url,mode){
 const p=await browser.newPage({viewport:{width:1360,height:900}});
 const requests=[];p.on('request',r=>{if(/^https?:/.test(r.url()))requests.push(r.url())});
 try{
   await p.addInitScript(()=>{
     const o=new MutationObserver(()=>{
       if(document.getElementById('root')?.dataset.route==='home'){
         window.readyAt=performance.now();o.disconnect();
       }
     });
     o.observe(document,{subtree:true,attributes:true,attributeFilter:['data-route']});
   });
   await p.goto(url);
   await p.waitForFunction(()=>performance.getEntriesByName('first-contentful-paint').length>0,null,{timeout:5000});
   assert.deepEqual(requests,[url]);
   const result=await p.evaluate(async()=>{
     const root=document.getElementById('root');
     function visit(hash){
       return new Promise((resolve,reject)=>{
         const timer=setTimeout(()=>reject(Error('No route '+hash)),4000);
         const o=new MutationObserver(()=>{
           if(root.dataset.route===hash){
             const t=performance.now()-start;o.disconnect();clearTimeout(timer);resolve(t);
           }
         });
         o.observe(root,{attributes:true,attributeFilter:['data-route']});
         const start=performance.now();location.hash=hash;
       });
     }
     const home=window.readyAt,paint=performance.getEntriesByName('first-contentful-paint')[0].startTime;
     const first=await visit('observatory');
     if(document.querySelectorAll('.obs-row').length!==10)throw Error('incomplete catalog');
     await visit('home');const repeat=await visit('observatory');
     const input=document.querySelector('.obs-q input');
     input.value='W160';
     const start=performance.now();
     input.dispatchEvent(new Event('input',{bubbles:true}));
     const filter=performance.now()-start;
     if(document.querySelectorAll('.obs-row').length!==1)throw Error('Filter did not find W160');
     return [home,paint,first,repeat,filter].map(x=>+x.toFixed(2));
   });
   assert.deepEqual(requests,twoFiles(mode)?[url,new URL('catalog.json',url).href]:[url]);
   return result;
 }finally{await p.close()}
}
async function run(root,dir,files,order){
 const server=require('node:http').createServer((req,res)=>{
   const body=files[req.url.split('?')[0]];
   if(!body){res.writeHead(404);return res.end()}
   res.writeHead(200,{'Content-Type':req.url.endsWith('.json')?'application/json':'text/html; charset=utf-8',
     'Content-Length':body.length,'Content-Encoding':'gzip','Cache-Control':'no-store'});res.end(body);
 });
 const browser=await launch();
 try{
   await new Promise(resolve=>server.listen(0,'127.0.0.1',resolve));
   const url=k=>'http://127.0.0.1:'+server.address().port+'/'+k+'/index.html';
   for(const mode of modes)await check(browser,root,dir,url(mode),mode);
   const samples=Object.fromEntries(modes.map(k=>[k,[]]));
   for(const mode of modes)await trial(browser,url(mode),mode);
   for(const round of order)for(const k of round)samples[k].push(await trial(browser,url(k),k));
   return {version:browser.version(),samples};
 }finally{server.close();await browser.close()}
}
module.exports=run;
