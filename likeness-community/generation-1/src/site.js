(function(){
  'use strict';
  const data=JSON.parse(document.getElementById('payload').textContent);
  const root=document.getElementById('root'),nav=document.getElementById('nav'),toggle=document.getElementById('nav-toggle');
  const code='https://github.com/pjrny/authentichuman/tree/community-likeness-gen2/likeness-community/generation-1';
  document.getElementById('brandmark').src=data.logo;
  document.getElementById('code-link').href=code;
  const el=(node,tag,cls='',text)=>{
    const item=document.createElement(tag);
    if(cls)item.className=cls;
    if(text!==undefined)item.textContent=text;
    node.append(item);return item;
  };
  function link(node,route,label,cls){const a=el(node,'a',cls,label);a.href=route;return a}
  function saveJSON(filename,record){
    const url=URL.createObjectURL(new Blob([JSON.stringify(record,null,2)+'\n'],{type:'application/json'}));
    const a=link(document.body,url,'');a.download=filename;a.hidden=true;a.click();a.remove();
    setTimeout(()=>URL.revokeObjectURL(url),30000);
  }
  const badges={paper:'In paper',dossier:'Dossier','watch-pending':'Pending review','watch-skip':'Skipped'};
  function refList(node,ids,questions=false){
    const list=el(node,'div','ah-refs');
    ids.forEach(id=>{
      const r=data.records.find(r=>r.id===id);
      const a=link(list,'#observatory/'+id,'','ah-ref');
      el(a,'span','eyebrow',id);el(a,'strong','',questions?data.curated.find(c=>c.id===id).question:r.title);
      el(a,'span','ah-status',badges[r.status]);
      el(a,'span','ah-arr','↗').setAttribute('aria-hidden','true');
    });
  }
  function bar(node,title,label,route) {
    const head=el(node,'div','ah-bar ah-section-head');
    el(head,'h2','',title);if(label)link(head,route,label+' →','text');
  }
  function icon(node,key){
    const paths={
      identify:'M3 8V4h4m10 0h4v4M3 16v4h4m10 0h4v-4M9 10a3 3 0 1 0 6 0 3 3 0 1 0-6 0m-2 8q5-6 10 0',
      protect:'M12 2 4 6v6q0 6 8 10 8-4 8-10V6L12 2Zm-4 10 3 3 5-6',
      monetize:'M4 6h16M12 3v17M7 21h10M6 6 2 14h8L6 6m12 0-4 8h8L18 6M2 14q4 5 8 0m4 0q4 5 8 0',
      'likeness-agent':'M3 4h18v13H9l-6 4V4Zm4 5h10M7 13h6',
      assetid:'M9 3 6 21M18 3l-3 18M3 9h18M2 15h18',
      'bearer-bond':'M3 3v18h18M7 15l4-5 4 2 6-8m-5 0h5v5'
    };
    const ns='http://www.w3.org/2000/svg',svg=document.createElementNS(ns,'svg'),p=document.createElementNS(ns,'path');
    svg.setAttribute('viewBox','0 0 24 24');svg.setAttribute('aria-hidden','true');svg.setAttribute('width','28');svg.setAttribute('height','28');
    p.setAttribute('d',paths[key]||paths.identify);p.setAttribute('fill','none');p.setAttribute('stroke','currentColor');p.setAttribute('stroke-width','1.55');p.setAttribute('stroke-linejoin','round');p.setAttribute('stroke-linecap','round');svg.append(p);node.append(svg);
  }
  function cards(node,items){
    const grid=el(node,'div','ah-cards');
    items.forEach(s=>{
      const a=link(grid,'#service/'+s.key,'','ah-card');
      const top=el(a,'div','ah-bar');icon(top,s.key);
      el(top,'span','ah-arr','↗').setAttribute('aria-hidden','true');
      el(a,'h3','',s.name);el(a,'p','',s.intro);
      el(a,'span','ah-go',s.action+' →');
    });
  }
  function heading(title,description,tag){
    const page=el(root,'section','wrap ah-section');
    el(page,'div','eyebrow',tag);el(page,'h1','ah-title',title);el(page,'p','ah-lead',description);
    return page;
  }
  function home(){
    const hero=el(root,'section','ah-hero'),frame=el(hero,'div','wrap ah-hero-layout');
    const copy=el(frame,'div','ah-copy');
    el(copy,'div','eyebrow','Likeness community');
    const h=el(copy,'h1','','Your likeness.');el(h,'em','','Your terms.');
    el(copy,'p','','Decide how your face and voice can be used. Check an offer, compare what you’d earn and see which rights you’d be giving up.');
    const actions=el(copy,'div','ah-actions');
    link(actions,'#desk','Review a sample offer →','btn primary');
    link(actions,'#tools','Explore tools','btn');
    const art=el(frame,'div','ah-plate');art.setAttribute('aria-hidden','true');
    const disk=el(art,'div','ah-disk');
    el(disk,'div','ah-lines');el(art,'div','ah-orbit orbit-a');el(art,'div','ah-orbit orbit-b');
    const mark=el(art,'img','ah-mark');mark.src=data.logo;mark.alt='';
    el(art,'span','ah-star star-a','✳');el(art,'span','ah-star star-b','✦');
    el(art,'span','ah-plate-id','AH   /   01');
    const content=el(root,'section','wrap ah-section ah-home');
    bar(content,'Start with a question','All '+data.services.length+' tools','#tools');cards(content,data.services.slice(0,3));
    const strip=el(content,'div','ah-strip');
    const block=el(strip,'div','');el(block,'div','eyebrow','The Observatory');
    el(block,'h2','',data.records.length+' research records');
    el(block,'p','','Read the source, its limitations and the editor’s decision. Follow a related record to see what changed.');
    link(strip,'#observatory','Browse the catalog →','btn');
    refList(content,data.curated.map(c=>c.id),true);
    const explainer=el(content,'div','ah-next');
    el(explainer,'span','','Curious how the decisions work?');link(explainer,'#skills','Read the skill library →','text');
  }
  function tools(){
    const wrap=heading('Tools for your likeness','Start with a question. Each tool runs in this tab and shows its assumptions alongside the research.',data.services.length+' services');
    cards(wrap,data.services);
    const band=el(wrap,'div','ah-strip');
    const block=el(band,'div');el(block,'div','eyebrow','Request desk');el(block,'h2','','A complete offer, term by term');
    el(block,'p','','Try adding a voice to a portrait request and see which decisions change.');link(band,'#desk','Review an offer →','btn');
  }
  function skills(){
    const wrap=heading('Skill library','Each skill names its inputs, dependencies and outputs. Inspect the rules that created each result, or save their definitions for an independent review.','How the site works');
    bar(wrap,'The request desk','Try it','#desk');
    const list=el(wrap,'div','ah-flow');
    for(const [i,s] of data.desk.skills.entries()){
      const block=el(list,'article','');
      el(block,'div','eyebrow','0'+(i+1)+' / '+s.id);
      el(block,'h3','',s.label);el(block,'p','',s.text);
      el(block,'div','ah-small',s.needs.length?'Uses '+s.needs.join(' + '):'Starts with the offer');
      el(block,'code','',s.returns);
    }
    const desk=el(wrap,'details','ah-fold');
    el(desk,'summary','','Inspect all four desk contracts');el(desk,'pre','',JSON.stringify(data.desk.skills,null,2));
    bar(wrap,'Tool definitions','Try all tools','#tools');
    for(const s of data.services){
      const d=el(wrap,'details','ah-fold');
      el(d,'summary','',s.name+' · '+s.steps.length+' operations');
      el(d,'p','',s.limit);el(d,'p','','Inputs are listed first. Each operation then names a result, an operator and its dependencies. Rules match those results to explanations.');
      el(d,'pre','',JSON.stringify({inputs:s.fields,operations:s.steps,types:s.types,rules:s.notes,amounts:s.metrics||[],effects:s.effects},null,2));
      link(d,'#service/'+s.key,'Open this tool →','text');
    }
    const save=el(wrap,'button','btn primary ah-inline','Save skill definitions ↓');
    save.onclick=()=>saveJSON('authentic-human-skills.json',{profile:data.profile,policy:data.policy,source:data.base,services:data.services,desk:data.desk});
  }
  function about(){
    const wrap=heading('About Authentic Human','This edition brings identity, protection and compensation together around one decision. Who may use a person’s likeness, under which terms?','Likeness community');
    const blocks=[
     ['What this site can do','The request desk simulates a fictional offer. The tools help compare terms, identify questions and prepare a local record. Only the person whose likeness is involved can decide what the example should mean for them.'],
     ['What stays here','The tools work without an account or an external server. Nothing is filed, signed, registered or paid. Selecting a file reads it in this tab. Downloads stay on your device. Refreshing clears in-memory choices. Source links leave this site when you open them.'],
     ['How to read the catalog','The Observatory retains every record in the source community’s identification, protection and monetization sections, including adjacent research. A paper, a lead awaiting review and a skipped item have different editorial status. Labels and claims come from the source catalog and may be incomplete.'],
     ['Why a decision expires','A decision on one draft applies only to that revision. Even a shorter term requires a fresh review. The example keeps evidence, the rules for a comparison and decisions separate. None of these examples establishes legal authority.']
    ];
    const col=el(wrap,'div','ah-info');
    for(const [title,body] of blocks){const section=el(col,'article');el(section,'h2','',title);el(section,'p','',body)}
    const info=el(wrap,'div','ah-next');el(info,'span','eyebrow','Source '+data.base.slice(0,8));
    const a=link(info,'https://github.com/pjrny/authentichuman/tree/'+data.base+'/likeness-community','Original community snapshot ↗','text');a.target='_blank';a.rel='noopener noreferrer';
    link(info,'#skills','Inspect the rules →','text');
  }
  function changeMenu(open){toggle.setAttribute('aria-expanded',String(open));nav.classList.toggle('open',open);toggle.textContent=open?'Close':'Menu'}
  toggle.onclick=()=>changeMenu(!nav.classList.contains('open'));
  document.addEventListener('keydown',e=>{if(e.key==='Escape'&&nav.classList.contains('open')){changeMenu(false);toggle.focus()}});
  document.getElementById('skip').onclick=()=>root.focus();
  const kit={el,link,saveJSON,refList,bar};
  function route(){
    const [view,key,...extra]=(location.hash.slice(1)||'home').split('/');
    let title,active=view;
    changeMenu(false);root.replaceChildren();
    const item=data.services.find(s=>s.key===key);
    if(view==='service'&&item&&!extra.length){active='tools';title=item.name;mountTool(root,data,item,kit)}
    else if(view==='observatory'&&!extra.length){title='Observatory';mountObservatory(root,data,key)}
    else if(view==='desk'&&!key){title='Request desk';mountDesk(root,data)}
    else if(view==='tools'&&!key){title='Tools';tools()}
    else if(view==='skills'&&!key){title='Skill library';skills()}
    else if(view==='about'&&!key){title='About';about()}
    else if(view==='home'&&!key){title='Likeness community';home()}
    else{title='Page unavailable';link(heading(title,'This link does not match a page in this edition.','Authentic Human'),'#home','Back to home','text')}
    root.dataset.route=location.hash.slice(1)||'home';
    document.title=title+' · Authentic Human';
    for(const a of document.querySelectorAll('.ah-header a')){
      if(a.hash==='#'+active)a.setAttribute('aria-current','page');else a.removeAttribute('aria-current');
    }
    root.focus({preventScroll:true});window.scrollTo(0,0);
  }
  window.addEventListener('hashchange',route);
  nav.addEventListener('click',e=>{if(e.target.closest('a'))changeMenu(false)});
  route();
})();
