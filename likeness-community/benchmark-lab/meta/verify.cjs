'use strict';
const {execFileSync}=require('node:child_process');
const assert=require('node:assert/strict');
// Encode the seven inputs to the v1 predicate only. Other fields remain
// untouched and continue to be validated by the AH/1 compiler.
function gate(records){
 const exe=process.env.AH_BLOOD_GATE;
 if(!exe)throw Error('Build the validator first and set AH_BLOOD_GATE');
 const codes=[
  ['section',['A','B','D','S','E','F']],
  ['status',['dossier','paper','watch-pending','watch-skip']],
  ['stance',['FOR','AGAINST','MIXED']],
  ['confidence',['Low','Medium','High']],
  ['importance',['1','2','3','4','5']],
  ['mission_fit',['peripheral','adjacent','core']]
 ];
 assert.equal(records.length,350);
 const input=Buffer.from(records.flatMap(row=>[
   ...codes.map(([k,labels])=>labels.indexOf(row[k])+1),Object.keys(row).length
 ]));
 assert.equal(input.length,2450);
 const receipt=execFileSync(exe,[],{input,timeout:10000,encoding:'utf8'});
 assert.equal(receipt,'valid 350\n');
}
module.exports=gate;
