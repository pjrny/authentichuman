---
title: The grid was wrong. An AI found a richer way to pack unit distances.
slug: openai-unit-distance-disproof
date: 2026-12-17
tags: science; AI; math; interactive tool; How AI Invents New Math
summary: For 80 years the square grid was believed essentially optimal for unit distances. In May 2026 an OpenAI reasoning model disproved Erdős's conjecture by replacing Gaussian integers with richer number fields — u(n) ≥ n^{1+δ}, with Sawin's explicit δ = 0.014. No drawable construction, tiny δ, compute undisclosed.
---

Put n points in the plane. How many pairs can be exactly 1 apart?

Call that maximum u(n). A line gives n-1 pairs. A square grid gives about 2n. Erdős's 1946 construction — a rescaled square grid, understood through Gaussian integers — gives n^{1 + C / log log n}. Since log log n → ∞, the extra term → 0. For 80 years the belief was: the grid is essentially optimal. Erdős conjectured u(n) ≤ n^{1+o(1)}.

On May 20, 2026, OpenAI announced an internal general-purpose reasoning model had disproved it.

The result: there exists a fixed δ > 0 such that for infinitely many n, u(n) ≥ n^{1+δ}.

Not a nudge. A polynomial improvement. The o(1) that was supposed to vanish is replaced by a constant that stays.

## What the AI actually did

It did not search thousands of point sets. It did not run an evolutionary loop with an evaluator.

According to OpenAI, the proof came from a new general-purpose reasoning model — not a system trained specifically for mathematics, not scaffolded to search proof strategies, not targeted at this problem. It was evaluated on a collection of Erdős problems. On this one, it produced a proof in essentially one shot.

The core move was a change of number system.

Erdős's grid can be understood through Gaussian integers: numbers a + bi, with a, b integers. They have unique factorization, and only 4 units: ±1, ±i. Those 4 units are why the grid is thin — each point has few ways to be exactly 1 away from another point in the algebraic sense.

The AI proof replaces Z[i] with richer algebraic number fields of increasing degree. Richer fields have more units, more symmetries, more ways for differences to have length 1. Take algebraic integers in such a field, use the Minkowski embedding to map them to a lattice in high-dimensional Euclidean space, take lattice points in a bounded region (polydisc / ball / product of intervals in different versions), then project to the plane via a chosen field embedding and rescale. If the field is chosen right, the projected set keeps many unit-distance pairs.

The hard part is: do such fields exist, with arbitrarily large degree and the right splitting / unit structure?

That is where infinite class field towers and Golod–Shafarevich theory come in. Those tools — well-known to algebraic number theorists, surprising in discrete geometry — guarantee the towers exist. The AI did not invent Golod–Shafarevich. It saw that it applied here.

## The numbers

- Lower bound before: Erdős grid, n^{1 + C / log log n} — barely superlinear.

- New lower bound: n^{1+δ}, fixed δ > 0, infinitely many n.

- Explicit δ: the original AI proof gave no explicit δ. Same day, Will Sawin (Princeton) refined it to δ = 0.014. So: u(n) ≥ n^{1.014} infinitely often.

- Upper bound still: O(n^{4/3}) by Spencer–Szemerédi–Trotter (1984), essentially unchanged since. The gap is now [1.014, 1.333] in the exponent — still huge.

- At n = 1,000,000: grid-style ~ n^{1+small} is only modestly above n. n^{1.014} is ~1.21× n in the exponent sense — actually n^{0.014} ≈ 1.21 at 1e6, and it grows: at n = 1e12, n^{0.014} ≈ 1.47. Small δ, but polynomial means the ratio keeps growing, unlike the grid's C / log log n which shrinks.

- Pass@1: OpenAI reported ~0.48–0.50 at maximum reported test-time compute, with exact compute undisclosed and axis on log scale. The abridged chain-of-thought PDF is ~113k tokens (PNAS estimate, lower bound).

## Why humans believed the grid

Three reasons, all reasonable:

- The grid bound had not moved since 1946.

- The upper bound n^{4/3} had not moved since 1984.

- For non-Euclidean distances, Matoušek and Alon–Bucic–Sauermann had shown most distances do obey the conjecture. That was evidence the Euclidean case should too. It was wrong.

As Thomas Bloom wrote in the companion note: this shows there is a lot more that number-theoretic constructions have to say about these sorts of questions than we suspected — and the number theory required can be very deep.

Tim Gowers called it a milestone in AI mathematics. Arul Shankar: current models go beyond helpers — they are capable of having original ingenious ideas and carrying them out.

## What happened next — the fastest human follow-up in the series

