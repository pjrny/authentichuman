import {readFileSync as read,writeFileSync as write,mkdirSync,readdirSync} from 'node:fs';
import {fileURLToPath} from 'node:url';
import {resolve,join} from 'node:path';
import {createHash} from 'node:crypto';
import compiler from './src/compiler.js';
import language from './src/language.js';
import deskEngine from './src/desk-engine.js';
export const here=fileURLToPath(new URL('.',import.meta.url));
const src=p=>read(resolve(here,p),'utf8').replace(/\r\n/g,'\n');
const hash=s=>createHash('sha256').update(s).digest('hex');
const json=x=>JSON.stringify(x,null,2)+'\n';
const cssFiles=['site.css','desk.css','observatory.css'];
const jsFiles=['language.js','desk-engine.js','desk.js','observatory.js','tools.js','site.js'];
export function inputs(){
  const tsv=src('../data/observatory-likeness.tsv');
  const digests=Object.fromEntries(compiler.parseTSV(tsv).filter(r=>r.analysis==='papers/'+r.id+'.md').map(r=>[r.id,src('../../'+r.analysis)]));
  return {tsv,digests,spec:JSON.parse(src('community.ah.json')),desk:JSON.parse(src('desk.json')),
    packets:readdirSync(join(here,'../packets')).filter(f=>/^service-[a-z-]+\.json$/.test(f)).sort().map(f=>JSON.parse(src('../packets/'+f))),
    logo:'data:image/webp;base64,'+read(join(here,'../../assets/logo/logo-minimalist-head.webp')).toString('base64')};
}
export function build(raw=inputs()){
  const compiled=compiler.compile(raw,language,deskEngine.validateDesk);
  const css=cssFiles.map(f=>src('src/'+f)).join('\n');
  const js=jsFiles.map(f=>src('src/'+f)).join('\n;\n');
  const html=compiler.renderPage(src('src/template.html'),css,js,compiled.data);
  const views=compiled.projections.map(v=>({id:v.id,surface:v.surface,digest:hash(JSON.stringify(v))}));
  const manifest={version:'ah/1',base:compiler.BASE,sourceScope:'A/B/D public TSV and service packets',
    policy:compiled.data.policy,records:compiled.records.length,services:compiled.services.length,
    sourceSHA256:hash(JSON.stringify(raw)),compilerSHA256:hash(src('src/compiler.js')+src('build.mjs')+js+css+src('src/template.html')),
    siteSHA256:hash(html),viewSetSHA256:hash(JSON.stringify(views)),views};
  return {...compiled,manifest,html};
}
if(process.argv[1]&&resolve(process.argv[1])===fileURLToPath(import.meta.url)){
  const result=build(), dir=join(here,'dist');
  mkdirSync(dir,{recursive:true});
  write(join(dir,'index.html'),result.html);
  write(join(dir,'manifest.json'),json(result.manifest));
  write(join(dir,'projections.json'),json(result.projections));
  write(join(dir,'agent-index.json'),json({profile:result.data.profile,policy:result.data.policy,
    services:result.data.services,desk:result.data.desk.skills,evidence:result.projections.filter(v=>v.id.startsWith('obs/')&&v.surface==='card')}));
  console.log('Generation 1',result.records.length,'records,',result.services.length,'services,',result.projections.length,'views');
  console.log('SHA-256',result.manifest.siteSHA256);
  if(process.argv.includes('--benchmark')){
    const {benchmark}=await import('./benchmark.mjs');
    const comparison=benchmark(result);
    write(join(dir,'benchmark.json'),json(comparison));console.log(json(comparison));
  }
}
