'use strict';
// A tiny compiler for a finite decision domain. General text never becomes executable.
function table(spec,engine){
 const reasons=spec.rules.map(r=>r.reason),entries=[];
 function add(i,choice){
   if(i<spec.fields.length){
     const f=spec.fields[i];
     f.values.forEach((_,j)=>add(i+1,{...choice,[f.key]:j}));return;
   }
   const r=engine.evaluate(spec,choice,1);
   const mask=r.reasons.reduce((m,note)=>{
     if(!reasons.includes(note))reasons.push(note);
     return m|(1<<reasons.indexOf(note));
   },0);
   if((mask!==0)!==(r.state==='blocked'))throw Error('Policy requires a different lookup model');
   entries.push(mask);
 }
 add(0,{});
 if(reasons.length>8||entries.length!==324)throw Error('Rebuild the domain');
 return {reasons,masks:Buffer.from(entries).toString('base64')};
}
function specialize(source,t){
 const start=source.indexOf('    const out = {};'),end=source.indexOf('    return out.review;',start);
 if(start<0||end<start)throw Error('Review engine changed');
 const body=`    let index=0;
    const terms={};
    for(const f of fields){
      index=index*f.values.length+choice[f.key];
      terms[f.key]=f.values[choice[f.key]];
    }
    const mask=maskBytes.charCodeAt(index);
    if(!Number.isFinite(mask))throw Error('Unknown request');
    const reasons=labels.filter((_,i)=>mask&(1<<i));
    const e=economics[choice.basis],baseUSD=e.base==='grossUSD'?grossUSD:e.base==='poolUSD'?poolUSD:null;
    const fee={baseUSD,percent:e.percent,creatorCents:baseUSD===null?null:baseUSD*e.percent};
    const request={profile,policy,revision,asset,buyer,grossUSD,terms,fee};
    const matches=decision && decision.source===JSON.stringify(request);
    const state=reasons.length?'blocked':matches&&decision.answer==='yes'?'accepted':matches&&decision.answer==='no'?'declined':'review';
    return {request,reasons,state,simulation:true,externalGrants:[],effects:[]};`;
 return (source.slice(0,start)+body+source.slice(end+'    return out.review;'.length)).replace('  const initialChoice',()=> '  const maskBytes=atob('+JSON.stringify(t.masks)+'),labels='+JSON.stringify(t.reasons)+';\n  const initialChoice');
}
module.exports={table,specialize};
