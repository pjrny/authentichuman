// Shared by the offline browser and the Node builder. No I/O or effect executor.
const DeskEngine = (() => {
  'use strict';
  const check = (value, why) => { if (!value) throw new Error(why); };
  const same = (a, b) => JSON.stringify(a) === JSON.stringify(b);
  const shape = (obj, keys) => check(obj && typeof obj === 'object' && !Array.isArray(obj)
    && same(Object.keys(obj).sort(), keys.split(' ').sort()), 'Unexpected fields in desk data');
  const label = s => typeof s === 'string' && s.trim().length > 0;

  // Numeric selections have fixed meanings in this profile. Changing a term, rate,
  // or allowed set requires deliberate review of the profile and its fixtures.
  const terms = [
    ['use', ['Still portrait','Portrait + voice','Synthetic replica'], [0]],
    ['channel', ['Web editorial','Paid advertising','All channels'], [0]],
    ['days', ['30 days','14 days','90 days','Perpetual'], [0,1]],
    ['training', ['Excluded','Included','Unspecified'], [0]],
    ['basis', ['80% of gross','100% of talent pool','100% of unknown pool']]
  ];
  const rates = [['grossUSD',80],['poolUSD',100],['unknown',100]];
  const contract = {
    terms: [[], 'Terms', ['W542','W555']],
    fee: [['terms'], 'AmountOrUnknown', ['W160','W448','W447']],
    limits: [['terms'], 'Reasons', ['W119','W417']],
    review: [['fee','limits'], 'ReviewState', ['W435','W01']]
  };

  function validateDesk(spec) {
    shape(spec, 'profile policy asset buyer grossUSD poolUSD fields economics rules skills');
    check(spec.profile === 'ah-demo/1' && spec.policy === 'creator-review/1', 'Unknown desk profile or policy');
    check(spec.asset === 'Portrait 07' && spec.buyer === 'Northline Studio'
      && spec.grossUSD === 1000 && spec.poolUSD === 650, 'Unsupported offer');
    const {fields, economics, rules, skills} = spec;
    check(Array.isArray(fields) && fields.length === 5 && Array.isArray(rules) && rules.length === 4
      && Array.isArray(economics) && economics.length === 3 && Array.isArray(skills)
      && skills.length === 4, 'Incomplete desk definition');
    for (const [i, f] of fields.entries()) {
      shape(f,'key label values');
      check(f.key === terms[i][0] && same(f.values,terms[i][1]) && label(f.label), 'Changed term dictionary');
    }
    for (const [i, r] of rules.entries()) {
      shape(r,'key allow reason');
      check(r.key === terms[i][0] && same(r.allow,terms[i][2]) && label(r.reason), 'Changed creator limits');
    }
    for (const [i, e] of economics.entries()) {
      shape(e,'base percent');
      check(same([e.base,e.percent],rates[i]), 'Changed fee basis');
    }
    const nodes = new Map();
    for (const s of skills) {
      shape(s,'id needs returns effects label text refs');
      check(typeof s.id === 'string' && Object.hasOwn(contract,s.id) && !nodes.has(s.id), 'Unknown or duplicate skill');
      check(Array.isArray(s.needs) && same(s.effects,[]) && label(s.label) && label(s.text), 'Invalid skill or effect');
      nodes.set(s.id,s);
    }
    const sorted = [], active = new Set(), done = new Set();
    function visit(id) {
      if (done.has(id)) return;
      check(!active.has(id) && nodes.has(id), 'Cycle or missing dependency');
      active.add(id);
      const node = nodes.get(id);
      for (const parent of node.needs) visit(parent);
      check(same([node.needs,node.returns,node.refs],contract[id]), 'Incompatible skill contract');
      sorted.push(node);
      active.delete(id);
      done.add(id);
    }
    visit('review');
    check(sorted.length === nodes.size, 'Unreachable skill');
    return {...spec, skills: sorted};
  }

  const initialChoice = spec => Object.fromEntries(spec.fields.map(f => [f.key,0]));
  function evaluate(spec, choice, revision, decision = null) {
    const {asset,buyer,policy,profile,grossUSD,poolUSD,fields,rules,economics} = spec;
    check(Number.isSafeInteger(revision) && revision > 0 && Object.keys(choice).length === fields.length
      && fields.every(f => Object.hasOwn(choice,f.key) && Number.isInteger(choice[f.key])
        && choice[f.key] >= 0 && choice[f.key] < f.values.length), 'Unknown request');
    const out = {};
    for (const op of spec.skills) {
      switch (op.id) {
        case 'terms':
          out.terms = Object.fromEntries(fields.map(f => [f.key,f.values[choice[f.key]]]));
          break;
        case 'fee': {
          const e = economics[choice.basis];
          const base = e.base === 'grossUSD' ? grossUSD : e.base === 'poolUSD' ? poolUSD : null;
          out.fee = {baseUSD:base, percent:e.percent, creatorCents:base === null ? null : base * e.percent};
          break;
        }
        case 'limits':
          out.limits = rules.filter(r => !r.allow.includes(choice[r.key])).map(r => r.reason);
          break;
        case 'review': {
          const reasons = out.limits.slice();
          if (out.fee.creatorCents === null) reasons.push('Ask for the dollar value of the talent pool.');
          const request = {profile,policy,revision,asset,buyer,grossUSD,terms:out.terms,fee:out.fee};
          // An in-memory comparison for this simulated offer only. No authentication.
          const matches = decision && decision.source === JSON.stringify(request);
          const state = reasons.length ? 'blocked'
            : matches && decision.answer === 'yes' ? 'accepted'
            : matches && decision.answer === 'no' ? 'declined' : 'review';
          out.review = {request,reasons,state,simulation:true,externalGrants:[],effects:[]};
          break;
        }
        default: throw new Error('Unknown operation');
      }
    }
    return out.review;
  }

  // Selectors and pasted JSON use the same five-element, single-field edit.
  function applyEdit(spec, choice, revision, edit) {
    check(Array.isArray(edit) && edit.length === 5, 'Use a five-item edit array.');
    const [verb, profile, base, key, value] = edit;
    check(verb === 'replace' && profile === spec.profile, 'Only replace edits for this profile are allowed.');
    check(base === revision, 'The revision has changed. Load the current example.');
    const field = spec.fields.find(f => f.key === key);
    check(field && field.values.includes(value), 'Choose a listed field and its exact value, including units.');
    const index = field.values.indexOf(value);
    check(index !== choice[key], 'That term already has this value.');
    const updated = {...choice,[key]:index};
    return {choice:updated, revision:base+1, review:evaluate(spec,updated,base+1)};
  }

  return {validateDesk, evaluate, initialChoice, applyEdit};
})();
if (typeof module !== 'undefined' && module.exports) module.exports = DeskEngine;
