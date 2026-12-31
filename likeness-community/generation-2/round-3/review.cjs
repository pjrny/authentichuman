'use strict';
// A sample local draft policy. The trusted adapter does exact integer-cent
// comparison outside AH/1. No rounding into the legacy whole-dollar UI.
const assert=require('node:assert/strict');
const fs=require('node:fs');
const L=require('../../generation-1/src/language.js');
const bind=require('../round-2/bind.cjs');
const mod={
 key:'screen-draft',name:'Review draft terms',action:'Screen a staged offer',
 intro:'Check staged fields against example preferences.',headline:'What needs revision?',
 about:'Synthetic preferences only',outcome:'Local review notes',
 refs:['example-policy/1'],related:[],effects:[],limit:'No offer can be accepted or sent.',
 fields:[['amount','check','At least USD 750'],['duration','check','At most 30 days'],
   ['training','check','Training explicitly excluded']],
 steps:[['within','all','amount','duration','training']],
 notes:[[false,'amount','Review the fee below the example minimum.'],
   [false,'duration','Review the requested duration.'],
   [false,'training','Review training permissions.'],
   [true,'within','Within the sample limits. A person still needs to review the draft.']]
};
function inspect(x){
 assert.equal(x.stage,'local draft');
 assert(typeof x.buyer==='string'&&x.buyer.trim().length>0);
 assert(Number.isSafeInteger(x.amount_cents)&&x.amount_cents>=0);
 assert(Number.isSafeInteger(x.days)&&x.days>0);
 assert(['included','excluded'].includes(x.training));
 return {amount:x.amount_cents>=75000,duration:x.days<=30,training:x.training==='excluded'};
}
function screen(evidence){
 const fast=bind(mod),ref=L.lower(mod);
 const reviews={};
 for(const [k,r] of Object.entries(evidence)){
  if(r.state!=='ready'){assert.equal(r.draft,null);continue}
  const flags=inspect(r.draft),actual=fast(flags);
  assert.deepEqual(actual,L.run(ref,flags));assert.deepEqual(actual.effects,[]);
  reviews[k]={flags,notes:actual.notes,effects:[]};
 }
 assert.equal(Object.keys(reviews).length,8);
 for(const fee of [74999,75000,75001])for(const days of [30,31])for(const training of ['included','excluded']){
  const flags=inspect({buyer:'Demo',stage:'local draft',amount_cents:fee,days,training});
  assert.equal(fast(flags).notes.includes(mod.notes.at(-1)[2]),fee>=75000&&days<=30&&training==='excluded');
 }
 return {policy:mod,checks:12,reviews};
}
module.exports=screen;
if(require.main===module)console.log(JSON.stringify(screen(JSON.parse(fs.readFileSync(process.argv[2]))),null,2));
