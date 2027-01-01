# Authentic Human · Generation 1

[Open the single-file download](https://github.com/pjrny/authentichuman/raw/refs/heads/community-likeness-gen2/likeness-community/generation-1/index.html) and save it as `index.html`. Open that file in a recent Chromium browser. It works offline. GitHub's source viewer displays the HTML code.

This branch starts from [Muse's community snapshot](https://github.com/pjrny/authentichuman/tree/440da1f1c01dab4ef1f58f49efe56f51cd634ea4/likeness-community). The new files are isolated from the original Rust site, Python compiler, 356 packets and research data. Nothing in Generation 1 writes to the original ledger, publishes a website, sends a message, issues a license or accepts money.

## Generation 2 integration

On this branch the shared AH/1 runtime can prepare a validated program for repeated use. Tool counts follow the compiled modules. [Benchmark 4](../generation-2/round-4/) compares the original interpreter with the prepared evaluator and tests updates on two synthetic catalogs. The [pre-update snapshot](https://github.com/pjrny/authentichuman/tree/9528ffbb750cc40d13ec9deb2566b490a74b9343/likeness-community/generation-1) remains reproducible. Trial imports and the seventh test tool stay outside the six public modules.

## Try the site

| Route | What to do |
| --- | --- |
| `#home` | Choose a tool or follow one of the research questions. |
| `#tools` | Check an identity claim, plan a response, compare creator fees, set an agent's limits, compare a local file fingerprint or explore the D′ pricing hypothesis. Each produces a local result and links to evidence. |
| `#desk` | Review a fictional offer. Accept it locally, change a single term and inspect the revision history. Try a machine edit, compare fee bases, decline or export the full simulation. |
| `#observatory` | Search 350 records, filter by topic and review state, inspect every original field, read linked digests or export a filtered TSV. |
| `#observatory/W160` | Read the licensing caveats and follow W448. A skipped note can document disagreement without overruling the source. |
| `#skills` | Inspect typed steps, rule explanations and dependencies. Download the skill definitions. |
| `#about` | Check publication scope, privacy and provenance. |

The original A/B/D filter includes adjacent topics. All 350 entries remain accessible in the research index. Only a small, explicitly selected set is featured. Five matching Markdown digests are embedded as inert text. The page loads no remote content. Opening an external source link intentionally leaves the page. A file comparison reads at most 25 MiB in the browser using Web Crypto. The fingerprint can be identifying. Downloaded reports remain under the user's control.

## Build and compare

Run these commands from this directory with Node 22 or 24. The build and data checks require no packages, accounts, network or API keys.

```sh
node build.mjs --benchmark
node tests/compiler.mjs
node tests/desk.cjs
```

Equivalently, run `npm test`. The builder writes a standalone `dist/index.html`, an agent index, the full projections, a SHA-256 manifest and the benchmark result. It never writes the legacy benchmark file. The committed standalone page is checked against a new build. When intentionally changing the website, regenerate the page with `node build.mjs`, review it, copy `dist/index.html` to the local `index.html` in this directory, then run the tests. Keep the pinned source immutable for comparisons. The benchmark deliberately stops on corpus drift.

For a separate Python replay of Muse's exact compiler from this directory, run the following.

```sh
python -I -B -X utf8 ../compiler/compiler.py ../packets
```

The optional browser suite uses `playwright-core` and Chrome. Install it in a development copy with `npm install --ignore-scripts --no-save --package-lock=false playwright-core@1.55.1` and run `node tests/browser.cjs` after building. Set `AH_CHROME` to a local Chromium or Edge executable to select a different browser. It checks the actual file offline, navigation, file hashing, download data, form actions, observatory states and narrow screens.

## Measured comparison

| Common check | Muse snapshot | Generation 1 |
| --- | ---: | ---: |
| Observatory rows plus services | 350 + 6 | 350 + 6 |
| Menu, card and detail records | 1,068 | 1,068 |
| Original TSV fields used in reconstructed packet or retained in detail | 13 of 21 | 21 of 21 |
| Nonempty analysis fields carried in the evidence detail | 0 of 320 | 320 of 320 |
| Pending evidence entries carrying a legacy capability label | 145 | 0 |

The baseline SHA-256 is `f47cded957276ddc9d618d7fee0c353f9901ebc571723da4d61c7ab6ddbe762a`. The independent replay reads the 356 prior packet files, rebuilds the 350 evidence packets from TSV, holds the six services constant and checks both manifest hashes. Generation 1 compares its output by source ID, surface, status and each of the 7,350 original cells. Its own hashes differ by design. See [the measured comparison](receipts/comparison.json), [policy fixtures](receipts/first-run.json) and [comparison code](benchmark.mjs).

The 145 older labels are descriptions, not evidence that an external action ran. Similarly, empty effects arrays cannot prove production access control. Generation 1 supplies a website where the old community compiler supplied a manifest. A speed or model-quality comparison would require a different experiment.

## How the language works

[community.ah.json](community.ah.json) defines service programs. A field declares a named input and its type. A step names a result, a closed operation and its dependencies. For example, `["first","share","gross","share"]` computes the first offer using the gross amount and its percentage. A note uses `[expectedBoolean,resultId,explanation]`. A metric exposes an amount in cents. Related service IDs and evidence citations are navigational links, never executable dependencies. The compiler topologically orders steps and rejects cycles, unknown operators, type conflicts, unresolved citations and external effects.

[desk.json](desk.json) is the stricter review profile. Four linked operations prepare terms, calculate compensation, enforce creator limits and record a local decision. Its only machine edit is a revision-bound replacement such as `["replace","ah-demo/1",1,"days","14 days"]`. An edit cannot approve anything. Changing the field dictionary or policy requires updating the trusted profile and tests.

This is a small JSON-based skill language with a trusted JS interpreter. It borrows Blood's explicit dependency idea. It requires no Blood installation. Public inputs are reviewed repository files. Do not feed unreviewed private archives into this public compiler. The full TSV is embedded deliberately, including the analysis field. Filtered spreadsheet downloads prefix formula-like text with an apostrophe and announce the number of altered cells. The original TSV and all JSON evidence fields remain exact. Hashes check consistency only.

## Release boundary

Keep the production workflow, original canvas and outbound integrations separate. The D′ tool tests a local reformulation of the price scenario. The original [canvas](../services/bearer-bond-canvas.html) stays intact, including the non-likeness sections. No identity verification, remote AI calls, registry enrollment or rights enforcement is implemented. Site artwork uses the original [minimalist head](../../assets/logo/logo-minimalist-head.webp). See the repository [license](../../LICENSE).
