# Generation 1 — Meta integration

The [original Meta package](meta/original/) remains a separate, byte-preserved import. We kept its decision test and built two additional website variants. The decision programs and whole websites have different clocks.

## Website runs

| Run | Scope | Visits | Receipt |
| --- | --- | ---: | --- |
| [01](https://github.com/pjrny/authentichuman/actions/runs/52885968701) | Original seven sites | 147 | [Raw trials](results/run-01.json) |
| [02](https://github.com/pjrny/authentichuman/actions/runs/52896546075) | Eight sites including the new Rust + lazy version | 168 | [Raw trials](results/run-02.json) |
| [03](https://github.com/pjrny/authentichuman/actions/runs/52896971835) | Nine sites including Meta Blood + AH/1 | 189 | [Raw trials](results/run-03.json) · [CSV](results/sites-03.csv) |

Meta’s supplied seven-site comparison reuses Run 01. It adds no independent browser observations. Retain its historical offline column only as supplied evidence. Full offline requires opening the complete catalog from a standalone file with network disabled. Each split variant needs a server for the catalog.

## Run 03 | Nine websites on the same runner

| Site | Build ms | Initial kB | Full kB | Paint ms | First catalog ms | Filter ms | Offline |
|---|---:|---:|---:|---:|---:|---:|:---:|
| AH/1 original | 58.49 [57.14–59.91] | 292.7 | 292.7 | 112 [108–116] | 7.3 | 0.4 | Yes |
| Plain JavaScript | 34.91 [34.53–35.55] | 291.8 | 291.8 | 112 [108–116] | 7.7 | 0.4 | Yes |
| Rust generator | 6.97 [6.73–7.17] | 291.8 | 291.8 | 108 [104–116] | 7.2 | 0.4 | Yes |
| Lazy JavaScript | 33.54 [32.99–34.69] | 146.0 | 293.9 | 108 [100–112] | 15.8 | 0.4 | No |
| SVG skill map | 72.81 [71.47–74.33] | 298.1 | 298.1 | 112 [108–116] | 22.5 | 0.4 | Yes |
| Table + archive | 73.16 [72.00–73.95] | 295.4 | 295.4 | 104 [92–104] | 21.5 | 0.4 | Yes |
| AH/1 split | 62.19 [60.74–63.17] | 146.7 | 294.6 | 104 [100–108] | 15.5 | 0.3 | No |
| Rust + lazy | 6.12 [6.00–6.25] | 146.0 | 293.9 | 108 [100–112] | 16.3 | 0.5 | No |
| Meta Blood + AH/1 | 64.07 [62.50–65.38] | 292.7 | 292.7 | 112 [108–112] | 7.5 | 0.4 | Yes |

Build and paint show the median and the middle half of 21 trials in brackets, in milliseconds. The interval is the sixth through sixteenth sorted observations. Sizes use decimal kB of gzip body bytes with or without the external catalog. The catalog clock measures a completed route in the DOM. Filter measures a synchronous W160 input event and redraw after reopening the Observatory. The test server uses no-store. No persistent-cache or remote-network latency is simulated. Compare within a run. Runner and timing variation make it unsafe to rank identical browser payloads by a few milliseconds.

- **Rust + lazy** is the missing combination Meta suggested. It writes both the HTML and the external catalog in native Rust. Both files must match the existing lazy JavaScript output byte for byte. The frozen Rust benchmark embeds the catalog digest from Run 01. JavaScript computes it during generation. The harness and browser independently check the actual catalog digest.
- **Meta Blood + AH/1** is our integration of Meta’s predicate into the existing compiler. A local [adapter](meta/verify.cjs) encodes section, status, stance, confidence, importance, mission fit and column count for all 350 parsed records. The [Blood entry point](meta/gate.blood) applies the imported row_valid definition to each seven-byte row. Publication requires a successful exit and exact receipt. CI tests a valid stream, a short stream and seven malformed final fields. The browser must get the same bytes as AH/1. The validator checks a projection of the corpus. It introduces neither a new renderer nor a promise to validate all field semantics.
- **Compilation is separate.** The one-time Rust compiler invocation took 856.82 ms, and compiling the Blood site validator took 2,129.91 ms. Build times include process launch, the additional validator invocation where applicable, and writing output. Five original single-file variants and Blood + AH/1 run entirely offline. All three split variants reject a mismatched response.

## Decision programs | 168,000 synthetic combinations

[Meta v1 input](meta/original/benchmark/vectors.json) · [Primary CI](https://github.com/pjrny/authentichuman/actions/runs/52896702562) · [Repeat CI](https://github.com/pjrny/authentichuman/actions/runs/52896971839) · [Receipts](results/meta-v1.json)

| Program | Median ms, first job | Median ms, repeat job | Result |
| --- | ---: | ---: | --- |
| Meta Python reference | 49.726 | 89.058 | 261877425 |
| Independent Rust control | 3.230 | 4.521 | 261877425 |
| Meta Blood 0.0.28 | 0.946 | 1.373 | 261877425 |
| Meta Rattle | — | — | Unproved, no timed run |

Each cell uses 21 separate process launches after a warmup. Time includes startup, printing, output capture and exit. The harness rejects a wrong checksum or nonzero exit. The same checksum is necessary and insufficient to establish program equivalence. The Rust control decodes indices using division and modulo and checks fixed cases. Blood uses nested loops. This experiment does not isolate an intrinsic language advantage. Its timings cannot be substituted for website build or paint times.

Meta reported **113.2 ms** as the best of five internal Python calls with the repository absent. Repeating that internal timer in the primary comparison job gave **38.50 ms**. Both are excluded from the process-median table. The fresh job first ran a separate preflight without Blood to establish the reference and isolate whole-site generation. The [original Rust site](../../Cargo.toml) rebuilt 76 pages, 22 themes and 29 logo assets in an isolated temporary checkout. Its 289 output files matched on the second pass. The primary preflight measured a cold Cargo build of 2,585.64 ms, warm Cargo run of 69.94 ms and one direct invocation of 52.99 ms. This is the broader site, separate from Generation 1.

The v1 checksum also mixes four tag combinations, 28 sort keys and constants 5, 6 and 18. Keep these constants fixed even though the likeness site exposes six services. Changing the benchmark definition requires a new version. The supplied property test compares fixed dates and samples a bounded value. Four Blood tests passed. To build against 0.0.28 the harness changes two local variable declarations from “let mut” to “let” in a temporary copy. The imported source, checksum and vectors stay intact. Kernel compilation for the primary comparison job was 357.79 ms for Blood and 92.90 ms for Rust, following the preflight. The repeat is recorded separately.

### Gaps uncovered by replay

- **Real data.** All 350 Generation 1 rows have the expected 21 fields and pass the Blood predicate. Meta's additional dataset vocabulary only allows “no”, “unknown” and strings beginning “yes”. It flagged 242 rows, including descriptive values such as “none named”. Strict validation is recorded as failed. Keep free text intact for any future mapping. The broader 658-row TSV has 447 flagged rows, including 14 confidence capitalization issues on rows already flagged for datasets.
- **Thoughts.** All 81 files had the required front matter under Meta's check. Meta classified 11 as thoughts only, 35 as tools only and 35 as both. Its fixture assigns both filters when both tags occur. The [original generator](../../src/main.rs) gives the exact tool tag priority and handles resources separately. Do not treat the fixture as proof of full legacy tag parity.
- **Rattle.** The package contains source and contract scaffolding. [sort_key](meta/original/rattle/src/main.rt) requires importance ≤ 5 but the exhaustive test calls it with 6. No proof-enabled Rattle toolchain ran here. Resolve the domain explicitly, verify obligations, and check the actual computed line and process exit before recording a timing. The second printed line contains the expected constant even when the result differs.
- **Provenance.** All 20 files from the supplied archive are under meta/original. Archive SHA-256 is 71a37d5c3388e884cfd02d9c2a3b13cd4fdd2c6eaee4bb1945a475958c7bc498. Original instructions and workflow remain inactive as evidence. Active workflows have read-only repository permissions, run only on this benchmark branch and never deploy.

## Reproduce from this directory

Use a complete checkout of the measured revision on Linux with Chrome, Node 22, Rust, Cargo, Python 3.12 and Blood 0.0.28. See [website workflow](../../.github/workflows/likeness-benchmark-lab.yml) and [decision workflow](../../.github/workflows/likeness-decision-kernels.yml) for the pinned Blood installer and environment. The independent kernel harness writes its legacy build only inside a newly created temporary directory.

```sh
QA="$(mktemp -d)"
export BLOOD_TOOLCHAIN=local BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1
python3 meta/build-gate.py "$QA/row-check"
export AH_BLOOD_GATE="$QA/row-check"
node generate.cjs blood ../generation-1 "$QA/blood-site"
rustc --edition=2021 -O rust.rs -o "$QA/site-rust"
"$QA/site-rust" ../generation-1 "$QA/rust-lazy" --lazy
AH_BLOOD=1 python3 meta/compare.py --legacy
npm install --prefix "$QA" --ignore-scripts --no-audit --no-fund playwright-core@1.55.1
AH_RESULTS="$QA/receipt.json" NODE_PATH="$QA/node_modules" AH_CHROME="$(command -v google-chrome)" node run.cjs
```

Open the offline page from the new output directory. The generated Blood page has no runtime compiler dependency. For a 21-trial run, use the driver and browser environment shown above. The Node-only check skips the two Rust builders, Blood and Chromium. Keep the full-site and kernel receipts separate.
