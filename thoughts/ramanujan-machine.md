---
title: The Ramanujan Machine didn't prove anything. It guessed beautifully.
slug: ramanujan-machine
date: 2026-12-19
tags: science; AI; math; interactive tool; How AI Invents New Math
summary: The Technion's Ramanujan Machine enumerates polynomial continued fractions, matches them to pi, e, Catalan's G and zeta(3), and calls the match a conjecture. Dozens of hits, 38 later proved by humans — and a 586-billion lesson in why numeric match is not proof.
---

The Ramanujan Machine didn't prove anything. It guessed beautifully — and made humans do the proving.

In 2019-2021, a team at the Technion — undergraduates led by Gal Raayoni, Shahar Gottlieb, Yahel Manor and others under Ido Kaminer — built a system named for Srinivasa Ramanujan, the mathematician who famously wrote down formulas without proofs.

The Ramanujan Machine does one thing, relentlessly:

Enumerate polynomial continued fractions. Evaluate them numerically. Match them to famous constants. Call the match a conjecture.

A Polynomial Continued Fraction (PCF) looks like this:

a0 + b1 / (a1 + b2 / (a2 + b3 / (a3 + ...)))

where a(n) and b(n) are polynomials in n. Pick small integer coefficients for those polynomials, evaluate to 30 terms, and you get a number. If that number equals pi, e, Catalan's G, or zeta(3) — or a simple rational transform of one — you have a candidate formula.

That is the whole trick. No understanding. No proof. Just brute-force pattern-matching at scale.

And it worked. The Nature paper (Nature 590, 67-73, 2021) reports dozens of well-known plus previously unknown continued fraction representations for pi, e, Catalan's constant, and values of the Riemann zeta function.
## The famous hits
1. e, the simplest: e = 3 + (-1) / (4 + (-2) / (5 + (-3) / (6 + (-4) / (7 + ...)))) a(n) = n+3, b(n) = -n

2. e/(e-2): e/(e-2) = 4 - 1 / (5 - 2 / (6 - 3 / (7 - 4 / (8 - ...))))

3. 4/(pi-2): 4/(pi-2) = 3 + 13 / (5 + 24 / (7 + 35 / (9 + 46 / (11 + ...))))

4. 4/(3*pi-8): 4/(3pi-8) = 3 - 11 / (6 - 23 / (9 - 35 / (12 - 4*7 / (15 - ...))))

5. 24/pi^2 — the showpiece, unproven at publication: 24/pi^2 = 2 + 701 + 81^4 / (2 + 712 + 82^4 / (2 + 723 + 83^4 / (...))) Here a(n) = 2 + 7n*(n+1), b(n) = 8*n^4

6. 8/(7*zeta(3)) — Apéry's constant: A PCF with similar polynomial shape, unproven at publication. zeta(3) = 1.2020569... is famously irrational (Apéry 1978) but its continued fraction structure is still mysterious — exactly why a machine guess matters.
## How it searches — Meet-in-the-Middle
Two algorithms in the paper:

MITM-RF (Meet-In-The-Middle Regular Formulas): Enumerate the left side — a rational transform (c0 + c1eta) / (c2 + c3eta) of a constant eta — to low precision (say 10 digits) and store in a hash table. Enumerate the right side — PCFs — to the same low precision. Look for matches. Re-evaluate survivors at higher precision to kill false positives.

Gradient Descent tailored to continued fractions: Optimize polynomial coefficients to minimize error against the target, using the recurrent structure of PCFs.

Both are based on matching numerical values. The paper says it plainly: they conjecture formulas without providing proofs and without requiring prior knowledge of any underlying mathematical structure.
## Why this is in the series
Ramanujan Machine is the purest form of one discovery style in this series:

Data-driven conjecture mining.

Compare it to the others:

FunSearch / AlphaEvolve: evolutionary search + exact evaluator = verified constructions
AlphaProof / Aristotle: verifier-in-the-loop = proof or nothing
Ramanujan Machine: numeric match = conjecture, proof left to humans

