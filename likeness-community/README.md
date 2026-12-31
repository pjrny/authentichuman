# Likeness Community — knowledge well
Fork of Authentic Human, likeness only: **verification · identity · protection · monetization**.
Skills, tools, capabilities, functionality — one packet per thing, compiled to ceilings.

## Scope (stripped from parent site)
- Kept: likeness services (Identify / Protect / Monetize / Likeness Agent / AssetID / Bearer Bond),
  Observatory likeness slice — sections A Identification (160) + B Protection (69) + D Monetization (121)
  = **350 rows** in `data/observatory-likeness.tsv`, Bearer Bond canvas in `services/`.
- Stripped: simulation library/tools, organizer/event playbooks, storytelling/taxonomy/simulation
  Observatory rows (S/E/F, 325 rows), general thoughts. Parent site unchanged.

## Packet compiler prototype
`compiler/compiler.py` — parse/schema-validate → gate evaluation → ceiling meet →
surface projection (menu/card/detail) → emit + hash + manifest. Fail-closed:
invalid packet raises naming packet+field; gate-failed capability absent, not greyed.
356 packets in `packets/` (350 Observatory rows + 6 services), generated from parent sources.

Run: `python3 compiler/compiler.py packets` · `python3 benchmark/benchmark.py`

Benchmark 2026-12-30: 1,068 projections, reproducibility hash-equal,
fail-closed 4/4, Rule 0 non-cosmetic (150/356 packets where packet structure
changes output), facts authored twice = 0. See `benchmark/results.json`.

## Language choice
`docs/LANGUAGE-CHOICE.md` — typed-block packets (canonical JSON), deterministic
envelope → dCBOR later, pure-predicate gates, Quasar pure/effect, OpenProse scripts,
MCP/A2A transport, lattice-meet visibility. Reject list included.

## Ceilings
public < member (info.authentichuman.co) < operator (internal.authentichuman.co).
Role = named ceiling. Watch-pending rows render flagged: catalogue ≠ endorsement.
