'use strict';
const assert=require('node:assert/strict');
const path=require('node:path'),{pathToFileURL}=require('node:url');
const {chromium}=require('playwright-core');
async function main(){
 const browser=await chromium.launch({headless:true,...(process.env.AH_CHROME?
    {executablePath:process.env.AH_CHROME}:{channel:'chrome'})});
 try{
  const p=await browser.newPage();
  const errors=[];
  p.on('pageerror',e=>errors.push(e.message));
  p.on('request',r=>{if(r.url().startsWith('http'))errors.push(r.url())});
  await p.context().setOffline(true);
  p.setDefaultTimeout(4000);
  await p.goto(pathToFileURL(path.resolve(process.argv[2]||'Generation-2-Round-2.html')).href);
  const get=id=>p.locator('#'+id);
  const value=async id=>await get(id).textContent();
  const tab=k=>p.locator('[data-tab="'+k+'"]').click();
  const state=async()=>JSON.parse(await value('machine'));
  assert.deepEqual(errors,[]);
  const tools=await get('tool').locator('option').evaluateAll(list=>list.map(o=>o.value));
  assert.equal(tools.length,6);
  for(const k of tools){
   await get('tool').selectOption(k);
   assert.equal(JSON.parse(await value('receipt')).skill,k);
   assert((await value('conditions')).includes('Shown'));
  }
  await get('tool').selectOption('monetize');
  assert.equal(JSON.parse(await value('receipt')).amounts[2][1],15000);
  await get('in-share').fill('101');
  assert.equal(JSON.parse(await value('receipt')).status,'invalid');
  await get('in-share').fill('35');
  assert.equal(JSON.parse(await value('receipt')).amounts[2][1],-30000);
  await tab('review');
  assert.equal((await state()).state,'review');
  await get('yes').click();
  assert.equal((await state()).state,'accepted');
  await get('pick-days').selectOption('1');
  assert.equal((await state()).state,'review');
  assert((await value('verdict')).includes('expired'));
  await get('no').click();
  assert.equal((await state()).state,'declined');
  await get('multi').click();
  assert.equal((await state()).mask,31);
  assert.equal((await state()).reasons.length,5);
  assert(await get('yes').isDisabled());
  await get('allowed').click();
  await get('yes').click();
  for(const f of ['read','lower','decide','confirm','bind','render','delivery','tampered']){
   await get('fault').selectOption(f);
   assert.equal((await state()).status,'fault');
   assert.equal((await state()).decision,null);
   assert(await get('yes').isDisabled()&&await get('no').isDisabled());
  }
  await get('fault').selectOption('');
  assert.equal((await state()).state,'review');
  await tab('formats');
  for(const k of tools){
   await get('packetTool').selectOption(k);
   for(const f of ['ah1','symbolic','algebra','graph','hypergraph','tensor','binary']){
    await get('codec').selectOption(f);
    assert((await value('payload')).length>0);
   }
  }
  await tab('speed');
  assert((await value('browser')).includes('Chrome'));
  for (const width of [1280,390]){
   await p.setViewportSize({width,height:860});
   for(const k of ['skills','review','formats','speed']){
    await tab(k);
    assert(await p.evaluate(()=>document.documentElement.scrollWidth<=window.innerWidth),'overflow '+width+' '+k);
   }
  }
  assert.deepEqual(errors,[]);
  console.log('Offline lab passed. Six tools, 42 packet views, revision expiry, refusal, eight fault replays and two viewport widths.');
 }finally{await browser.close()}
}
main().catch(e=>{console.error(e);process.exitCode=1});
