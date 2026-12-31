# Site build benchmark results

Source: table supplied 2026-12-30. 147 measured Chromium visits, 21 trials
per build. All seven builds preserved 350 research records, 7,350 data
fields, six services, and five paper digests. Downloads are
gzip-compressed. Times are medians from one hosted Linux machine running
Chrome 159.

| Architecture | Build time | Initial download | First paint | Offline |
| --- | ---: | ---: | ---: | --- |
| Generation 1 / AH/1 | 65.81 ms | 292.7 KB | 112 ms | yes |
| Traditional JavaScript | 38.05 ms | 291.8 KB | 112 ms | yes |
| Rust | 7.56 ms | 291.8 KB | 112 ms | yes |
| Lazy JavaScript | 36.69 ms | 146.0 KB | 104 ms | yes |
| Your SVG hybrid | 80.61 ms | 298.1 KB | 112 ms | yes |
| My mathematical hybrid | 80.22 ms | 295.4 KB | 108 ms | yes |
| AH/1 with lazy loading | 67.53 ms | 146.7 KB | 104 ms | yes |

## Derived readings

- Pareto frontier on build time, download, and first paint: Rust and
  Lazy JavaScript only. Every other build is beaten or matched on all
  three by at least one of those two.
- User-facing only (download and first paint): Lazy JavaScript leads,
  with AH/1 with lazy loading 0.7 KB behind at the same 104 ms paint.
- Lazy loading roughly halves initial download: 291.8 KB to 146.0 KB
  for JavaScript, 292.7 KB to 146.7 KB for AH/1.
- Halving download bought 8 ms of first paint (112 ms to 104 ms), so
  paint on this setup is not mainly byte-bound.
- Rust generation at 7.56 ms is 4.85x faster than Lazy JavaScript and
  10.66x faster than the SVG hybrid. This reads as generator execution
  time, not a cold toolchain compile.
- Blood and Rattle kernels are not site builds and have no download or
  first-paint row. Their measured gate is the shared checksum in
  vectors.json. Do not estimate site numbers for them.
