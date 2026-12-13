---
title: Harmonic / Aristotle: The Prover That Doesn't Trust Itself
slug: harmonic-aristotle
date: 2026-12-12
tags: science; AI; math; interactive tool; How AI Invents New Math
summary: Aristotle didn't ask an LLM to sound right. It asked it to prove it — in Lean — or it doesn't count. Machine-verified Lean 4 proofs for 5 of 6 problems on IMO 2025, gold-medal-equivalent performance.
---

Aristotle didn't ask an LLM to sound right. It asked it to prove it — in Lean — or it doesn't count.

Harmonic (Palo Alto, co-founded by Vlad Tenev of Robinhood and Tudor Achim) built Aristotle as a math foundation model trained with reinforcement learning over 2 years. Its rule is brutal and simple: informal reasoning can brainstorm, but only a complete Lean 4 proof with no gaps, no sorryAx, counts as solved.

That rule produced the strongest verified result in this series so far.

## Headline: IMO 2025 Gold

Aristotle produced machine-verified Lean 4 proofs for 5 of 6 problems on IMO 2025 — gold-medal-equivalent performance. Gold for humans is a perfect score on 5 of 6. Aristotle's proofs are on GitHub.

It failed Problem 6, the hardest. It still beat AlphaProof's IMO 2024 silver (4/6, 28/42) on trust: every claimed solution was kernel-checked.

In March 2026, Harmonic released Aristotle Agent — an autonomous mathematician that turns English problems into formal proofs, runs up to 24 hours on larger tasks, and ranked #1 on ProofBench (Vals AI) by 15 points over the nearest competitor, per Harmonic.

## The 3 Subsystems — Why It's Not Just One LLM Call

### 1. Lean Proof Search — Monte Carlo Graph Search (MCGS)

A large transformer is both policy and value function. It proposes Lean tactics conditioned on proof state, history, and informal proof. Search uses PUCT, progressive widening, and AND/OR logic: a state is proven if ANY action succeeds, an action succeeds only if ALL its resulting states are proven. It prioritizes the bottleneck — the hardest child state first.

Key trick: equivalence merging. States equal in goals + context + variable names are merged. The hypertree becomes a hypergraph. Same proof state reached two ways is searched once, not twice. This is why it scales.

It also interleaves informal reasoning: hidden chain-of-thought + informal comments in the tactic output, co-evolved in RL. Comments persist so later steps can see earlier thinking.

### 2. Lemma-Based Informal Reasoning

Generate an informal proof, break it into lemmas, formalize each lemma into Lean, iterate on formal feedback. If a lemma fails, the informal proof is revised. This bridges the huge corpus of natural-language math to formal math.

Training used statement autoformalization (initial formalization → Lean REPL judging → correction), expert iteration on proofs found by search, and test-time training (TTT) — learning from its own experience at inference time.

### 3. Geometry Solver

Plane geometry solved outside Lean, AlphaGeometry-style, but still requires a machine-verified solution. Geometry is where pure tactic search struggles most — auxiliary constructions are the hard creative step.

## The Flywheel

Propose (LLM / policy proposes tactics + lemmas) → Exact Gate (Lean kernel accepts/rejects, no appeal) → Fast Feedback (pass/fail, tactic errors, value backup in ms-seconds) → Reuse (verified proofs become training data, lemmas become library, contributions to Mathlib).

Harmonic reports Aristotle made novel contributions to Mathlib, caught subtle mistakes in a popular textbook, and showed proficiency in category theory and homological algebra — broader than contest math.

## Try It Yourself — Free Tool

I rebuilt the core loop as a free browser tool you can run:

Tool: [Aristotle Mini — Verifier-in-the-Loop Prover](../harmonic-aristotle-mini/)

What it has:

- MCGS Prover: 3 theorems including distributivity (P ∧ (Q ∨ R)) → ((P ∧ Q) ∨ (P ∧ R)) from the Aristotle paper Fig 1. Run auto-search, watch nodes, merged equivalent states, value/visits. Click tactics — intro, cases, left, right, constructor, exact, apply, split. Wrong tactic = red Lean kernel rejection. All goals closed = green VERIFIED, no sorryAx.
- Lemma Decomposer: Paste informal proof, split into lemmas, formalize each, prove them, unlock main theorem.
- Verifier Lab: Paste Lean-like script, run verifier. It rejects sorry, sorryAx, admit, unclosed goals. Load buggy proof to see it fail.
- How It Works: The 3 subsystems + flywheel + counter-evidence.

Note: This is a teaching simulation with a small propositional checker that enforces the same rule as Lean — no gaps, no sorry — not the real Lean kernel.

## Counter-Evidence — What Aristotle Does NOT Prove

Don't let gold-medal fool you. The honest limits:

- **Failed P6:** The hardest IMO 2025 problem was unsolved. Gold-equivalent is 5/6, not 6/6.
- **Manual formalization gap:** In the IMO evaluation, initial translation of English statements to Lean still required human intervention. Aristotle Agent in March 2026 claims to close this, but the Oct 2025 paper's result relied on human-formalized statements. Statement fidelity is the binding constraint — a proof of the wrong formalization proves the wrong thing. This is the Xena / statement-mismatch critique that applies to all verifier-in-the-loop systems.
- **No conjecturing, no theory:** Aristotle solves given problems. It doesn't invent new frameworks, conjectures, or pillars. No downstream half-life like category theory or information theory yet.
- **Compute + cost undisclosed:** No full cost / failure ledger in the paper. Test-time training + 24h autonomous runs imply industrial compute. Not replicable by a laptop.
- **Narrow gate:** Only works where Lean + Mathlib can express the problem and check it fast. Physics, messy real-world specs, and unformalizable problems are out of scope. Harmonic's expansion to software/hardware verification (compiling C/Verilog to Lean via proprietary compilers) is promising but the compilers themselves are unverified — single-run limits stem from proof scripts requiring 10-100x more code than source, per Harmonic.
- **ProofBench is vendor-benchmarked:** #1 by 15 points is Harmonic-reported on Vals AI's ProofBench. Independent replication (e.g. ArXivLean) found Aristotle does not outperform one-shot baselines in some settings and runs on its own infrastructure with unknown tools. Treat ranking as directional, not gospel.
- **Hallucination-free is scoped:** CEO Tudor Achim's claim is "within quantitative reasoning domains Aristotle supports, we guarantee no hallucinations" — because the verifier checks. Outside those domains, or if the formalization is wrong, the guarantee evaporates. Hallucinations are still the idea generator; verification is the filter.
- **Unreadable proofs:** Machine-found Lean proofs are often long, ugly, and uninsightful. They prove, they don't explain.

Verdict: Highest trust per result in this series so far — verifier-in-the-loop is the only loop where a pass means the statement as formalized is true. But trust is only as good as the formalization, and Aristotle still needs humans to state the problem correctly and to turn proofs into understanding.

## Sources

- Harmonic Team, Aristotle: IMO-level Automated Theorem Proving, arXiv:2510.01346, Oct 2025
- Harmonic Aristotle IMO 2025 proofs — github.com/harmonic-ai
- Harmonic Aristotle Agent launch, March 2026 — ProofBench via Vals AI
- TechCrunch / VentureBeat / EE Times coverage of Harmonic expansion to formal verification for software/hardware, Oct 2026

## Series status

This is 5 of 26 in the How AI Invents New Math series. Next: #6 Family 379 — Euclidean tensor prices.
