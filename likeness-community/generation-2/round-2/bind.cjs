'use strict';
// Experimental placement of AH/1 work. Bind validated input reads, operations
// and output rules to numbered slots once. No generated JavaScript or eval.
// The primitive semantics below are a second implementation and must be
// checked against AH/1 before using a new program or language revision.
const Language = require('../../generation-1/src/language.js');
const need = (ok, msg) => { if (!ok) throw Error(msg); };
const check = x => {need(typeof x==='boolean','Choose a valid option.');return x;};
const usd = x => {need(Number.isSafeInteger(x)&&x>=0&&x<=1e8,'Enter whole dollars from 0 to 100,000,000.');return 100*x;};
const percent = x => {need(Number.isSafeInteger(x)&&x>=0&&x<=100,'Enter a whole percentage from 0 to 100.');return x;};
const filehash = x => {need(typeof x==='string'&&/^[a-fA-F0-9]{64}$/.test(x),'Use a 64-character SHA-256 fingerprint.');return x.toLowerCase();};
const readers = {check,usd,percent,filehash,digest:x=>x===''?'':filehash(x)};
const op = {
  all:ids=>v=>{for (const i of ids) if(!v[i]) return false;return true;},
  any:ids=>v=>{for (const i of ids) if(v[i]) return true;return false;},
  not:([i])=>v=>!v[i], present:([i])=>v=>v[i].length>0,
  share:([i,j])=>v=>Math.round(v[i]*v[j]/100),
  minus:([i,j])=>v=>v[i]-v[j], greater:([i,j])=>v=>v[i]>v[j],
  equal:([i,j])=>v=>v[i]===v[j]
};
module.exports=function bind(source){
  const mod=Language.lower(source);
  const slots=new Map();
  const fields=mod.fields.map(([key,kind],i)=>{
    slots.set(key,i);
    const read=readers[kind];
    return x=>read(x[key]);
  });
  const slot=id=>{need(slots.has(id),'Unknown input');return slots.get(id);};
  const statements=mod.steps.map(([id,name,...args])=>{
    const run=op[name](args.map(slot));
    slots.set(id,slots.size);
    return run;
  });
  const rules=mod.notes.map(([flag,id,text])=>{
    const i=slot(id);
    return (v,out)=>{if (v[i]===flag)out.push(text);};
  });
  const metrics=(mod.metrics||[]).map(([id,text])=>{
    const i=slot(id);
    return v=>[text,v[i]];
  });
  return values=>{
    need(Object.keys(values).length===fields.length,'Unexpected inputs or effects');
    const v=new Array(slots.size);
    let at=0;
    for (const read of fields) v[at++]=read(values);
    for (const run of statements) v[at++]=run(v);
    const notes=[];
    for(const test of rules) test(v,notes);
    const amounts=[];
    for(const amount of metrics) amounts.push(amount(v));
    return {notes,amounts,effects:[]};
  };
};
