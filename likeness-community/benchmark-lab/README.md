# Generation 1 — nine website builds and Meta’s decision benchmark

**[Open the current results and reproduction instructions](META.md)** · [Website CSV](results/sites-03.csv) · [Kernel receipts](results/meta-v1.json) · [Original Meta package](meta/original/)

Run 03 adds **Rust + lazy** and **Meta Blood + AH/1** to the seven original variants. All nine passed Chromium checks. The two new generators reproduced their corresponding browser outputs byte for byte. The separate kernel comparison ran Meta’s Blood implementation and an independent Rust control against the supplied Python checksum. Rattle is registered and unproved.

The current full run needs Blood 0.0.28. Use [the new instructions](META.md#reproduce-from-this-directory). The following seven-site analysis and commands describe [Run 01 at its original revision](https://github.com/pjrny/authentichuman/tree/b649f0807b385bf9cf71a3f572f9d35182210d16/likeness-community/benchmark-lab).

---

# Likeness — Seven ways to ship Generation 1

**Keep AH/1 as the source of the rules. Compile a split site for visits and a single file for offline use.** Changing delivery saved much more initial traffic than changing the implementation language. A handwritten evaluator was fastest in the measured loop. The case for a skill language is being able to change a rule in one place and verify every resulting decision.

[Measured commit](https://github.com/pjrny/authentichuman/commit/b649f0807b385bf9cf71a3f572f9d35182210d16) · [Successful Chromium run](https://github.com/pjrny/authentichuman/actions/runs/52885968701) · [Raw trials, checksums and versions](results/run-01.json) · [Generation 1 control](https://github.com/pjrny/authentichuman/tree/917b5c6624887934c878c769c413a74eef03bc0b/likeness-community/generation-1)

## Which build was Muse?

There are three different pieces of software in the lineage.

| Project | Implementation | Comparable output |
| --- | --- | --- |
| [Original website](../../Cargo.toml) | Rust static generator | Broader Authentic Human site |
| [Muse's community compiler](https://github.com/pjrny/authentichuman/blob/440da1f1c01dab4ef1f58f49efe56f51cd634ea4/likeness-community/compiler/compiler.py) | Python | 356 packets, 1,068 projections. See the [previous reconstruction](../generation-1/receipts/comparison.json) |
| [Generation 1](../generation-1/build.mjs) | Node/JavaScript, typed AH/1 definitions, browser interpreter | Complete likeness site, the control below |

The first two answer different questions from this trial. The new Rust row is a separate static generator for the Generation 1 site. Blood influenced the design. No Blood compiler, Qwen model, browser fork or live user accounts were involved.

## Run 01

21 measured rounds per variant after warmup. Medians in milliseconds. Decimal kB are actual gzip-9 response bodies, excluding HTTP headers. Full means a visit that also opens the catalog. Disk counts all necessary uncompressed files.

| Variant | Build ms | Initial kB | Full kB | Disk kB | Home ready ms | Paint ms | First catalog ms | Reopen ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| gen1 · AH/1 control | 65.81 | 292.7 | 292.7 | 709.2 | 56.5 | 112 | 7.1 | 11.6 |
| plain · handwritten JavaScript | 38.05 | 291.8 | 291.8 | 706.4 | 56.9 | 112 | 7.4 | 11.3 |
| rust · optimized native builder | 7.56 | 291.8 | 291.8 | 706.4 | 56.2 | 112 | 7.7 | 10.4 |
| lazy · conventional split | 36.69 | 146.0 | 293.9 | 708.4 | 51.3 | 104 | 15.6 | 8.8 |
| svg · skill map and media | 80.61 | 298.1 | 298.1 | 454.0 | 53.7 | 112 | 22.8 | 12.0 |
| index · decision table and archive | 80.22 | 295.4 | 295.4 | 447.0 | 53.9 | 108 | 23.0 | 9.6 |
| split · AH/1 on demand | 67.53 | 146.7 | 294.6 | 711.2 | 50.8 | 104 | 16.1 | 8.8 |

### Reading the differences

- **Publishing.** Rust generated the same bytes as plain JS in about one fifth of the time. The executable took 1,040 ms to compile separately. It embeds the fixture at compile time. A fresh Node process loads the fixture on each invocation. Both skip the full AH/1 compilation. A native rewrite of that compiler would need its own parity benchmark.
- **Visiting.** The two identical pages have the same median paint, with small differences on other clocks. The middle halves of their home timings were 55.3–58.6 and 53.3–58.8 ms. Treat differences of that order as noise. On this runner the AH/1 split version and the conventional split version painted at 104 ms each. The lazy version represents deferred delivery only. We did not install WordPress, PHP, a database or plugins.
- **Catalog trade-off.** AH/1 split saves 145,959 bytes on a home-only visit (49.9%). On first opening the Observatory, it fetches 147,909 bytes. Median time to render that route rose from 7.1 to 16.1 ms on loopback. A real request also pays network costs. With one fresh visit and a share p opening the catalog, expected bytes are 146,703 + 147,909p. The split wins on payload below 98.68% readership. This is a traffic model, with no cache hits or request overhead.
- **Portable files.** Both hybrids defer decompression, while still delivering the entire catalog upfront. The SVG hybrid shrinks the file by 36.0% on disk. The table variant saves 37.0%. Both cost slightly more after HTTP gzip and spend longer opening the catalog. They need a modern browser with DecompressionStream and Web Crypto. Use the original as the compatibility fallback.
- **Next byte to examine.** The original 111,890-byte WebP logo remains embedded throughout. Try a separate cached version and smaller display sizes before inventing another representation. Keep the original asset for lossless recovery.

## Two experimental directions

### A visible package with a tiny directory

[illustrated.cjs](illustrated.cjs) puts the skill programs, a compact directory, a picture, a short synthesized click and a compressed research archive inside inline SVG. A trusted HTML host supplies navigation, accessibility, form controls, local downloads and a bounded interpreter. The map and optional cue are interactive. Open the home page, type **voice** and then **account voice**. Inspect the directory or click a spoke. The additional map is extra work unique to this variant.

This takes inspiration from [Qwen-SVG](https://github.com/QwenLM/Qwen-SVG) and [Adrien Cros's .ava notation](https://avalon-network.com/en/research/ava-symbolic-notation-agent-memory). It uses an original AH header, without promising compatibility with either format. [An SVG used as an image has execution restrictions](https://developer.mozilla.org/en-US/docs/Web/SVG/Guides/SVG_as_an_image). An ordinary document can supply the runtime and preserve standard browser controls.

The optional directory.txt is also available independently of the page. It adds **760 bytes** if retrieved, or 426 bytes gzipped. It fits the community, profile, zero external effects, eight routes, terms and evidence references. JSON holding the same header and rows costs 952 bytes or 460 gzipped. Rows alone cost 428 bytes gzipped. The gain in compressed bytes is small. Model cost, token counts, comprehension and training efficiency remain unmeasured.

[Routing](routing.cjs) uses a binary skill-by-term incidence matrix. Each distinct matching term gives every connected skill 1 divided by the number of skills sharing that term. Return tied maxima together and abstain on zero. This is one weighted vote over a graph. No trained beliefs or probabilities are involved.

| Exact expected answer | Flat votes | Shared votes |
| --- | ---: | ---: |
| Single intended skill | 11/18 | 15/18 |
| Correct full set of ambiguous skills | 4/6 | 4/6 |
| Correctly abstained | 2/4 | 2/4 |
| All hand-labeled cases | 17/28 | 21/28 |

Five cases improved and one regressed. **Search hotel** still suggests the Observatory. These [28 probes](routing-test.cjs) were written with the graph visible, using supplied tags rather than raw-language understanding. Keep routing advisory. Test a blinded set from a second community before relying on it.

### A compiler that does finite work once

[table.cjs](table.cjs) converts five finite choices into an integer by multiplying the running index by each field's number of options and adding that field's selected index. The 324 entries each hold one byte of reason flags. Decoding recovers every blocking reason in order. The application still constructs the exact fee and current request and rechecks any human response. A table never stores permission to act. This is a fixed-profile experiment, limited to eight flags, with drift checks.

| Evaluator | Median µs per full evaluation |
| --- | ---: |
| AH/1 interpreter | 0.710 |
| Generated table | 0.279 |
| Handwritten JavaScript | 0.176 |

[compute.cjs](compute.cjs) checks 1,620 scenarios against two alternatives, 3,240 exact receipt comparisons. Then it times the 324 initial cases plus current and stale accept/decline on each of four eligible offers. Each engine gets three warmup rounds, then 15 rotated rounds of 27,200 evaluations in Node. Input validation, request construction, reason evaluation and a checksum are included. Code generation and browser display are excluded. The table implementation also changes object construction, so the whole evaluator is the unit of comparison. The absolute saving per user decision is well below one microsecond here. Benchmark large batches before introducing operational complexity.

### What actually requires a skill language?

[plain-test.cjs](plain-test.cjs) compares the handwritten tools with the interpreter on 1,118 tool receipts, 138 invalid tool inputs, 324 offers, 648 decisions and 3,564 edits. The sample desk always gives 320 blocked and four reviewable offers. The conventional site retains the original definitions for inspection and export. Its calculations use handwritten branches.

One deliberate edit reverses the operands of the fee difference. AH/1 changes +$150 to −$150. Handwritten code still returns +$150. That is evidence the program controls the outcome. It also shows why any editable program needs a review process and tests against independently approved values. The test never alters the fixture.

## What the measurements cover

- Same original TSV, six public service packets, five paper digests, image, stylesheet, application and visible reference material. Each reconstructed payload is compared with the control, including **all 7,350 cells**. The pinned control hash is checked. First and last artifact hashes must match, and Rust and JS must be byte-identical. Each renderer preserves the public records, without assessing the truth of their contents.
- [run.cjs](run.cjs) measures process launch through writing the website files, on a warm filesystem. Every AH/1 path runs the pinned build including its projections, hashes and original HTML construction. Hybrid paths then repackage that result. Standalone manifest exports, compression for HTTP and the build of the Rust executable are outside those timers. The optional directory is written inside the SVG build timer. This is a comparison of these implementations, with differing work.
- [browser.cjs](browser.cjs) checks the five self-contained sites offline. For the two split sites it checks the HTTP request list and tests a deliberately mismatched response. All seven exercise six services, edits, expiry, local file hashing, catalog navigation and downloads, including 13 routes at five widths. The SVG links, ambiguity and user-triggered audio get extra checks.
- Fresh Chrome contexts on 127.0.0.1, viewport 1360 × 900, no-store gzip, sequential navigation, one warmup and 21 balanced trials per variant. Readiness is measured after the first home route mutation. Paint is browser first contentful paint. Catalog timers run from hash change initiation to DOM route completion, with the first ten rows checked. Reopen follows a trip home, without a pause to settle rendering. Clocks overlap. No network throttling, HTTP service load, model latency, server persistence or real rights processing is simulated.
- One hosted Linux runner with Node 22.24.0, Rust 1.100.1 and Chrome 159.0.8154.58. Single-machine measurements are descriptive. Repeat across mobile devices, slow connections and independent machines before choosing performance thresholds.

## Reproduce

From this directory in a full checkout of the lab branch, with Node 22+, Rust and Chrome installed, use a separate temporary directory for the browser driver.

```sh
QA="$(mktemp -d)"
npm install --prefix "$QA" --ignore-scripts --no-audit --no-fund playwright-core@1.55.1
rustc --edition=2021 --test rust.rs -o "$QA/check-rust"
"$QA/check-rust"
AH_RESULTS="$QA/trial.json" NODE_PATH="$QA/node_modules" AH_CHROME="$(command -v google-chrome)" node run.cjs
```

Use a new results filename for each run. For a data and parity check using Node alone, run `node run.cjs ../generation-1 --local-check`. This skips Rust and Chrome and does one local round. To keep the generated sites for inspection use the following commands.

```sh
OUT="$(mktemp -d)"
for mode in gen1 plain lazy svg index split
do
  node generate.cjs "$mode" ../generation-1 "$OUT/$mode"
done
rustc --edition=2021 -O rust.rs -o "$QA/site-rust"
"$QA/site-rust" ../generation-1 "$OUT/rust"
python3 -m http.server 8080 --bind 127.0.0.1 --directory "$OUT"
```

Open e.g. http://127.0.0.1:8080/svg/ or http://127.0.0.1:8080/split/. The simple preview server is separate from the timed gzip server. Offline use works by opening index.html directly for all except lazy and split. This lab targets a fixed source revision. The adapters deliberately stop on unexpected source changes.

## Roadmap with exit tests

1. **Gen 1, now.** Preserve the original as the reference. Retain both the online and single-file delivery options in this lab. The “folder name” is an index of claims about a package. A client can choose a candidate from that index without executing it. A digest can detect a catalog mismatch relative to a trusted page. Replacing both the page and the archive defeats that check. Preserve originals, versioned interpreters and test receipts.
2. **Gen 2, server command.** Add a separate authenticated command adapter. Bind decisions to exact actor, asset, purpose, terms, policy version, revision and expiry. Deny missing, changed, replayed and revoked decisions on the server. Keep the simulation offline. A hint, score, identity label or model vote never confers authority. Test with a non-production ledger and prove no command escapes a rejected review.
3. **Gen 3, modular platform.** Start with assets, permissions, contracts and an audit log. Use one versioned interface for a legacy or Odoo adapter and a self-hosted adapter. Keep private identity out of public discovery metadata. Demonstrate the same skill in a second community with a different policy, export and reimport its assets, and compare receipts without changing the UI renderer.
4. **Gen 4, optional host.** Evaluate an owned storage service, native worker or Chromium shell only after measuring a bottleneck. Keep the standard browser as a reference client, exercise offline recovery and require replay parity. Compare CPU, memory, energy, operator time and update burden. Continue with a custom host only if measured advantages cover its maintenance cost.
