// Reproduce the pinned public corpus without executing the legacy code.
// Also check the original in likeness-community with:
// python -I -B -X utf8 compiler/compiler.py packets
// Run this module's benchmark(buildResult) from the Generation 1 CLI.
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {readFileSync, readdirSync} from 'node:fs';
import {fileURLToPath} from 'node:url';
import {join} from 'node:path';

const root = fileURLToPath(new URL('../', import.meta.url));
const read = name => readFileSync(join(root, name), 'utf8').replaceAll('\r\n', '\n');
const digest = text => createHash('sha256').update(text, 'utf8').digest('hex');
const commit = '440da1f1c01dab4ef1f58f49efe56f51cd634ea4';
const compilerHash = '903db1cd5fb19f2a7e70ccf84d4b68ad1b6707cba7b6dbfdc9e5fcdbf60dce37';
const tableHash = 'b4f0b3641e0464fe7a54c96e85b68d25ed69678cbd5d71fe1dda7aa9aea6ed7e';
const published = 'f47cded957276ddc9d618d7fee0c353f9901ebc571723da4d61c7ab6ddbe762a';
const surfaces = ['menu','card','detail'];

function ordered(value) {
  if (Array.isArray(value)) return value.map(ordered);
  if (!value || typeof value !== 'object') return value;
  return Object.fromEntries(Object.keys(value).sort().map(k => [k, ordered(value[k])]));
}
const hash = value => digest(JSON.stringify(ordered(value)));
function countBy(values) {
  const counts = new Map();
  for (const v of values) counts.set(v, (counts.get(v) ?? 0) + 1);
  return Object.fromEntries([...counts.keys()].sort().map(k => [k, counts.get(k)]));
}

// Use only original TSV fields and fixed section rules. No packet lookups here.
const mapping = {
  A: ['identify','identification','verify-origin'],
  B: ['protect','protection','seal-for-duration'],
  D: ['likeness','monetization','license-likeness']
};
const evidenceId = row => 'obs/' + row.id.toLowerCase();
function fromRow(r) {
  const [icon, segment, label] = mapping[r.section];
  return {
    id: evidenceId(r), kind: 'observatory-row', title: r.title, summary: r.claim,
    icon, segments: [segment], domains: ['likeness'], ceiling: 'public', status: r.status,
    capability: r.url ? label : 'none', capability_target: r.url,
    provenance: {date:r.date, licence:'catalogued-source-link-only', source:r.source_name, url:r.url},
    blocks: [{type:'evidence', confidence:r.confidence, importance:Number(r.importance),
      key_fact:r.key_fact, section:r.section, stance:r.stance, tags:r.tags.split(';')}]
  };
}

// Independent 0.1.0 projection for this public fixture only. Assert the
// preconditions for this simplified replay instead of silently generalizing.
function legacyViews(p) {
  assert.equal(p.ceiling, 'public');
  assert.ok(p.provenance.licence);
  if (!['none','quote'].includes(p.capability)) assert.ok(p.capability_target);
  const capabilities = p.status === 'watch-skip' || p.capability === 'none' ? [] : [p.capability];
  const flagged = p.status === 'watch-pending';
  const packet_hash = hash(p);
  return surfaces.map(surface => {
    const view = {id:p.id, kind:p.kind, title:p.title, icon:p.icon,
      surface, ceiling:'public', flagged, capabilities, packet_hash};
    if (surface === 'card') {
      view.summary = [...p.summary].slice(0,240).join('');
      view.segments = p.segments;
    }
    if (surface === 'detail') {
      view.summary = p.summary;
      view.blocks = p.blocks;
      view.provenance = p.provenance;
      if (capabilities.length) view.capability_target = p.capability_target;
    }
    return {packet:p.id, packet_hash, ceiling:'public', surface, compiler:'0.1.0',
      output_hash:hash(view), capabilities, flagged};
  });
}

function sources() {
  assert.equal(digest(read('compiler/compiler.py')), compilerHash, 'Legacy compiler changed');
  const table = read('data/observatory-likeness.tsv');
  assert.equal(digest(table), tableHash, 'Pinned TSV changed');
  const [header,...lines] = table.replace(/\n$/, '').split('\n');
  const fields = header.split('\t');
  assert.equal(fields.length, 21);
  const rows = new Map();
  for (const line of lines) {
    const cells = line.split('\t');
    assert.equal(cells.length, fields.length, 'Malformed row ' + cells[0]);
    const row = Object.fromEntries(fields.map((field,i) => [field,cells[i]]));
    const id = evidenceId(row);
    assert(!rows.has(id), 'Duplicate source ' + id);
    rows.set(id,row);
  }
  assert.equal(rows.size,350);
  const files = readdirSync(join(root,'packets')).filter(f => f.endsWith('.json')).sort();
  const packets = files.map(f => JSON.parse(read('packets/' + f)));
  assert.equal(packets.length,356);
  assert.equal(new Set(packets.map(p => p.id)).size,packets.length,'Duplicate legacy ID');
  const services = new Map(packets.filter(p => p.kind === 'service').map(p => [p.id,p]));
  assert.equal(services.size,6);
  return {fields,rows,services,packets};
}

