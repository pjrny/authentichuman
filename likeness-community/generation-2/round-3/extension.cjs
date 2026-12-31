'use strict';
// Offline extension experiment. All review decisions below are synthetic.
// No requests leave this process. The generated site is held only in memory.
const assert=require('node:assert/strict');
const {createHash}=require('node:crypto');
const {readFileSync}=require('node:fs');
const vm=require('node:vm');
const Language=require('../../generation-1/src/language.js');
const bind=require('../round-2/bind.cjs');
const {formats,encode,decode}=require('../round-2/formats.cjs');

const fixture={
  key:'royalty-check',name:'Reconcile a royalty statement',
  intro:'Compare an expected creator share with the payment reported.',
  action:'Check a payment',headline:'Does this payment match the stated share?',
  about:'Use whole US dollars and a whole percentage for this local illustration.',
  outcome:'Payment comparison',refs:['W375'],related:['monetize'],effects:[],
  limit:'This example excludes deductions, taxes and timing. It cannot verify an agreement or move funds.',
  fields:[['basis','usd','Reported gross revenue',1200],
    ['rate','percent','Creator percentage',25],['received','usd','Reported payment',250]],
  steps:[['difference','minus','expected','received'],['expected','share','basis','rate'],
    ['under','greater','expected','received'],['over','greater','received','expected'],
    ['match','equal','expected','received']],
  metrics:[['expected','Expected share'],['difference','Expected minus reported']],
  notes:[[true,'under','The reported payment is below the expected share.'],
    [true,'over','The reported payment exceeds the expected share.'],
    [true,'match','The amounts match.']]
};
const request={version:'ah/1',module:fixture};
const digest=x=>createHash('sha256').update(JSON.stringify(x)).digest('hex');
// An independent arithmetic oracle for whole dollars, with cents as output.
function oracle({basis,rate,received}){
  const expected=basis*rate,delta=expected-100*received;
  const note=delta===0?'The amounts match.':delta>0?
    'The reported payment is below the expected share.':'The reported payment exceeds the expected share.';
  return {notes:[note],amounts:[['Expected share',expected],['Expected minus reported',delta]],effects:[]};
}
function grid(){
  const rows=[];
  for(const basis of [0,1,49,1200,100000000])for(const rate of [0,1,25,33,100])
    for(const received of [0,1,49,250,300,100000000])rows.push({basis,rate,received});
  return rows;
}
function createHost(modules){
  const ops=new Set(modules.flatMap(m=>m.steps.map(step=>step[1])));
  const registry=new Map(modules.map(m=>[m.key,bind(m)]));
  const pending=new Map(),reviewed=new Set();
  function extend(candidate){
    Language.exact(candidate,'version module');
    const {module:m,version}=candidate;
    if(version!=='ah/1')throw Error('Unknown language');
    if(!Array.isArray(m.effects)||m.effects.length)throw Error('Effects forbidden');
    if(registry.has(m.key))throw Error('Duplicate skill');
    for(const [,op] of m.steps)if(!ops.has(op)){
      // No code, customer text or original source bytes in this ticket.
      if(!/^[a-z][a-z0-9-]{0,63}$/.test(op))throw Error('Invalid operation');
      const key=version+'/'+op;
      if(!pending.has(key))pending.set(key,{op,version,state:'pending',requests:0});
      pending.get(key).requests++;
      return {state:'pending'};
    }
    const fn=bind(m); // includes AH/1 structural validation
    if(!reviewed.has(digest(candidate)))throw Error('Missing review');
    return {state:'admitted',registry:new Map(registry).set(m.key,fn)};
  }
  return {extend,registry,pending,reviewed};
}
// Exercise the existing trusted renderer with a minimal DOM test double.
// This checks initialization, field updates and output, not browser layout.
function testMount(data,service){
  const script=readFileSync(require.resolve('../../generation-1/src/tools.js'),'utf8');
  const nodes=[];
  const el=(parent,tag,style,text)=>{
    const node={tag,style,text,children:[],setAttribute(){},replaceChildren(){this.children=[];},
      get valueAsNumber(){return Number(this.value)}};
    nodes.push(node);
    if(parent)parent.children.push(node);
    return node;
  };
  const mount=vm.runInNewContext(script+'\nmountTool',{Language});
  let result;
  mount(null,data,service,{el,link(){},bar(){},refList(){},saveJSON:(_,x)=>result=x});
  const save=nodes.find(n=>n.text==='Save result ↓');
  save.onclick();
  const before=JSON.parse(JSON.stringify(result.output));
  assert.deepEqual(before,oracle({basis:1200,rate:25,received:250}));
  const payment=nodes.find(n=>n.id==='input-received');
  payment.value='300';payment.oninput();save.onclick();
  assert.deepEqual(JSON.parse(JSON.stringify(result.output)),oracle({basis:1200,rate:25,received:300}));
}
function timing(fn,n){
  let sum=0;
  const samples=[];
  for(let r=-4;r<21;r++){
    const start=process.hrtime.bigint();
    for(let i=0;i<n;i++)sum+=fn(i);
    if(r>=0)samples.push(Number(process.hrtime.bigint()-start)/1000/n);
  }
  assert(sum>0);
  const sorted=[...samples].sort((a,b)=>a-b);
  return [5,10,15].map(i=>+sorted[i].toFixed(5));
}
async function run(){
  const {inputs,build}=await import('../../generation-1/build.mjs');
  const raw=inputs(),base=build(raw),host=createHost(raw.spec.modules);
  const {extend,registry,pending,reviewed}=host;
  const ocr=structuredClone(request);
  ocr.module.key='scan-royalty';ocr.module.steps[0][1]='ocr';
  for(let i=0;i<3;i++)assert.equal(extend(ocr).state,'pending');
  assert.equal(pending.size,1);
  assert.equal(registry.size,6);
  assert.throws(()=>extend(request),/Missing review/);
  assert.throws(()=>extend({...request,approved:true}),/Unsupported/);
  assert.throws(()=>extend({...request,version:'ah/2'}),/Unknown language/);
  assert.throws(()=>extend({...request,module:{...fixture,effects:['send']}}),/Effects forbidden/);
  assert.throws(()=>extend({...request,module:raw.spec.modules[0]}),/Duplicate skill/);
  // Simulate the host recording review of this one fixture only.
  reviewed.add(digest(request));
  assert.throws(()=>extend({...request,module:{...fixture,name:'Changed'}}),/Missing review/);
  const installed=extend(request);
  assert.equal(installed.state,'admitted');
  const runBound=installed.registry.get(fixture.key),cases=grid();
  for(const x of cases)assert.deepEqual(runBound(x),oracle(x));
  for(const k of formats){
    const {bytes}=encode(fixture,k);
    const m=decode(bytes,k);assert.deepEqual(m,fixture);
    const p=Language.lower(m),fn=bind(m);
    for(const x of cases){
      const expected=oracle(x);
      assert.deepEqual(Language.run(p,x),expected);
      assert.deepEqual(fn(x),expected);
    }
  }
  const invalid=[{rate:101},{received:-1},{basis:1.5},{payment:1},{rate:null}];
  for(const bad of invalid){
    const x={...cases[0],...bad};
    assert.throws(()=>runBound(x));assert.throws(()=>Language.run(Language.lower(fixture),x));
  }
  // The existing compiler also needs a matching public service descriptor.
  const packet={id:'service/'+fixture.key,title:'Royalty reconciliation',kind:'service',
    ceiling:'public',status:'paper',provenance:{licence:'own-work',source:'Synthetic review fixture'}};
  const next={...raw,spec:{...raw.spec,modules:[...raw.spec.modules,fixture]},packets:[...raw.packets,packet]};
  const after=build(next),views=base.manifest.views;
  assert.equal(after.services.length,7);
  assert.deepEqual(after.records,base.records);
  assert.deepEqual(after.manifest.views.slice(0,views.length),views);
  assert.deepEqual(after.manifest.views.slice(views.length).map(v=>v.surface),['menu','card','detail']);
  assert(after.html.includes(fixture.headline));
  testMount(after.data,after.services.at(-1));
  assert.equal(installed.registry.size,7);
  for(const [key,fn] of registry)assert.equal(installed.registry.get(key),fn);
  const timingUs={
    install:timing(()=>extend(request).registry.size,128),
    run:timing(i=>runBound(cases[i%cases.length]).notes.length,cases.length*32),
    rebuild:timing(()=>build(next).html.length,1)
  };
  return {
    id:fixture.key,skillsBefore:base.services.length,skillsAfter:after.services.length,
    unchangedViews:views.length,addedViews:after.manifest.views.length-views.length,
    beforeHTMLBytes:Buffer.byteLength(base.html),afterHTMLBytes:Buffer.byteLength(after.html),
    unchangedRecords:base.records.length,oracleCases:cases.length,formats:formats.length,
    parity:cases.length*formats.length*2,invalidInputs:invalid.length,rejected:6,
    missingTool:{...pending.values().next().value,unique:pending.size},approvalSimulation:true,
    coreEdits:0,rendererEdits:0,rendererFixtureChecks:2,externalEffects:0,
    node:process.version,units:'microseconds, Q1 median Q3 of 21 batch averages after 4 warmups',timingUs,
    limitations:'In-memory fixture. Review is simulated. Install excludes writing, review and tests. Rebuild includes all seven tools with warm source data. The generic renderer passed a DOM test double. The site still says six services in fixed copy. No deployment or live OCR.'
  };
}
module.exports=run;
module.exports.fixture=structuredClone(fixture);
if(require.main===module)run().then(data=>console.log(JSON.stringify(data))).catch(e=>{console.error(e);process.exitCode=1});
