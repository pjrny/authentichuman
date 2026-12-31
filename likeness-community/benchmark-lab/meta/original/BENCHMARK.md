# Benchmark registry

One row per build. Times only enter this table from
`benchmark/results.json` produced by the harness on a named machine;
unmeasured builds stay `unmeasured`, not estimated.

| Benchmark id | Source branch | Build | Workload | Correctness gate | Status |
| --- | --- | --- | --- | --- | --- |
| authentichuman/community-likeness/rust/v1 | community-likeness | Rust static-site generator (`cargo run --release`) | Full site generation into `dist/` | Existing site output | baseline, unmeasured here |
| authentichuman/community-likeness/reference/v1 | community-likeness | Python reference oracle (`benchmark/reference.py`) | Exhaustive decision-logic vectors + real TSV/thoughts validation | Shared checksum in `benchmark/vectors.json` | measured by harness |
| authentichuman/community-likeness/blood/v1 | community-likeness | Blood kernel (`blood/`) | Same exhaustive vectors, `blood test` + `blood run` | Same shared checksum | added, needs Blood toolchain |
| authentichuman/community-likeness/rattle/v1 | community-likeness | Rattle kernel (`rattle/`) | Same exhaustive vectors, contracts checked at build | Same shared checksum + proofs | added, needs x86-64 Linux + Rattle build |

## Rules for adding a build

- Same source branch, duplicated, never edited in place.
- Same vectors (`benchmark/vectors.json`); a build that changes the
  checksum is a different benchmark, not a faster one.
- Report wall time, toolchain version, OS/arch, and whether proofs or
  property tests ran. A skipped toolchain is reported as skipped.
