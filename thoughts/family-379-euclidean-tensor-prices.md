---
title: Family 379 — Euclidean Tensor Prices: A New Costing Language for Tensors
slug: family-379-euclidean-tensor-prices
date: 2026-12-13
tags: science; AI; math; interactive tool; How AI Invents New Math
summary: A bit shared between two sites costs their Euclidean distance; a bit shared among any finite set costs the normalized mean width of their convex hull. Family 379 prices tensors geometrically — and claims omega = 9/4. Upper bound solid, lower bound unreviewed.
---

Family 379 didn't just claim a number. It claimed a new costing language for tensors — and then used it to price everything else.

On Nov 24, 2026, OpenAI's openai/math dropped Family 379: seven manuscripts, 533 pages in the full Nov 24 release, anchored by an 86-page paper: "Euclidean geometry in the asymptotic spectrum of tensors."

## The headline in one line

A bit shared between two sites costs their Euclidean distance. A bit shared among any finite set of sites costs the normalized mean width of their convex hull — for three sites, half the perimeter of their triangle.

That is Theorem 1.1, Euclidean prices.

Why does that matter? Because Strassen's asymptotic spectrum already gave us a way to assign a number F(T) to every tensor — monotone under restriction, multiplicative under tensor product, additive under direct sum, normalized so a single product costs 1. Take log2 F(T) and call it a price. Products add prices. Restrictions only decrease price. A network that builds a tensor must pay at least the price of its output.

Family 379 says: you can choose those prices to be Euclidean. Distance prices pairwise sharing. Mean width prices shared sharing.

Two sites: cost = distance. Three sites A, B, C: cost = (d_AB + d_BC + d_CA) / 2 = half perimeter = normalized mean width.

Price depends only on labelled distances, is homogeneous under dilation, invariant under isometries, and unchanged by adding unused sites.

Then the geometry becomes a reusable comparator: "This geometry lets the companion papers compare a tensor with the networks that produce it."

Seven manuscripts apply the one framework:

- Euclidean geometry in the asymptotic spectrum of tensors (foundational pricing paper)
- Valiant's hierarchy separations — Paths, trees and grids separate VF, VBP, VP, VNP
- Circuit lower bounds for Hamiltonian cycle and the permanent
- Logarithmic exponent of finite Fourier transforms — exponent 1/2
- Logarithmic exponent of integer multiplication on tapes — n (1 + log n)^(1/2 + o(1))
- The matrix multiplication exponent is nine fourths (omega = 9/4 exactly, dual exponent alpha = 1/2)
- An exponential bound for sunflowers (fixed-petal Erdos-Rado)

## Try It Yourself — Free Tool

I rebuilt the core as a free tool you can run in your browser:

Tool: [Euclidean Price Lab — Family 379](../family-379-euclidean-tensor-prices-mini/)

It has a Price Calculator (drag sites, see convex hull, mean width, price per bit live), a Triangle vs Tripod comparator (where 9/4 comes from), and a Matrix Multiplication Exponent Explorer (n^2 vs n^2.25 vs n^2.371 vs n^2.807 vs n^3, plus the claimed per-size bound ceil(n^(9/4)/2) gates).


## How the 9/4 argument works — in plain language
The matrix multiplication tensor T_n is three wires i, j, k joining sites A, B, C in a triangle, each carrying log2 n bits.

A rank decomposition with r terms builds the same tensor from one label shared by all three sites. Pricing both sides:

(perimeter) * log2 n <= D * log2 r

where D is the price per bit of the shared label.

A geometry with a large ratio perimeter / D forces r to be large.

Euclidean triangle alone gives ratio exactly 2: equilateral triangle side 2, perimeter 6, D = 3 (half perimeter), ratio = 2. That only recovers omega >= 2.

The 9/4 comes from the tripod. Tips 2 apart, if a shared label costs 8/3 per bit there, ratio = 6 / (8/3) = 9/4.

The paper argues by contradiction: a matrix product with exponent below 9/4 would make prices rigid enough to compress tensor networks for one specific task — checking whether words in each of several lists are all distinct — below a lower bound it proves for that task. Most of the 111-page matrix paper, plus the 86-page geometry companion, builds that compression.

New machinery invented en route, per the paper:

