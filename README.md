# Authentic Human — authentichuman.co

The public website for **Authentic Human** (Houston, TX — Verify. Protect.
Monetize.), built as a **Rust static-site generator** and deployed with
**GitHub Pages**.

Repo: `pjrny/authentichuman` — the site is generated from `main`.

## How it works

GitHub Pages is static-only, so there is no Rust web server. Instead:

- `src/main.rs` is a dependency-free Rust program (standard library only)
  that contains all site content as editable data/templates and writes a
  complete static site into `dist/`.
- `.github/workflows/pages.yml` runs on every push to `main`: it installs
  Rust, runs `cargo run --release`, and deploys `dist/` with the official
  Pages actions.
- `dist/CNAME` contains `authentichuman.co`, so Pages serves the site on the
  custom domain (DNS for the domain points at GitHub Pages — set the apex
  A records / `www` CNAME in Cloudflare, and enable the custom domain in the
  repo's Pages settings).

## Build locally

```sh
# one-time: install Rust from https://rustup.rs
cargo run --release        # builds and generates dist/
# preview:
python3 -m http.server --directory dist 8000
# open http://localhost:8000
```

## Editing content

Everything lives in `src/main.rs`:

- **Services** — the `SERVICES` table (5 services: likeness-agent,
  local-llm, ethical-framework, scientific-simulator, story-factory).
- **Blogs** — the `BLOGS` table (6 niches, hero format: who / hook /
  problem / losers / approach / example / winners / free tools / CTA).
- **Home page** — `home_body()` (hero, value prop, about, winners/losers,
  the master system diagram, blogs, projects, services, governance teaser).
- **Governance page** — `governance_body()` (C2PA policy, model card,
  NIST AI RMF ethics, AI disclosure TOS). Governance lists **no people** —
  policy only, by design.
- **Themes** — the `THEMES` table generates one CSS file per "reality"
  into `dist/assets/themes/` (17 realities + TempleOS = 18). The header
  switcher swaps the stylesheet and persists the choice in `localStorage`
  only; pressing **S** cycles realities.

## The Observatory

`/observatory/` is the public research catalog behind the paper *Your Face
Is a Bearer Bond*: every finding the weekly research watch tracks on
whether authenticity becomes the most valuable asset — catalogued, rated,
and open. It is deliberately plain (TempleOS-tight): compact rows, live
counts, and client-side search/filtering with no external requests.

- **Data file:** `data/observatory.tsv` — one tab-separated row per entry,
  parsed at build time via `include_str!` in `src/main.rs`
  (`observatory_body()`). No database, no runtime fetching.
- **Columns (21):** `id | date | section | title | claim | key_fact |
  stance | status | source_name | source_type | peer_reviewed | evidence |
  confidence | importance | tags | url | country | datasets |
  mission_fit | keep_digging | analysis`. Sections are short codes
  (A Identification, B Protection/Quantum, D Monetization, S Storytelling,
  E Simulation, F Taxonomy), mapped to names in the generator.
- **Country:** the jurisdiction or population the entry concerns
  (e.g. `US`, `Denmark`, `EU`, `India`), or `Global` when it is not tied
  to one place.
- **Datasets:** `yes — <short name/description>` when the work rests on a
  named or public dataset or a measured corpus; `no` when it does not;
  `unknown` when that cannot be told from the source. Never guessed.
- **Mission fit:** `core` = directly serves identifying, protecting, or
  monetizing human identity (physical or intellectual), AI governance, or
  the human-in-the-loop; `adjacent` = supports a pillar (storytelling,
  simulation) or a sector the company serves; `peripheral` = interesting
  but off-mission.
- **Keep digging:** `yes` when the watch should keep tracking that paper
  or line — importance ≥ 4, a live legal/standards process, or the
  strongest counter-evidence in its section; `no` otherwise.
- **Analysis:** relative path `papers/<ID>.md` to a written digest of the
  paper in this repo (see below), else blank. Rows with a digest show an
  "Analysis →" link on the page; the generator copies `papers/*.md` into
  `dist/papers/` at build time so the link resolves.
- **Status:** `dossier` = one of the six baseline research scans
  (2026-10-30), shown as DOSSIER — BASELINE; `paper` = integrated into the
  paper (shown as IN PAPER v3); `watch-pending` = a weekly-watch candidate
  awaiting the owner's approve/edit/skip, shown honestly as WATCH —
  PENDING REVIEW (catalogued, **not** an endorsed finding); `watch-skip` =
  recommended skip.
- **Stance:** FOR / AGAINST / MIXED relative to the section's hypothesis
  (H1) vs its null (H0).
- **Confidence:** High = primary source verified (peer-reviewed paper,
  official record, court filing, standards body, or a measured test with a
  stated method); Medium = credible secondary reporting or a preprint;
  Low = vendor claim or preliminary result.
- **Importance (1–5):** 5 = verdict-moving (peer-reviewed landmark,
  enacted law, strongest counter-evidence); 4 = strong primary evidence;
  3 = solid supporting item; 2 = minor or status update; 1 = weak or
  preliminary.
- **Filters on the page:** full-text search plus section, stance, status,
  source type, confidence, minimum importance, tag, country, and mission
  fit. Default sort is importance, then date, both descending.
- **Paper digests:** `papers/<ID>.md` holds one structured digest per
  major paper (sections: what it does, value to Authentic Human, method &
  formulas, how it addressed the problem, conclusions, content types &
  data, and the gates — mission fit, keep-digging, confidence,
  peer-review — each with its reason). Every digest states its basis at
  the top: paper abstract + full text, abstract only, or the verified
  watch summary where the full text was not retrieved.

**Weekly flow:** the Monday research watch appends new rows to
`data/observatory.tsv` as `watch-pending` (ids `W<nn>`, continuing the
sequence), the owner rules approve/edit/skip in chat, approved rows move
to `paper` when integrated — and the next push to `main` rebuilds and
redeploys the page with everything else.

## The Bearer Bond workbench (LMA area)

`/services/likeness-agent/bearer-bond/` hosts the interactive workbench
edition of the paper *Your Face Is a Bearer Bond* — the research behind
the Likeness Agent service. It follows the same standalone-canvas
pattern as the on-chain-ledger Thought: the generator adds a thin site
layer (`bearer_bond_page()` in `src/main.rs`) over the canvas.

- **Canvas:** `services/likeness-agent/bearer-bond/canvas.html` — the
  workbench edition (v1.0.3): the paper text of that edition, the
  scenario builder, the adversarial/proof run views, and the audit
  section, all running in the visitor's browser. The layer adds the
  branded header bar (Home / Likeness Agent / Observatory / Thoughts),
  an edition note, and two mobile patches (the canvas's sticky header —
  title, download buttons and tab nav in one — and the ingestion hub's
  internally-scrolling resource list apply on xl screens only). The
  canvas is maintained in-repo since the workbench update (Observatory
  queue insertion, run ledger, baseline comparison — see below); the
  original v1.0.3 upload is preserved untouched at
  `tools/canvas-v1.0.3-original.html` (kept out of `dist/` — the
  generator never serves `tools/`).
- **Insert from the Observatory:** the generator also emits
  `observatory.json` next to the page (built from
  `data/observatory.tsv` by `observatory_json()` in `src/main.rs`). The
  workbench's Resource Ingestion Hub fetches it and offers every
  catalogued finding — searchable, filterable by section and by
  high-confidence — for one-click insertion into the run queue. Queued
  Observatory items use the exact same store and item shape as
  drag-and-drop/paste resources (`bb_resources` in localStorage), with
  the tag `Observatory <W-id>` as the provenance label.
- **Run ledger & baseline comparison:** every executed optimization
  run is appended to a persistent local ledger (`bb_run_ledger` in
  localStorage): timestamp, workbench version, modalities, target
  focus, a snapshot of the scenario settings, the queued resources
  used, and the run's results. Each run is also evaluated under the
  *previous* run's settings (recomputed through the same simulator
  logic — the scenario math itself is unchanged), and the run report
  shows current vs. previous vs. a cached baseline: the per-scenario
  outcomes of the first run executed under the page's default settings
  (`bb_baseline_cache`). The Run Ledger view (Run Engine tab) lists
  past runs and exports the whole ledger (.MD/.JSON) through the same
  download idiom as the run reports; the existing run exports
  (Export .MD/.JSON, Download Run Results) now include the settings
  snapshot and the baseline comparison as well. **Submit Run Ledger**
  packages the full ledger as a single `bearer-bond-run-ledger.json`
  download for the weekly review — the collection endpoint is not
  wired up yet; the submission instruction text lives in one place in
  the canvas (`LEDGER_SUBMIT_NOTE`) so it can be repointed when the
  endpoint is chosen. Ledger data is settings, results, timestamps
  and workbench version only — no personal data.
