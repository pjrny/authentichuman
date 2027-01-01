// AH/1. Trusted operation table shared by build-time checks and the offline evaluator.
// Programs are JSON data. No dynamic code generation, plugin loading or implicit network calls.
const Language = (function () {
  const ensure = (ok, msg) => { if (!ok) throw new Error(msg); };
  const word = s => typeof s === 'string' && s.trim().length > 0;
  const identifier = s => word(s) && /^[a-z][a-z0-9-]*$/.test(s) && !Object.hasOwn(Object.prototype,s);
  const exact = (obj, keys) => ensure(obj && !Array.isArray(obj) &&
    Object.keys(obj).sort().join('|') === keys.split(' ').sort().join('|'), 'Unsupported or missing fields in ' + keys);
  const fields = {check:'bool', usd:'money', percent:'percent', digest:'hash', filehash:'hash'};
  // Multiplication converts an integer percentage of cents to the creator amount in cents.
  const ops = {
    all:['bool', 'bool+', (...args)=>args.every(Boolean)],
    any:['bool', 'bool+', (...args)=>args.some(Boolean)],
    not:['bool', 'bool', a=>!a],
    share:['money', 'money percent', (a,b)=>Math.round(a*b/100)],
    minus:['money', 'money money', (a,b)=>a-b],
    greater:['bool', 'money money', (a,b)=>a>b],
    equal:['bool', 'same', (a,b)=>a===b],
    present:['bool', 'hash', a=>a.length>0]
  };
  function lower(mod) {
    exact(mod, 'key name intro action headline about outcome refs fields steps notes limit effects related'+(Object.hasOwn(mod,'metrics')?' metrics':''));
    ensure(identifier(mod.key) && [mod.name,mod.intro,mod.action,mod.headline,mod.about,mod.outcome,mod.limit].every(word), 'Invalid label');
    ensure(Array.isArray(mod.effects)&&!mod.effects.length, 'External effects are unavailable');
    ensure(Array.isArray(mod.refs)&&mod.refs.length && Array.isArray(mod.related), 'Missing references');
    const types=new Map(), nodes=new Map(), order=[], active=new Set();
    ensure(mod.fields.length>0 && mod.fields.length<=24 && mod.steps.length<=64, 'Field or program size');
    for(const [id,kind,label,initial,...extra] of mod.fields) {
      ensure(identifier(id)&&!types.has(id)&&Object.hasOwn(fields,kind)&&word(label)&&!extra.length, 'Invalid field '+id);
      if(kind==='usd'||kind==='percent') read(kind,initial);
      else ensure(initial===undefined,'Unexpected field default '+id);
      types.set(id,fields[kind]);
    }
    for(const step of mod.steps) {
      const [id,op]=step;
      ensure(identifier(id)&&!types.has(id)&&!nodes.has(id)&&Object.hasOwn(ops,op),'Unknown op or duplicate output '+id);
      nodes.set(id,step);
    }
    function visit(id) {
      if(types.has(id))return types.get(id);
      ensure(nodes.has(id)&&!active.has(id),'Missing or cyclic dependency '+id);
      active.add(id);
      const [,op,...deps]=nodes.get(id), inputs=deps.map(visit);
      const [result,signature]=ops[op];
      const valid=signature==='bool+' ? inputs.length>=2&&inputs.every(t=>t==='bool') :
        signature==='same' ? inputs.length===2&&inputs[0]===inputs[1] : inputs.join(' ')===signature;
      ensure(valid,'Invalid input types for '+id);
      order.push(nodes.get(id));types.set(id,result);active.delete(id);
      return result;
    }
    [...nodes.keys()].sort().forEach(visit);
    ensure(Array.isArray(mod.notes)&&mod.notes.length,'A result must explain itself');
    for(const [when,id,note,...extra] of mod.notes) ensure(!extra.length&&typeof when==='boolean'&&types.get(id)==='bool'&&word(note),'Invalid rule '+id);
    for(const [id,label,...extra] of mod.metrics||[])ensure(!extra.length&&types.get(id)==='money'&&word(label),'Invalid amount '+id);
    return {...mod,steps:order,types:Object.fromEntries(types)};
  }
  function read(kind,value){
    if(kind==='check'){ensure(typeof value==='boolean','Choose a valid option.');return value}
    if(kind==='digest'||kind==='filehash'){
      ensure(typeof value==='string' && (kind==='digest'&&value===''||/^[a-fA-F0-9]{64}$/.test(value)),'Use a 64-character SHA-256 fingerprint.');
      return value.toLowerCase();
    }
    const pct=kind==='percent';
    ensure((pct||kind==='usd')&&typeof value==='number'&&Number.isSafeInteger(value)&&value>=0&&value<=(pct?100:100000000),
      pct?'Enter a whole percentage from 0 to 100.':'Enter whole dollars from 0 to 100,000,000.');
    return pct?value:value*100;
  }
  function run(mod,values){
    ensure(Object.keys(values).length===mod.fields.length&&mod.effects.length===0,'Unexpected inputs or effects');
    const out=Object.create(null);
    for(const [id,kind] of mod.fields)out[id]=read(kind,values[id]);
    for(const [id,op,...args] of mod.steps){
      ensure(args.every(k=>Object.hasOwn(out,k))&&Object.hasOwn(ops,op),'Unresolved operation');
      out[id]=ops[op][2](...args.map(k=>out[k]));
    }
    return {notes:mod.notes.filter(([target,id])=>out[id]===target).map(r=>r[2]),
      amounts:(mod.metrics||[]).map(([id,label])=>[label,out[id]]),effects:[]};
  }
  // Bind a validated AH/1 source once for repeated evaluations. The executable
  // plan owns its slots. It shares the interpreter's input and operation semantics.
  function prepare(source){
    const m=lower(source), slots=new Map();
    const input=m.fields.map(([id,kind],i)=>{
      slots.set(id,i);
      return values=>read(kind,values[id]);
    });
    const steps=m.steps.map(([id,op,...deps])=>{
      const run=ops[op][2], args=deps.map(key=>slots.get(key));
      slots.set(id,slots.size);
      if(args.length===1)return v=>run(v[args[0]]);
      if(args.length===2)return v=>run(v[args[0]],v[args[1]]);
      return v=>run(...args.map(i=>v[i]));
    });
    const rules=m.notes.map(([target,id,note])=>[target,slots.get(id),note]);
    const metrics=(m.metrics||[]).map(([id,label])=>[slots.get(id),label]);
    return values=>{
      ensure(Object.keys(values).length===input.length,'Unexpected inputs or effects');
      const v=new Array(slots.size), notes=[];
      let i=0;
      for(const fn of input)v[i++]=fn(values);
      for(const fn of steps)v[i++]=fn(v);
      for(const [target,index,note] of rules)if(v[index]===target)notes.push(note);
      return {notes,amounts:metrics.map(([index,label])=>[label,v[index]]),effects:[]};
    };
  }
  return {lower,run,prepare,exact,ensure};
})();
if(typeof module!=='undefined')module.exports=Language;