- Price formalism: spectral points recast as log-scale prices
- Mean-width pricing, identified with Bryant-Tupper mean-width diversity (2014), including a flat diagonal uniqueness law (Thm 5.3)
- Optimal-transport lemmas: gathering cost as weighted-median (Thm 3.1); multi-marginal Kantorovich bound with LP-duality certificates (Prop 3.3)
- Geodesic / CAT(0) structure: four-point inequality for crossing wires forces complete geodesic spectral spaces to be CAT(0) (Thm 4.3), yielding flats of every finite dimension
- Compression / self-evaluating grid argument excluding approximate cube corners; concentration on high-dimensional frames gives one isometry-invariant system
- Copying inequality / submodularity (Prop 5.2): appending a copy of a shared index inside the convex hull costs exactly zero — the lemma making sunflower and matrix applications quantitative
- The extra quarter: equilateral-triangle vs tripod placement with identical pairwise distances are distinguished by price; the tripod branch point pushes the exponent argument to 9/4
## Counter-Evidence — What Family 379 Does NOT Prove
Do not let the headline fool you. The honest limits are in the papers, the Lean scope notes, and the outside checks:

Two halves, very different standing. Upper bound omega <= 9/4: OpenAI Oct 2 preprint over C, independently reproved within weeks by Houxi Lu (every characteristic), Amanov / van den Berg / Zuiddam (full exposition over every field, plus proof these ingredients cannot give below 9/4), Dogan / Lysikov / Sakabe / Walter, and Uznanski for rectangular. That half is as close to established as a two-month-old result can be. Lower bound omega >= 9/4: no independent expert review reported as of late Nov 2026. Treat as serious, partly machine-checked claim, not settled fact.

Lean covers only part. Foundational paper only on a convex Euclidean chart with jointly convex diagonal prices; shared-bit price identified with normalized mean width there. Matrix paper: Lean proves exponent 9/4 for division-free circuits computing formal polynomial identities over every field. Per-size bound ceil(n^(9/4)/2) gates is NOT formalized. Division case is claimed in scope doc, not independently rerun / reviewed. A Lean check is not a human review: it shows the Lean theorem follows, not that the Lean statement matches what mathematicians mean by omega.

Correlated failure risk. Lower bound rests on the same Euclidean tensor geometry used the same week to claim VP != VNP, plus an unreviewed companion. If that framework has a gap, several results fall together.

Existence, not construction. Theorem 1.1 is an existence proof for Euclidean prices. Known explicit spectral points — grouped singleton quantum functionals, Strassen support functionals, laminar quantum extensions — produce only clustered-star and finite tree pseudometrics on wires, per follow-up work. No explicit Euclidean spectral point is exhibited. CAT(0) but not Euclidean for the rank metric in related work.

Mean width was not invented here. Bryant and Tupper defined mean-width diversity in 2014. The new part is identifying it as the diagonal price in this system and building a compatible pricing system around it. Community revision Dec 10, 2026 added those citations after the original omitted them.

OpenAI's own track record in this release: On Oct 7, 2026 OpenAI withdrew three manuscripts after a sign error invalidated a cancellation argument and broke two dependent papers, and revised 14 others. Xena Project critique: of ~290 papers with Lean code, ~38 do not state or prove their main theorem. Lean-checking a file is not Lean-checking the PDF's claim; statement-matching is a separate human task.

No reasoning traces for Families 379/380; no human check claimed; unrefereed as of late Nov 2026. No full cost / failure ledger. Average ~3 hours ChatGPT Pro thinking compute per kept result across ~4,000 problems posed — repo-wide figure, not a proof of correctness.

Model is narrow. Formal arithmetic circuits, outputs must match as identities, even over finite fields. No claim about Word-RAM / bit-level integer algorithms, GPU code, memory, or constants. Asymptotic only: no size where it beats today's methods. Practical libraries still use schoolbook or Strassen because constants in asymptotic constructions are enormous.

Conflict noted in the paper itself: finite-size bound conflicts with Zhi-Wei Sun's unrefereed Sept 2026 preprint arXiv:2610.13971. That is a flag for a referee, not a resolution.

Generativity signal, honestly hedged: the earlier Oct 2 claim omega <= 9/4 over C was independently re-derived within weeks by three outside groups, and Baitian Li recast the core as a general untwisting lemma for semidirect sums of tensors — humans are already extracting reusable lemmas. The Nov 24 exactness / lower-bound claim had no outside replay found as of Nov 27, 2026, and whether its cost model coincides with standard omega is exactly what a referee must check.

Verdict: Best new costing language in this series — if it holds, it is a framework other results are built on, not just a result. But until an independent expert checks the list-distinctness lower bound and the compression argument, and checks that the Lean statement matches the paper's definition of omega, treat omega = 9/4 as: upper bound solid, lower bound unreviewed.

## Sources

 github.com/openai/math Family 379, Euclidean geometry in the asymptotic spectrum of tensors (Nov 24, 2026), The matrix multiplication exponent is nine fourths (Nov 24, 2026), oai-math-revised community notes Dec 10, 2026, TechMeasured Nov 26, 2026, Quantum Research Center Nov 26, 2026, lowrank.github.io, mathcommunity.github.io/oai-math-revised.

## Series status

This is 6 of 26 in the How AI Invents New Math series.
