'use strict';
// Domain hints, not credentials. Hyperedges connect purpose, media, operations and output.
const edges={
 identify:['identity','person','origin','evidence','account','portrait','review'],
 protect:['misuse','alert','portrait','voice','response','evidence','report'],
 monetize:['fees','compare','buyer','percentage','money','offer'],
 'likeness-agent':['delegate','buyer','reply','limits','prepare','assistant'],
 assetid:['file','fingerprint','hash','version','compare','origin'],
 'bearer-bond':['premium','scarcity','origin','hypothesis','money','market'],
 desk:['decision','offer','terms','change','training','review','voice'],
 observatory:['catalog','research','citation','source','evidence','paper','search']
};
const href=id=>['desk','observatory'].includes(id)?'#'+id:'#service/'+id;
// Two-step traversal of the term-to-tasks incidence matrix, with degree discounts.
// Each feature contributes 1/degree across adjacent skills. Return all tied leaders.
function rank(tags,graph=edges,weighted=true) {
 const scores=Object.fromEntries(Object.keys(graph).map(id=>[id,0]));
 for(const tag of new Set(tags)){
   const found=Object.keys(graph).filter(id=>graph[id].includes(tag));
   for(const id of found) scores[id]+=weighted?1/found.length:1;
 }
 const best=Math.max(...Object.values(scores));
 return best?Object.keys(scores).filter(id=>Math.abs(scores[id]-best)<1e-8):[];
}
function describe(data){
 return Object.entries(edges).map(([id,tags])=>[id,href(id),tags,data.services.find(x=>x.key===id)?.refs||[]]);
}
function symbols(rows){
 return ['@AH/1 Likeness local ~effects=0',...rows.map(([id,link,tags,refs])=>id+'>'+link+' | '+tags.join(' ')+' | '+refs.join(' '))].join('\n');
}
function parse(str){
 const [head,...rows]=str.split('\n');
 if(head!=='@AH/1 Likeness local ~effects=0')throw Error('Unsupported header');
 return rows.map(l=>{const [path,tags,refs]=l.split(' | ');const [id,link]=path.split('>');return [id,link,tags.split(' '),refs?refs.split(' '):[]]});
}
module.exports={rank,describe,symbols,parse,edges};
