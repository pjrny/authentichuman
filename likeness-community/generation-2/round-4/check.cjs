'use strict';
const assert=require('node:assert/strict');
const fs=require('node:fs'), path=require('node:path'),{pathToFileURL}=require('node:url');
const {chromium}=require('playwright-core');
const {build,channel,hash}=require('./catalog.cjs');
const {fixture}=require('../round-3/extension.cjs');
const dir=path.resolve(process.argv[3]);
const read=p=>fs.readFileSync(p,'utf8').replace(/\r\n/g,'\n');
const original=read(path.resolve(process.argv[2],'language.js'));
const current=read(require.resolve('../../generation-1/src/language.js'));
const oldData=JSON.parse(read(path.join(dir,'public.json')));
const newData=JSON.parse(read(path.join(dir,'updated.json')));
const changes=[],refusals=[];
function reject(label,fn){
  assert.throws(fn);refusals.push(label);
}
async function main(){
  const browser=await chromium.launch({headless:true,executablePath:process.env.AH_CHROME||'google-chrome'});
  try{
    const errors=[],page=await browser.newPage();
    page.setDefaultTimeout(5000);
    await page.context().setOffline(true);
    page.on('pageerror',e=>errors.push(e.message));
    page.on('request',r=>{if(r.url().startsWith('http'))errors.push(r.url())});
    async function open(file,html,route=''){
      const full=path.join(dir,file+'.html');
      fs.writeFileSync(full,html);
      await page.goto(pathToFileURL(full).href+route);
      assert.deepEqual(errors,[]);
    }
    const gen=await import('../../generation-1/build.mjs');
    const raw=gen.inputs(), baseline=gen.build(raw);
    assert.equal(baseline.records.length,350);
    assert.equal(baseline.services.length,6);
    assert.equal(baseline.projections.length,1068);
    assert.equal(Object.keys(baseline.data.digests).length,5);
    const extended=structuredClone(raw);
    extended.spec.modules.push(fixture);
    extended.packets.push({id:'service/'+fixture.key,title:'Royalty reconciliation',
      kind:'service',ceiling:'public',status:'paper',provenance:{licence:'own-work'}});
    const added=gen.build(extended);
    assert.deepEqual(added.manifest.views.slice(0,1068),baseline.manifest.views);
    assert.equal(added.projections.length,1071);
    for(const [n,b] of [[6,baseline],[7,added]]){
      await open('ah1-'+n,b.html,'#tools');
      assert((await page.locator('#root').innerText()).toLowerCase().includes(n+' services'));
    }
    await page.locator('#root a[href="#service/royalty-check"]').first().click();
    const answer=page.locator('.ah-answer');
    assert.match(await answer.innerText(),/below/);
    for(let i=0;i<24;i++)await page.locator('#input-received').fill(String(277+i));
    assert.match(await answer.innerText(),/amounts match/);
    await page.locator('#input-received').fill('301');
    assert.match(await answer.innerText(),/exceeds/);
    await page.locator('#input-rate').fill('101');
    assert.match(await answer.innerText(),/percentage/);
    assert(await page.locator('button:has-text("Save result")').isDisabled());
    let renders=0;
    for(const site of ['ikt','connectors']){
      const live=channel(site), a=build(original,site,oldData), b=build(current,site,oldData);
      const fresh=build(current,site,newData), rollback=build(original,site,newData);
      const api=(route,method='GET')=>live.fetch(new Request('https://sample.invalid/api/'+route,{method}));
      const estimate=(pin,sku='AX-10')=>api('estimate?revision='+pin+'&sku='+sku+'&units=30');
      assert.equal(api('catalog').status,503);
      assert.notEqual(a.pin,b.pin);
      assert.equal(a.manifest.theme,b.manifest.theme);
      assert.deepEqual(a.data,b.data);
      assert.equal(build(current,site,oldData).pin,b.pin);
      assert.equal(fresh.pin===b.pin,site==='ikt');
      live.activate(a,a.pin,undefined,oldData);
      reject('no-review',()=>live.activate(b,undefined,a.pin,oldData));
      reject('altered-page',()=>live.activate({...b,html:b.html+'!'},b.pin,a.pin,oldData));
      reject('stale-writer',()=>live.activate(b,b.pin,b.pin,oldData));
      reject('wrong-site',()=>live.activate(build(current,site==='ikt'?'connectors':'ikt',oldData),b.pin,a.pin,oldData));
      reject('unknown-schema',()=>build(current,site,{...oldData,schema:'ah-products/2'}));
      const privateData=structuredClone(oldData);
      privateData.sites[site][0].buyer='INTERNAL';
      reject('private-field',()=>build(current,site,privateData));
      assert.equal(live.read().pin,a.pin);
      live.activate(b,b.pin,a.pin,oldData);
      assert.equal(estimate(a.pin).status,409);
      assert.equal(api('catalog','POST').status,405);
      assert.equal(api('catalog?site=other').status,404);
      assert.equal((await estimate(b.pin).json()).subtotalCents,site==='ikt'?37200:5850);
      live.activate(fresh,fresh.pin,b.pin,newData);
      if(site==='connectors'){
        assert.equal(estimate(b.pin,'DX-40').status,409);
        reject('obsolete-data-rollback',()=>live.activate(a,a.pin,fresh.pin,newData));
        assert.equal(live.read().pin,fresh.pin);
      }
      live.activate(rollback,rollback.pin,fresh.pin,newData);
      assert.deepEqual((await api('catalog').json()).products,fresh.data.products);
      assert.equal(estimate(rollback.pin,'DX-40').status,404);
      live.activate(fresh,fresh.pin,rollback.pin,newData);
      assert.deepEqual(live.read(),build(current,site,newData));
      for(const [label,v] of Object.entries({before:a,after:b,withdrawal:fresh,rollback})){
        assert(!/INTERNAL|example\.invalid/.test(v.html));
        assert(!v.html.includes(site==='ikt'?'Arbor Lock':'Aster & Vale'));
        await open(site+'-'+label,v.html);
        const options=page.locator('option');
        assert.equal(await options.count(),v.data.products.length);
        assert((await options.first().textContent()).includes(v.data.products[0].title));
        await page.locator('#check').check();
        assert.match(await page.locator('#status').textContent(),/minimum/);
        await page.locator('#qty').fill('30');
        assert.equal(await page.locator('#total').textContent(),site==='ikt'?'$372.00':'$58.50');
        assert.equal(await page.locator('#status').textContent(),'Ready for review.');
        if(v.data.products.length>1){
          await page.locator('#part').selectOption({index:1});
          assert(!await page.locator('#check').isChecked());
        }
        assert.deepEqual(errors,[]);renders++;
      }
      changes.push({site,before:a.pin,after:b.pin,withdrawal:fresh.pin,rollback:rollback.pin,
        productsBefore:b.data.products.length,productsAfter:fresh.data.products.length,theme:b.manifest.theme});
    }
    console.log(JSON.stringify({browser:browser.version(),offline:true,networkRequests:errors.length,
      baseline:baseline.manifest.siteSHA256,viewDigest:baseline.manifest.viewSetSHA256,
      skills:[6,7],originalViews:1068,newViews:3,records:350,fields:7350,papers:5,
      pilotRenders:renders,changes,refusals,approval:'simulated',externalWrites:0}));
  }finally{await browser.close()}
}
main().catch(e=>{console.error(e);process.exitCode=1});
