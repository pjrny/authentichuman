'use strict';
const {rank,describe,symbols,parse}=require('./routing.cjs');
const assert=require('node:assert/strict');
// Nonmusical, user-triggered UI click. Signed 8-bit PCM stored as unsigned bytes with midpoint 128.
function click(){
 let seed=5;
 return Buffer.from(Array.from({length:480},(_,i)=>{
   seed=(Math.imul(1664525,seed)+1013904223)>>>0;
   return Math.round(128+(seed/2**32-0.5)*80*Math.exp(-i/92));
 })).toString('base64');
}
function illustrate(data,safe,packed){
 const rows=describe(data), memory=symbols(rows);
 assert.deepEqual(parse(memory),rows);
 const map=rows.map(([id,href],i)=>{
   const theta=i*Math.PI/4;
   const x=Math.round(240+152*Math.cos(theta)),y=Math.round(151+112*Math.sin(theta));
   return '<line x1="240" y1="151" x2="'+x+'" y2="'+y+'" stroke="#90b596" stroke-width="1.6"/><a href="'+href+'" aria-label="'+id+'"><rect x="'+(x-70)+'" y="'+(y-18)+'" width="140" height="36" rx="18" fill="#f7f6ee"/><text x="'+x+'" y="'+(y+5)+'" fill="#124633" font-size="15" text-anchor="middle">'+id+'</text></a>';
 });
 const svg='<svg id="carrier" width="0" height="0" style="position:absolute" aria-hidden="true" xmlns="http://www.w3.org/2000/svg">'+
   '<metadata id="memory">'+memory.replaceAll('>','&gt;')+'</metadata><metadata id="programs">'+safe({desk:data.desk,services:data.services})+'</metadata>'+
   '<metadata id="capsule-data">'+packed+'</metadata><metadata id="cue">'+click()+'</metadata>'+
   '<defs><image id="source-logo" width="54" height="68" href="'+data.logo+'"/><symbol id="compass" viewBox="0 0 480 302">'+
   '<rect width="480" height="302" fill="#133e34" rx="16"/>'+map.join('')+
   '<circle cx="240" cy="151" r="46" fill="#ff8250"/><use href="#source-logo" x="213" y="117"/></symbol></defs></svg>';
 return {svg,memory};
}
function attach(el,link,node,data){
 const p=el(node,'section','ah-panel');
 const columns=el(p,'div','ah-columns');columns.style.marginTop='0';
 const block=el(columns,'div');
 el(block,'div','eyebrow','Local skill map');
 el(block,'h2','','Choose a starting point');
 el(block,'p','','Enter one or more topics. The map suggests tools. You decide which to open.');
 const label=el(block,'label','ah-field','Topics');
 const search=el(label,'input');search.id='intent';search.placeholder='Try voice, misuse or offer';
 const hit=el(block,'div','ah-next');hit.style.marginTop='6px';hit.setAttribute('aria-live','polite');
 const signal=el(block,'button','text ah-inline','Play the map’s audio cue');
 signal.type='button';
 signal.onclick=async()=>{
  try{
   const ctx=new AudioContext();
   await ctx.resume();
   const raw=atob(document.getElementById('cue').textContent),buf=ctx.createBuffer(1,raw.length,8000);
   const out=buf.getChannelData(0);
   for(let i=0;i<out.length;i++)out[i]=(raw.charCodeAt(i)-128)/128;
   const src=ctx.createBufferSource();src.buffer=buf;src.connect(ctx.destination);src.onended=()=>ctx.close();src.start();
   signal.textContent='Play the cue again';
  }catch{signal.textContent='Audio unavailable here'}
 };
 const svg=el(columns,'div');svg.innerHTML='<svg viewBox="0 0 480 302" role="group" aria-label="Likeness skill map" style="width:100%;display:block"><use href="#compass"/></svg>';
 const memory=document.getElementById('memory').textContent;
 const edges=Object.fromEntries(memory.split('\n').slice(1).map(s=>[s.split('>')[0],s.split(' | ')[1].split(' ')]));
 const about=el(p,'details','ah-fold');el(about,'summary','','Inspect the compact route header');el(about,'pre','',memory);
 search.oninput=()=>{
   hit.replaceChildren();
   const winners=rank(search.value.toLowerCase().split(/[^a-z]+/),edges);
   if(!winners.length)el(hit,'span','ah-small','No clear match. Try file, fees, alert, voice or training.');
   for(const id of winners){
     const service=data.services.find(s=>s.key===id);
     if(service||['desk','observatory'].includes(id))link(hit,service?'#service/'+id:'#'+id,(service?.name||id)+' →','text');
   }
 };
 search.value='voice';search.oninput();
}
module.exports={illustrate,inject:'const rank='+rank.toString()+';\nconst attach='+attach.toString()+';\n'};
