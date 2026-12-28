---
title: Neural surrogates predict without explaining. Hand-written simulators explain, but take months. AutoSim has a coding agent write the whole simulator as readable code — then revises it against measurements.
slug: autosim
date: 2026-12-27
tags: science; AI; math; interactive tool; How AI Invents New Math
summary: AutoSim (Sakana AI) introduces programmatic regression: a coding agent writes complete, executable simulation programs — equations, boundaries, discretization, fitted parameters — and revises them against measurements. Lowest median terminal prediction error on 9 of 20 datasets; no new laws claimed, and physical plausibility is not in the automated gate.
---

Neural surrogates can predict a physical system without explaining it. Hand-written simulators explain it, but take months to build and tune. AutoSim asks: what if a coding agent writes the whole simulator — equations, boundaries, discretization, fitted parameters — as readable code, then revises it against measurements until its rollout matches the data?

## What it is

AutoSim, from Sakana AI (Wilson, Lange, Kulanthaivelu, Druga), introduces programmatic regression: the search for complete, executable simulation programs that reproduce observed dynamics.

It is not symbolic regression with a fixed solver scaffold. It is not a black-box neural surrogate. The artefact is source code a scientist can run, read, edit, ablate, and port.

Loop, up to 30 rounds in the paper's setup:

- Selection — agent picks a parent program from a branching tree in an SQLite knowledge base, using prior analyses
- Modification — agent edits equations, boundary rules, discretization, or parameter fitting
- Evaluation — framework runs the candidate in an isolated, read-only process, fits parameters on training data, scores autoregressive rollouts on held-out validation windows
- Analysis — agent describes what improved or missed the data

To apply it to a new problem you need three pieces: data splits + a rollout interface (single required entry point rollout, optional fit(train)), domain-relevant metrics (evaluation sits outside the candidate program, so you can score conservation, spectra, wake behaviour, forecast skill), and domain context (papers, hypotheses, or a baseline simulator seeded into the knowledge base).

Works with seven coding agents: Claude Code, Codex CLI, Gemini CLI, OpenCode, Pi, Cursor CLI, Antigravity. Code released Apache-2.0 alongside the paper, Dec 9, 2026.

## Evidence

Paper: arXiv:2612.11280, submitted Dec 7, 2026, v2 Dec 9, 2026. Tested on 20 physical datasets spanning acoustics, reaction-diffusion, fluid dynamics, and compressible flows, vs neural surrogates (DISCO, FNO, CNext U-Net, U-Net), symbolic regression (PySR, SymTorch), and evolutionary program search.

Headline: lowest median terminal prediction error among compared learned methods on 9 of 20 datasets. Leads on correlation duration and long-horizon error (t+32 and final step). Two of the 20 are measured flow recordings from RealPDEBench.

Manual audit of 3 generated solvers identified the physical terms and numerical schemes they implement — the basis for the interpretability claim. Formative interviews with 13 scientists: trust requires checking physical plausibility alongside accuracy, tracking changes across versions, and testing on independent data.

Collaborator directions named by Sakana: El Niño forecasting with JAMSTEC (compact oscillator models of SST, wind stress, subsurface heat), ant navigation with University of Toulouse (mechanistic models of visual orientation), robot finger dynamics with RSI Lab (readable joint dynamics from recorded motion + torques, tested on held-out recordings).

## Why it matters in this series

AutoSim sits in the empirical / approximate-gate tier, not the exact-gate tier. Its gate is execution against measurements, scored by prediction error. That is real feedback, but noisy truth — unlike Lean, a deterministic checker, or an immutable scalar metric.

Its most valuable part is the artefact choice: a readable program, not a weight file. Every candidate is code + evaluation record, so a researcher can ablate individual terms, port compact closures into community simulators, and feed what was learned back into the next search. That is reuse a black box cannot offer.

## Try it yourself

I rebuilt the loop as a free tool you can run in your browser:

Tool: [AutoSim Programmatic Regression Lab](../autosim-mini/)

Three labs: Programmatic Regression Simulator (4 systems, up to 30 iterations, live best-program code, rollout-error + trajectory charts, branching counts), Plausibility Gate (a cheating candidate that fits a short window but fails long-horizon / plausibility), and Evidence Decoder (how 9 of 20 shrinks under held-out + plausibility + replication + tie + audit rules). The simulator uses simulated trajectories and candidate programs to teach programmatic regression; it is not a live connection to Sakana AutoSim, Claude Code, Codex, or a real physics solver.

## Counter-evidence — what it does NOT prove

9 of 20 is not majority dominance. A tie counts for each tied method in Sakana's per-dataset chart. 9 wins means 11 datasets where another method was at least tied / better.

No new laws or proofs claimed. No new physical law discovered, no theorem proved. The claim is better long-horizon simulators, in readable form.

Preprint, unrefereed, self-reported. Baselines, compute, and code availability were unverified in the original Dec 7-8 check. No independent replication as of this writing.

Physical plausibility is NOT in the automated gate. The gate scores rollout error. Plausibility was checked only by post-hoc human audit of 3 solvers. A program can fit a window with wrong physics and still pass the automated gate — the exact failure the Plausibility Gate in the tool demonstrates.

Interpretability rests on 3 audited solvers out of the whole search. 3 of N is a sample, not a guarantee that every returned program is physically meaningful.

Cost is high: README-reported roughly 0.7 to 1.8 million tokens per round depending on model. Long-horizon accuracy is bought with agent compute, not a cheap closed-form discovery.

One test window per dataset in the rollout figure; the paper reports all test windows and all 20 datasets — do not read the figure as the full evaluation.

The 13-scientist interviews are formative, not a validation study. They say what trust would require — plausibility checks, version tracking, independent data — not that AutoSim already satisfies it in production use.

## Verdict

Best for: turning trajectory data into a first readable simulator you can inspect, edit, and steer — especially where governing models are incomplete or actively studied. Worst for: trusting rollout error alone as physical truth, or counting 9 of 20 as dominance. Require held-out + longer-horizon + plausibility + replication before a returned program becomes a claim about nature.

## Sources

arXiv:2612.11280 (Wilson et al., Dec 7 / v2 Dec 9, 2026); Sakana AI AutoSim blog / project page; How AI Invents New Math file, AutoSim entry.

## Series status

22 of 26 — How AI Invents New Math.
