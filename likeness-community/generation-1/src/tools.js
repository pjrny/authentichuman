// Renderer for compiled AH/1 service programs.
function mountTool(root,data,mod,kit){
  const {el,link,saveJSON,refList,bar}=kit;
  const wrap=el(root,'section','wrap ah-section');
  link(wrap,'#tools','← All tools','text');
  el(wrap,'div','eyebrow ah-topic',mod.title);
  el(wrap,'h1','ah-title',mod.headline);
  el(wrap,'p','ah-lead',mod.about);
  const grid=el(wrap,'div','ah-columns');
  const form=el(grid,'section','ah-panel');
  const row=el(form,'div','ah-bar');
  el(row,'h2','ah-panel-title',mod.name);
  const reset=el(row,'button','text','Reset');
  const controls={}, values={};
  // One plan per mounted tool. Drop it on navigation. Older browser builds
  // and comparison providers can keep using the original run interface.
  let evaluate, visits=0;
  function execute(){
    if(!evaluate&&++visits>=16&&typeof Language.prepare==='function'){
      const {id,status,title,types,...source}=mod;
      evaluate=Language.prepare(source);
    }
    return evaluate?evaluate(values):Language.run(mod,values);
  }
  let digest='',busy=false,serial=0,receipt;
  const fileMode=mod.fields.some(f=>f[1]==='filehash');
  for(const [key,kind,label,initial] of mod.fields){
    const line=el(form,'label','ah-field ah-'+kind);
    const caption=el(line,'span','',label), box=el(line,'input','');
    controls[key]=box;
    if(kind==='check'){
      box.type='checkbox';line.prepend(box);
    }else if(kind==='filehash'){
      box.type='file';
      box.onchange=async()=>{
        const turn=++serial,file=box.files[0];digest='';busy=false;
        if(!file){display();return;}
        if(file.size>25*1024*1024){message('Choose a file no larger than 25 MiB.');return;}
        if(!globalThis.crypto?.subtle){message('File comparison requires Web Crypto. Open in a recent Chromium browser locally or over HTTPS.');return;}
        busy=true;display();
        try{
          const sum=await crypto.subtle.digest('SHA-256',await file.arrayBuffer());
          if(turn!==serial)return;
          digest=Array.from(new Uint8Array(sum),v=>v.toString(16).padStart(2,'0')).join('');
          busy=false;display();
        }catch{if(turn===serial){busy=false;message('The file could not be read. Select it again.');}}
      };
    }else if(kind==='digest'){
      box.spellcheck=false;box.autocomplete='off';box.maxLength=128;box.placeholder='64 hexadecimal characters';
    }else{
      box.type='number';box.step='1';box.min='0';box.max=kind==='percent'?'100':'100000000';box.value=String(initial);box.inputMode='numeric';
    }
    if(kind!=='filehash')box.oninput=display;
    box.id='input-'+key;
  }
  const panel=el(grid,'aside','ah-panel ah-result');
  el(panel,'div','eyebrow','Local result');
  el(panel,'h2','ah-panel-title',mod.outcome);
  const result=el(panel,'div','ah-answer');result.setAttribute('aria-live','polite');
  el(panel,'p','ah-small',mod.limit);
  const download=el(panel,'button','btn primary','Save result ↓');
  download.onclick=()=>{if(receipt)saveJSON(mod.key+'-result.json',receipt)};
  function message(text){
    receipt=null;download.disabled=true;result.replaceChildren();el(result,'p','ah-msg',text);
  }
  function display(){
    if(fileMode&&(!digest||busy)){message(busy?'Reading file locally…':'Choose a file to begin.');return}
    try {
      for(const [key,kind] of mod.fields){
        const input=controls[key];
        values[key]=kind==='check'?input.checked:kind==='filehash'?digest:kind==='digest'?input.value.trim():input.valueAsNumber;
      }
      const output=execute();
      result.replaceChildren();
      if(fileMode)el(result,'code','ah-hash',digest);
      for(const [label,cents] of output.amounts){
        const pair=el(result,'div','ah-line');
        el(pair,'span','',label);
        el(pair,'b','',new Intl.NumberFormat('en-US',{style:'currency',currency:'USD',minimumFractionDigits:0,maximumFractionDigits:2}).format(cents/100));
      }
      const list=el(result,'ul','');
      output.notes.forEach(note=>el(list,'li','',note));
      receipt={profile:data.profile,source:data.base,mode:'local illustration',skill:mod.id,inputs:{...values},
        amountUnit:'USD cents',output,limitations:mod.limit,sourceIds:mod.refs};
      download.disabled=false;
    }catch(e){message(e.message)}
  }
  reset.onclick=()=>{
    ++serial;digest='';busy=false;
    for(const [key,kind,,initial] of mod.fields){
      const field=controls[key];if(kind==='check')field.checked=false;else field.value=initial===undefined?'':String(initial);
    }
    display();
  };
  display();
  if(mod.key==='monetize'||mod.key==='likeness-agent')link(form,'#desk','Try a complete offer →','text ah-inline');
  if(mod.key==='bearer-bond'){
    const note=el(wrap,'details','ah-fold');
    el(note,'summary','','How this relates to Your Face Is a Bearer Bond');
    el(note,'p','','The original canvas explores a premium when origin is knowable and supply is scarce. This exercise separates both assumptions from the payment difference. A premium can appear even if one assumption is missing. The outcome is a question for research.');
    el(note,'p','','The original workbench remains in the source branch. Its remote model and ledger actions are outside this local tool.');
  }
  bar(wrap,'Research behind this tool','All records','#observatory');
  refList(wrap,mod.refs);
  if(mod.related.length){
    const next=el(wrap,'div','ah-next');el(next,'span','eyebrow','Related tools');
    for(const key of mod.related)link(next,'#service/'+key,data.services.find(m=>m.key===key).name+' →','text');
  }
}
