# Benchmark 4 · Business intake and reversible updates

**Read each permitted document once for a whole migration.** For one record, start with its known sources and all sources that might still apply. A complete set of fields is an unsafe stopping rule. In this synthetic run a later withdrawal, price conflicts and unreadable evidence changed the decision.

[Measured results](results/round4.json) · [Intake and runtime run](https://github.com/pjrny/authentichuman/actions/runs/53192768396) · [Six-site comparison](results/controls.json) · [Historical controls run](https://github.com/pjrny/authentichuman/actions/runs/53192818022) · [IKT pilot handoff](PILOT.md)

## Question 1 · Can a system organize unfamiliar information?

The Python worker constructs 41 synthetic files. The experiment allows it to read 39. One private email and one unassigned PDF stay closed. The tests use WordPress product XML, XLSX rows, text PDFs, email notices and an unsupported attachment. They include contradictory numbers, repeated evidence, a spreadsheet formula, a broken file and a blank PDF. They never contact a business system.

Five rotating trials per strategy on the same Linux runner. Median elapsed time covers opening, decoding, associating and evaluating 17 requests in one batch, including an empty index at the start of every indexed trial. Fixture creation, independent rechecks, human review and site rendering are outside the timer. Read counts and bytes include repeat visits to the same file.

| Strategy | Reads | Bytes | Median ms | Correct | Wrongly cleared |
| --- | ---: | ---: | ---: | ---: | ---: |
| Rescan each permitted site for every request | 498 | 1,072,828 | 700.141 | 17/17 | 0 |
| Read matching and unassigned product scopes | 53 | 151,581 | 97.980 | 17/17 | 0 |
| Decode once per batch, reuse within it | 39 | 81,770 | 53.965 | 17/17 | 0 |
| Stop at first complete record | 44 | 141,694 | 88.235 | 10/17 | 7 |

The batch approach used 45% less time than per-request scoped reading and was 12.97 times as fast as repeated full scans. Its advantage comes from avoiding repeated file decoding. It still walks the inventory for each request. A different folder size, distribution of queries or network cost can change the result. The three complete methods returned identical evidence and decisions, with four drafts ready for human review and thirteen held. Reversing input order and replaying evidence preserved the result.

**What the system can discover.** We removed original filenames, extensions and trusted product hints in [blind.py](blind.py). Site and read permissions were retained. Known file signatures routed 14 spreadsheets, 17 XML candidates, four PDFs and three notices to their readers. One file stayed unknown. A product schema was proposed from the recognized fields. Two sites share AX-10, so a global SKU key would merge different products. The candidate key is the pair of site and SKU. The readers and candidate entity family are predefined. This does not demonstrate arbitrary schema induction or identification of a business owner from its content.

| With no trusted product labels | Valid drafts found | Valid drafts delayed | Wrong clears |
| --- | ---: | ---: | ---: |
| Hold a site with unattached evidence | 2 | 2 | 0 |
| Drop unattached files | 4 | 0 | 4 |

Holding the affected site also hid a wrong-SKU problem in this fixture. A valid-looking identifier in a document can itself be wrong. A human still needs to confirm assignments before release. Use a trusted product map to narrow the hold. Inspecting an unsupported format or a scan should generate a reader or OCR request. The benchmark saw one of each. This is weak evidence for investing in either capability. Never let a document select permissions, install a parser or grant itself priority.

## Question 2 · Which evidence can change a decision?

[ingest.py](ingest.py) records file digest, site, permitted use, assigned scope, location, parser, proposed fields and blocks. It then drops each contributing file individually and recomputes the outcome. Twenty of 41 file/record pairs changed the decision or product values. A duplicate may hide the influence of either copy. These are retrospective explanations. They do not justify dropping a document from a future batch.

For AX-10 in IKT, the duplicate XML title survives removal of one copy. Removing the spreadsheet loses the price and minimum. For FX-60 the email blocks a seemingly complete draft. Notice emails cannot supply public prices. An unresolved source, a changed notice or uncertain access stops automatic progression. The test deliberately overwrites a synthetic notice under the same filename. The next clean batch revokes only DX-40 on Connectors.

## Which parts belong in AH/1?

The original design asked for one pinned fact per source, explicit dependencies and a public projection before rendering. [Round 1](../README.md) showed the benefit of a stable outcome across provider swaps. [Round 2](../round-2/) tested binding and skill failure. [Round 3](../round-3/) found that early success could miss a withdrawal and tested a new skill through a substitute renderer. This round keeps the existing AH/1 grammar and checks the real browser.

- **Integrated into the working AH/1 build.** [Language.prepare](../../generation-1/src/language.js) validates a source and binds its operations to numbered slots. It shares the interpreter's input readers and operations. The [renderer](../../generation-1/src/tools.js) prepares on the sixteenth evaluation of a mounted tool and drops the plan when leaving it. This threshold is a heuristic. The observed preparation cost requires about twelve *subsequent evaluations including the prepared call* to pay back on this host. A short session that just reaches the threshold can lose time. Callers with a known batch can prepare immediately. The original interpreter remains available.
- **Verified.** Six programs agreed on 1,118 valid inputs and 138 invalid inputs across the frozen interpreter, plain reference, new interpreter and prepared plan. Another 24 invalid program definitions were refused. The public build retains 350 records, 7,350 fields, five paper digests, six services and 1,068 views. The seventh royalty skill was mounted only in the experiment. Its three added views left the original views unchanged. The site derives counts from its records. Browser input, rate validation and disabled download were exercised after the switch to prepared execution.
- **Kept separate.** Import readers, native toolchains and business records stay outside the public AH/1 runtime. The new draft skill uses existing boolean statements and local explanations. The application computes quantity and price, and passes minimum and confirmation flags to the skill. No AI inference, custom browser or live payment service participates.

Across 21 timed batches after four warmups, the previous evaluator took 1.466 µs per call, the prepared plan 0.451 µs and preparation plus one evaluation 11.932 µs. This is a **3.25×** speedup for repeated evaluation. It measures neither page speed nor cost per business decision. The original proposal's 15% total-cost threshold for a new dialect remains untested. No new dialect was admitted.

## Blood and other providers

[Python Tree-sitter Blood](https://pypi.org/project/tree-sitter-blood/0.1.4/) parsed the existing decision program and exposed its standard I/O requirement and I/O failure declaration. The grammar also accepted a typed probe and rejected a missing brace. These are syntax checks. The separate pinned Blood 0.0.28 compiler built the kernel. Rust, Blood, JavaScript and the AH/1 table had to reproduce every byte of three 324-mask policy tables. A stale policy, changed bytes, truncation and an unknown provider were rejected.

| Execution path | New table µs | Prepared policy available µs |
| --- | ---: | ---: |
| Direct JavaScript | 33.738 | 30.242 |
| AH/1 table | 731.633 | 2.820 |
| Rust process | 2,311.806 | 2,211.925 |
| Blood process | 2,112.239 | 2,100.577 |

These are medians for 20 held-out trials alternating two synthetic policy changes after 8 warmups and 20 selection trials on the original policy. The provider chosen on the original policy was fastest in both held-out profiles. Native paths include launching a process and crossing the bridge. The reusable table is already built against a preidentified policy. Compilation and byte checks are separate. This compares integration choices. A resident worker may reverse the ranking. No worker was deployed.

[Six-site replay](results/controls.json) used Node 22 and Chrome 158 over 126 visits. The two control sites retained their historical hashes by reading their [original checkout](https://github.com/pjrny/authentichuman/tree/9528ffbb750cc40d13ec9deb2566b490a74b9343). The four modular variants generated identical site files using the working checkout. Rust with lazy loading had the lowest median build time at 8.67 ms. Paint medians spanned 136–140 ms. The control experiment runs on a separate job from the Node 24 policy measurements.

[Independent CI replay](https://github.com/pjrny/authentichuman/actions/runs/53193204869) repeated all 17 indexed decisions, recorded a 46.421 ms median and a 3.06× warm evaluation speedup, and checked all eight embedded previews and the mobile layout. Runtime performance varies between runners.

## Reproduce

Use a full checkout on Linux, Python 3.12, Node 24, Rust, Chrome and Blood 0.0.28. The [workflow](../../../.github/workflows/likeness-gen2-round4.yml) includes toolchain setup and AH/1 regression commands. Run here with a fresh directory.

```sh
T="$(mktemp -d)"
mkdir "$T/before"
git show 9528ffbb750cc40d13ec9deb2566b490a74b9343:likeness-community/generation-1/src/language.js > "$T/before/language.js"
python3 -m venv "$T/env"
. "$T/env/bin/activate"
pip install -r requirements.txt
npm install --prefix "$T/qa" --ignore-scripts --no-audit --no-fund playwright-core@1.55.1
export NODE_PATH="$T/qa/node_modules" AH_CHROME="$(command -v google-chrome)"
export BLOOD_TOOLCHAIN=local BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1
python inspect_blood.py > "$T/syntax.json"
python ingest.py "$T"
python blind.py > "$T/blind.json"
node runtime.cjs "$T/before" > "$T/runtime.json"
node check.cjs "$T/before" "$T" > "$T/update.json"
node providers.cjs > "$T/providers.json"
node report.cjs "$T"
node lab.cjs "$T" "$T/lab.html"
node ui-test.cjs "$T/lab.html"
```

Open the generated lab.html locally. The comparison requires all four providers. The readers consume generated examples only. Human approval is simulated. The fixtures, answer key and extraction rules were developed together. Timing data and safety results apply to this small corpus. Test separately with independently labeled, redacted business exports before drawing operational conclusions.