function compareSources({rows,fields,packets,services}) {
  const stored = JSON.parse(read('benchmark/results.json'));
  assert.equal(stored.reproducibility.manifest_hash,published,'Legacy receipt changed');
  const used = new Set();
  const flat = packets.map(p => {
    if (services.has(p.id)) return p;
    assert(rows.has(p.id),'Legacy packet absent from TSV ' + p.id);
    // Track every field consulted during exact reconstruction.
    const r = new Proxy(rows.get(p.id), {get(target,key) { used.add(key); return target[key]; }});
    const rebuilt = fromRow(r);
    assert.deepEqual(rebuilt,p,'Packet differs for ' + p.id);
    return rebuilt;
  });
  const before = packets.flatMap(legacyViews);
  const control = flat.flatMap(legacyViews);
  const originalDigest = hash(before), controlDigest = hash(control);
  assert.equal(originalDigest,published,'Independent legacy replay mismatch');
  assert.equal(controlDigest,published,'Flat control replay mismatch');
  assert.equal(before.length,control.length);
  const differingViews = before.filter((v,i) => v.output_hash !== control[i].output_hash).length;
  assert.equal(differingViews,0);
  const details = before.filter(v => v.surface === 'detail' && rows.has(v.packet));
  const pending = details.filter(v => v.flagged).flatMap(v => v.capabilities);
  const records = [...rows.values()];
  const unused = fields.filter(k => !used.has(k));
  const unusedPopulated = Object.fromEntries(unused.map(k => [k,records.filter(r => r[k] !== '').length]));
  const watchedRows = records.filter(r => ['watch-pending','watch-skip'].includes(r.status)).length;
  return {
    legacy: {compiler:'0.1.0', publishedDigest:published, originalDigest, projections:before.length,
      evidenceDetailsWithCapabilityLabel:details.filter(v => v.capabilities.length > 0).length,
      pendingWithCapabilityLabel:pending.length, pendingLabels:countBy(pending),
      watchedRows, reportedRuleZero:stored.rule0.packets_where_packet_structure_changes_output,
      reportedMutationChecks:stored.fail_closed},
    flatControl:{exactReconstructedPackets:rows.size, unchangedServicePackets:services.size,
      comparedObservatoryViews:details.length * surfaces.length, differingViews, controlDigest,
      fieldsUsed:used.size, unusedPopulated,
      method:'Fixed section mapping from TSV with six original services held constant. Both inputs use the same independent public projection.'}
  };
}

function checkNew(result,{rows,services,fields}) {
  const indexed = new Map();
  for (const item of result.records) {
    const id = evidenceId(item);
    assert(rows.has(id) && !indexed.has(id),'Unknown or duplicate record ' + id);
    assert.deepEqual({...item}, rows.get(id),'Record changed ' + id);
    indexed.set(id,rows.get(id));
  }
  assert.equal(indexed.size,rows.size,'Missing records');
  for (const item of result.services) {
    assert(services.has(item.id) && !indexed.has(item.id),'Unknown or duplicate service ' + item.id);
    indexed.set(item.id,services.get(item.id));
  }
  assert.equal(indexed.size,rows.size + services.size,'Missing services');
  const missing = new Set([...indexed.keys()].flatMap(id => surfaces.map(s => id + '/' + s)));
  let details = 0, exactCells = 0, nonempty = 0, effects = 0, statuses = 0;
  for (const view of result.projections) {
    const key = view.id + '/' + view.surface;
    assert(indexed.has(view.id) && surfaces.includes(view.surface) && missing.delete(key),
      'Invalid or duplicate projection ' + key);
    assert.equal(view.status,indexed.get(view.id).status,'Incorrect status for ' + key);
    statuses++;
    assert.deepEqual(view.effects,[],'Unexpected effects or missing list for ' + key);
    effects += view.effects.length;
    if (rows.has(view.id) && view.surface === 'detail') {
      const row = rows.get(view.id);
      assert(view.evidence && typeof view.evidence === 'object','Missing evidence for ' + key);
      assert.deepEqual(Object.keys(view.evidence).sort(),[...fields].sort(),'Evidence keys changed for ' + key);
      for (const field of fields) {
        assert.equal(view.evidence[field],row[field],'Changed ' + field + ' for ' + key);
        exactCells++;
        if (row[field] !== '') nonempty++;
      }
      details++;
    } else {
      assert(!Object.hasOwn(view,'evidence'),'Unexpected evidence for ' + key);
    }
  }
  assert.equal(missing.size,0,'Missing projection ' + missing.values().next().value);
  assert.equal(details,rows.size);
  assert.equal(exactCells,rows.size * fields.length);
  return {projections:result.projections.length, exactStatuses:statuses, completeEvidenceDetails:details,
    fieldsPerEvidenceDetail:fields.length, exactCells, nonemptyCells:nonempty, declaredEffects:effects};
}

export function benchmark(result) {
  const source = sources();
  const generation1 = checkNew(result,source);
  const records = [...source.rows.values()];
  return {
    baselineCommit:commit,
    corpus:{observatoryRows:records.length, services:source.services.size, surfaces:[...surfaces],
      sections:countBy(records.map(r => r.section)), observatoryStatuses:countBy(records.map(r => r.status)),
      fields:source.fields.length},
    ...compareSources(source),
    generation1,
    limits:[
      'Legacy capabilities are labels. The four legacy mutation checks are copied from the published receipt.',
      'Empty effects lists establish a property of the records only. Runtime authorization requires separate tests.',
      'Cell equality includes blanks and establishes fidelity to the pinned TSV, without validating the research claims.',
      'The legacy compiler has no equivalent website output. Page size, runtime speed and model tokens are excluded.'
    ]
  };
}
