'use strict';
const fs=require('node:fs'),path=require('node:path'),assert=require('node:assert/strict');
const get=name=>fs.readFileSync(path.join(__dirname,name),'utf8');
const evidence=JSON.parse(fs.readFileSync(process.argv[2]));
const data={evidence,royalty:require('./extension.cjs').fixture,queries:Object.fromEntries([...require('./eval/open.json'),...require('./eval/sealed.json')].map(q=>[q.id,q]))};
for(const t of ['discovery','intake','extension','unlabeled','review','boundary'])data[t]=JSON.parse(get('results/'+t+'.json'));
assert.deepEqual(require('./review.cjs')(evidence),data.review);
for(const row of data.intake.cases)assert.equal(evidence[row.id].state,row.scoped.state);
const page=get('lab.html').replace('/*--runtime--*/',()=>get('../../generation-1/src/language.js'))
 .replace('/*--data--*/null',()=>JSON.stringify(data).replaceAll('<','\\u003c'));
fs.writeFileSync(process.argv[3]||'Generation-2-Intake-Lab.html',page);
