'use strict';
// A read-only Worker-style adapter and two static applications. Only the
// synthetic public projection goes here. A deployment supplies a fixed site.
const assert=require('node:assert/strict');
const {createHash}=require('node:crypto');
const sites=require('./sites.json');
const language=require('../../generation-1/src/language.js');
const fields=(data,names)=>assert.deepEqual(Object.keys(data).sort(),names.split(' ').sort());
const hash=x=>createHash('sha256').update(typeof x==='string'?x:JSON.stringify(x)).digest('hex');
const skill={
  key:'draft-check',name:'Check a draft',intro:'Draft review',action:'Check',
  headline:'Can this draft go to review?',about:'Local example',outcome:'Status',
  limit:'No inventory or compatibility check. Nothing will be sent.',
  effects:[],refs:['public-catalog'],related:[],
  fields:[['minimum','check','Meets minimum'],['checked','check','Checked product code']],
  steps:[['ready','all','minimum','checked']],
  notes:[[false,'minimum','Raise the quantity to the minimum.'],
         [false,'checked','Check the product code.'],[true,'ready','Ready for review.']]
};
function project(source,site){
  fields(source,'schema sites');
  assert.equal(source.schema,'ah-products/1');
  assert(Object.hasOwn(sites,site));
  assert(Object.hasOwn(source.sites,site)&&Array.isArray(source.sites[site]));
  const seen=new Set();
  const products=source.sites[site].map(p=>{
    fields(p,'sku title priceCents minQty');
    const {sku,title,priceCents,minQty}=p;
    assert(typeof sku==='string'&&/^[A-Z]{2}-[0-9]{2}$/.test(sku)&&!seen.has(sku));
    seen.add(sku);
    assert(typeof title==='string'&&title.trim()&&title.length<=160&&!/[\x00-\x1f@]/.test(title));
    assert(Number.isSafeInteger(priceCents)&&priceCents>0&&priceCents<=1e9);
    assert(Number.isSafeInteger(minQty)&&minQty>0&&minQty<1e6);
    return {sku,title,priceCents,minQty};
  }).sort((a,b)=>a.sku<b.sku?-1:1);
  return {schema:source.schema,site,products};
}
function app(Language,skill,catalog){
  const get=id=>document.getElementById(id);
  const select=get('part'), qty=get('qty'), confirm=get('check');
  const mod=Language.lower(skill);
  const assess=Language.prepare?Language.prepare(skill):x=>Language.run(mod,x);
  for(const p of catalog.products)select.add(new Option(p.sku+' · '+p.title,p.sku));
  function draw(){
    const p=catalog.products[select.selectedIndex], n=qty.valueAsNumber;
    get('total').textContent='—';
    if(!p){get('status').textContent='No available samples.';return}
    get('terms').textContent='Minimum '+p.minQty+' units · $'+(p.priceCents/100).toFixed(2)+' each';
    if(!Number.isInteger(n)||n<1||n>=1e6){
      get('status').textContent='Enter 1 to 999,999 whole units.';return;
    }
    get('total').textContent='$'+(n*p.priceCents/100).toFixed(2);
    get('status').textContent=assess({minimum:n>=p.minQty,checked:confirm.checked}).notes.join(' ');
  }
  select.onchange=()=>{confirm.checked=false;draw()};
  qty.oninput=draw;confirm.onchange=draw;draw();
}
const safe=x=>JSON.stringify(x).replaceAll('<','\\u003c');
function build(core,site,source){
  assert(!/<\/script/i.test(core));
  language.lower(skill);
  const data=project(source,site), theme=sites[site];
  fields(theme,'name heading accent caption');
  assert(/^#[0-9a-f]{6}$/.test(theme.accent)&&[theme.name,theme.heading,theme.caption].every(s=>!/[<>]/.test(s)));
  const html='<!doctype html><html lang="en"><meta charset="utf-8">'+
    '<meta name="viewport" content="width=device-width,initial-scale=1">'+
    '<meta http-equiv="Content-Security-Policy" content="default-src \'none\'; script-src \'unsafe-inline\'; style-src \'unsafe-inline\'; form-action \'none\'; base-uri \'none\'">'+
    '<title>'+theme.heading+' · '+theme.name+'</title><style>*{box-sizing:border-box}body{margin:auto;max-width:740px;padding:5vw;background:#f5f4ee;color:#18292b;font:17px/1.5 system-ui}article{padding:clamp(18px,4vw,40px);background:white;border-top:5px solid '+theme.accent+'}h1,output{font-size:clamp(26px,5vw,36px);letter-spacing:-.04em;line-height:1.2}strong,output{color:'+theme.accent+'}label,output{display:block;margin:16px 0}input,select{max-width:100%;margin:6px 0;padding:9px;font:inherit}select,input[type=number]{display:block;width:100%}small{display:block;margin:12px 0}</style>'+
    '<main><strong>'+theme.name+'</strong><small>'+theme.caption+' · Fictional data</small><article><h1>'+theme.heading+'</h1>'+
    '<label>Product<select id="part"></select></label><div id="terms"></div>'+
    '<label>Units<input type="number" min="1" max="999999" value="1" id="qty"></label>'+
    '<label><input type="checkbox" id="check"> I checked the product code</label>'+
    'Sample subtotal<output id="total"></output><div id="status" aria-live="polite"></div></article><small>'+skill.limit+'</small></main>'+
    '<script>'+core+'\n;('+app.toString()+')(Language,'+safe(skill)+','+safe(data)+');</script></html>';
  const manifest={version:1,site,core:hash(core),theme:hash(theme),catalog:hash(data),skill:hash(skill),html:hash(html)};
  return {html,data,manifest,pin:hash(manifest)};
}
// In-memory two-phase staging. The revision pin is test approval, not a signature.
// Updating the active pointer is synchronous within this single process.
function channel(site){
  let active;
  function activate(candidate,reviewedPin,expectedPin,current){
    assert.equal(active?.pin,expectedPin,'Stale writer');
    const {manifest,pin,html,data}=candidate;
    assert.equal(manifest.version,1);
    assert.equal(manifest.site,site);
    assert.equal(hash(manifest),pin);
    assert.equal(reviewedPin,pin,'Review required');
    assert.equal(hash(html),manifest.html);
    assert.equal(hash(data),manifest.catalog);
    assert.equal(hash(sites[site]),manifest.theme);
    assert.equal(hash(skill),manifest.skill);
    assert.deepEqual(data,project(current,site),'Stale product source');
    active=structuredClone(candidate);
    return pin;
  }
  function fetch(request){
    const {pathname,searchParams}=new URL(request.url);
    const reply=(body,status=200)=>Response.json(body,{status,headers:{'Cache-Control':'no-store'}});
    if(request.method!=='GET')return reply({},405);
    if(!active)return reply({},503);
    if(pathname==='/api/catalog'&&!searchParams.size)return reply({revision:active.pin,...active.data});
    if(pathname!=='/api/estimate')return reply({},404);
    if(searchParams.size!==3||!['revision','sku','units'].every(k=>searchParams.has(k)))return reply({},400);
    if(searchParams.get('revision')!==active.pin)return reply({},409);
    const row=active.data.products.find(p=>p.sku===searchParams.get('sku'));
    if(!row)return reply({},404);
    const q=searchParams.get('units');
    if(!/^[1-9]\d{0,5}$/.test(q))return reply({},400);
    return reply({subtotalCents:row.priceCents*Number(q),meetsMinimum:Number(q)>=row.minQty,effects:[]});
  }
  return {activate,fetch,read:()=>structuredClone(active)};
}
module.exports={build,channel,hash,skill};
