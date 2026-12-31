// Conventional implementation of the six fixed tools and the one sample offer.
// Share the UI, field labels, explanatory text and export formats with the other site.
// The step lists on the skill pages are documentation. These functions never run them.
const Language = (() => {
  'use strict';
  function check(value) {
    if (typeof value !== 'boolean') throw Error('Choose a valid option.');
    return value;
  }
  function dollars(value) {
    if (!Number.isSafeInteger(value) || value < 0 || value > 100000000) {
      throw Error('Enter whole dollars from 0 to 100,000,000.');
    }
    return value;
  }
  function percent(value) {
    if (!Number.isSafeInteger(value) || value < 0 || value > 100) {
      throw Error('Enter a whole percentage from 0 to 100.');
    }
    return value;
  }
  function fingerprint(value) {
    if (typeof value !== 'string' || !/^[0-9a-fA-F]{64}$/.test(value)) {
      throw Error('Use a 64-character SHA-256 fingerprint.');
    }
    return value.toLowerCase();
  }
  function run(mod, values) {
    if (Object.keys(values).length !== mod.fields.length || mod.effects.length !== 0) {
      throw Error('Unexpected inputs or effects');
    }
    const notes = [], amounts = [];
    const note = index => notes.push(mod.notes[index][2]);
    const amount = (index,cents) => amounts.push([mod.metrics[index][1],cents]);
    switch (mod.key) {
      case 'identify':
        if (!check(values.account)) note(0);
        if (!check(values.origin)) note(1);
        if (!check(values.authority)) note(2);
        if (!check(values.scope)) note(3);
        if (!notes.length) note(4);
        break;
      case 'protect':
        if (!check(values.link)) note(0);
        if (!check(values.original)) note(1);
        if (!check(values.terms)) note(2);
        if (check(values.sent)) note(4);
        else if (!notes.length) note(3);
        break;
      case 'monetize': {
        // A whole dollar amount times a whole percent gives exact cents.
        const a = dollars(values.gross) * percent(values.share);
        const b = dollars(values.pool) * percent(values.rate);
        amount(0,a);
        amount(1,b);
        amount(2,a-b);
        note(a > b ? 0 : a < b ? 1 : 2);
        break;
      }
      case 'likeness-agent': {
        if (check(values.read)) note(0);
        if (check(values.compare)) note(1);
        if (check(values.draft)) note(2);
        if (!notes.length) note(3);
        const send = check(values.send), sign = check(values.sign);
        if (send || sign) note(4);
        break;
      }
      case 'assetid': {
        const current = fingerprint(values.current);
        if (values.previous === '') note(0);
        else note(current === fingerprint(values.previous) ? 1 : 2);
        break;
      }
      case 'bearer-bond': {
        const difference = (dollars(values.known) - dollars(values.other)) * 100;
        const visible = check(values.visible), scarce = check(values.scarce);
        amount(0,difference);
        if (visible && scarce) note(difference > 0 ? 0 : 1);
        else note(difference > 0 ? 2 : 3);
        break;
      }
      default: throw Error('Unknown tool');
    }
    return {notes,amounts,effects:[]};
  }
  return {run};
})();

