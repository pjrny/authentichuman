import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import {build,inputs,here} from '../build.mjs';
import Language from '../src/language.js';
import {benchmark} from '../benchmark.mjs';
const raw=inputs(), b=build(raw), fresh=build();
assert.equal(fresh.html,b.html);
assert.deepEqual(fresh.manifest,b.manifest);
assert.equal(b.html,readFileSync(join(here,'index.html'),'utf8').replaceAll('\r\n','\n'),'Regenerate the downloadable site');
assert.equal(b.services.length,6);
assert.equal(b.projections.length,1068);
assert.equal(b.records.length,350);
assert.equal(Object.keys(b.data.digests).length,5);
assert.deepEqual(JSON.parse(b.html.split('<script id="payload" type="application/json">')[1].split('</script>')[0]),b.data);
const cases=[
  x=>x.spec.policy='private',x=>x.spec.language='ah/2',x=>x.spec.modules[0].effects.push('publish'),
  x=>x.spec.modules[0].fields[0][1]='unknown',x=>x.spec.modules[0].steps[0][2]='complete',
  x=>x.spec.modules[0].steps[0][2]='unbound',x=>x.spec.modules[0].steps[0][1]='run',
  x=>x.spec.modules[2].steps[0][2]='rate',x=>x.spec.modules[0].refs[0]='W999999',
  x=>x.packets[0].ceiling='operator',x=>x.packets[0].provenance.licence='',
  x=>x.tsv+=x.tsv.split('\n')[1]+'\n', x=>x.tsv=x.tsv.replace('watch-pending','unreviewed'),
  x=>x.tsv=x.tsv.replace('\tA\t','\tA\tjunk\t'),x=>delete x.digests.W01
];
for(const change of cases){const x=structuredClone(raw);change(x);assert.throws(()=>build(x))}
const update=structuredClone(raw), original=b.records.find(r=>r.id==='W160');
const line=update.tsv.split('\n').find(l=>l.startsWith('W160\t'));
const cells=line.split('\t');cells[3]='Corrected title';cells[7]='watch-skip';cells[20]='<script>example</script>';
update.tsv=update.tsv.replace(line,cells.join('\t'));
const corrected=build(update), selected=corrected.projections.filter(p=>p.id==='obs/w160');
assert.equal(selected.length,3);
assert(selected.every(v=>v.title==='Corrected title'&&v.status==='watch-skip'));
assert.equal(original.status,'watch-pending');
assert.equal(corrected.manifest.views.filter((v,i)=>v.digest!==b.manifest.views[i].digest).length,3);
assert(!corrected.html.includes(cells[20]));
assert.equal(corrected.data.records.find(r=>r.id==='W160').analysis,cells[20]);
const mod=key=>b.services.find(s=>s.key===key);
const reordered=structuredClone(raw);
reordered.spec.modules.find(m=>m.key==='protect').steps.reverse();
const rebuilt=build(reordered);
assert.deepEqual(rebuilt.services,b.services);
assert.equal(rebuilt.html,b.html);
const run=(key,input)=>Language.run(mod(key),input);
const money={gross:1000,share:80,pool:650,rate:100};
assert.deepEqual(run('monetize',money).amounts.map(row=>row[1]),[80000,65000,15000]);
for(const share of [-1,101,0.2,NaN,null,'80'])assert.throws(()=>run('monetize',{...money,share}));
assert.equal(run('protect',{original:true,terms:true,link:true,sent:false}).notes.length,1);
assert.equal(run('identify',{account:false,origin:false,authority:false,scope:false}).notes.length,4);
assert.deepEqual(run('likeness-agent',{read:true,compare:true,draft:true,send:true,sign:true}).effects,[]);
assert.match(run('assetid',{current:'a'.repeat(64),previous:'a'.repeat(64)}).notes[0],/match/);
assert.throws(()=>run('assetid',{current:'a',previous:''}));
const answers=new Set();
for(const known of [10,20])for(const visible of [true,false]){
  answers.add(run('bearer-bond',{known,other:15,visible,scarce:true}).notes[0]);
}
assert.equal(answers.size,4);
const receipt=benchmark(b);
assert.equal(receipt.generation1.exactCells,7350);
assert.deepEqual(receipt,JSON.parse(readFileSync(join(here,'receipts/comparison.json'),'utf8')));
assert.throws(()=>benchmark(corrected));
console.log('6 service programs, 15 invalid builds, correction trace, reordering, benchmark and snapshot passed.');
