---
title: Three Erdős problems fell in one week. The gate is the breakthrough, not the proposer.
slug: erdos-problems-gpt-aristotle
date: 2026-12-18
tags: science; AI; math; interactive tool; How AI Invents New Math
summary: In January 2026 a GPT-5.2 Pro + Aristotle pipeline closed Erdős problems #728 and #729 and disproved #397, all Lean-checked. The pipeline — propose, formalize, exact gate, reuse — is the story. Lowest-hanging fruit, statement clarified, humans heavily in the loop.
---

Three Erdős problems fell in one week. Not because an LLM got smarter at math — because it finally had to pass a gate that can't be bluffed.

In January 2026, a pipeline closed three problems from Paul Erdős's catalogue:

- #728 — factorial divisibility, logarithmic gap — proved, Lean-checked
- #729 — same machinery, bounded large prime factors — proved, Lean-checked
- #397 — central binomial products — DISPROVED by an explicit infinite family

The pipeline is the story, not any single proof:

1. Propose → 2. Formalize → 3. Exact Gate → 4. Reuse

GPT-5.2 Pro proposes an informal proof. Harmonic's Aristotle formalizes it in Lean 4. The Lean kernel checks every step. No gaps, no sorry, no hand-waving. Survivors become infrastructure.

That is Method Rank 4 → 2 in this series: Frontier-LLM hypothesis + human filtering, upgraded by a verifier-in-the-loop gate.

## #728 — The logarithmic gap

Erdős asked: how large can the gap a+b-n get while a! b! still divides n! (a+b-n)! ?

The AI answer, written up as arXiv:2601.07421 (Sothanaphan, Jan 27 2026):

For any constants 0 < C1 < C2 and 0 < ε < 1/2 there are infinitely many triples (a,b,n) with εn ≤ a,b ≤ (1-ε)n such that a! b! | n! (a+b-n)! and C1 log n < a+b-n < C2 log n.

Reduction: divisibility of factorials is prime-by-prime. By Legendre, v_p(m!) = sum floor(m/p^k). By Kummer, v_p of a binomial = number of carries when adding in base p.

So the whole problem becomes: build a,b,n with carry-rich, spike-free base-p integers — many carries in the right places, no prime blowing up the valuation. GPT-5.2 Pro found that construction. Aristotle turned it into Lean. Terence Tao called it close to autonomous, though the statement first had to be clarified.

Operated by Kevin Barreto. Formalized by Boris Alexeev / Aristotle. First Erdős problem regarded as fully resolved autonomously by an AI system.

## #729 — The variant that proves reuse

#729 asks: for every C>0, is there a K such that infinitely many (a,b,n) have a+b > n + C log n and the denominator of n!/(a!b!) has no prime factor > K?

Barreto and Leeham fed GPT-5.2 the #728 proof and asked: modify it. After iterations between 5.2 Thinking, 5.2 Pro, and Aristotle, they got a full Lean proof. Same machinery, new target. That is what a pipeline is for — not one trick, but a reusable loop.

## #397 — The disproof that is even cleaner

#397 asked: are there only finitely many solutions to product_i binom(2 m_i, m_i) = product_j binom(2 n_j, n_j) with distinct m_i, n_j?

Neel Somani prompted GPT-5.2 Pro. In ~15 minutes of thinking it produced a parametric counterexample:

For any a ≥ 2, let c = 8a² + 8a + 1. Then: C(a) · C(2a+2) · C(c) = C(a+1) · C(2a) · C(c+1) where C(k) = binom(2k, k).

One identity, infinitely many a, infinitely many counterexamples. So: NO — not finitely many. DISPROVED (LEAN). Aristotle formalized it, Tao verified within ~24 hours.

Try it yourself in the tool below — Lab 2 checks the identity exactly with BigInt for any a you pick.

## Why this matters

