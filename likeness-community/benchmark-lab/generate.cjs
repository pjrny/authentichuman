'use strict';
const fs=require('node:fs'),{resolve,join}=require('node:path'),{pathToFileURL}=require('node:url');
const {createHash}=require('node:crypto'),assert=require('node:assert/strict');
const read=file=>fs.readFileSync(file,'utf8').replaceAll('\r\n','\n');
const safe=x=>JSON.stringify(x).replaceAll('<','\\u003c').replaceAll('>','\\u003e').replaceAll('&','\\u0026');
const hash=x=>createHash('sha256').update(x).digest('hex');
const twoFiles=mode=>['lazy','split','rustlazy'].includes(mode);
const modes=['gen1','plain','rust','lazy','svg','index','split','rustlazy','blood'];
function swap(s,x,y){
 assert.equal(s.split(x).length,2,'Expected one insertion point '+x);
 return s.replace(x,()=>y);
}
// A direct table reader for this fixed TSV, separate from the AH/1 compiler.
function conventional(root){
 const [keys,...lines]=read(resolve(root,'../data/observatory-likeness.tsv')).replace(/^\uFEFF/,'').trimEnd().split('\n');
 const columns=keys.split('\t'),digests={},seen=new Set();
 assert.equal(columns.length,21);assert.equal(lines.length,350);
 const records=lines.map(line=>{
   const values=line.split('\t');assert.equal(values.length,columns.length);
   const row=Object.fromEntries(columns.map((k,i)=>[k,values[i]]));
   assert(/^(W[0-9]+|SEC-[ABD])$/.test(row.id)&&!seen.has(row.id));seen.add(row.id);
   if(row.analysis==='papers/'+row.id+'.md')digests[row.id]=read(resolve(root,'../../'+row.analysis));
   return row;
 });
 assert.equal(Object.keys(digests).length,5);
 const logo='data:image/webp;base64,'+fs.readFileSync(resolve(root,'../../assets/logo/logo-minimalist-head.webp')).toString('base64');
 return {...require('./traditional.json'),logo,digests,records};
}
// Both deferred strategies check the exact research bytes before parsing. The host
// page is trusted. This detects mismatched files, not a maliciously replaced host.
function defer(site,split,digest){
 const load=split?
  "const response=await fetch('./catalog.json',{credentials:'omit',redirect:'error'});if(!response.ok)throw Error('Catalog unavailable');" :
  "const archive=Uint8Array.from(atob(document.getElementById('capsule-data').textContent),s=>s.charCodeAt(0));"+
  "const response=new Response(new Blob([archive]).stream().pipeThrough(new DecompressionStream('gzip')));";
 return swap(swap(site,'data.records.length+','data.total+'),'function route(){',
 'let reading;\nasync function readArchive(){'+load+
 "const bytes=await response.arrayBuffer(),check=Array.from(new Uint8Array(await crypto.subtle.digest('SHA-256',bytes)),x=>x.toString(16).padStart(2,'0')).join('');"+
 "if(check!=='"+digest+"')throw Error('Different catalog');return JSON.parse(new TextDecoder().decode(bytes));}\n"+
 "async function route(){const wanted=location.hash;if(/^#observatory(?:$|\\/)/.test(wanted)&&!data.digests){"+
 "try{reading??=readArchive();Object.assign(data,await reading)}catch{reading=null;if(location.hash!==wanted)return;root.replaceChildren();"+
 "const p=heading('Catalog unavailable','The research file could not be read or verified. Reopen the original build in a current browser.','Observatory');"+
 "link(p,'#home','Return home','text');root.dataset.route='error';return}if(location.hash!==wanted)return;}");
}
async function generate(mode,root,out){
 assert(modes.includes(mode)&&!mode.startsWith('rust'));
 const store=(name,x)=>fs.writeFileSync(join(out,name),x);
 fs.mkdirSync(out,{recursive:true});
 const direct=mode==='plain'||mode==='lazy';
 const built=direct?null:(await import(pathToFileURL(join(root,'build.mjs')).href)).build();
 if(mode==='blood')require('./meta/verify.cjs')(built.data.records);
 if(mode==='gen1'||mode==='blood')return store('index.html',built.html);
 const src=f=>read(join(root,'src',f));
 const data=direct?conventional(root):built.data;
 const css=['site.css','desk.css','observatory.css'].map(src).join('\n');
 let site=src('site.js'),template=src('template.html'),payload=data,extra='';
 let core=direct?[read(join(__dirname,'plain.js'))]:[src('language.js'),src('desk-engine.js')];
 if(mode!=='plain'){
   const {records,digests,...header}=data;
   const catalog=JSON.stringify({records,digests});
   const refs=new Set([...data.curated.map(c=>c.id),...data.services.flatMap(s=>s.refs)]);
   payload={...header,total:records.length,records:records.filter(r=>refs.has(r.id)).map(({id,title,status})=>({id,title,status}))};
   site=defer(site,twoFiles(mode),hash(catalog));
   if(twoFiles(mode)){
     store('catalog.json',catalog);
     template=swap(template,"connect-src 'none'","connect-src 'self'").replace('No sign-in or connection is required.','The catalog requires the accompanying local server.');
     site=swap(site,'The tools work without an account or an external server.','Tools run locally. Opening the Observatory requests the public catalog from this site.');
   }else{
     const packed=require('node:zlib').gzipSync(catalog,{level:9}).toString('base64');
     if(mode==='index'){
       const {table,specialize}=require('./table.cjs');
       core[1]=specialize(core[1],table(data.desk,require(join(root,'src/desk-engine.js'))));
       extra='<script type="application/octet-stream" id="capsule-data">'+packed+'</script>';
     }else{
       const {illustrate,inject}=require('./illustrated.cjs');
       const {svg,memory}=illustrate(data,safe,packed);
       extra=svg;
       // Optional directory entry for discovery without opening the site.
       store('directory.txt',memory);
       delete payload.services;delete payload.desk;delete payload.logo;
       const initial="const data=JSON.parse(document.getElementById('payload').textContent);";
       const mount="const content=el(root,'section','wrap ah-section ah-home');";
       site=swap(site,initial,initial+"Object.assign(data,JSON.parse(document.getElementById('programs').textContent));data.logo=document.getElementById('source-logo').getAttribute('href');");
       site=swap(site,mount,mount+'attach(el,link,content,data);');
       core.push(inject);
     }
   }
 }
 const js=[...core,src('desk.js'),src('observatory.js'),src('tools.js'),site].join('\n;\n');
 assert(!/<\/script/i.test(js)&&!/<\/style/i.test(css));
 const slots={JS:js,CSS:css,DATA:safe(payload)};
 if(extra)template=swap(template,'<script id="payload"',extra+'<script id="payload"');
 const html=template.replace(/@@(DATA|CSS|JS)@@/g,(_,key)=>slots[key]);
 store('index.html',html);
}
module.exports={modes,twoFiles,generate,hash};
if(require.main===module){
 const [mode,root,out]=process.argv.slice(2);generate(mode,resolve(root),resolve(out)).catch(e=>{console.error(e);process.exitCode=1});
}
