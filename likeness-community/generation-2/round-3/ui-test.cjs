'use strict';
const {chromium}=require('playwright-core'),assert=require('node:assert/strict');
const path=require('node:path'),{pathToFileURL}=require('node:url');
async function main(){
 const browser=await chromium.launch({headless:true,executablePath:process.env.AH_CHROME||'google-chrome'});
 try{
  const p=await browser.newPage();
  const errors=[];
  p.on('pageerror',e=>errors.push(e.message));
  p.on('request',r=>{if(r.url().startsWith('http'))errors.push(r.url())});
  p.setDefaultTimeout(4000);await p.context().setOffline(true);
  await p.goto(pathToFileURL(path.resolve(process.argv[2])).href);
  const get=id=>p.locator('#'+id),tab=k=>p.locator('[data-tab="'+k+'"]').click();
  assert.deepEqual(errors,[]);
  const intake=require('./results/intake.json');
  for(const c of intake.cases){
   await get('case').selectOption(c.id);
   const receipt=JSON.parse(await get('machine').textContent());
   assert.equal(receipt.state,c.scoped.state);
   assert.equal(await get('policy').isVisible(),c.scoped.state==='ready');
   if(receipt.screen)assert.deepEqual(receipt.screen.output.effects,[]);
  }
  await get('case').selectOption('I02');
  assert.match(await get('feedback').textContent(),/below/);
  await get('fee').fill('600');
  assert.match(await get('feedback').textContent(),/Within/);
  await tab('stop');
  assert.equal(await p.locator('[data-jump]').count(),7);
  await p.locator('[data-jump="I08"]').click();
  assert.equal(await get('case').inputValue(),'I08');
  assert.match(await get('outcome').textContent(),/withdrawal/);
  await tab('route');
  for(const row of require('./results/discovery.json').trace){
   await get('request').selectOption(row.id);
   assert((await get('routing').textContent()).includes(row.state));
  }
  await tab('tools');
  assert((await get('royalty').textContent()).includes('$50.00 difference'));
  await get('paid').fill('300');
  assert((await get('royalty').textContent()).includes('$0.00 difference'));
  await get('rate').fill('101');
  assert.match(await get('royalty').textContent(),/percentage/);
  for(const width of [1280,390]){
   await p.setViewportSize({width,height:820});
   for(const k of ['inbox','stop','route','tools']){
    await tab(k);
    assert(await p.evaluate(()=>document.documentElement.scrollWidth<=window.innerWidth),'overflow '+k);
   }
  }
  assert.deepEqual(errors,[]);
  console.log('Passed 18 folder cases, 40 routing traces, slider changes, royalties and mobile/desktop offline layouts.');
 }finally{await browser.close()}
}
main().catch(e=>{console.error(e);process.exitCode=1});
