---
title: AlphaGeometry — The AI That Learns to Draw the Extra Line
slug: alphageometry
date: 2026-12-16
tags: science; AI; math; interactive tool; How AI Invents New Math
summary: AlphaGeometry didn't ask an LLM to prove a theorem — it asked it to draw the extra line, then let an exact symbolic engine decide. 25 of 30 Olympiad geometry problems solved, trained on 100 million synthetic theorems with zero human-written proofs. Geometry only, in its own formal language.
---

AlphaGeometry didn't ask an LLM to prove a theorem. It asked it to draw the extra line, then let logic decide.

Google DeepMind's AlphaGeometry (Nature, Jan 17, 2024) is the cleanest version of the neuro-symbolic discovery flywheel:

1. Propose -> 2. Exact Gate -> 3. Fast Feedback -> 4. Reuse

The problem with Olympiad geometry isn't calculation. It's the auxiliary construction — the extra point, line, or circle that isn't in the problem statement, but without which the proof stalls. Humans stare at the diagram until insight hits. AlphaGeometry splits the job:

- Neural language model (151M parameters) proposes auxiliary constructions: a midpoint, an intersection, a new circle, a reflection.
- Symbolic deduction engine (DD + AR — Deductive Database + Arithmetic Reasoning) exhaustively derives every fact that follows from the premises + the new construction. Angles, ratios, distances — closed under rules, no hallucinations allowed.
- If the goal is reached, you have a checkable proof. If not, the loop proposes another construction.

That split is the insight. The LLM is allowed to guess. The engine is not allowed to be wrong.
## Why synthetic data saved it

There was almost no large corpus of machine-readable Olympiad proofs to train on. So DeepMind generated its own:

Sample random geometric premises -> run the symbolic engine to closure -> trace back which premises were actually needed -> keep only minimal, informative theorems.

Result: 100 million synthetic theorems and proofs, zero human-written proofs. The generator wasn't the model — it was a symbolic system with a correctness guarantee, so every example was true.
## Headline results

AlphaGeometry (v1, Jan 2024):

- Solved 25 of 30 latest Olympiad-level geometry problems within standard Olympiad time limit
- Previous best method: 10 of 30
- Approaching average IMO gold medalist (25.9)
- Published peer-reviewed in Nature: Trinh et al., "Solving olympiad geometry without human demonstrations"

AlphaGeometry 2 (Feb 2025 preprint, Gemini + DDAR2):

- Solved 42 of 50 IMO geometry problems from 2000-2024 (IMO-AG-50: 45 problems formalized as 50 cases)
- 84% vs 54% for v1
- Above reported average gold-medalist score of 40.9
- Upgrades: expanded formal language (locus / movement, linear equations for angles / ratios / distances) raising coverage from 66% to 88%, Gemini-based proposer, Shared Knowledge Ensemble of Search Trees (SKEST), faster C++ DDAR2 engine

In the combined system: AlphaProof + AlphaGeometry 2 at IMO 2024 solved 4/6 (28/42, silver level). AlphaProof alone solved 3/5 non-geometry. Geometry was the part AlphaGeometry owned.
## What it actually invented en route

No new pillar theory — but it did produce the classic move humans miss: the right auxiliary construction at the right time, found by search, not by intuition. In many solved problems, the proof required 1-2 auxiliary constructions and 100+ deduction steps. The engine does the tedious closure. The model does the creative leap.

## Try It Yourself — Free Tool

I rebuilt the core loop as a free tool you can run in your browser:

Tool: [AlphaGeometry Mini — Auxiliary Construction Lab](../alphageometry-mini/)

It has 3 labs: Isosceles Base Angles, Thales / Right Angle in Semicircle, and Midsegment Theorem. Each one stalls with DDAR alone, then unlocks when you pick the right auxiliary construction — angle bisector, radius OC, or extending the midsegment. You see the proposer candidates, the deductive database filling up, and the full proof trace to QED.

Note: This is a teaching simulation with a small hand-coded checker enforcing the same no-gaps rule, not the real DDAR engine or Lean kernel.

## Counter-Evidence — What AlphaGeometry Does NOT Prove

Don't let 25/30 fool you. The honest limits are in the paper and follow-ups:

- Geometry only, in its own language: Limited to Euclidean plane geometry stated in its formal language. It does not solve combinatorics, number theory, algebra, or any other domain. Symbolic engines rely on domain-specific rules. Transfer to other math is unclear.
- Manual formalization bottleneck: Natural-language IMO problems had to be manually translated into AlphaGeometry syntax. NL2AGBench (2025) calls this a significant usability bottleneck. A proof of the wrong formalization proves the wrong thing. AlphaProof had the same issue.
- No conjecturing, no theory: It proves given theorems. It does not invent conjectures, definitions, or frameworks. No category theory, no schemes, no new pillar.
- Proofs are long and unreadable: Some solutions need 2 auxiliary constructions and 100+ low-level deduction steps, with many steps extremely tedious to a human reader. In that case, search-based proof is less readable and less intuitive than coordinate bashing. It proves, it doesn't explain.
- Model luck and search cost: The auxiliary space is unbounded. What is not human-reproducible is the search. Top-k sampling without tree search solved only 9/26 aux-requiring problems in AG2 ablations; tree search was needed. No full public cost / failure ledger for every run.
- Synthetic data distribution: Trained on random synthetic diagrams. Real Olympiad problems are adversarially selected for human difficulty, not random. Coverage expansion to 88% in AG2 still leaves 12% unrepresentable.
- Verifier is only as good as its language: DDAR checks what it can express. Outside that, or if formalization is wrong, the guarantee evaporates. "Hallucination-free" is scoped to the supported domain.
- Not retrained by search: In v1, the LM was trained once on synthetic data before search runs; it was not retrained by search results. AG2's SKEST shares knowledge across trees, but it's still not a full online learning loop.

Verdict: Highest trust per result in geometry — because the gate is exact — but narrowest scope in this series so far. It wins where you can formalize the domain completely and grade every step exactly. It does not generalize to "do math" in general.
## Sources

- Nature 2024, Trinh et al., Solving olympiad geometry without human demonstrations, DOI 10.1038/s41586-023-06924-6
- Google DeepMind blog, AlphaGeometry: An Olympiad-level AI system for geometry
- AlphaGeometry2 preprint, Feb 5 2025, arXiv:2502.03544 — Gold-medalist Performance in Solving Olympiad Geometry with AlphaGeometry2, 42/50 IMO-AG-50
- NL2AGBench, arXiv, Benchmarking LLM Auto-Formalization for AlphaGeometry
## Series status

This is 9 of 26 in the How AI Invents New Math series. Next: #10 OpenAI unit-distance disproof.
