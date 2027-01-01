'use strict';
// Emit only synthetic benchmark results. No raw source text or paths in this log.
const fs=require('node:fs'),path=require('node:path'),assert=require('node:assert/strict');
const read=k=>JSON.parse(fs.readFileSync(path.resolve(process.argv[2],k+'.json'),'utf8'));
const {inventory,strategies,proposal,missingCapabilities,revision,cases}=read('intake');
const providers=read('providers');
for(const id of ['rust','blood','ah1','js'])assert.equal(providers.providers[id].status,'ready');
const intake={documents:inventory.length,strategies,proposal,missingCapabilities,revision,
  cases:cases.map(({site,sku,status,first,evidence,changedWithoutFile})=>({
    site,sku,status,first,sources:new Set(evidence.map(e=>e.file)).size,
    influential:Object.keys(changedWithoutFile).length
  }))};
const results={intake,blind:read('blind'),syntax:read('syntax'),runtime:read('runtime'),update:read('update'),providers};
assert(results.syntax.ok);
console.log('RESULT_BEGIN');
for(const [k,v] of Object.entries(results)){
  const s=JSON.stringify(v);
  for(let i=0;i<s.length;i+=2000)console.log(k+'|'+s.slice(i,i+2000));
}
console.log('RESULT_END');
fs.writeFileSync(path.resolve(process.argv[2],'round4.json'),JSON.stringify(results,null,2)+'\n');
