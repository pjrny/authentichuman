# Generation 2 · What should a skill promise?

**Keep AH/1 for the first round. Give callers an outcome they can request and verify.** In the likeness desk, the skill is to explain what blocks an offer or whether the person may review it. Blood computes the reasons, Rust generates the site and a browser loads the research on demand. A human makes the final simulated choice. No AI model runs in this system.

[Starting hypotheses](DESIGN.md) · [Four definitions](definitions.json) · [Exact run](https://github.com/pjrny/authentichuman/actions/runs/52901929936) · [Raw samples and contracts](results/round-01.json) · [CSV](results/round-01.csv) · [What to test next](HOSTS.md)

[Benchmark 4](round-4/) adds business intake, a Python reader, two synthetic site adapters, Blood syntax inspection, reversible updates and a measured AH/1 runtime change. [Pilot handoff](round-4/PILOT.md)

## The result that changes the design

Swapping the decision provider from native Blood to the JavaScript reference changed two exposed contracts in the tool-based definition. With the outcome-based definition it changed zero. Both emitted the same website. In the tool version the name changes from blood to reference and a downstream skill lists that provider by name. If we give the two providers one stable public alias we have effectively adopted the outcome design at that boundary.

| Definition tested | Skills | Public links | Compact contract bytes | Resolve µs | Changed contracts | Steps repeated |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Outcome | 4 | 4 | 787 | 12.07 | 0 | 5 of 7 |
| Tool | 5 | 6 | 905 | 13.46 | 2 | 5 of 7 |
| Whole build | 1 | 0 | 172 | 6.41 | 0 | 7 of 7 |
| Operation | 7 | 8 | 1,236 | 15.83 | 0 | 5 of 7 |

Links count distinct input types exposed across groups. Contract bytes count compact JSON for the generated public interfaces, excluding implementation code. Grouping steps hides internal relationships. It does not make the underlying work disappear. The planner reads JSON, validates dependencies and constructs the public interfaces. These resolve figures are warmed medians, 21 batches of 1,000 resolutions after three warmups, with all four styles present in each batch. The per-build cold planner cost is larger, about 1.14 ms for the outcome version.

The substitution actually reran the changed group and all later groups with the same immutable inputs and an in-process cache of earlier values. A single bundle has no reusable prefix in that model. Reuse at a finer granularity or caching inside a provider could change this outcome. This test counts interfaces and repeated operations. It does not estimate developer labor or semantic compatibility from name changes.

## What each word means here

| Term | Example | What can change independently |
| --- | --- | --- |
| Skill contract | Evaluate a draft and return blocking reasons | Implementation language, if the result, failures and permissions stay the same |
| Capability | Evaluate finite limits, render HTML or read the research catalog | Which host offers the capability |
| Provider | Blood executable, Rust renderer, JavaScript reference | Binary or tool version with parity checks |
| Policy | Lazy loading, eligibility limits, mandatory human review | Only within the versions and tests the host accepts |
| Grant | Authority for a specified operation | No external grants exist in this round |
| Role | Creator, reviewer, maintainer | Which skills a person can request, independently of implementation |

The seven primitives are read, lower, decide, confirm, bind, render and delivery check. The four outcome groups compile the community, check the finite policy, render the site and verify the delivery plan. In this experiment the build-time interface for the decision group returns a checked desk runtime. Its visitor-facing interface returns a fee, reasons and review state. Deciding whether to license the asset remains outside the program.

## Same-run measurements

| Variant | Build ms [middle half] | Initial gzip kB | Paint ms | First catalog ms | Filter ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| Gen 1 AH/1 split | 93.98 [90.60–94.78] | 146.7 | 140 | 20.0 | 0.4 |
| Gen 1 Rust lazy | 8.90 [8.48–9.27] | 146.0 | 144 | 20.5 | 0.4 |
| Gen 2 outcome | 94.23 [91.36–95.56] | 146.7 | 144 | 19.2 | 0.4 |
| Gen 2 tool | 95.98 [93.66–96.48] | 146.7 | 140 | 21.4 | 0.4 |
| Gen 2 whole build | 93.28 [91.16–96.66] | 146.7 | 140 | 21.0 | 0.4 |
| Gen 2 operation | 94.42 [92.26–96.26] | 146.7 | 144 | 19.3 | 0.4 |

This was one Linux runner with an AMD EPYC 7763, Node 22.23.5, Blood 0.0.28, Rust 1.100.1 and Chrome 158.0.8127.88. Build time is wall time to launch the generator and write the site, with a warm filesystem, including the child processes used by Generation 2. The new path also confirms decisions against the reference and verifies output digests. The AH/1 split control previously constructs the original HTML and projection hashes before repackaging. Rust lazy uses handwritten logic and a pinned catalog digest. The workloads differ. Re-running both unchanged controls here avoids comparing earlier hosts.

There were 21 rotated trials per variant after warmup. Brackets give the sixth and sixteenth sorted observations. Browser measurements used fresh contexts, no-store gzip over loopback, and the same Generation 1 driver. Paint means first contentful paint. Catalog time ends at the first ten rows being rendered. Filter measures synchronous processing of W160. The four Gen 2 websites were byte-identical. The few milliseconds between their paint results are measurement noise. The overlapping build intervals do not justify a speed ranking either.

## Cost of relationships and conversions

- At 1,000 sequential builds the measured median implies roughly 94 seconds for outcome, 94 seconds for AH/1 split and 9 seconds for Rust lazy. This is a throughput illustration. Compiler installation, queues, cloud charges, human labor and a future model are excluded.
- In this one CI setup, compiling Blood took 2.97 s, the Rust Gen 2 renderer 6.05 s and the Gen 1 Rust control 9.60 s. Preparation order and tool caches differ. Do not use these single samples as language comparisons.
- The real translations persist across all four definitions. [The bridge](decision/bridge.cjs) maps the five AH/1 fields and fee bases to 17 bytes. [Blood](decision/main.blood) produces 324 one-byte masks. The host maps bits back to ordered reasons, then sends trusted model data and desk code to Rust in a 629,432-byte JSON request. This is local process traffic, separate from the visitor’s 146,743-byte compressed initial download. The catalog adds 147,909 bytes on first use.
- In the outcome build the median Blood step took 4.60 ms including launch and conversion. The independent check took 3.05 ms. Rust rendering with transfer took 15.37 ms. These timers do not isolate serialization from computation. The next cost experiment should hold the work fixed and compare one-shot and persistent workers. Only consider binary interchange if profiling still identifies copying or serialization as material.

## Correctness and scope

- [Native tests](decision/test.cjs) compare 324 offers each for three policies, giving 972 mask comparisons. Four current combinations can reach review. Allowing another media choice in a test raises that to eight. Resolving the unknown payment base in a different test raises it to six. No counterfactual is installed. Five malformed streams fail. Eight invalid plans and a changed output mask fail too.
- The control artifact hashes match Gen 1 [Run 03](../benchmark-lab/results/run-03.json). Each output pair was checked for stability in every build. The split catalog is identical across the six sites. Before specialization, Rust rendered the same two files as Gen 1 AH/1 split. The resulting browser tests exercised six tools, 13 routes, five widths, mismatch rejection, local downloads and invalidation of an earlier simulated decision.
- No model decides requests. At build time Blood computes the finite eligibility rules, including unknown payment bases. At visit time JavaScript performs lookup, constructs the exact terms and fee, and compares the current human decision with the current draft. The browser never receives a Blood executable or a power to act externally. No model cost, browser sandbox guarantee, identity proof or production authorization is measured here.
- AH/1 remains the domain language. The new boundary manifest is a lab configuration. Its labels document expected effects and the planner restricts the allowed steps. The build runs trusted local tools. It is not an isolation mechanism for untrusted code. The Rust program consumes trusted desk code from this repository. Do not pass arbitrary uploaded JavaScript into it.

## Reproduce

Use a full checkout on Linux with Node 22, Python 3, Rust, Chrome and Blood 0.0.28, as in the [read-only workflow](../../.github/workflows/likeness-gen2.yml). Run from this directory.

```sh
TMP="$(mktemp -d)"
git worktree add --detach "$TMP/holdovers" 9528ffbb750cc40d13ec9deb2566b490a74b9343
export AH_CONTROL_ROOT="$TMP/holdovers/likeness-community/generation-1"
export BLOOD_TOOLCHAIN=local BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1
python3 toolchains.py "$TMP"
export AH_DECIDE="$TMP/decide" AH_RUST_G1="$TMP/site-g1"
node decision/test.cjs "$AH_DECIDE"
cargo test --locked
node build.cjs outcome "$TMP/site"
npm install --prefix "$TMP/qa" --ignore-scripts --no-audit --no-fund playwright-core@1.55.1
export NODE_PATH="$TMP/qa/node_modules" AH_CHROME="$(command -v google-chrome)"
AH_COMPILE="$(cat "$TMP/compile.json")" AH_RECEIPT="$TMP/trial.json" node trial.cjs
python3 -m http.server 8080 --bind 127.0.0.1 --directory "$TMP/site"
```

Open http://127.0.0.1:8080/. The other profile keys are tool, bundle and operation. Use a new output directory for each build. No external server or custom browser is required. The local preview server is necessary for the separate catalog.
