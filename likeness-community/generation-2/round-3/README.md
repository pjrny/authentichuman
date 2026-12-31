# Generation 2 · Round 3 · When to stop reading

**Decision.** Use a small directory to shortlist skills, inspect the matching contract and open the selected program on demand. For repeated typed requests, cache a field-signature index and bind the tool on reuse. Keep a deterministic policy in charge of disclosure and external actions. Use a separate evidence check before passing a draft to a skill.

The [first hosted rerun](https://github.com/pjrny/authentichuman/actions/runs/53023522108) replicated all three experiments. All experiments run beside the existing site. No real Drive, business database, customer files, provider credentials or production approval system was used.

## From raw business data to a draft

A community defines its terms, destinations, supported readers, limits and who may decide. Here the destination is a local licensing draft for portrait AH-07. The source can be a PDF, a saved website, a CSV or a note. File readers return observations, including the source and position. They never execute instructions from the documents. The system can build draft rows before it has a production database. Writing to a real application would require its field mapping, permissions and conflict policy.

The stopping rule in this experiment requires a complete inventory, supported values for buyer, amount in cents, duration and AI training, and no unresolved in-scope source, conflict or withdrawal. A known unrelated subject can be skipped. Unassigned text remains uncertain. A missing reader becomes a pending request. Restricted items stay closed. Running out of budget records an incomplete search. A staged draft cannot grant rights.

| Strategy | Correct | False ready | Bodies read | Body bytes | Median ms per 18 folders |
|---|---:|---:|---:|---:|---:|
| Scan permitted sources | 18/18 | 0 | 43 | 12,289 | 41.12 |
| Check relevant and unknown subjects | 18/18 | 0 | 26 | 6,493 | 38.92 |
| Stop at the first complete draft | 11/18 | 7 | 28 | 8,241 | 38.77 |

The 47.2% reduction in source bytes is 35.4% including the 4,087 inventory bytes read in each pass. Timing ranges overlap. There is no demonstrated latency advantage for this small folder set. Early stopping missed later conflict, withdrawal, unsupported format, restricted access, incomplete listing, a budget cutoff and a conflicting German price. The full baseline respects access and the one explicit budget. [Input cases, quartiles, replay and sample evidence](results/intake.json) · [Reader and limits](intake/README.md)

**Remove all labels.** The same first visit had to examine all 43 eligible files. Only three drafts qualified automatically. Unassigned content or access ambiguity held back five more. The original folder-level inventory and explicit AH identifiers in some documents still exist. This is a controlled test of removing subject labels, not unconstrained document understanding.

**Repeat the visit.** With a simulated trusted publisher supplying immutable object revisions, 43 cached observations supported a repeat with zero body reads. After one new withdrawal and one restriction, one 200-byte reread and two evictions invalidated two drafts. The final states matched a fresh scan. Inventory checks, storage and coordination still cost work. Without reliable change signals, scan again. Re-evaluate authority on every visit. [Revision experiment](results/unlabeled.json)

**Evidence to AH/1.** Only the scoped strategy can stage a row. Eight drafts have linked evidence for every field. Duplicate replay wrote zero new rows. A trusted adapter compares exact cents and days to fictional preferences ($750 minimum, 30 days maximum, training excluded), then sends three booleans to AH/1. Six drafts met the sample limits and two fell below the threshold. These preferences are illustrative. No amount is rounded to the legacy whole-dollar input. The handoff also tests twelve boundary combinations. [Review receipts](results/review.json)

## Forty paired requests, eight implementations

All implementations process the same 20 practice and 20 separately authored holdout requests. Four in each half cover each of edit, retrieval, disclosure, correction and denial. A reviewer generated and checked the holdout independently. The commitment was recorded before scoring. The file is public now and cannot be treated as an unseen test for later work. The two initial harness issues were worker buffer conversion and strict declaration order in a contract check. No labels or classifier training examples were changed in response to scoring.

| Mode | Mechanism | Fresh pass µs | Warm µs | Hosted warm µs |
|---|---|---:|---:|---:|
| A | Eager AH/1 interpreter | 16.82 | 5.42 | 2.44 |
| B | Eager bound functions | 19.91 | 3.20 | 1.97 |
| C | Selected tool only | 21.97 | 3.38 | 1.89 |
| D | Topological levels in one process | 20.19 | 5.96 | 2.84 |
| E | Two workers sharing the request queue | 44.88 | 9.85 | 7.20 |
| F | Field hyperedges and set intersection | 21.17 | 2.13 | 1.11 |
| G | Cached exact signatures, bind on second use | 19.62 | 1.36 | 0.85 |
| H | Local text classifier, then signature check | 44.56 | 22.65 | 14.94 |

Units are microseconds per request, medians of paired batch averages. Each of 21 trials after four warmups starts a new cache for a shuffled 40-request batch and reuses it for six passes. A fresh pass is not a process launch. Mode E gives each worker a separate copy of the source store and omits thread startup. Its workers process different requests. No per-skill remote execution or live network was benchmarked. Mode G chooses local interpretation or binding on reuse. Its speedup also includes indexed routing. This does not isolate the effect of the binding threshold. The hosted rerun used a different CPU. [Local results](results/discovery.json) · [Hosted results](results/discovery-ci.json)

- All eight matched 40 expected decisions each. The 16 executions also matched independent handwritten outputs. Seven lookups returned metadata. Six forbidden operations, three stale requests, four invalid value sets and four ambiguous requests were handled. All skills in this release have zero external effects. This is a deliberately limited policy test, with no authenticated grants.
- Inputs here are already structured. Dispatch uses exact field names, then the tool validates values. A lookup may return information without validating values. The local classifier learns character-trigram centroids from catalog metadata and eligible practice requests. It ranked the correct skill first on 14/14 practice and **7/13 eligible holdouts**. Seven other holdouts have no correct skill to guess. The classifier only reorders candidate inspection. It cannot override exact matching. No hosted model or LLM was run.
- A contract reports input names/types, ordered operand dependencies, outputs, effects, version, packet size and prior warm timing. The original service links do not imply dependencies. The trial checked 25 statement dependencies, 42 bad contract variants, six changed packets, six output mismatches and six successful reversed declarations. Digests in this private test harness track byte equality, not publisher identity.
- With a fresh client for every request, progressive loading opened 20 packets versus 186 and selected 40,036 versus 206,181 gzip bytes. With a shared cache, both eventually used all six skills and 6,651 bytes. Those are sums of compressed in-memory artifacts touched, not network transfer measurements. The read counter excludes the request, runtime, classifier training examples, packaging and infrastructure. A 15% total-cost improvement per correct decision remains unproven.

## Adding a tool

The new royalty checker used four of the eight existing operations. Its formula calls share, minus, greater and equal. A simulated host review pinned the proposed definition. The interpreter, binder and seven encodings passed 2,100 comparisons with an independent arithmetic oracle across 150 examples. All 350 records and 1,068 existing projections were unchanged. The new program and corresponding service descriptor added three projections. Registry admission did not require editing the generic renderer or interpreter. Fixed site copy still says six tools. The exercise used an in-memory site build and a renderer test double. It did not publish a seventh service.

Three OCR requests produced one pending ticket. Two synthetic .vxq imports produced a separate pending reader request. Documents cannot grant themselves permissions or install code. A proposed provider would still need review of its inputs, outputs, allowed effects, error cases, tests and deployment permissions. The timing for registration excludes authoring, review and testing. [Admission results](results/extension.json)

## Reproduce from this folder

Use Node 24, Python 3.10+, ReportLab 4.4.10 and Poppler pdftotext. Start with a new trial directory. The [workflow](../../../.github/workflows/likeness-gen2-round3.yml) runs the comparison and checks the interactive report offline in Chrome.

```sh
node run.cjs
node extension.cjs
python3 intake/run.py --out trial
python3 intake/unlabeled.py --trial trial
python3 intake/boundary.py
python3 intake/export.py trial > trial/evidence.json
node review.cjs trial/evidence.json
node lab.cjs trial/evidence.json trial/report.html
```

The report uses the saved trial metrics and the newly verified synthetic evidence. Open it locally to explore the 18 folders, test preferences, compare candidates and try the royalty calculation. The independent scripts print new results and leave the archived samples untouched.

## Scope before any real intake

The extraction patterns and fixtures were developed together. They support limited English and German phrasing. Seven [supplementary cases](results/boundary.json) cover an unassigned withdrawal, missing PDF text, grouping and duration ambiguities, and German withdrawal. These controls do not establish reliable recognition of arbitrary prices, translations, negations, authority or entity boundaries. An apparently complete inventory can still be wrong. Verify legitimate access and exact business destinations, test against independently labelled and appropriately redacted examples, keep provenance and disputed evidence, and isolate all real data from this public demonstration.
