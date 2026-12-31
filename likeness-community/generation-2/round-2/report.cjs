'use strict';
// Build an offline report from checked-in measurements without a server.
const fs=require('node:fs'), path=require('node:path'),assert=require('node:assert/strict');
const {encode,formats}=require('./formats.cjs');
const read=f=>fs.readFileSync(path.resolve(__dirname,f),'utf8');
const {modules}=require('../../generation-1/community.ah.json');
const spec=require('../../generation-1/desk.json');
const previous=require('../results/round-01.json');
const skills=require('./results/skills.json');
const browser=require('./results/browser.json');
const native=require('./results/native.json');
const first=require('./results/replication.json');
assert.equal(native.commit,skills.env.commit);
assert.equal(native.commit,browser.commit);
assert.deepEqual(skills.desk,require('./trace.cjs')());
const before=Object.entries(previous.results).map(([k,v])=>[k,previous.definitions[k]?.skills??'Control',v.buildMs[1],v.paintMs[1]]);
const examples={};
for(const m of modules){
  examples[m.key]={};
  for(const k of formats){
    const {logic,bytes}=encode(m,k);
    const hash=require('node:crypto').createHash('sha256').update(bytes).digest('hex');
    assert.equal(hash,skills[m.key].formats[k].hash);
    examples[m.key][k]=logic.toString(['tensor','binary'].includes(k)?'hex':'utf8');
  }
}
const pack={rejection:require('./results/rejection.json'),modules,spec,skills,browser,native,first,before,examples,formats};
const template=read('lab.html');
const file=template.replace('/*--language--*/',()=>read('../../generation-1/src/language.js'))
  .replace('/*--desk--*/',()=>read('../../generation-1/src/desk-engine.js'))
  .replace('/*--data--*/null',()=>JSON.stringify(pack).replaceAll('<','\\u003c'));
fs.writeFileSync(process.argv[2]||'Generation-2-Round-2.html',file);