- **Current paper:** `services/likeness-agent/bearer-bond/paper.pdf`
  sits next to the page and is the **current** edition of the paper,
  generated from the canonical draft — the workbench's built-in text is
  the older workbench edition, so the layer's header button downloads
  `paper.pdf`, and a small script intercepts the workbench's own
  "Download Latest Paper (PDF)" button (capture phase, before its
  handler) and serves `paper.pdf` instead. The edition note on the page
  says all of this plainly.
- **Regenerating the PDF:** whenever the canonical draft
  (`research-paper-draft.md`, v5 as of December 2026) is updated, run

  ```sh
  tools/build-paper-pdf.sh [--version N] [--version-date "D Month YYYY"]
  ```

  It renders the draft to styled HTML (`tools/build_paper_pdf.py`:
  title page + full draft incl. all references) and prints it with a
  headless Chromium found on the machine — no network, no pandoc. Then
  rebuild the site (`cargo run --release`) so `dist/` picks up the new
  `paper.pdf`.
- **Links in:** the Likeness Agent service page carries a "research
  behind it" card, and the Observatory links to the workbench and the
  PDF from the top of its page. The route is in `sitemap.xml` like
  every other page.

## Thoughts

`thoughts/` holds the long-form posts — the author's own pieces (the
arguments behind the explainer videos, with research, slides and the
verbatim transcript), distinct from the niche Blogs and from the
Observatory. One markdown file per post; the generator reads the folder
at build time (`load_thoughts()` in `src/main.rs`), so adding a post
needs **no code change**.

