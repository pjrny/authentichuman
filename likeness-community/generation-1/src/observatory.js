/* Read-only projection of the original 21-field catalogue. All source text stays inert. */
function mountObservatory(root, data, id) {
  const fields = ['id','date','section','title','claim','key_fact','stance','status','source_name',
    'source_type','peer_reviewed','evidence','confidence','importance','tags','url','country',
    'datasets','mission_fit','keep_digging','analysis'];
  const sections = {A:'Identification', B:'Protection', D:'Monetization'};
  const statuses = {dossier:'Dossier', paper:'Paper', 'watch-pending':'Pending review', 'watch-skip':'Skipped'};
  const limit = 10;
  const defaults = () => ({q:'', section:'', status:'', type:'', peer:'', tag:'', sort:'original', page:1});
  // Keep only in-memory UI state. Searches never enter the URL, storage or the export.
  const state = mountObservatory.state || (mountObservatory.state = defaults());
  const records = data.records;
  const make = (tag, cls, text) => {
    const el = document.createElement(tag);
    if (cls) el.className = cls;
    if (text !== undefined) el.textContent = text;
    return el;
  };
  const link = (href, cls, text) => {
    const a = make('a', cls, text);
    a.href = href;
    return a;
  };
  const button = (text, cls, action) => {
    const b = make('button', cls, text);
    b.type = 'button';
    b.addEventListener('click', action);
    return b;
  };
  const tags = row => row.tags.split(';').map(t => t.trim()).filter(Boolean);
  const norm = text => text.normalize('NFKD').replace(/\p{M}/gu, '').toLowerCase();
  const recordUrl = row => '#observatory/' + encodeURIComponent(row.id);
  const status = row => make('span', 'obs-status' + (row.status.startsWith('watch-') ? ' obs-watch' : ''), statuses[row.status] || row.status);
  const meta = row => make('span', 'obs-meta', row.id + '  /  ' + sections[row.section] + '  /  ' + row.date);
  const shell = make('section','obs-shell wrap');
  root.replaceChildren(shell);

  function disclosure(title, text) {
    const panel = make('details','obs-disclosure');
    panel.append(make('summary','',title), make('p','',text));
    return panel;
  }
  function reason(row) {
    switch (row.status) {
      case 'watch-pending': return 'The editor marked this lead for review. Even a “verified” evidence label leaves the review open.';
      case 'watch-skip': return 'The editor skipped this lead. It stays visible so you can trace the decision.';
      case 'dossier': return 'This overview combines several claims. The linked source may cover only part of it.';
      default: return '“Paper” is an editorial category. Check the source type and peer review field separately.';
    }
  }
  function source(row) {
    const card = make('aside','obs-source');
    card.append(make('h2','','Source record'), make('p','obs-byline',row.source_name));
    if (row.url) {
      let u;
      try { u = new URL(row.url); } catch { /* Unrecognized references stay as text. */ }
      if (u && u.protocol === 'https:' && !u.username && !u.password) {
        const a = link(u.href,'obs-ext','Open ' + u.hostname + ' ↗');
        a.target = '_blank';
        a.rel = 'noopener noreferrer';
        card.append(a,make('p','obs-note','Opens a new tab. The external source requires internet access and may have changed.'));
      } else {
        card.append(make('p','obs-note','This reference has no usable HTTPS link. Its original text is preserved below.'));
      }
    } else card.append(make('p','obs-note','The catalogue supplied no source URL.'));
    const facts = make('dl','obs-facts');
    for (const [key, label] of [
      ['source_type','Source type'],['peer_reviewed','Peer reviewed'],['evidence','Evidence label'],
      ['confidence','Confidence'],['importance','Importance'],['stance','Stance'],['country','Location'],
      ['mission_fit','Mission fit'],['keep_digging','Investigate further'],['datasets','Datasets']
    ]) facts.append(make('dt','',label),make('dd','',row[key] || 'Unspecified'));
    card.append(facts);
    return card;
  }
  function related(row) {
    const box = make('section','obs-related');
    const rowTags = tags(row).map(norm);
    const refs = r => (r.title+' '+r.claim+' '+r.analysis).match(/\b(?:W\d+|SEC-[ABD])\b/g) || [];
    const direct = refs(row);
    const matches = [];
    for (const r of records) {
      if (r.id === row.id) continue;
      const shared = tags(r).filter(tag => rowTags.includes(norm(tag)));
      const ref = direct.includes(r.id) || refs(r).includes(row.id);
      if (ref || shared.length) matches.push({r, shared, ref});
    }
    if (!matches.length) return box;
    box.append(make('h2','','Related records'), make('p','obs-note','Explicit references come first, followed by records with the most tags in common. A connection does not imply agreement.'));
    const list = make('div','obs-matches');
    matches.sort((a,b) => b.ref - a.ref || b.shared.length - a.shared.length);
    for (const {r,shared,ref} of matches.slice(0,3)) {
      const a = link(recordUrl(r),'obs-match');
      a.append(make('span','obs-meta',r.id + ' / ' + (ref ? 'Cross-reference' : shared.slice(0,2).join(' · '))),
        make('strong','',r.title),status(r));
      list.append(a);
    }
    box.append(list);
    return box;
  }
  function detail(row) {
    shell.append(link('#observatory','obs-back','← Back to the Observatory'));
    if (!row) {
      shell.append(make('h1','','Record unavailable'),make('p','','This identifier is outside the local catalogue. Return to the index to search the included records.'));
      return;
    }
    const heading = make('div','obs-detail-head');
    const line = make('div','obs-line');
    line.append(meta(row),status(row));
    heading.append(line,make('h1','',row.title),make('p','obs-caveat',reason(row)));
    const grid = make('div','obs-layout');
    const body = make('article','obs-body');
    body.append(make('p','obs-note','The claims, dates and assessments below come from the saved catalogue. They have not been independently checked for this edition.'));
    for (const [key,label] of [['claim','Recorded claim'],['key_fact','Key finding'],['analysis','Editorial notes']]) {
      body.append(make('h2','',label),make('p',key === 'key_fact' ? 'obs-finding' : '',row[key] || 'No entry supplied.'));
    }
    const tagBar = make('div','obs-tags');
    for (const tag of tags(row)) {
      const b = button(tag, 'obs-tag', () => {
        Object.assign(state,defaults(),{tag});
        location.hash = 'observatory';
      });
      b.title = 'Show all records tagged ' + tag;
      tagBar.append(b);
    }
    body.append(make('h2','','Explore a tag'),tagBar);
    const digest = data.digests && data.digests[row.id];
    if (typeof digest === 'string' && digest.trim()) {
      const notes = disclosure('Read the saved digest','Plain Markdown from the local snapshot. Links and embedded instructions are inactive.');
      notes.append(make('pre','obs-pre',digest));
      body.append(notes);
    } else body.append(make('p','obs-note','No separate digest accompanies this entry. The full source is outside the local catalogue.'));
    const raw = make('details','obs-disclosure');
    raw.append(make('summary','','Original record · ' + fields.length + ' fields'));
    const original = make('dl','obs-facts obs-raw');
    for (const key of fields) original.append(make('dt','',key),make('dd','',row[key] || '—'));
    raw.append(original);
    body.append(raw);
    grid.append(body,source(row));
    shell.append(heading,grid,related(row));
  }
  if (id) {
    detail(records.find(row => row.id === id));
    return;
  }
  const indexed = records.map(row => ({row, tags:tags(row), text:norm(fields.map(k => row[k]).join(' '))}));
  const intro = make('div','obs-intro');
  const lead = make('div','');
  lead.append(make('p','eyebrow','Research index / ' + records.length + ' records'),make('h1','','Likeness Observatory'));
  intro.append(lead,make('p','','Trace how people prove identity, protect their likeness and negotiate its use. Search the saved research, then follow a claim back to its source.'));
  shell.append(intro);
  const guide = disclosure('How to read these records','This offline catalogue preserves editorial labels and dates, including effective dates. A “paper” may be a contract, statute or study. Dossiers summarize several sources. Pending and skipped entries remain visible for review. Evidence labels describe the original assessment. Check the linked source before relying on any claim.');
  shell.append(guide);
  const tabs = make('div','obs-tabs');
  tabs.setAttribute('role','group');
  tabs.setAttribute('aria-label','Topic');
  const tabButtons = new Map();
  for (const [key,label] of Object.entries({'':'All topics',...sections})) {
    const count = key ? records.filter(row => row.section === key).length : records.length;
    const b = button(label,'obs-tab',() => { state.section = key; resetPage(); });
    b.append(make('span','',String(count)));
    tabs.append(b);
    tabButtons.set(key,b);
  }
  const controls = make('div','obs-controls');
  const filters = new Map();
  const addFilter = (key,label,options) => {
    const group = make('label','obs-control obs-' + key);
    const input = make(options ? 'select' : 'input','');
    if (options) for (const [value,name] of Object.entries(options)) input.add(new Option(name,value));
    else {
      input.type = 'search';
      input.autocomplete = 'off';
      input.placeholder = 'Name, tag, fact or record ID';
    }
    input.value = state[key];
    input.addEventListener(options ? 'change' : 'input',() => { state[key] = input.value; resetPage(); });
    filters.set(key,input);
    group.append(make('span','',label),input);
    controls.append(group);
  };
  addFilter('q','Search records');
  addFilter('status','Status',{'':'All statuses',...statuses});
  const types = [...new Set(records.map(row=>row.source_type))].sort();
  addFilter('type','Source',{'':'All sources',...Object.fromEntries(types.map(t=>[t,t.replaceAll('-',' ')]))});
  addFilter('peer','Peer reviewed',{'':'Any','yes':'Yes','no':'No','na':'N/A'});
  addFilter('sort','Order', {original:'Catalogue order', newest:'Newest date', oldest:'Oldest date', importance:'Importance', title:'Title A–Z'});
  const clear = () => {
    Object.assign(state,defaults());
    for (const [key,input] of filters) input.value = state[key];
    resetPage();
    filters.get('q').focus();
  };
  const toolbar = make('div','obs-toolbar');
  const count = make('p','obs-count');
  count.setAttribute('role','status');
  const tagControl = button('','obs-tag',() => {state.tag = ''; resetPage(); filters.get('q').focus();});
  const reset = button('Reset','text',clear);
  const exportButton = button('Export TSV ↓','obs-export',download);
  toolbar.append(count,tagControl,reset,exportButton);
  const list = make('div','obs-list');
  const pager = make('div','obs-pager');
  const exportNote = make('p','obs-note obs-export-note');
  exportNote.setAttribute('role','status');
  shell.append(tabs,controls,toolbar,list,pager,exportNote);
  let matches = [];
  function resetPage() {
    state.page = 1;
    refresh();
  }
  function refresh() {
    const words = norm(state.q).trim().split(/\s+/).filter(Boolean);
    const exactID = /^(?:w\d+|sec-[abd])$/i.test(state.q.trim());
    matches = indexed.filter(({row,tags,text}) =>
      (!state.section || row.section === state.section) &&
      (!state.status || row.status === state.status) &&
      (!state.type || row.source_type === state.type) &&
      (!state.peer || row.peer_reviewed === state.peer) &&
      (!state.tag || tags.includes(state.tag)) &&
      (exactID ? row.id.toLowerCase() === words[0] : words.every(w=>text.includes(w)))
    ).map(item=>item.row);
    const sorts = {
      newest:(a,b)=>b.date.localeCompare(a.date),
      oldest:(a,b)=>a.date.localeCompare(b.date),
      importance:(a,b)=>Number(b.importance)-Number(a.importance),
      title:(a,b)=>a.title.localeCompare(b.title,'en')
    };
    if (sorts[state.sort]) matches.sort(sorts[state.sort]);
    for (const [s,b] of tabButtons) b.setAttribute('aria-pressed',String(state.section === s));
    tagControl.hidden = !state.tag;
    tagControl.textContent = state.tag + ' ×';
    tagControl.setAttribute('aria-label','Remove tag ' + state.tag);
    exportButton.disabled = !matches.length;
    exportNote.textContent = 'The TSV includes all matching rows and 21 fields. A leading apostrophe protects formula-like values when opened in a spreadsheet. The original record stays unchanged.';
    showPage();
  }
  function turn(page) {
    state.page = page;
    showPage();
    const first = list.querySelector('a');
    if (first) first.focus({preventScroll:true});
    toolbar.scrollIntoView({block:'start'});
  }
  function showPage() {
    const pages = Math.max(1,Math.ceil(matches.length / limit));
    state.page = Math.min(pages,state.page);
    const start = (state.page - 1)*limit;
    const rows = matches.slice(start,start + limit);
    count.textContent = rows.length ? (start+1) + '–' + (start+rows.length) + ' of ' + matches.length + (matches.length===1?' record':' records') : '0 records';
    list.replaceChildren();
    pager.replaceChildren();
    if (!rows.length) {
      const empty = make('div','obs-empty');
      empty.append(make('h2','','No matching records'),make('p','','Try a shorter search or remove a filter.'),button('Clear all filters','btn',clear));
      list.append(empty);
      return;
    }
    for (const r of rows) {
      const a = link(recordUrl(r),'obs-row');
      const key = make('span','obs-key');
      key.append(make('span','obs-code',r.id),make('span','',sections[r.section]),make('span','',r.date));
      const result = make('span','obs-result');
      result.append(make('strong','',r.title),make('span','',r.key_fact || r.source_name));
      const arrow = make('span','obs-arrow','→');
      arrow.setAttribute('aria-hidden','true');
      a.append(key,result,status(r),arrow);
      list.append(a);
    }
    if (pages === 1) return;
    const prev = button('← Previous','obs-step',()=>turn(state.page-1));
    const next = button('Next →','obs-step',()=>turn(state.page+1));
    prev.disabled = state.page === 1;
    next.disabled = state.page === pages;
    const page = make('select','');
    page.setAttribute('aria-label','Results page');
    for (let i=1;i<=pages;i++) page.add(new Option('Page '+i+' of '+pages,String(i)));
    page.value = String(state.page);
    page.addEventListener('change',()=>turn(Number(page.value)));
    pager.append(prev,page,next);
  }
  function download() {
    if (!matches.length) return;
    let changed = 0;
    const cell = value => {
      const text = String(value ?? '').replace(/[\t\r\n]/g,' ');
      if (/^\s*[=+\-@]/.test(text)) { changed++; return "'" + text; }
      return text;
    };
    const lines = [fields.join('\t'), ...matches.map(row => fields.map(key => cell(row[key])).join('\t'))];
    const blob = new Blob([lines.join('\r\n')+'\r\n'],{type:'text/tab-separated-values;charset=utf-8'});
    const url = URL.createObjectURL(blob);
    const a = link(url,'');
    a.download = 'likeness-observatory-' + matches.length + '.tsv';
    a.hidden = true;
    shell.append(a);
    a.click();
    a.remove();
    setTimeout(()=>URL.revokeObjectURL(url),30000);
    exportNote.textContent = 'Prepared ' + matches.length + ' rows across 21 fields. Added a leading apostrophe to ' + changed + (changed===1?' formula-like value.':' formula-like values.') + ' The original records remain unchanged.';
  }
  refresh();
}
