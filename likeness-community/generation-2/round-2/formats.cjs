'use strict';
// AH2R/1 transports the original AH/1 declaration order, including forward
// references. The caller still runs AH/1 lower() to check types and cycles.
const formats = Object.freeze(['ah1','symbolic','algebra','graph','hypergraph','tensor','binary']);
const ops = ['all','any','not','share','minus','greater','equal','present'];
const symbols = '&|!%->=?';
const infix = {all:'∧',any:'∨',minus:'−',greater:'>',equal:'='};
const json = x => Buffer.from(JSON.stringify(x));
const utf8 = new TextDecoder('utf-8',{fatal:true,ignoreBOM:true});
const check = ok => { if (!ok) throw Error('Invalid AH2R/1 encoding'); };
const identifier = id => typeof id==='string' && /^[a-z][a-z0-9-]{0,254}$/.test(id)
  && !Object.hasOwn(Object.prototype,id);

function validate(fields,steps) {
  check(Array.isArray(fields) && fields.length>0 && fields.length<=24);
  check(Array.isArray(steps) && steps.length<=64);
  const names = new Set();
  for (const row of [...fields,...steps]) {
    check(Array.isArray(row) && identifier(row[0]) && !names.has(row[0]));
    names.add(row[0]);
  }
  for (const [,op,...args] of steps) {
    check(ops.includes(op) && args.length<=255 && args.every(a=>names.has(a)));
    check(op==='all'||op==='any' ? args.length>=2 : args.length===(op==='not'||op==='present'?1:2));
  }
}

function expression([out,op,...args]) {
  const [a,b]=args;
  const rhs=op==='share' ? 'round('+a+'×'+b+'÷100)' :
    op==='present' ? 'len('+a+')>0' : op==='not' ? '¬'+a : args.join(infix[op]);
  return out+'←'+rhs;
}
function parseExpression(line) {
  const [out,rhs,...rest]=line.split('←');
  check(rhs && !rest.length);
  let m=/^round\(([a-z0-9-]+)×([a-z0-9-]+)÷100\)$/.exec(rhs);
  if(m)return [out,'share',m[1],m[2]];
  m=/^len\(([a-z0-9-]+)\)>0$/.exec(rhs);
  if(m)return [out,'present',m[1]];
  if(rhs.startsWith('¬'))return [out,'not',rhs.slice(1)];
  for (const [op,s] of Object.entries(infix)) if(rhs.includes(s))return [out,op,...rhs.split(s)];
  throw Error('Unknown expression');
}

// Two byte-oriented variants share the same output-name dictionary. The
// implicit input dictionary is the declared field order. IDs are zero based.
function pack(fields,steps,dense) {
  const ids=[...fields,...steps].map(row=>row[0]);
  const parts=[Buffer.of(steps.length)];
  for(const [id] of steps)parts.push(Buffer.of(id.length),Buffer.from(id));
  const slots=Math.max(0,...steps.map(row=>row.length-2));
  if(dense)parts.push(Buffer.of(slots));
  for(const [,op,...args] of steps){
    if(!dense){
      parts.push(Buffer.from([ops.indexOf(op),args.length,...args.map(a=>ids.indexOf(a))]));
      continue;
    }
    // Dense u8 one-hot operator matrix [step,op] and incidence tensor
    // [step,argument position,source]. All-zero slices denote right padding.
    const row=Buffer.alloc(ops.length+slots*ids.length);
    row[ops.indexOf(op)]=1;
    args.forEach((arg,i)=>{row[ops.length+i*ids.length+ids.indexOf(arg)]=1;});
    parts.push(row);
  }
  return Buffer.concat(parts);
}
function unpack(fields,bytes,dense) {
  let i=0;
  const byte=()=>{check(i<bytes.length);return bytes[i++]};
  function oneHot(width) {
    let id=-1;
    for(let j=0;j<width;j++) {
      const bit=byte();
      check(bit===0||(bit===1&&id===-1));
      if(bit)id=j;
    }
    return id;
  }
  const count=byte(),outputs=[];
  check(count<=64);
  for(let j=0;j<count;j++){
    const size=byte();check(i+size<=bytes.length);
    outputs.push(utf8.decode(bytes.subarray(i,i+size)));i+=size;
  }
  const ids=fields.map(row=>row[0]).concat(outputs),slots=dense?byte():0;
  const steps=outputs.map(id=>{
    const op=ops[dense?oneHot(ops.length):byte()];
    const n=dense?slots:byte(),args=[];
    for(let j=0;j<n;j++){
      const src=dense?oneHot(ids.length):byte();
      if(src===-1)continue;
      check(j===args.length && src<ids.length);
      args.push(ids[src]);
    }
    return [id,op,...args];
  });
  check(i===bytes.length);
  if(dense)check(slots===Math.max(0,...steps.map(row=>row.length-2)));
  return steps;
}