It manufactures targets. Humans convert them to knowledge.

And humans did. A follow-up paper proved 38 Ramanujan Machine conjectures by solving the equation in two ways, using a differential equation or Petkovsek's algorithm. An independent audit in 2026 found 39 rows decided, 38 survive as printed, 1 refuted with a correction certified. That is a good hit rate for guessing — but it took human proof to turn guesses into theorems.
## Try it yourself — free tool
Tool: [Ramanujan Machine Mini — Conjecture Hunter](../ramanujan-machine-mini/)

In the tool:

Hunter: Pick pi, e, Catalan G, zeta(3), ln2, sqrt2, phi, pi^2. Run Meet-in-the-Middle search over small integer polynomial coefficients, see hits, error, depth stability.
Gallery: Verify the 6 famous conjectures above — slide depth 5 to 100, watch error collapse (or not).
False-Positive Lab: See why numeric match is not proof. Run random PCFs at low precision, re-check at high precision, watch most hits evaporate.
## Counter-evidence — what the Machine does NOT prove
Read this before you hype it:

1. No proofs, by design. It produces conjectures without exactly knowing why they're true. The Technion team said so. Proving is outsourced to humans. A conjecture that stays unproven is not a result, it's a to-do.

2. Numeric match ≠ truth — the 586 billion lesson. A 2026 GPU-accelerated re-search exhaustively searched 586 BILLION equal-degree polynomial CFs through degree 8. It found 7,030 "transcendental hits" at double precision. Re-checking at 100-digit precision with PSLQ showed ALL 7,030 were false positives. Double precision lies. If you only check to 10 digits, you will hallucinate formulas.

3. Limited to one shape. Only PCFs. If the truth isn't a polynomial continued fraction, the Machine will never find it. No series, no integrals, no general functions, no theory.

4. No why. It doesn't explain why 24/pi^2 has that 8*n^4 pattern. It doesn't connect to modular forms, hypergeometric functions, or anything else. Ramanujan himself had intuition — this has enumeration.

5. Many hits are rediscoveries. Dozens of outputs were well-known formulas. Novelty has to be checked against literature, not just against the hash table. The Oct 2025 lesson from the Erdős project applies here too: proof-correct / numerically-correct is not the same as new.

6. Human labor is the bottleneck. The paper itself notes: computational power AND proving power (time spent by an intelligent being trying to prove or refute) are key assets. The Machine makes the bottleneck worse in one sense — it generates more conjectures than humans can prove.

7. Not autonomous science. No experiment, no closed loop, no verifier. Compare to AlphaProof: Lean kernel says yes/no. Here, the gate is "matches to 10 digits, maybe." That's a soft gate.

Verdict: Best in this series at manufacturing beautiful targets cheaply. Worst in this series at telling you which targets are true. Use it as a conjecture generator, not an oracle. Always re-check at higher precision, always demand a proof.
## Sources
Raayoni et al., Generating conjectures on fundamental constants with the Ramanujan Machine, Nature 590, 67-73 (2021), DOI 10.1038/s41586-021-03229-3, arXiv:1907.00265
Proof and generalization of conjectures of Ramanujan Machine — proves 38 conjectures via differential equation / Petkovsek's algorithm
Ramanujan Machine continued-fraction sheets audit, 2026 — 39 decided, 38 survive, 1 refuted with correction
GPU-accelerated re-search note, 2026-04-07 — 586B equal-degree PCFs, 7,030 double-precision hits, all false positives at 100-digit PSLQ
New Scientist: Computer attempts to replicate the dream-like maths of Ramanujan — "produces conjectures without exactly knowing why they're true"
Zeilberger Opinion: some conjectures new, some still unproved; machine does what Ramanujan excelled at — make interesting conjectures

## Series status

Day 12 of How AI Invents New Math.