**Thoughts vs Tools (2026-12-13):** one listing, two doors. A post whose
front-matter tags contain the exact tag `tool` is an interactive tool
(Tools filter only); the explainer Thought about a tool carries
`interactive tool` and appears in **both** filters — it is a Thought,
and it belongs with its tool; everything else is Thoughts only.
`/thoughts/` defaults to Thoughts, `/tools/` (top nav) defaults to
Tools, and filter chips (Thoughts / Tools / All, with counts) switch on
either page. Tool pages (`<slug>-mini`) carry the full site menu above
the canvas plus their paired Thought (`<slug>`: title, summary, link to
the full piece) combined into the page. Post URLs stay at
`thoughts/<slug>/` for both kinds, so links from Blogs, service pages
and social posts never break. New explainer tools just need the `tool`
tag and the `-mini` slug pairing — they appear under Tools
automatically.

**Workflow — package → post:**

1. Start from a source package (argument, transcript, slide breakdown,
   sources, media inventory) — see `explainer-blog-package` for the
   format these arrive in.
2. Author one markdown file into `thoughts/` (any filename; the slug
   comes from the front matter), body in the supported subset below.
   Keep the author's first-person voice and closing question; carry the
   sources over; put the verbatim transcript last, under a
   `## Transcript` heading. Claims a package lists as checked-and-
   excluded never appear as facts.
3. Copy the post's media into `thoughts/<slug>/` (slide images, art,
   video) and reference images by bare filename.
4. Rebuild (`cargo run --release`), review the pages under
   `dist/thoughts/`, then push on the owner's word.

**Front matter** (between `---` lines at the top of the file):

