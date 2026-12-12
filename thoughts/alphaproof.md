---
title: AlphaProof: Don't trust the LLM. Trust the verifier.
slug: alphaproof
date: 2026-12-11
tags: science; AI; math; interactive tool; How AI Invents New Math
summary: AlphaProof didn't ask an LLM to be right. It asked an LLM to propose proof steps, then let the Lean kernel decide — and with AlphaGeometry 2 it scored 28 of 42 at IMO 2024, silver-medal level, one point below gold.
---

AlphaProof didn't ask an LLM to be right. It asked an LLM to propose proof steps, then let the Lean kernel decide.

Google DeepMind's AlphaProof is a verifier-in-the-loop theorem prover. A Gemini-based model proposes tactics in Lean, the Lean kernel checks each step exactly, and reinforcement learning updates the proposer from what passes and what fails. It treats proof like a game — like AlphaZero for Go — where the board is the current goal state, a move is a tactic, and winning means no goals left.

That loop is why it is the highest-trust system in this series so far.

## The headline result

At IMO 2024 in Bath, AlphaProof + AlphaGeometry 2 together solved 4 of 6 problems for 28 of 42 points — silver-medal level, one point below gold (29).

Breakdown:

- AlphaProof solved 3 of 5 non-geometry problems in Lean: P1, P2, and P6 — P6 was the hardest problem, solved fully by only 5 of 609 human contestants.
- AlphaGeometry 2 solved the geometry problem P4.
- P3 and P5, both combinatorics, were not solved.

AlphaProof also blew past previous work on competition-math benchmarks in the Nature paper (Hubert et al., Olympiad-level formal mathematical reasoning with reinforcement learning, Nature 2025, News & Views Mar 2026 by Talia Ringer).

## How it works — Propose, Gate, Feedback, Reuse

- **Proposer:** Gemini model fine-tuned on human Lean proofs proposes tactics / proof steps.
- **Exact Gate:** Lean kernel type-checks each step. Pass or fail, no partial credit, no vibes.
- **Fast Feedback:** Tactic errors return in seconds to minutes and update beliefs about partial work.
- **Reuse:** Solved proofs become training data. Survivors become prompts, curriculum, infrastructure.

The curriculum trick: only a small portion of known math is stated in Lean, so AlphaProof used a Gemini autoformalizer to translate natural-language problems into Lean. It generated multiple translations per statement — about 80 million formal statements total — and learned from trying to prove or disprove them even when the translation wasn't perfect. For hard problems, it built a problem-specific curriculum of variants and tried those first.

That is the industrial flywheel: automate the evaluation before you automate the work.

## Try it yourself — free tool

Tool: [AlphaProof Mini — Verifier-in-the-Loop Prover](../alphaproof-mini/)

What it has:

- 3 theorems to prove: a^2 + b^2 >= 2ab, (a+b)^2 = a^2 + 2ab + b^2, If n is even then n^2 is even
- Tactic palette, goal state, Lean-like proof script building live
- Verifier log with green check / red X, Lean-style errors. sorry always fails — the kernel rejects it.
- Proposer Suggests button = hint for next correct tactic
- Autoformalization demo: informal -> Lean, with the 80M-statement note
- Curriculum stats: attempts, passes, rejects, solved lemmas

## Counter-evidence — what AlphaProof does NOT prove

- **Manual formalization at IMO:** The IMO 2024 problems were manually formalized into Lean before AlphaProof worked on them. That step itself requires mathematical judgment a human contestant doesn't need. Autoformalization helps at scale, but the headline demo was not end-to-end from English.
- **Up to 3 days per problem:** Some IMO solutions took up to 3 days of computation vs two 4.5-hour human sessions. One came within minutes, but this was not a competition-time result.
- **No conjecturing, no theory:** AlphaProof proves given theorems. It doesn't invent new conjectures, frameworks, or pillars. No new branch of math, no new concept with 30-year half-life.
- **Verifier only checks the given statement:** If the formal statement is mistranslated, a verified proof proves the wrong thing. The gate is exact, the translation is not.
- **Coverage gaps:** Lean / mathlib doesn't cover everything. Geometry needed a separate system. Combinatorics P3/P5 failed. Proofs can be long, brittle, and unreadable — machine-checkable, not human-insightful.
- **Compute is industrial-scale:** Academic groups can't replicate the training run without an industrial partner. The Nature News & Views is explicit on this.
- **Small sample:** 6 IMO problems is a dramatic demo, not a broad benchmark. Later systems (OpenAI, Harmonic Aristotle) have since claimed gold-level results — the race moved on.
- **RL can overfit tactics:** Learning to satisfy Lean is not the same as learning mathematics. It can learn tactic patterns that pass without understanding.

Verdict: Highest trust per result in the series — because the verifier kills hallucinations. Still unmatched for pillars: human theory-building. AlphaProof wins on verified results per dollar and per week where the gate exists; humans hold the record for results per concept over decades.

## Sources

- DeepMind, July 2024: AlphaProof + AlphaGeometry 2 IMO 2024, 28/42
- Hubert et al., Nature 2025: Olympiad-level formal mathematical reasoning with reinforcement learning
- Ringer, Nature News & Views, Mar 2026, Vol 651: AlphaProof to the test — 80M formal statements, pre-training / fine-tuning / main loop, manual formalization + multi-day compute caveats
- New Scientist, MIT Tech Review, Scientific American coverage of IMO 2024 breakdown P1/P2/P6 + P4

## Series status

4 of 26 done. Next up: #5 Harmonic / Aristotle.
