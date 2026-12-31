// Generation 1 composes the public legacy records with local, pure skill modules.
// No code from a packet, record, external page or Markdown file enters script context.
const BASE = '440da1f1c01dab4ef1f58f49efe56f51cd634ea4';
const COLUMNS='id date section title claim key_fact stance status source_name source_type peer_reviewed evidence confidence importance tags url country datasets mission_fit keep_digging analysis'.split(' ');
function parseTSV(tsv) {
  const lines=tsv.replace(/^\uFEFF/,'').replace(/\r\n/g,'\n').replace(/\n$/,'').split('\n');
  if(lines.shift()!==COLUMNS.join('\t'))throw Error('Unknown catalog columns');
  const ids=new Set();
  return lines.map((line,index)=>{
    const cells=line.split('\t');
    if(cells.length!==COLUMNS.length || /[\r\u0000]/.test(line))throw Error('Ambiguous fields at line '+(index+2));
    const row=Object.fromEntries(COLUMNS.map((key,i)=>[key,cells[i]]));
    if(!/^(W\d+|SEC-[ABD])$/.test(row.id)||ids.has(row.id)||!row.title.trim()||
      !['A','B','D'].includes(row.section)||!['watch-pending','watch-skip','paper','dossier'].includes(row.status))
      throw Error('Unknown or duplicate evidence at line '+(index+2));
    ids.add(row.id);return row;
  });
}
function compile({tsv,spec,packets,desk,digests,logo}, language, validateDesk) {
  const {ensure,exact,lower}=language;
  exact(spec,'language policy modules curated');
  ensure(spec.language==='ah/1'&&spec.policy==='public-read-local-review/1','Unsupported policy');
  const records=parseTSV(tsv), ids=new Set(records.map(r=>r.id));
  ensure(records.length>0,'Empty source');
  const deskSpec=validateDesk(desk);
  for(const skill of deskSpec.skills)ensure(skill.refs.every(id=>ids.has(id)),'Unknown desk citation');
  const services=spec.modules.map(m=>{
    const module=lower(m), id='service/'+m.key, source=packets.find(s=>s.id===id);
    ensure(source?.kind==='service'&&source.ceiling==='public'&&source.status==='paper'&&
      source.provenance?.licence==='own-work'&&source.title?.trim(),'Unapproved service '+id);
    ensure(m.refs.every(ref=>ids.has(ref)),'Unknown service evidence');
    return {id,status:source.status,title:source.title,...module};
  });
  const keys=new Set(services.map(s=>s.key));
  ensure(keys.size===services.length&&services.length===packets.length,'Duplicate or unmatched service');
  ensure(services.every(s=>s.related.every(id=>id!==s.key&&keys.has(id))),'Unknown service relationship');
  ensure(spec.curated.length>0 && spec.curated.every(c=>ids.has(c.id)&&c.question?.trim()),'Unknown featured evidence');
  const papers={};
  for(const r of records){
    if(r.analysis==='papers/'+r.id+'.md'){
      ensure(!!digests[r.id],'Missing source digest '+r.id);
      papers[r.id]=digests[r.id];
    }
  }
  const projections=[];
  function emit(head,card,detail){
    for(const [surface,content] of [['menu',{}],['card',card],['detail',detail]]){
      projections.push({...head,surface,effects:[],...content});
    }
  }
  for(const row of records){
    const head={id:'obs/'+row.id.toLowerCase(),title:row.title,status:row.status,href:'#observatory/'+row.id};
    emit(head,{section:row.section,summary:row.claim,grade:row.evidence},{evidence:row,digest:papers[row.id]||null});
  }
  for(const s of services){
    const head={id:s.id,title:s.title,status:s.status,href:'#service/'+s.key};
    emit(head,{name:s.name,summary:s.intro,action:s.action},{program:s});
  }
  // Each route reads the detail projection. Same source correction also regenerates the short views.
  const detail=projections.filter(v=>v.surface==='detail');
  const data={profile:spec.language,base:BASE,policy:spec.policy,logo,desk:deskSpec,digests:papers,
    records:detail.filter(v=>v.evidence).map(v=>v.evidence),
    services:detail.filter(v=>v.program).map(v=>v.program),curated:spec.curated};
  return {records,services,projections,data};
}
function renderPage(template,css,js,data) {
  const safe=JSON.stringify(data).replaceAll('<','\\u003c').replaceAll('>','\\u003e').replaceAll('&','\\u0026');
  if (/<\/script/i.test(js)||/<\/style/i.test(css)) throw Error('Unexpected inline terminator');
  const parts={CSS:css,JS:js,DATA:safe};
  return template.replace(/@@(CSS|JS|DATA)@@/g,(_,key)=>parts[key]);
}
module.exports={BASE,COLUMNS,compile,renderPage,parseTSV};
