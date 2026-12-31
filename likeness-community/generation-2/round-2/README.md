# Generation 2 · Round 2 · Inside a skill

A **skill** is a reusable contract for an outcome. It names its inputs, dependencies, ordered statements, conditions, outputs, allowed effects, expected failures and the point where a person must decide. A provider implements that contract. A format stores it. A view explains it.

**Recommendation.** Keep AH/1 for authoring. Resolve dependencies and bind operators once when a program loads. For small, finite policies, verify a table against every combination and use that table for lookups. Keep the provider replaceable. Nothing here calls an AI model, signs a contract, authenticates a person, contacts a buyer or grants rights.

This directory is an experiment beside the existing site. Generation 1, the original community data, Meta's supplied sources and the Generation 2 round 1 implementation are unchanged.

## What actually ran

| Question | Experiment | Evidence |
|---|---|---|
| What does a single skill cost? | Six original tools, direct JS, AH/1 and bound JS | [21-trial results](results/skills.json) |
| Which formats preserve the program? | Six tools × seven encodings with a shared evaluator | [Codecs](formats.cjs) |
| What does failure mean? | All 324 offers, invalid plans, injected faults, stale approvals | [Trace](trace.cjs) and the desk entry in [results](results/skills.json) |
| What is the cost of an expected rejection? | Same input reader returning a result or throwing an error | [Local trial](results/rejection.json) |
| Why did Blood look faster? | Same checksum, matched and mismatched enumeration on two CPUs | [AMD](results/native.json) and [Intel](results/replication.json) |
| What belongs in the browser? | Same two computations in Node and offline Chrome | [Browser trial](results/browser.json) |
| Did the full sites still work? | Four grouping choices plus two Generation 1 controls | [Same-commit site run](results/site-control.json) |