| Field | Meaning |
|---|---|
| `title` | Post title |
| `slug` | URL slug — the page is generated at `thoughts/<slug>/` |
| `date` | ISO date (`YYYY-MM-DD`); the index sorts newest first |
| `tags` | Semicolon-separated topic tags |
| `summary` | 1–2 line summary (index card + page lede + meta description) |
| `video` | Bare filename of a video in `thoughts/<slug>/`, **or** a full external URL (rendered as a "Watch the video" button); may be blank |
| `video_note` | Optional note shown under the video (e.g. why it isn't embedded) |
| `html_file` | Optional. Names a standalone HTML canvas in `thoughts/<slug>/`; when set, the generator serves that file as the post page instead of rendering the markdown body — for interactive pieces whose own visualizations and dynamics must survive untouched. The generator applies only a thin site layer: a branded Authentic Human header bar after `<body>`, plus two mobile-usability patches (the canvas's sticky header and its inspector panel's internal scroll apply on xl screens only, so a phone never gets a viewport-filling sticky header or a scroll trap). Content, sources, ordering and dynamics are never altered. The canvas keeps its own design and does not take the site themes. The `.md` file then only carries the index metadata. |

**Supported markdown subset:** `##` / `###` headings, paragraphs,
`**bold**`, `*italic*`, `[text](url)`, `![alt](image.png)` on its own
line (an italic-only line directly after an image becomes its
caption), `- ` list items, `> ` blockquotes, `---` rules, pipe tables
(`| a | b |` rows with a `|---|---|` separator under the header row),
and verdict scoreboards. Anything else renders as plain text.

**Scoreboards:** a fenced block — `:::scoreboard` on its own line, one
claim per line as `Claim | Verdict | Strongest citation`, closed by
`:::` on its own line — renders as a filterable verdict board (the
pattern the research dossiers use). The verdict's full wording is
displayed; its prefix buckets it for the filter (Supported / Mixed /
Unsupported / Doesn't exist / Documented / Not proven). Introduced
2026-12-07 when the Education and Male/Female dossiers were ported
into their posts in full.

**Video hosting rule:** if the final video file is ≤ 50 MB, copy it
into `thoughts/<slug>/` and set `video:` to its filename — it is
embedded on the page. If it is larger (or missing), set `video:` to
the recorded social publication URL (e.g. the Facebook post) so the
page links out instead; if neither exists, leave `video:` blank and
say why in `video_note:`.

## Logos

`assets/logo/` holds the owner's original logos, chroma-keyed to
transparency and shipped as WebP (`logo-<reality>-<variant>.webp`); the
theme switcher swaps the header/hero logo together with the theme.
Untouched originals are archived in `assets/logo/originals/` — see
`assets/logo/README.md` for the full mapping table. 15 of 17 realities
have a real logo; Retro's two badges are archive-only (their artwork
carries pre-2018 dates) and Eurotrash has none yet — both fall back to
the Minimalist mark.

## Brand rules (do not break)

- Public brand is **Authentic Human** alone. Patron Journey / pjrny.com
  appears only as a project/partner/case study and in the footer credit.
- No old brand name anywhere in the output.
- No street address (city only: Houston, TX), no named advisors/employees,
  no placeholder verification signatures. Contact on blog/service pages is
  the owner's WhatsApp (wa.me link, interest pre-filled) and templated
  email to message+<interest>@pjrny.com — owner's instruction, 2026-10-27.
- Winners/Losers stats on the home page are sourced (Upwork / LinkedIn /
  WEF) — do not swap in unsourced numbers.

## Layout

```
Cargo.toml
src/main.rs                  # the generator + all content
data/observatory.tsv         # The Observatory research catalog (see above)
papers/                      # Per-paper digests linked from the catalog
thoughts/                    # Long-form posts: one .md per post + thoughts/<slug>/ media
services/likeness-agent/bearer-bond/  # Workbench canvas + current paper.pdf (see above)
tools/                       # build-paper-pdf.sh + build_paper_pdf.py (paper PDF regeneration)
assets/logo/                 # logo source files (copied into dist)
.github/workflows/pages.yml  # Pages deployment (branch: main)
dist/                        # generated output (git-ignored)
```
