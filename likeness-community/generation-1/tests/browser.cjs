// Optional end-to-end check with playwright-core and a Chromium executable.
const {chromium}=require('playwright-core'), assert=require('node:assert/strict'), path=require('node:path');
const {pathToFileURL}=require('node:url');
(async()=>{
  const browser=await chromium.launch({headless:true,...(process.env.AH_CHROME?{executablePath:process.env.AH_CHROME}:{channel:'chrome'})});
  const errors=[],net=[];
  try{
    const p=await browser.newPage({viewport:{width:1360,height:900}});
    p.setDefaultTimeout(6000);
    p.on('pageerror',e=>errors.push(String(e)));
    p.on('request',r=>{if(/^https?:/.test(r.url()))net.push(r.url())});
    p.on('console',m=>{if(m.type()==='error')errors.push(m.text())});
    await p.context().setOffline(true);
    const url=pathToFileURL(path.resolve(__dirname,'../dist/index.html')).href;
    await p.goto(url);
    await p.locator('.ah-copy').waitFor();
    assert.equal(await p.locator('.ah-card').count(),3);
    assert(await p.locator('#brandmark').evaluate(n=>n.naturalWidth>0));
    await require('./desk-browser.cjs')(p);
    await require('./observatory.cjs')(p);
    async function go(hash){
      await p.evaluate(hash=>{location.hash=hash},hash);
      await p.waitForFunction(hash=>location.hash==='#'+hash&&document.getElementById('root').dataset.route===hash,hash);
    }
    await go('tools');assert.equal(await p.locator('.ah-card').count(),6);
    await go('service/monetize');assert.match(await p.locator('.ah-answer').innerText(),/\$800/);
    await p.fill('#input-share','120');assert(await p.locator('.ah-result button').isDisabled());
    await p.click('.ah-panel .text');assert.match(await p.locator('.ah-answer').innerText(),/\$650/);
    await go('service/assetid');
    await p.setInputFiles('#input-current',{name:'demo.txt',mimeType:'text/plain',buffer:Buffer.from('abc')});
    await p.locator('.ah-hash').waitFor();
    const hex=await p.locator('.ah-hash').textContent();
    assert.equal(hex,'ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad');
    await p.fill('#input-previous',hex);assert.match(await p.locator('.ah-answer').innerText(),/fingerprints match/);
    await go('service/protect');await p.check('#input-link');
    await go('service/likeness-agent');await p.check('#input-sign');assert.match(await p.locator('.ah-answer').innerText(),/Withheld/);
    for(const route of ['home','tools','desk','about','skills','observatory','observatory/W160','service/monetize','service/assetid','service/identify','service/bearer-bond','service/likeness-agent','service/protect']){
      await go(route);assert.equal(await p.locator('main h1').count(),1);
      for(const width of [320,390,768,1024,1360]){
        await p.setViewportSize({width,height:900});
        assert(await p.evaluate(()=>document.documentElement.scrollWidth<=innerWidth),route+' overflows at '+width);
      }
    }
    assert.deepEqual(errors,[]);assert.deepEqual(net,[]);
    console.log('Browser passed.',browser.version(),'No HTTP requests or script errors.');
  }finally{await browser.close()}
})().catch(e=>{console.error(e);process.exitCode=1});
