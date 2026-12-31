'use strict';
// Export a small, independently inspectable index before reading any packet.
// Output directory must be new so archived results cannot be overwritten.
const fs=require('node:fs'),path=require('node:path'),assert=require('node:assert/strict');
const {createHash}=require('node:crypto');
const {formats,encode,decode}=require('./formats.cjs');
const {modules,language,policy}=require('../../generation-1/community.ah.json');
const Language=require('../../generation-1/src/language.js');
const results=require('./results/skills.json');
const directory=process.argv[2];
if(!directory)throw Error('Pass a new destination directory');
fs.mkdirSync(directory);
const save=(file,body)=>fs.writeFileSync(path.join(directory,file),body,{flag:'wx'});
const json=(file,data)=>save(file,JSON.stringify(data,null,2)+'\n');
const measured=results.env;
const index={schema:'ah2r/catalog/1',language,policy,mode:'illustration',inference:false,
 externalEffects:[],sourceCommit:measured.commit,trial:measured.run,
 timings:'Node warm median microseconds per valid call. See results/skills.json in the benchmark.',
 skills:[],desk:'offer-desk.json'};
const detail=[];
for(const m of modules){
 const p=Language.lower(m),s=results[m.key];
 const packets={};
 for(const kind of formats){
  const file=m.key+'.'+kind+'.ah2r';
  const {bytes}=encode(m,kind);
  const sha256=createHash('sha256').update(bytes).digest('hex');
  assert.equal(sha256,s.formats[kind].hash);
  assert.deepEqual(decode(bytes,kind),m);
  save(file,bytes);
  packets[kind]={file,sha256,bytes:bytes.length};
 }
 const time=key=>results['time/'+m.key+'/'+key+'/ok'][0][1];
 index.skills.push({id:m.key,name:m.name,goal:m.intro,fields:m.fields.map(([id,kind])=>({id,kind})),
  operations:[...new Set(p.steps.map(s=>s[1]))],returns:['notes','amounts','effects'],
  statementCount:p.steps.length,conditionCount:p.notes.length,related:m.related,effects:m.effects,
  limit:m.limit,compiledOrder:s.executionOrder,medianUs:{ah1:time('ah1'),bound:time('bound'),plain:time('plain')},packets});
 detail.push({key:m.key,validCases:s.valid,invalidCases:s.invalid,source:m,
  statements:p.steps.map(([id,op,...inputs])=>({id,op,inputs,type:p.types[id],trueCount:s.statementTrue[id]??null})),
  conditions:p.notes.map(([equals,field,then],i)=>({field,equals,then,hits:s.noteHits[i],misses:s.valid-s.noteHits[i]}))});
}
json('index.json',index);
json('statements.json',detail);
json('offer-desk.json',results.desk);
save('README.txt',[
 'Authentic Human / Generation 2 / Round 2',
 'Read index.json first. Each tool has seven equivalent encodings. Choose one.',
 'statements.json includes the original AH/1 modules and the per-condition test counts.',
 'offer-desk.json is a separate finite demonstration. Masks are in field order with the last field varying fastest.',
 'Zero reasons sends the exact revision to a human. No decision grants rights. No model calls.',
 'The packet files are data. Match a separately trusted hash, decode with formats.cjs and validate with Language.lower.',
 'The included hashes can detect accidental changes. They do not establish the identity of the publisher.',
 'See https://github.com/pjrny/authentichuman/tree/community-likeness-gen2/likeness-community/generation-2/round-2',
 ''
].join('\n'));
console.log(index.skills.length+' skills, '+modules.length*formats.length+' packet files verified.');