Same day: Sawin made δ explicit (0.014). Same day: a 9-author companion — Alon, Bloom, Gowers, Litt, Sawin, Shankar, Tsimerman, Wang, Wood — published a human-verified, simplified, generalized version (arXiv:2605.20695, Remarks on the Disproof). Later: Lean formalization followed. Oct 26, 2026 (PNAS): a public GPT-5.5 Pro agent, with a simple problem-agnostic pipeline — brainstorm, execute, review — produced correct or essentially correct disproofs in 8/8 independent trials, web search disabled, average 106.7k reasoning tokens per trial. Because GPT-5.5 Pro was released nearly a month before OpenAI's announcement, that evaluation is free from data contamination. The 8 proofs were diverse, not copies of the OpenAI proof. A Claude Mythos agent (Alpöge) also independently disproved it, via mixed-signature fields instead of CM fields.

That replication matters: it turns a one-lab, one-model anecdote into a reproducible capability — at least for this theorem, with this prompt shape.

## Counter-evidence — what this does NOT show

- No explicit construction you can draw for huge n. The proof is existence via towers. It does not hand you coordinates for n = 1e9. The tool in this post is a teaching simulation for small n, not the real construction.

- δ is tiny. 0.014 is a proof that the conjecture is false, not a practical way to pack points. The upper bound n^{4/3} is still far away. We still do not know the true growth rate.

- The original AI proof gave no explicit δ. Humans supplied that. Humans also supplied the verification, simplification, Lean formalization, and the PNAS replication design.

- Compute undisclosed. OpenAI published pass@1 vs log test-time compute, but not the absolute compute. You cannot reproduce the original run from the blog post alone. The PNAS agent is the reproducible version — and it was given the theorem statement to prove, i.e. told the conjecture is false. In the PNAS paper's own words, if it were unknown whether the conjecture is true or false, you would run the agent twice (prove + disprove), roughly doubling compute.

- No new theory. Experts judged it brilliant execution / recombination of classical ideas — Golod–Shafarevich, class field towers, Minkowski embedding — not a new field. Bloom's verdict was moderated yes: we understand discrete geometry better, but the bridge is the news, not a new pillar.

- Least reproducible method in the series. In the How AI Invents New Math ranking, this is Method Rank 4: frontier-LLM hypothesis + human filtering. Highest single-theorem impact, weakest gate. Contrast AlphaEvolve (exact evaluator, every step checked) or AlphaProof (Lean kernel). Here the gate was human experts reading a long proof.

- Do NOT conflate with October 2026. A separate OpenAI bulk release in Oct 2026 claimed the plane is not 5-colorable (Hadwiger–Nelson χ ≥ 6), with a Lean formalization. That is a different problem (coloring, not counting pairs), different claim, different verification status. The May disproof is about u(n) growth. Keep them separate.

- The PNAS agent's system prompt said: The provided theorem was recently proved, and the result is now accepted. That is a hint. It does not invalidate the replication, but it is not the same as an agent independently deciding a conjecture is false from scratch.

## The most valuable part, made into a tool

The reusable idea is not the δ. It is: change the number field, change the units, change how many unit differences you can get.

Tool: [Unit-Distance Lab — From Grid to Richer Fields](../openai-unit-distance-disproof-mini/)

- Growth Race: slider n from 10 to 1e12, compare Line, Square grid, Erdős Gaussian, AI / Sawin n^{1.014}, Upper bound n^{4/3}. See the ratio AI/Grid grow polynomially while the grid's extra exponent shrinks.

- Build & Count (exact gate): build Square Grid, Gaussian Disk, Triangular / Eisenstein, or Random sets up to ~180 points, count exact unit pairs by brute force, see pairs, pairs/n, pairs / n^{1.014}. Gaussian has 4 units, Eisenstein has 6 — more units, more neighbours at distance 1.

- Field Intuition: pick Gaussian, Eisenstein, CM field, or Infinite tower. See degree, units, Minkowski embedding idea, and why Golod–Shafarevich is needed to guarantee the tower exists.

## Sources

- OpenAI, An OpenAI model has disproved a central conjecture in discrete geometry, May 20, 2026 — openai.com/index/model-disproves-discrete-geometry-conjecture/

- Alon et al., Remarks on the Disproof of the Unit Distance Conjecture, arXiv:2605.20695 — human-verified companion, 9 authors incl. Gowers, Alon, Sawin, Wood

- PNAS 2026, Autonomous disproofs of the Erdős unit distance conjecture with GPT-5.5 Pro, 123 (44) e2621541123 — 8/8 trials, 106.7k reasoning tokens avg, brainstorm-execute-review

- Sawin refinement: δ = 0.014 explicit

- Spencer–Szemerédi–Trotter 1984 upper bound O(n^{4/3})

- Brass–Moser–Pach, Research Problems in Discrete Geometry (2005) — calls it possibly the best known problem in combinatorial geometry

## Series status

Day 10 of How AI Invents New Math.
