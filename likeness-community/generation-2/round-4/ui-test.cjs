'use strict';
const {chromium}=require('playwright-core');
const assert=require('node:assert/strict'),{pathToFileURL}=require('node:url'),path=require('node:path');
(async()=>{
  const b=await chromium.launch({executablePath:process.env.AH_CHROME||'google-chrome',headless:true});
  try{
    const p=await b.newPage(),errors=[];
    p.setDefaultTimeout(4000);
    p.on('pageerror',e=>errors.push(String(e)));
    p.on('request',r=>{if(/^https?:/.test(r.url()))errors.push(r.url())});
    await p.context().setOffline(true);
    await p.goto(pathToFileURL(path.resolve(process.argv[2])).href);
    const click=key=>p.locator('[data-id="'+key+'"]').click();
    assert.equal(await p.locator('#case option').count(),17);
    for(const m of ['full','scoped','indexed','first']){
      await p.locator('#mode').selectOption(m);
      assert.equal(await p.locator('#caseResult .bad').count(),m==='first'?1:0);
    }
    await click('sites');
    const frame=p.frameLocator('#page');
    for(const site of ['connectors','ikt']){
      await p.locator('#site').selectOption(site);
      for(const step of ['before','after','withdrawal','rollback']){
        await p.locator('#step').selectOption(step);
        const count=site==='connectors'&&['withdrawal','rollback'].includes(step)?1:2;
        await p.waitForFunction(([count,title])=>{
          const iframe=document.querySelector('#page');
          return iframe.srcdoc.includes(title)&&iframe.srcdoc.includes('DX-40')===(count===2&&title==='Arbor Lock');
        },[count,site==='ikt'?'Aster & Vale':'Arbor Lock']);
        await frame.locator('#qty').fill('30');
        await frame.locator('#check').check();
        assert.equal(await frame.locator('option').count(),count);
        assert.equal(await frame.locator('#total').textContent(),site==='ikt'?'$372.00':'$58.50');
      }
    }
    await click('speed');
    await p.locator('#profile').selectOption('reuse');
    assert.equal(await p.locator('#paths tr').count(),4);
    await p.setViewportSize({width:375,height:812});
    for(const k of ['speed','intake','sites']){
      await click(k);
      assert(await p.evaluate(()=>document.documentElement.scrollWidth<=innerWidth));
    }
    assert.deepEqual(errors,[]);
    console.log('All four methods, eight site previews, provider tabs and mobile width passed offline.');
  }finally{await b.close()}
})().catch(e=>{console.error(e);process.exitCode=1});
