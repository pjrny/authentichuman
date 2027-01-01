'use strict';
// Run after check.cjs and report.cjs. Only the synthetic site's pages and
// summarized metrics are bundled. The private intake receipt stays out.
const fs=require('node:fs'),path=require('node:path'),assert=require('node:assert/strict');
const dir=path.resolve(process.argv[2]);
const read=f=>fs.readFileSync(path.join(dir,f),'utf8');
const results=JSON.parse(read('round4.json'));
const pages={};
assert.equal(results.intake.documents,41);
assert.equal(results.update.pilotRenders,8);
for(const id of ['ikt','connectors'])for(const state of ['before','after','withdrawal','rollback']){
  const name=id+'-'+state;
  pages[name]=read(name+'.html');
  assert(!/INTERNAL|example\.invalid/.test(pages[name]));
}
const data=JSON.stringify({results,pages}).replaceAll('<','\\u003c');
const html=fs.readFileSync(path.join(__dirname,'lab.html'),'utf8').replace('@@DATA@@',()=>data);
fs.writeFileSync(process.argv[3],html);
