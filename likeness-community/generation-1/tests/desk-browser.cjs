'use strict';
// Optional Playwright test. Pass a page showing the bundled local home page.
module.exports = async function deskBrowser(page) {
  const assert = require('node:assert/strict');
  const fs = require('node:fs');
  const el = key => page.locator('#desk-'+key);
  const click = key => el(key).click();
  const select = (key,index) => el('pick-'+key).selectOption(String(index));
  const record = async () => JSON.parse(await el('code').textContent());
  async function state(value,revision) {
    const r = await record();
    assert.equal(r.state,value);
    assert.equal(r.request.revision,revision);
    assert.deepEqual(r.effects,[]);
    assert.deepEqual(r.externalGrants,[]);
    assert.equal(r.simulation,true);
  }
  const route = async path => {
    await page.evaluate(s=>{location.hash = s;},path);
    if (path==='desk') await el('reset').waitFor();
    else await el('reset').waitFor({state:'hidden'});
  };
  const viewport = page.viewportSize();
  try {
    await route('desk');
    await click('reset');
    await state('review',1);
    assert.equal(await el('amount').textContent(),'$800');
    await click('accept');
    assert.equal(await el('dialog').isVisible(),false);
    await el('understand').check();
    await click('accept');
    await click('cancel');
    await state('review',1);
    await click('accept');
    await click('yes');
    await state('accepted',1);
    await select('days',1);
    await state('review',2);
    assert.match(await el('result').textContent(),/decision for revision 1 expired/);
    await click('decline');
    await state('declined',2);
    await page.locator('.desk-links a[href="#observatory/W160"]').click();
    await el('reset').waitFor({state:'hidden'});
    assert.equal(new URL(page.url()).hash,'#observatory/W160');
    await route('desk');
    await state('declined',2);
    await select('use',1);
    await state('blocked',3);
    assert.equal(await el('accept').count(),0);
    await select('use',0);
    await click('compare');
    await state('review',5);
    assert.equal(await el('amount').textContent(),'$650');
    await select('basis',2);
    await state('blocked',6);
    assert.equal(await el('amount').textContent(),'Unknown');
    await page.locator('.desk-machine > summary').click();
    await el('edit').fill('["approve","ah-demo/1",6,"days","30 days"]');
    await click('apply');
    await state('blocked',6);
    await el('edit').fill('["replace","ah-demo/1",2,"days","30 days"]');
    await click('apply');
    await state('blocked',6);
    await el('edit').fill('["replace","ah-demo/1",6,"basis","80% of gross"]');
    await click('apply');
    await state('review',7);
    const [file] = await Promise.all([page.waitForEvent('download'),click('save')]);
    const saved = JSON.parse(fs.readFileSync(await file.path(),'utf8'));
    assert.deepEqual(saved,await record());
    assert.equal(saved.edits.length,6);
    assert.equal(saved.priorLocalDecisions.length,2);
    const widths = [320,390,430,768,820,1024,1360];
    for (const width of widths) {
      await page.setViewportSize({width,height:844});
      assert(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth),'Overflow at '+width);
    }
    await page.locator('.desk-machine > summary').click();
    await click('reset');
    await state('review',1);
    return {widths,invalidated:true,retainedAfterNavigation:true,exportMatched:true};
  } finally {
    if (viewport) await page.setViewportSize(viewport);
  }
};
