# Benchmark build: community-likeness duplicated, Blood + Rattle kernels

Source branch: `pjrny/authentichuman` at `community-likeness`
New branch created by the duplicate script: `benchmark/community-likeness-rattle-blood`
Benchmark id: `authentichuman/community-likeness/rattle-blood/v1`

This overlay does not modify the existing site generator. It adds, beside it:

- `benchmark/` - registry entry, test vectors, a stdlib-only Python reference
  oracle, and the harness that times and cross-checks every build.
- `blood/` - a Blood package porting the branch's decision logic, with
  property-style exhaustive tests in the same file.
- `rattle/` - a Rattle crate (src + specs + proofs + BUILD.bazel) porting the
  same decision logic as total functions with contracts.
- `.github/workflows/benchmark-community-likeness.yml` - CI for the reference
  oracle and Blood; Rattle is manual-only (see limits below).

## Duplicate the branch and apply this overlay

From a clean clone of the repo, with this zip unzipped next to it:

```sh
benchmark/duplicate-branch.sh /path/to/authentichuman /path/to/this-overlay
# review, then push yourself:
git -C /path/to/authentichuman push -u origin benchmark/community-likeness-rattle-blood
```

The script fetches, creates the new branch from `origin/community-likeness`,
copies the overlay in, runs the harness, and commits locally. It never pushes
unless you pass `--push` as the third argument.

Manual equivalent:

```sh
git fetch origin community-likeness
git switch -c benchmark/community-likeness-rattle-blood origin/community-likeness
cp -R /path/to/this-overlay/. .
python3 benchmark/run_benchmark.py --root .
git add benchmark blood rattle .github/workflows/benchmark-community-likeness.yml README-BENCHMARK.md BENCHMARK.md
git commit -m "Add Blood + Rattle benchmark build of community-likeness"
```

## What is ported, and what is not

Ported exactly (same inputs, same outputs, one shared checksum):

- Observatory row validity: 21 columns, section codes A/B/D/S/E/F, status
  dossier/paper/watch-pending/watch-skip, stance FOR/AGAINST/MIXED,
  confidence High/Medium/Low, importance 1-5, mission fit
  core/adjacent/peripheral.
- Keep-digging rule: yes when importance >= 4, or a live legal/standards
  process, or the strongest counter-evidence in its section.
- Observatory default sort key: importance descending, then date descending.
- Thoughts/Tools classification: exact tag `tool` means Tools only,
  `interactive tool` means both, otherwise Thoughts only.
- Registry invariants: 5 services, 6 blog niches, 17 realities + TempleOS
  = 18 themes.

Not ported yet, on purpose:

- HTML templating, file IO, markdown rendering, theme CSS generation, and
  the Bearer Bond canvas stay in the existing Rust generator. Blood could
  take these over (it has HTTP/JSON/SQL and native + WebAssembly targets),
  but writing that port without a Blood toolchain to check it against would
  produce guessed stdlib calls. The kernel boundary is where the next port
  starts: feed it the same TSV and thoughts front matter the harness
  already validates.
- Rattle gets only the pure kernel. It targets x86-64 Linux with no glibc,
  is a research preview, and is not security audited, so it is the
  verification benchmark, not a deployment target for the site.

Ambiguity flagged, not hidden: if a Thought carried both `tool` and
`interactive tool`, the branch README does not say which filter wins. This
benchmark defines both-tags as both-filters (bitmask 3) so the case is
visible in the vectors instead of silently dropped.

## Run the benchmark

```sh
python3 benchmark/run_benchmark.py --root .            # oracle + real TSV/thoughts if present
python3 benchmark/run_benchmark.py --root . --run-cargo  # also time cargo run --release (writes dist/)
cd blood && blood test && blood run                    # Blood kernel + exhaustive test
bazel run //benchmark/rattle:authentichuman_benchmark_kernel  # Rattle, x86-64 Linux, from a Rattle checkout
```

Wait: the Rattle crate in this overlay lives at `rattle/` in the repo root,
so from a Bazel workspace that vendors Rattle the label is
`//rattle:authentichuman_benchmark_kernel`. The harness only attempts it
with `--run-rattle`, because building the Rattle compiler itself is the
expensive part and should never happen by accident in CI.

Results land in `benchmark/results.json` and `benchmark/RESULTS.md`.
A missing toolchain is recorded as `skipped_toolchain_absent`, never as a
zero or an estimated time.
