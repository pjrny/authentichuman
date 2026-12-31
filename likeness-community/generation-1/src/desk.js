// Keep this fictional offer in memory across hash routes. Reloading clears it.
const renderCreatorDesk = (() => {
  'use strict';
  const {evaluate, initialChoice, applyEdit} = DeskEngine;
  const dollars = new Intl.NumberFormat('en-US',{
    style:'currency',currency:'USD',minimumFractionDigits:0,maximumFractionDigits:2
  });
  const money = value => dollars.format(value);
  const fresh = spec => ({choice:initialChoice(spec),revision:1,decision:null,edits:[],history:[]});
  const amount = fee => fee.creatorCents === null ? 'Unknown' : money(fee.creatorCents / 100);
  const append = (parent,tag,txt,cls='') => {
    const el = document.createElement(tag);
    el.textContent = txt;
    el.className = cls;
    parent.append(el);
    return el;
  };

  function summary({buyer,asset,terms:t,fee}) {
    const use = {'Still portrait':'the original portrait','Portrait + voice':'the portrait and your voice',
      'Synthetic replica':'a synthetic replica'}[t.use];
    const where = {'Web editorial':'in a web editorial','Paid advertising':'in paid advertising',
      'All channels':'across all channels'}[t.channel];
    const when = t.days === 'Perpetual' ? 'without an end date' : 'for '+t.days;
    const pay = fee.creatorCents === null ? 'Your share depends on an undisclosed pool.' :
      'Your share would be '+amount(fee)+' ('+t.basis.toLowerCase()+').';
    return buyer+' requests '+use+' from '+asset+' '+where+' '+when+'. AI training is '+t.training.toLowerCase()+'. '+pay;
  }

  let session;
  return function render(root,data) {
    const spec = data.desk;
    session ??= fresh(spec);
    root.innerHTML = `
      <div class="wrap desk-ui">
        <div class="desk-head">
          <div><div class="eyebrow">Creator tools &nbsp; / &nbsp; Simulation</div>
          <h1>Request desk</h1>
          <p>Change a term in this fictional offer. See what you would earn and which uses fit your limits.</p></div>
          <button id="desk-reset" class="text" type="button">Reset example</button>
        </div>
        <div class="desk-grid">
          <section class="desk-sheet" aria-labelledby="desk-buyer">
            <div class="desk-cover">
              <div class="desk-art"><img id="desk-logo" alt=""></div>
              <div id="desk-asset" class="eyebrow"></div>
              <h2 id="desk-buyer"></h2>
              <p id="desk-gross"></p>
            </div>
            <div class="desk-pad">
              <div id="desk-fields"></div>
              <div class="desk-pay" aria-live="polite" aria-atomic="true">
                <div><strong>Creator amount</strong><p id="desk-math"></p></div>
                <span id="desk-amount"></span>
              </div>
              <button type="button" class="text" id="desk-compare"></button>
            </div>
          </section>
          <section class="desk-sheet desk-pad" aria-labelledby="desk-state">
            <div class="desk-line">
              <span class="eyebrow">Your decision</span>
              <span id="desk-rev"></span>
            </div>
            <div id="desk-result" aria-live="polite" aria-atomic="true"></div>
            <div id="desk-actions"></div>
            <p class="desk-muted">This simulation issues no license, sends no message and makes no payment. Reset or reload to clear the history.</p>
            <details><summary>Creator limits</summary><ul id="desk-limits"></ul></details>
            <details><summary id="desk-history-title">Revision history</summary><ol id="desk-history"></ol></details>
          </section>
        </div>
        <div class="desk-links">
          <a class="text" href="#observatory/W160">Why the fee basis matters &nbsp; ↗</a>
          <a class="text" href="#skills">Explore the four skills &nbsp; ↗</a>
        </div>
        <details class="desk-sheet desk-machine">
          <summary>Machine edits &amp; JSON record</summary>
          <div class="desk-grid">
            <div>
              <label for="desk-edit"><strong>Try a single edit</strong></label>
              <p>Use the current revision and an exact field value. Edits can change terms only. Every change clears the decision.</p>
              <textarea id="desk-edit" spellcheck="false" rows="3" maxlength="400"></textarea>
              <div class="desk-row">
                <button id="desk-apply" type="button" class="btn">Apply edit</button>
                <button id="desk-sample" type="button" class="text">Load current example</button>
              </div>
              <p role="status" id="desk-edit-status"></p>
              <details><summary>Allowed fields and values</summary><ul id="desk-values"></ul></details>
            </div>
            <div><div class="desk-line"><strong>Current record</strong>
              <button id="desk-save" type="button" class="text">Save JSON</button></div>
              <pre id="desk-code" tabindex="0" aria-label="Current simulation record"></pre>
            </div>
          </div>
        </details>
        <dialog id="desk-dialog" aria-labelledby="desk-confirm-title" aria-describedby="desk-confirm-text">
          <div class="eyebrow">Local simulation</div>
          <h2 id="desk-confirm-title"></h2><p id="desk-confirm-text"></p>
          <div class="desk-row">
            <button type="button" id="desk-cancel" class="btn" autofocus>Go back</button>
            <button type="button" id="desk-yes" class="btn primary">Confirm simulation</button>
          </div>
        </dialog>
      </div>`;
    const el = key => root.querySelector('#desk-'+key);
    const write = (key,val) => { el(key).textContent = val; };
    const dialog = el('dialog');
    let review, pending, exampleRevision;
    el('logo').src = data.logo;
    write('asset',spec.asset+'  /  Offer 01');
    write('buyer',spec.buyer);
    write('gross',money(spec.grossUSD)+' gross fee · USD');
    for (const rule of spec.rules) append(el('limits'),'li',rule.reason);
    append(el('limits'),'li','The fee basis must be known. Every revision needs a fresh decision.');
    for (const f of spec.fields) {
      const label = append(el('fields'),'label',f.label);
      const select = append(label,'select','');
      select.id = 'desk-pick-'+f.key;
      f.values.forEach((value,i) => { append(select,'option',value).value = i; });
      select.onchange = () => change(['replace',spec.profile,session.revision,f.key,f.values[Number(select.value)]]);
      const row = append(el('values'),'li','');
      append(row,'code',f.key);
      row.append(' — '+f.values.join(' · '));
    }

    function record() {
      return {...review, latestEdit:session.edits.at(-1) ?? null, edits:session.edits,
        priorLocalDecisions:session.history.filter(h=>h.revision !== session.revision)};
    }
    function change(edit) {
      const {choice,revision} = session;
      const next = applyEdit(spec,choice,revision,edit);
      const field = spec.fields.find(f=>f.key === edit[3]);
      session.edits.push({field:field.label,from:field.values[choice[field.key]],to:edit[4],prior:review.state,edit});
      session.choice = next.choice;
      session.revision = next.revision;
      session.decision = null;
      render();
      if (exampleRevision === revision) example();
    }
    function decide(answer) {
      if (review.state !== 'review') return;
      session.decision = {source:JSON.stringify(review.request),answer};
      session.history.push({revision:session.revision,answer,request:review.request});
      render();
      el('state').focus({preventScroll:true});
    }
    function example() {
      exampleRevision = session.revision;
      const days = session.choice.days === 1 ? '30 days' : '14 days';
      el('edit').value = JSON.stringify(['replace',spec.profile,session.revision,'days',days]);
      write('edit-status','');
    }
    el('edit').oninput = () => { exampleRevision = null; write('edit-status',''); };
    el('apply').onclick = () => {
      try {
        change(JSON.parse(el('edit').value));
        write('edit-status','Applied to revision '+session.revision+'. Review the new terms above.');
      } catch (error) {
        write('edit-status',error instanceof SyntaxError ? 'Use a valid JSON array with double quotes.' : error.message);
      }
    };
    el('sample').onclick = example;
    el('reset').onclick = () => {
      session = fresh(spec);
      render();
      example();
    };
    el('cancel').onclick = () => dialog.close();
    el('yes').onclick = () => {
      dialog.close();
      if (pending === JSON.stringify(review.request)) decide('yes');
    };
    el('save').onclick = () => {
      const blob = new Blob([JSON.stringify(record(),null,2)+'\n'],{type:'application/json'});
      const link = document.createElement('a');
      link.href = URL.createObjectURL(blob);
      link.download = 'simulated-review-'+session.revision+'.json';
      link.click();
      setTimeout(()=>URL.revokeObjectURL(link.href),1000);
    };

    function render() {
      const {revision,choice,decision,edits,history} = session;
      review = evaluate(spec,choice,revision,decision);
      const {request,state,reasons} = review;
      const {fee} = request;
      for (const f of spec.fields) el('pick-'+f.key).value = String(choice[f.key]);
      write('amount',amount(fee));
      write('math',fee.baseUSD === null ? 'Talent pool amount missing'
        : fee.percent+'% × '+money(fee.baseUSD)+(choice.basis === 0?' gross fee':' talent pool'));
      const alt = choice.basis === 0 ? 1 : 0;
      const altFee = evaluate(spec,{...choice,basis:alt},revision).request.fee;
      const altBasis = spec.fields.find(f=>f.key === 'basis').values[alt];
      write('compare','Try '+altBasis.toLowerCase()+' → '+amount(altFee));
      el('compare').onclick = () => change(['replace',spec.profile,revision,'basis',altBasis]);
      write('rev','Revision '+String(revision).padStart(2,'0'));
      write('edit-status','');
      write('history-title','Revision history ('+revision+')');
      const log = el('history');
      log.replaceChildren();
      const decisions = new Map(history.map(h=>[h.revision,h.answer === 'yes'?'Accepted':'Declined']));
      for (let i=revision; i>=1; i--) {
        const event = edits[i-2];
        const desc = event ? event.field+' changed from '+event.from+' to '+event.to : 'Original offer';
        append(log,'li','R'+i+' · '+desc+(decisions.has(i)?' · '+decisions.get(i):''));
      }
      write('code',JSON.stringify(record(),null,2));
      const result = el('result'), actions = el('actions');
      result.replaceChildren();
      actions.replaceChildren();
      const [headline,detail] = {
        blocked:['Outside your limits','Change the flagged terms before you can accept.'],
        review:[revision===1?'Ready for review':'Review the revision','This offer fits the example limits. You decide whether to accept.'],
        accepted:['Draft accepted','Your decision covers revision '+revision+' only. Edit any term to see the approval expire.'],
        declined:['Draft declined','Your decision closes revision '+revision+'. Change any term to consider a new draft.']
      }[state];
      const h = append(result,'h2',headline);
      h.id = 'desk-state';
      h.tabIndex = -1;
      append(result,'p',detail);
      const last = edits.at(-1);
      if (last && !decision) {
        const diff = append(result,'div',last.field+' changed from '+last.from+' to '+last.to+'.','desk-diff');
        if (last.prior === 'accepted' || last.prior === 'declined') {
          append(diff,'strong','The decision for revision '+(revision-1)+' expired.');
        }
      }
      const panel = append(result,'div','','desk-summary'+(reasons.length?' desk-warn':''));
      append(panel,'div',reasons.length?'What must change':'In plain language','eyebrow');
      if (reasons.length) {
        const list = append(panel,'ul','');
        reasons.forEach(reason=>append(list,'li',reason));
        append(actions,'button','Edit flagged terms','btn').onclick = () => {
          const first = spec.rules.find(r=>!r.allow.includes(choice[r.key]));
          el('pick-'+(first?.key ?? 'basis')).focus();
        };
      } else {
        append(panel,'p',summary(request));
      }
      if (state !== 'review') return;
      const label = append(actions,'label','','desk-check');
      const check = append(label,'input','');
      check.type = 'checkbox';
      check.id = 'desk-understand';
      append(label,'span','I reviewed the use, duration, training terms and fee.');
      const warning = append(actions,'div','','desk-notice');
      warning.setAttribute('role','alert');
      check.onchange = () => { warning.textContent = ''; };
      const row = append(actions,'div','','desk-row');
      const accept = append(row,'button','Accept draft','btn primary');
      accept.id = 'desk-accept';
      accept.onclick = () => {
        if (!check.checked) {
          warning.textContent = 'Review the terms and check the box first.';
          check.focus();
          return;
        }
        pending = JSON.stringify(request);
        write('confirm-title','Accept revision '+revision+'?');
        write('confirm-text',summary(request)+' This records a local decision only.');
        dialog.showModal();
        el('cancel').focus();
      };
      const decline = append(row,'button','Decline','btn');
      decline.id = 'desk-decline';
      decline.onclick = () => decide('no');
    }
    render();
    example();
  };
})();

function mountDesk(root, data) { renderCreatorDesk(root, data); }