function logicBytes({fields,steps},key){
  switch(key){
    case 'ah1':return json(steps);
    case 'symbolic':return Buffer.from(steps.map(([out,op,...args])=>out+':'+symbols[ops.indexOf(op)]+args.join(',')).join(';'));
    case 'algebra':return Buffer.from(steps.map(expression).join(';'));
    case 'graph':return json({nodes:steps.map(([out,op])=>[out,op]),
      edges:steps.flatMap(([out,,...args])=>args.map((src,i)=>[src,out,i]))});
    case 'hypergraph':return json({arcs:steps.map(([out,op,...args])=>[args,op,out])});
    case 'tensor':case 'binary':return pack(fields,steps,key==='tensor');
    default:throw Error('Unsupported representation');
  }
}
function parseLogic(fields,b,key){
  if(key==='tensor'||key==='binary')return unpack(fields,b,key==='tensor');
  const s=utf8.decode(b);
  if(key==='symbolic')return s===''?[]:s.split(';').map(line=>{
    const pos=line.indexOf(':');
    check(pos>0 && line.length>pos+2);
    return [line.slice(0,pos),ops[symbols.indexOf(line[pos+1])],...line.slice(pos+2).split(',')];
  });
  if(key==='algebra')return s===''?[]:s.split(';').map(parseExpression);
  const v=JSON.parse(s);
  if(key==='ah1')return v;
  if(key==='hypergraph'){
    check(Object.keys(v).length===1 && Array.isArray(v.arcs) && v.arcs.length<=64);
    return v.arcs.map(arc=>{
      check(Array.isArray(arc)&&arc.length===3&&Array.isArray(arc[0])&&arc[0].length<=255);
      return [arc[2],arc[1],...arc[0]];
    });
  }
  check(key==='graph' && Object.keys(v).length===2 && Array.isArray(v.nodes) && v.nodes.length<=64 && Array.isArray(v.edges));
  const nodes=new Map();
  for(const node of v.nodes){
    check(Array.isArray(node)&&node.length===2&&!nodes.has(node[0]));
    nodes.set(node[0],node);
  }
  for(const edge of v.edges){
    check(Array.isArray(edge)&&edge.length===3);
    const [src,dst,slot]=edge,step=nodes.get(dst);
    check(step && slot===step.length-2 && slot<255);
    step.push(src);
  }
  return v.nodes;
}

// Magic | version | format ID | metadata length | logic length. Lengths are
// big-endian u32. Empty steps remain representable. Treat all payloads as data.
function encode(mod,key) {
  validate(mod.fields,mod.steps);
  const header=json({...mod,steps:null}),logic=logicBytes(mod,key);
  check(header.length<=1048576 && logic.length<=8388608);
  const prefix=Buffer.alloc(14);
  prefix.write('AH2R');prefix[4]=1;prefix[5]=formats.indexOf(key);
  prefix.writeUInt32BE(header.length,6);prefix.writeUInt32BE(logic.length,10);
  return {bytes:Buffer.concat([prefix,header,logic]),logic};
}
function decode(bytes,key) {
  check(Buffer.isBuffer(bytes)&&bytes.length>=14&&bytes.readUInt32BE(0)===0x41483252);
  check(bytes[4]===1&&formats.includes(key)&&bytes[5]===formats.indexOf(key));
  const h=bytes.readUInt32BE(6),n=bytes.readUInt32BE(10);
  check(h<=1048576&&n<=8388608&&14+h+n===bytes.length);
  const mod=JSON.parse(utf8.decode(bytes.subarray(14,14+h)));
  check(mod && mod.steps===null && Array.isArray(mod.fields) && mod.fields.length<=24);
  mod.steps=parseLogic(mod.fields,bytes.subarray(14+h),key);
  validate(mod.fields,mod.steps);
  return mod;
}
module.exports={formats,encode,decode};
