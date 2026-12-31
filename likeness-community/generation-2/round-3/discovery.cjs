'use strict';
// The publisher alone sees every definition. Request handlers see only opaque blobs,
// their pinned digest list and the objects they select from this simulated store.
const {gzipSync}=require('node:zlib'),{createHash}=require('node:crypto');
const L=require('../../generation-1/src/language.js');
const bind=require('../round-2/bind.cjs');
const {encode,decode}=require('../round-2/formats.cjs');
const fmt=x=>Buffer.from(JSON.stringify(x)),hash=b=>createHash('sha256').update(b).digest('hex');
const need=(ok,why)=>{if(!ok)throw Error(why)};
const byOutput=rows=>JSON.stringify(rows.slice().sort(([a],[b])=>a<b?-1:a>b?1:0));
const allowed=new Set(['all','any','not','share','minus','greater','equal','present']);
const keys=fields=>fields.slice().sort().join('\0');
const variants={A:'Eager AH/1',B:'Eager bound',C:'Progressive',D:'Dependency graph',E:'Two workers',F:'Hypergraph',G:'Adaptive',H:'Text classifier'};
function publish(){
 const {modules,language,policy}=require('../../generation-1/community.ah.json');
 const results=require('../round-2/results/skills.json');
 const directory={language,policy,revision:1,effects:[],skills:[]};
 const records={};
 function add(id,bytes){records[id]={bytes,sha:hash(bytes),gzip:gzipSync(bytes,{level:9}).length};}
 for(const m of modules){
  const p=L.lower(m),id=m.key,packet=encode(m,'ah1').bytes;
  const fields=m.fields.map(([key,type])=>[key,type]);
  const desc={id,goal:m.intro,fields,effects:m.effects};
  const card={language,policy,id,revision:1,effects:m.effects,externalProviders:[],
    edges:p.steps.map(([key,op,...args])=>[key,op,args]),
    outputs:[...new Set([...m.notes.map(n=>n[1]),...(m.metrics||[]).map(n=>n[0])])],
    warmBoundUs:results['time/'+id+'/bound/ok'][0],
    sha:hash(packet),size:packet.length};
  need(card.sha===results[id].formats.ah1.hash,'Round 2 packet mismatch');
  add(id,packet);add(id+'.card',fmt(card));directory.skills.push(desc);
 }
 add('directory',fmt(directory));
 return records;
}
function plan(card,desc){
 need(card.language==='ah/1'&&card.revision===1&&card.id===desc.id&&card.policy==='public-read-local-review/1','wrong contract');
 need(!card.effects.length&&!desc.effects.length&&!card.externalProviders.length,'unauthorized effect');
 const known=new Set(desc.fields.map(([k])=>k)),waiting=new Map();
 for(const [out,op,args] of card.edges){
  need(!known.has(out)&&!waiting.has(out)&&allowed.has(op)&&Array.isArray(args),'unsupported statement');
  waiting.set(out,args);
 }
 const waves=[];
 while(waiting.size){
  const next=[...waiting].filter(([,args])=>args.every(x=>known.has(x))).map(([out])=>out).sort();
  need(next.length>0,'unresolved dependency');
  waves.push(next);
  for(const key of next){known.add(key);waiting.delete(key)}
 }
 need(card.outputs.every(x=>known.has(x)),'missing output');
 return waves;
}
// Sparse, labeled field-to-skill hyperedges. A candidate must match every field
// including cardinality. The mask is a local index, never an authority grant.
function hypergraph(skills){
 const members=new Map();
 skills.forEach((s,i)=>s.fields.forEach(([f])=>members.set(f,(members.get(f)||0n)|(1n<<BigInt(i)))));
 return inputs=>{
  let bits=(1n<<BigInt(skills.length))-1n;
  for(const k of inputs)bits&=members.get(k)||0n;
  return skills.filter((s,i)=>(bits&(1n<<BigInt(i)))!==0n&&s.fields.length===inputs.length);
 };
}
// A small local supervised classifier. Train exclusively on public practice
// examples and the catalog descriptions. It can suggest a tool but cannot
// request additional access, authorize an effect, or change values.
function learn(skills,practice){
 function features(s){
  const v=new Map();
  for(const t of s.toLowerCase().match(/[a-z0-9]+/g)||[]){
   if(t.length<3)continue;
   const padded='^'+t+'$';
   for(let i=0;i+3<=padded.length;i++){
    const k=padded.slice(i,i+3);v.set(k,(v.get(k)||0)+1);
   }
  }
  return v;
 }
 const prototypes=skills.map(s=>features([s.goal,s.id,...s.fields.map(x=>x[0]),
   ...practice.filter(q=>q.expected.skill===s.id).map(q=>q.text)].join(' ')));
 const norm=v=>Math.sqrt([...v.values()].reduce((a,x)=>a+x*x,0))||1;
 const scales=prototypes.map(norm);
 return text=>{
  const f=features(text),len=norm(f);
  const scores=prototypes.map((v,i)=>{
   let dot=0;for(const [k,x] of f)dot+=x*(v.get(k)||0);
   return {id:skills[i].id,score:dot/(len*scales[i])};
  }).sort((a,b)=>b.score-a.score);
  return scores[0].score>scores[1].score?scores[0].id:null;
 };
}
function executor(mode,store,practice){
 need(Object.hasOwn(variants,mode),'bad mode');
 const cache=new Map(),loaded=new Map(),hits=new Map();
 let directory,intersect,classify,signatureIndex;
 const usage={gzip:0,raw:0,packets:0,cards:0,directories:0,bindings:0};
 function read(key,type){
  const obj=store[key];
  need(obj&&hash(obj.bytes)===obj.sha,'changed artifact');
  usage.gzip+=obj.gzip;usage.raw+=obj.bytes.length;usage[type]++;
  return obj.bytes;
 }
 function prepare(s){
  if(cache.has(s.id))return cache.get(s.id);
  const card=JSON.parse(read(s.id+'.card','cards'));
  const waves=plan(card,s);
  const ret={card,waves,desc:s};
  cache.set(s.id,ret);
  return ret;
 }
 function load(x){
  const id=x.desc.id;
  if(loaded.has(id))return loaded.get(id);
  const raw=read(id,'packets');
  need(hash(raw)===x.card.sha&&raw.length===x.card.size,'packet pin');
  const mod=decode(raw,'ah1'),p=L.lower(mod);
  need(p.key===id&&JSON.stringify(mod.fields.map(f=>f.slice(0,2)))===JSON.stringify(x.desc.fields),'different fields');
  need(byOutput(p.steps.map(([k,o,...v])=>[k,o,v]))===byOutput(x.card.edges),'different edges');
  const outputs=[...new Set([...p.notes.map(n=>n[1]),...(p.metrics||[]).map(n=>n[0])])];
  need(JSON.stringify(outputs)===JSON.stringify(x.card.outputs),'different outputs');
  if(mode==='D'){
   const byName=new Map(p.steps.map(row=>[row[0],row]));
   p.steps=x.waves.flat().map(k=>byName.get(k));
  }
  const f={raw:mod,run:v=>L.run(p,v)};
  if(!['A','D','G'].includes(mode)){f.run=bind(mod);usage.bindings++}
  loaded.set(id,f);
  return f;
 }
 function init(){
  if(directory)return;
  directory=JSON.parse(read('directory','directories'));
  need(directory.language==='ah/1'&&directory.policy==='public-read-local-review/1'&&directory.revision===1&&!directory.effects.length,'directory policy');
  if(mode==='A'||mode==='B')for(const s of directory.skills)load(prepare(s));
  if(mode==='F')intersect=hypergraph(directory.skills);
  if(mode==='H')classify=learn(directory.skills,practice);
  if(mode==='G'){
   signatureIndex=new Map();
   for(const s of directory.skills){
    const k=keys(s.fields.map(v=>v[0]));
    if(!signatureIndex.has(k))signatureIndex.set(k,[]);
    signatureIndex.get(k).push(s);
   }
  }
 }
 function dispatch(q){
  const none=state=>({state,skill:null});
  if(!['run','replace','lookup'].includes(q.op))return none('denied');
  if(q.revision!==1)return none('stale');
  init();
  const fields=Object.keys(q.values);
  if(fields.some(k=>!/^[a-z][a-z0-9-]*$/.test(k)))return none('clarify');
  const names=keys(fields);
  const proposal=classify?classify(q.text):null;
  // A suggestion changes the order of inspection only. Check for ambiguity even
  // after a suggestion passes, and fall back if it has the wrong signature.
  const ordered=proposal?directory.skills.slice().sort((a,b)=>Number(b.id===proposal)-Number(a.id===proposal)):directory.skills;
  const choices=intersect?intersect(fields):signatureIndex?signatureIndex.get(names)||[]:
   ordered.filter(s=>keys(s.fields.map(f=>f[0]))===names);
  if(choices.length!==1)return {...none('clarify'),proposal};
  const s=choices[0],x=prepare(s);
  const info={skill:s.id,proposal,estimatedBoundUs:x.card.warmBoundUs[1],payloadBytes:x.card.size};
  if(q.op==='lookup')return {...info,state:'info',goal:s.goal};
  const f=load(x);
  if(mode==='G'){
   const times=(hits.get(s.id)||0)+1;hits.set(s.id,times);
   if(times===2){f.run=bind(f.raw);usage.bindings++}
  }
  try{
   const output=f.run(q.values);
   need(output.effects.length===0,'unexpected effect');
   return {...info,state:'ok',output};
  }catch(e){
   if(!/^(Choose a valid option\.|Use a 64-character SHA-256 fingerprint\.|Enter a whole percentage from 0 to 100\.|Enter whole dollars from 0 to 100,000,000\.)$/.test(e.message))throw e;
   return {...info,state:'invalid',reason:e.message};
  }
 }
 return {dispatch,usage};
}
module.exports={publish,executor,variants,plan,hypergraph,learn,hash};