Erdős left 1,221 problems. Most are not pillars — they are test cases with a price tag ($5,000 for #3, $1,000 for #20, etc.) and a public forum. That makes them perfect for industrialized proof production: clear statement, clear gate, fast feedback.

The #728/#729/#397 week shows the loop can now close named open problems without a human writing the proof. The human still prompts, clarifies the statement, iterates, and vets. But the proof itself — the part that used to be the whole job — was generated + verified by machine.

That is the shift from AlphaProof (search in Lean) to this: LLM proposes in English, verifier forces it into Lean, kernel decides.

Try the pipeline yourself — free tool in browser:

Tool: [Erdős Pipeline Lab — GPT-5.2 Pro + Aristotle](../erdos-problems-gpt-aristotle-mini/)

## Counter-evidence — what this does NOT prove

Read this before you hype it:

- Lowest-hanging fruit. Tao himself emphasized these are the most accessible Erdős problems, not central structural conjectures. #142 (r_k(N) asymptotics, $10,000), #52 sum-product, Erdős–Hajnal, Sidorenko-type problems are untouched — none closable by finite search, each needs reusable density-increment / entropy / regularity machinery.

- Statement had to be clarified. For #728, the statement first had to be clarified before the proof counted. A proof of the wrong formalization proves the wrong thing. Statement-against-source is still human. Mistranslation, not proof search, is now the dominant error mode wherever Lean is the gate.

- Human in the loop, heavily. Barreto operated the system, prompted, iterated between models, fed #728 proof into #729. Somani prompted #397. This is not a button you press and get mathematics. It is a human + LLM + verifier team.

- #397 was not as new as it looked. Later literature review found #397 is a variant of Problem 3 from Day 1 of the 2012 Chinese Team Selection Test for the IMO, and a Gemini / Aletheia case study found the same counterexample independently. The Lean proof is correct. The novelty claim is thinner.

- The Oct 2025 trap is the control case. Same pipeline family, opposite epistemic value: In Oct 2025, OpenAI's Kevin Weil posted GPT-5 had solved 10 previously unsolved Erdős problems. Within days, Thomas Bloom (erdosproblems.com) replied: dramatic misrepresentation — GPT-5 had found existing papers Bloom hadn't catalogued, not new proofs. Only the Lean/expert gate distinguishes #728 (new) from Oct 2025 (retrieval). Without that gate, an LLM will happily present literature search as discovery.

- No new theory. No new framework, no new pillar. The #728 construction is clever, not general. It does not give you a method for the next 100 Erdős problems, let alone for #142.

- Undisclosed compute / prompts / failure ledger. No full cost, no failure count, no reasoning traces in the writeup. How many prompts failed? How many near-misses? Unknown. Replication is "run the same pipeline and hope", not "read the proof".

- Bloom froze labels. On Oct 6 2026 Bloom froze open/solved labels and paused claims after a flood of unverified AI manuscripts. Claimed Sep-Nov 2026 Lean proofs for #3 ($5,000) and #20 sunflower ($1,000) have no human sign-off yet. Many 2025 solves were rediscoveries. Treat every tracker entry as Medium confidence unless Tao / Lean + human review confirms it.

Verdict: Best evidence yet that LLM → Lean is becoming routine infrastructure for closing named open problems. Not evidence that AI can do theory-building. The gate is the breakthrough, not the proposer.

## What to try in the tool

- Lab 1: Search for #728 triples yourself, see gap vs log n, click a row to see Kummer carries.
- Lab 2: Slide a for #397, watch c = 8a²+8a+1 make LHS = RHS exactly.
- Lab 3: Try to pass the Lean gate with a gap or a sorry — it fails. Try the Oct 2025 trap — proof passes, novelty fails.

## Sources

- arXiv:2601.07421 — Resolution of Erdős Problem #728: a writeup of Aristotle's Lean proof (Sothanaphan, Jan 27 2026)
- erdosproblems.com/728, /729, /397
- erdosproblems.com forum thread 728, Tao verification
- OpenAI Early science acceleration experiments with GPT-5 (Oct 2025 literature finds)
- Bloom response to Weil claim — dramatic misrepresentation
- Semi-Autonomous Mathematics Discovery with Gemini / Aletheia case study (Aug 2026) — #397 as 2012 Chinese TST variant

## Series status

Day 11 of How AI Invents New Math.