const DeskEngine = (() => {
  'use strict';
  const names = ['use','channel','days','training','basis'];
  const choices = [
    ['Still portrait','Portrait + voice','Synthetic replica'],
    ['Web editorial','Paid advertising','All channels'],
    ['30 days','14 days','90 days','Perpetual'],
    ['Excluded','Included','Unspecified'],
    ['80% of gross','100% of talent pool','100% of unknown pool']
  ];
  // Check the fixed input and the associated documentation before packaging.
  // Each dependency list must describe the hand-written code below.
  function validateDesk(spec) {
    const same = (a,b) => JSON.stringify(a) === JSON.stringify(b);
    const text = s => typeof s === 'string' && s.trim() !== '';
    function fields(obj,keys) {
      if (!obj || typeof obj !== 'object' || Array.isArray(obj) ||
          !same(Object.keys(obj).sort(),keys.split(' ').sort())) throw Error('Unexpected fields in desk data');
    }
    fields(spec,'profile policy asset buyer grossUSD poolUSD fields economics rules skills');
    if (spec.profile !== 'ah-demo/1' || spec.policy !== 'creator-review/1') throw Error('Unknown desk profile or policy');
    if (spec.asset !== 'Portrait 07' || spec.buyer !== 'Northline Studio' ||
        spec.grossUSD !== 1000 || spec.poolUSD !== 650) throw Error('Unsupported offer');
    if (![spec.fields,spec.rules,spec.economics,spec.skills].every((list,i) =>
        Array.isArray(list) && list.length === [5,4,3,4][i])) throw Error('Incomplete desk definition');
    for (const [i,f] of spec.fields.entries()) {
      fields(f,'key label values');
      if (f.key !== names[i] || !same(f.values,choices[i]) || !text(f.label)) throw Error('Changed term dictionary');
    }
    for (const [i,r] of spec.rules.entries()) {
      fields(r,'key allow reason');
      if (r.key !== names[i] || !same(r.allow,i === 2 ? [0,1] : [0]) || !text(r.reason)) throw Error('Changed creator limits');
    }
    for (const [i,e] of spec.economics.entries()) {
      fields(e,'base percent');
      if (e.base !== ['grossUSD','poolUSD','unknown'][i] || e.percent !== (i === 0 ? 80 : 100)) throw Error('Changed fee basis');
    }
    const labels = [
      ['terms',[],'Terms',['W542','W555']],
      ['fee',['terms'],'AmountOrUnknown',['W160','W448','W447']],
      ['limits',['terms'],'Reasons',['W119','W417']],
      ['review',['fee','limits'],'ReviewState',['W435','W01']]
    ];
    const skills = labels.map(([id,needs,returns,refs]) => {
      const s = spec.skills.find(item => item.id === id);
      if (!s) throw Error('Unknown or duplicate skill');
      fields(s,'id needs returns effects label text refs');
      if (!same(s.effects,[]) || !text(s.label) || !text(s.text)) throw Error('Invalid skill or effect');
      if (!same([s.needs,s.returns,s.refs],[needs,returns,refs])) throw Error('Incompatible skill contract');
      return s;
    });
    return {...spec,skills};
  }

  function initialChoice() {
    return {use:0,channel:0,days:0,training:0,basis:0};
  }
  function evaluate(spec, choice, revision, decision = null) {
    if (!Number.isSafeInteger(revision) || revision < 1 || Object.keys(choice).length !== 5 ||
        names.some((key,i) => !Object.hasOwn(choice,key) || !Number.isInteger(choice[key]) ||
          choice[key] < 0 || choice[key] >= choices[i].length)) throw Error('Unknown request');
    const {profile,policy,asset,buyer,grossUSD,poolUSD,rules} = spec;
    const terms = {
      use: choices[0][choice.use], channel: choices[1][choice.channel],
      days: choices[2][choice.days], training: choices[3][choice.training], basis: choices[4][choice.basis]
    };
    const baseUSD = choice.basis === 0 ? grossUSD : choice.basis === 1 ? poolUSD : null;
    const percent = choice.basis === 0 ? 80 : 100;
    const fee = {baseUSD,percent,creatorCents:baseUSD === null ? null : baseUSD * percent};
    const reasons = [];
    if (choice.use !== 0) reasons.push(rules[0].reason);
    if (choice.channel !== 0) reasons.push(rules[1].reason);
    if (choice.days > 1) reasons.push(rules[2].reason);
    if (choice.training !== 0) reasons.push(rules[3].reason);
    if (baseUSD === null) reasons.push('Ask for the dollar value of the talent pool.');
    const request = {profile,policy,revision,asset,buyer,grossUSD,terms,fee};
    let state = 'review';
    if (reasons.length) state = 'blocked';
    else if (decision && decision.source === JSON.stringify(request)) {
      if (decision.answer === 'yes') state = 'accepted';
      if (decision.answer === 'no') state = 'declined';
    }
    return {request,reasons,state,simulation:true,externalGrants:[],effects:[]};
  }
  function applyEdit(spec, choice, revision, edit) {
    if (!Array.isArray(edit) || edit.length !== 5) throw Error('Use a five-item edit array.');
    const [verb,profile,base,key,value] = edit;
    if (verb !== 'replace' || profile !== spec.profile) throw Error('Only replace edits for this profile are allowed.');
    if (base !== revision) throw Error('The revision has changed. Load the current example.');
    const index = names.indexOf(key);
    const next = index < 0 ? -1 : choices[index].indexOf(value);
    if (next === -1) throw Error('Choose a listed field and its exact value, including units.');
    if (next === choice[key]) throw Error('That term already has this value.');
    const updated = {...choice,[key]:next};
    return {choice:updated,revision:base+1,review:evaluate(spec,updated,base+1)};
  }
  return {validateDesk,initialChoice,evaluate,applyEdit};
})();
if (typeof module !== 'undefined') module.exports = {Language,DeskEngine};