[Benchmark run](https://github.com/pjrny/authentichuman/actions/runs/52919317389) · [Native replication](https://github.com/pjrny/authentichuman/actions/runs/52919039662) · [Six-site controls](https://github.com/pjrny/authentichuman/actions/runs/52919317390) · [Report QA and rerun](https://github.com/pjrny/authentichuman/actions/runs/52919907114)

## Six executable skills

The full website uses a build pipeline. Its seven operations are read, lower, decide, confirm, bind, render and delivery. Round 1 varied how these operations were grouped. This round times the actual visitor tools independently. The four offer-review skills below are a separate, composed example.

| Tool | Inputs | Statements | Conditions | Valid / invalid | Hand JS µs | AH/1 µs | Bound µs | AH/1 invalid µs |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Identity evidence | 4 | 3 | 5 | 16 / 21 | 0.130 | 1.130 | 0.175 | 8.895 |
| Unwanted use | 4 | 3 | 5 | 16 / 21 | 0.131 | 1.121 | 0.171 | 8.879 |
| Licensing fees | 4 | 6 | 3 | 900 / 33 | 0.140 | 1.675 | 0.293 | 8.900 |
| Agent limits | 5 | 2 | 5 | 32 / 26 | 0.152 | 1.053 | 0.192 | 8.859 |
| File versions | 2 | 4 | 3 | 10 / 10 | 0.495 | 1.469 | 0.546 | 8.117 |
| Origin premium | 4 | 9 | 4 | 144 / 27 | 0.164 | 2.201 | 0.319 | 8.895 |

These are warm medians per call on Node 22.23.5, AMD EPYC 7763. Each trial shuffles tasks with a fixed seed and uses at least 3,600 valid calls or 160 invalid calls per tool, rounded up to complete grids. We discarded four warmups and recorded 21 batch averages. The receipt contains quartiles and samples under each time key. I/O, UI, compilation and validation of program structure are separate. These costs include checking input values, computing and constructing results. Comparing file versions uses supplied fingerprints and excludes hashing a file.

[Direct JS](../../benchmark-lab/plain.js) hand-codes six tools. It was fastest on every valid path here. [AH/1](../../generation-1/src/language.js) resolves named operations on each execution. [Binding](bind.cjs) validates once and preselects the reader, slots and operations. It executes 2.69–6.90× as many valid calls per unit time as the interpreter. Estimated extra setup over lowering pays back in about two calls per tool on these grids. This ratio of differences of medians is a planning estimate. Binding adds a second implementation of eight primitives that must be kept in sync. No production runtime changed.

### How statements and conditions differ

A statement computes a value, even when its value is false. A condition tests a value and decides whether to include a particular explanation. An amount metric exposes an integer result in cents. The 27 statements and 25 explanation rules use 23 fields and four amount metrics. All explanation rules were exercised.

For the default fee example, 80% of $1,000 gives 80,000 cents. 100% of $650 gives 65,000 cents. Subtracting gives 15,000 cents. The other three statements compare greater, less and equal. The corresponding messages appeared 390, 390 and 120 times in the 900-case grid. Equal payouts do not settle rights. The agent tool withheld contact or signing from 24 of 32 possible briefs. Overlapping explanations are intentional.

The report shows evaluation order, statement results, fired and skipped conditions and their frequencies for every skill. The catalog exposes those counts as data. The fixed grids are test coverage, not forecasts of customer behavior.

### What happens when something fails

| Situation | Machine result | Human action |
|---|---|---|
| Bad field or missing required input | Return the input issue, no usable result | Correct the field |
| Unsupported version, operation or dependency | Reject before execution | Restore a supported definition |
| A term violates policy | Successful evaluation with every reason | Revise the terms |
| Unknown fee base | Preserve unknown and block | Supply the missing amount |
| No blocking reason | Review this exact revision | Accept or decline locally |
| Terms change after an answer | Discard the old answer | Review the new revision if eligible |
| Provider throws or integrity check disagrees | Stop subsequent operations | Fix the fault and rerun the check |

A refusal is an ordinary outcome. A software fault leaves no trustworthy decision. The current AH/1 interpreter signals bad input by throwing. [A separate prototype](rejection.cjs) compares returning a structured rejection against throwing and catching a dedicated error with the same message. The same field reader checked 1,118 valid and 138 invalid cases, in 32 complete grids per trial. On the local Node 24.24.0 Xeon 8573C, invalid inputs cost 0.109 µs returned and 3.554 µs thrown. Valid calls cost 0.174 and 0.164 µs. Unexpected faults propagated both ways. These are validation-only figures. Do not subtract them from the skill timings above. CI replicated the direction on Node 22 at 0.093 vs 5.048 µs for invalid inputs.

### Four offer skills and five blocking conditions

1. **Terms** resolves five valid indices against the versioned dictionary and checks a positive revision.
2. **Fee** consumes terms and a fee schedule. It returns creator cents or unknown.
3. **Limits** consumes terms and checks media, placement, duration and training independently.
4. **Review** combines all reasons and the fee result. Only a matching answer for the exact request and revision changes a reviewable state.

| Condition | Passes when | Bit | Blocked | Sole reason |
|---|---|---:|---:|---:|
| Media | Still portrait | 1 | 216 | 8 |
| Placement | Editorial web | 2 | 216 | 8 |
| Duration | 14 or 30 days | 4 | 162 | 4 |
| Training | Excluded explicitly | 8 | 216 | 8 |
| Compensation | Known basis | 16 | 108 | 2 |

The distribution for zero through five reasons is 4, 30, 86, 116, 72 and 16. All 320 blocked offers stayed blocked after a simulated yes. The four eligible cases required review. We exercised both answers on each, then retried each answer against a new revision. No external effect occurred. A zero mask does not authorize anything.

All 28 provider-fault injections across four grouping choices stopped later operations. The tests use instrumented synchronous providers. Four invalid plans, three malformed or stale edits and a changed mask also failed their checks. No rollback of earlier writes or external transaction was tested. The embedded simulator replays those fault records. It uses the actual desk evaluator for normal offers.

## Seven representations

Only the program relationships vary. Each packet includes the same metadata, fields, notes, effects, references and metrics plus a 14-byte envelope. The envelope stores AH2R magic, version 1, format index, a big-endian metadata length and a big-endian logic length. All encodings lower to the same AH/1 program before execution. A tensor here stores a one-hot incidence relation. There is no inference or tensor accelerator.

| Format | Logic bytes | Complete bytes | Gzip bytes | Write µs | Decode + lower µs |
|---|---:|---:|---:|---:|---:|
| AH/1 arrays | 973 | 8,223 | 4,255 | 40.28 | 106.63 |
| Symbolic | 588 | 7,838 | 4,209 | 44.05 | 112.68 |
| Algebraic | 690 | 7,940 | 4,343 | 45.48 | 130.81 |
| Graph | 1,795 | 9,045 | 4,468 | 50.21 | 121.31 |
| Ordered hypergraph | 1,081 | 8,331 | 4,308 | 42.98 | 112.45 |
| Dense tensor | 986 | 8,236 | 4,227 | 54.32 | 115.20 |
| Binary IDs | 320 | 7,570 | 4,189 | 56.40 | 110.14 |

Bytes are totals for six separately framed files, each compressed independently with gzip level 9. Times sum six medians of 128-call batch averages. The logic shrank by 67.1% with IDs, while gzip totals shrank by only 1.55%. The 7,250 shared bytes outside the logic dominate these small examples. Keep a named, inspectable source. Consider a binary cache only when a larger workload justifies it.

All 42 programs decoded losslessly for this version and re-encoded byte-for-byte. All 7,826 valid runs matched the independent handwritten JS outputs, including empty effects, and 966 invalid runs matched error messages. Both the original and bound evaluators rejected 36 malformed programs. Unknown versions and truncation were rejected in 42 cases each. A changed byte changed the computed digest in 42 cases. A hash alone cannot identify a publisher or recover damaged content. Future versions require explicit migration, trusted provenance, preserved original bytes and replay of the same behavioral tests.

## Why the gap closed

The [original Rust kernel](../../benchmark-lab/meta/kernel.rs) decomposes each row number using remainder and quotient operations. The [Blood fixture](../../benchmark-lab/meta/original/blood/main.blood) uses nested loops. The [new Rust control](native/matched.rs) switches traversal while sharing scoring and I/O. No conclusion about compiler internals is needed. Changing traversal alone in Rust cut the AMD sustained median from 3.049 to 0.611 ms. Compiler optimization of the loops and the checksum recurrence can both matter. The experiment does not count hardware instructions.

| Implementation | AMD zero work ms | AMD one pass ms | AMD sustained ms | Intel sustained ms |
|---|---:|---:|---:|---:|
| Blood 0.0.28 | 0.640 | 1.274 | 0.658 | 0.552 |
| Rust 1.100.1 nested | 0.747 | 1.332 | 0.611 | 0.524 |
| Rust 1.100.1 mixed radix | 0.730 | 3.798 | 3.049 | 2.361 |
| C17 with Clang 18 | 0.565 | 1.233 | 0.668 | 0.575 |
| C17 with GCC 13 | 0.574 | 1.210 | 0.625 | 0.800 |

The old fixed executables took 1.226 and 3.788 ms on AMD and 0.920 and 2.816 ms on Intel, Blood then Rust. The new drivers read a count and seed at runtime. Each pass consumes 168,000 synthetic rows plus 35 extra checksum updates. The Python reference fixes the seed-7 result at 261877425. Additional seeds, counts and a 24-pass chain guard against returning one constant. This is a specific checksum workload. It does not test full website generation, compiler speed or every possible decision problem.

We measured 31 shuffled trials after three warmups. Zero work still includes the executable, pipes and result. Sustained time uses the median of paired differences between 24 passes and zero passes divided by 24. Subprocess wall time remains an estimate of computation. Compiler invocation times are recorded separately, with unequal cache states. AMD and Intel runs use distinct hosted machines.

For the actual Blood desk compiler, the AMD median was 0.632 ms empty, 0.641 ms for a 17-byte input and 324-byte dummy output, and 0.631 ms for the real table. The paired differences straddled zero over the middle half of trials. We cannot resolve a separate arithmetic cost at this scale. The browser never launches the Blood compiler per visitor.

### Browser and machine

| Host | Synthetic JS ms | Synthetic Rust/Wasm ms | Direct desk µs | Table desk µs |
|---|---:|---:|---:|---:|
| Node 22 | 3.649 | 0.706 | 1.200 | 0.443 |
| Chrome 158 | 3.504 | 0.746 | 0.733 | 0.405 |

Same in-process code in both hosts, on a separate AMD 7763 worker. Both desk paths are JS and return identical full records for all 324 fresh offers. The lookup uses the reference-generated table whose values the native provider must reproduce. The 31 trials each contain 24 synthetic passes or 10,368 desk evaluations. The separate Wasm kernel uses matched Rust. Chrome time excludes DOM, paint and human response. There was no Blood/Wasm, Rattle, AI-planner or custom browser timing. [Blood's compiler documentation](https://github.com/anomalyco/blood) describes native and WebAssembly targets. The project remains experimental.

In the [same-commit full-site run](results/site-control.json), the AH/1 lazy and Rust lazy controls took 70.97 and 5.55 ms to build. Median first paints were 108 and 104 ms. The four grouping variants took 70.96–71.75 ms to build with 108–112 ms paint. Those results include generation or browser work and use another runner. The standalone lab also retains the historical round 1 medians for comparison.

## Reproduce

Run in this directory from a checkout of the community-likeness-gen2 branch. No live site, personal data or model credentials are needed.

```sh
node trace.cjs
node skills.cjs
node rejection.cjs
node catalog.cjs sample-packets
node report.cjs Generation-2-Round-2.html
```

The catalog command requires a new output directory. Read index.json before opening a packet. statements.json holds the original AH/1 programs with counts, and offer-desk.json holds the independent desk records. The offline HTML includes the actual evaluator and the stored trial summaries. It does not retime the benchmarks on your device.

Native and browser measurements require the compilers and browser harness in the [workflow](../../../.github/workflows/likeness-gen2-round2.yml). With those dependencies installed and Chrome available, run the following.

```sh
python3 native/trial.py
node browser.cjs
node ui-test.cjs Generation-2-Round-2.html
```

The checks are deterministic. Timing depends on host hardware and load. New runs print structured observations without overwriting archived results.
