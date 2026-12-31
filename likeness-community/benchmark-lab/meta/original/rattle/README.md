# Rattle kernel

Layout follows the Rattle guide: `src/` code and contracts in `.rt`,
`specs/` AnTT definitions contracts use, `proofs/` AnTT proofs, and a
`BUILD.bazel` with a `rattle_binary` rule.

Build from a Bazel workspace that vendors https://github.com/anthropics/rattle
on x86-64 Linux:

```sh
bazel run //rattle:authentichuman_benchmark_kernel
```

`rattle build --unproved` skips proofs and carries no guarantees, so a
benchmark row produced that way must be labelled unproved. The proved
build is the benchmark; the unproved build is only a smoke test that the
checksum arithmetic agrees.
