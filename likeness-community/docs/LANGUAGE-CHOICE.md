# Language / format choice — reverse-engineered for a massive community
2026-12-30 · from uploads inventory (AI Languages 53 rows, LM-K2.2, UHA, corpus audit, Math Codex)

## Chosen stack
| Layer | Choice | Why it scales |
|---|---|---|
| Packet grammar | GEML-style **typed blocks** realised as canonical JSON + Markdown body | Typed, agent-mutable only through gate; JSON parsers everywhere, diffable, no lock-in. GEML syntax itself not adopted until a second community needs it (Rule 0). |
| Envelope | Deterministic canonical serialisation (sorted keys, no floats/clock), SHA-256 content address; **dCBOR later** | Byte-equality across engines (corpus-audit dual-engine gate). dCBOR is the wire upgrade path, not day-one dependency. |
| Governance | Governance digest bound into packet/manifest (UHA pattern) | Policy change visibly invalidates old projections instead of drifting. |
| Gates | Pure predicates (capability/status/licence/ceiling/schema), fail-closed; Lean/Dafny later for machine-checked predicates | Same predicates compile-time and runtime; KILL = PASS. |
| Capability | Quasar pure/effect split | Pure runs anywhere; effect needs token (info.* member / internal.* operator / form one-shot). |
| Script layer | OpenProse-style Markdown+YAML contracts | Closest to existing skill files; humans author, compiler trusts nothing. |
| Transport | MCP (agent↔tool) + A2A (agent↔agent) | Production-grade; packets ride them, never replace them. |
| Visibility | LM-K2.2 lattice meet: visible = meet(grammar, community ceiling, envelope ceiling) | Role = named ceiling, not identity. Clear Bones public; keyed Foggy Flesh off-platform. |
| Carrier | Qwen-SVG clear overlay (already live) | Multimodal surface, never bit-exact payload (dual-zone). |

## Rejected / deferred, with reason
- **LLMON / POML / SIL as packet grammar** — injection-separation/prompt-component value is real but agent-facing only; adopting as source grammar adds a parser every community member must run. Deferred to agent projection layer.
- **BQN/Uiua/APL** — simulation kernels only; readability cost kills massive-community authoring. Likeness fork has no array kernel need.
- **Esoteric/OISC (FlipJump/Logik), .ava/LLN compression claims** — unverified token savings in-sheet; kernel minimalism only.
- **After Babel / categorical homotopy** — unverified in inventory.
- **Lingua Mortalis keyed flesh on-platform** — UHA retires public LM hosting; clear-bones dialect only.
- **CodeAudio / lossy carriers for payloads** — dual-zone rule: lossy never carries bit-exact data.
- **Custom binary envelope day one** — dCBOR deferred; canonical JSON passes byte-equality now and every community can parse it.

## Scaling claim (falsifiable)
Adding skill N+1 = one grammar + one gate + projections, touches no existing
skill renderer. If it does, architecture failed and benchmark must say so.
