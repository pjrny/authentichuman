'use strict';
const fs=require('node:fs'),assert=require('node:assert/strict'),{join,resolve}=require('node:path');
const {execFileSync}=require('node:child_process');
const {pathToFileURL}=require('node:url');
const {createHash}=require('node:crypto');
const {plan,execute,profiles}=require('./planner.cjs');
const root=resolve(__dirname,'../generation-1');
const engine=require(join(root,'src/desk-engine.js')),language=require(join(root,'src/language.js'));
const compiler=require(join(root,'src/compiler.js'));
const {table,specialize}=require('../benchmark-lab/table.cjs');
const {compute}=require('./decision/bridge.cjs');
const hash=b=>createHash('sha256').update(b).digest('hex');
const deskSource=()=>fs.readFileSync(join(root,'src/desk-engine.js'),'utf8').replaceAll('\r\n','\n');
function confirm(data,masks){
  // An independent check of all entries, including reason order, before publication.
  assert.deepEqual(masks,table(data.desk,engine),'Decision provider changed meaning');
  return masks;
}
async function build(profile,output,previous=null){
  const t=process.hrtime.bigint();
  const p=plan(profile);
  const resolveMs=Number(process.hrtime.bigint()-t)/1e6;
  const {inputs}=await import(pathToFileURL(join(root,'build.mjs')).href);
  const dest=resolve(output),bin=process.env.AH_RENDER||join(__dirname,'target/release/render');
  let wireBytes=0;
  if(fs.existsSync(dest)&&fs.readdirSync(dest).length)throw Error('Use a fresh output directory');
  const steps={
    read:inputs,
    lower:raw=>compiler.compile(raw,language,engine.validateDesk).data,
    decide:data=>p.decision==='reference'?table(data.desk,engine):compute(data.desk,process.env.AH_DECIDE),
    confirm,
    bind:masks=>specialize(deskSource(),masks),
    render:(data,deskSource)=>{
      const input=JSON.stringify({data,deskSource,edition:'gen2'});
      wireBytes=Buffer.byteLength(input);
      execFileSync(bin,[root,dest],{input,timeout:20000,windowsHide:true});
      return dest;
    },
    delivery:out=>{
      const catalog=fs.readFileSync(join(out,'catalog.json'));
      const html=fs.readFileSync(join(out,'index.html'),'utf8');
      const digest=hash(catalog);
      assert(html.includes(digest)&&html.includes("fetch('./catalog.json'"),'Missing catalog binding');
      assert(html.includes('Generation 2 · Likeness community'));
      return {page:hash(html),catalog:digest};
    }
  };
  const run=execute(p,steps,previous);
  return {...run,resolveMs,wireBytes};
}
module.exports={build,confirm,root,hash};
if(require.main===module){
  const [name,out]=process.argv.slice(2);
  assert(Object.hasOwn(profiles,name)&&out,'node build.cjs PROFILE NEW_DIRECTORY');
  build(profiles[name],out).then(({ms,receipt,resolveMs,wireBytes})=>{
    console.log(JSON.stringify({ms,receipt,resolveMs,wireBytes}));
  }).catch(e=>{console.error(e);process.exitCode=1});
}
