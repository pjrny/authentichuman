---
title: Calibrate Then Optimize — Fit the Simulator, Then Give Every Bloc Its Own Lever
slug: calibrate-then-optimize-20261222
date: 2026-12-22
tags: resources; data; free-api; simulation; political; economic
summary: W394 + W393 paired deep dive — differentiable calibration from observed flows, then per-agent policy optimization — with a local toy tool, a W393 replay, a 2024 popular-vote backtest where heterogeneity overfits, and niche scenarios.
---

Local draft, unpushed. Door name (Lab vs Resources & Tools) and posting
approval mode still pending; nothing here is published.

## The two papers (checked)

- **W394 — Hamid et al., "A differentiable model of supply-chain shocks"**
  (arXiv:2511.05231). JAX supply-network ABM (~1,000 firms), GPU +
  automatic differentiation, generalized variational inference for
  calibration over thousands of parameters; >3 orders of magnitude speedup
  vs non-differentiable baselines claimed. Workshop paper (NeurIPS 2025
  Differentiable Systems workshop); validation on synthetic data.
  https://arxiv.org/html/2511.05231v1
- **W393 — Soykan et al., "Differentiable Agent-Based Modeling for
  Multi-Echelon Supply Chains"** (arXiv:2611.10999, 2026-11-07).
  Backprop-through-time tunes each agent's target level; 10,000 policies,
  53% cost reduction vs scalar baseline claimed; recovers newsvendor
  optima unsupervised. CC BY-NC-ND per the drop: re-implement the
  mechanic, do not reuse text/figures commercially.
  https://arxiv.org/abs/2611.10999
- **Counter-read (checked):** a PREreview of W393 argues the 10,000 agents
  are independent (scale claim says little about supply chains), the
  reported high-group optimum 17.7 looks wrong vs the Poisson 0.91
  quantile ~20 (learned 20.1 matches the quantile), and the
  interpretability experiment recovers what was built in.
  https://prereview.org/reviews/7b5dda85-fe4f-461e-a3f1-6033fe0b7734

Drop buckets today (18 items, 7 buckets): political (PoliticalSim
arXiv:2611.39340; electoral mixture models), economic (MADS/DABS
arXiv:2612.22657; MA-BPTT arXiv:2612.29267), generic (Flow-Lenia
morphogenesis; zero-shot LLM cyclone null), business (Concordia Island;
interaction-vs-placebo null W167), math-economic (digital-twin error
distributions; ForecastGym), math-political (Schelling 1971; Tetlock
2005), APIs/datasets (SwingState HF; VotePredictor API; Census ACS API;
Polling Forecast downloads). Items are leads from the drop, catalogued
watch-pending; only W393/W394 and the counter-read were primary-checked
tonight.

## Try the tool

`calibrate-then-optimize-mini.html` (local): enter observed flows for
three agents, it calibrates each mean, then gradient-descends one scalar
order-up-to level vs three per-agent levels (holding cost 1, shortage
cost 10, critical fractile 0.909). Note: Meta AI's drop again supplied a
tool *description* only — no HTML code in Drive — so this is a labelled
reconstruction of the described mechanic, not their file.

## Two runs (2026-12-22 evening)

### 1. Historical backtest

**W393 replay.** Two demand groups (mu 5 / mu 15), init level 12.
Our per-agent levels converge to 8.03 / 19.96, matching the Poisson
0.909-quantiles 8 / 20 and W393's learned 7.8 / 20.1 — and supporting
the PREreview point that W393's stated 17.7 optimum, not the learned
20.1, is the anomaly. Scalar cost 10.85 vs heterogeneous 5.85
(-46.1%, toy units).

**2024 US popular vote.** Calibrate on 2016 (D 48.18%) + 2020 (D 51.31%),
score 2024 (actual D 48.32%, R 49.80%). Scalar mean prediction 49.75%
(abs error 1.43pp). Heterogeneous trend extrapolation 54.44% (abs error
6.12pp). Heterogeneity fitted on two points overfits; the dumb scalar
wins. This is PoliSim's W50 verdict — needs_more_evidence, no untouched
holdout, no coefficient promotion — in miniature. Decisions/inputs
catalogued in the historic bucket; campaign-decision detail was not
catalogued tonight (gap, stated).

### 2. Niche scenarios (inputs are labelled guesses, not data)

- Texas governor GOTV, 3 blocs (mu 6/12/22): -53.5% toy cost.
- California governor, 3 near-homogeneous regions (9/11/13): -11.6%.
- Young-voter turnout push (3/8/18): -58.5%.
- Homogeneous control (12/12/12): 0.0% — placebo passes; heterogeneity
  only helps when agents actually differ (cf. W167 interaction placebo).

Calibration seed spread (30 flows/agent, 5 seeds): estimated means land
within ~±1.2 of truth at mu 20, ~±0.5 at mu 5. Thin flow data = noisy
calibration, before any optimization begins.

## Silo map to PoliSim (pjrny/PoliSim-DBE-Game, calibration branch)

https://github.com/pjrny/PoliSim-DBE-Game/tree/feature/2026-W50-calibration-observatory

- Observed flows -> calibration inputs for PoliSim coefficients
  (confidence: high as a *role* mapping; no coefficient change proposed
  outside their gate process).
- Per-agent level theta_i -> per-bloc/per-region lever setting instead
  of one national scalar (confidence: medium; guess).
- Gradient of cost wrt theta -> sensitivity diagnostic, like their
  observatory diagnostics (confidence: medium; guess).
- Does NOT map: inventory holding/shortage costs are not voter utility;
  Poisson demand is not turnout; a gradient is not a causal effect;
  toy cost reduction is not forecast accuracy. W50 status stands:
  needs_more_evidence, 1050/1050 reproducible, no promotion, empirical
  calibration blocked (no untouched holdout, 12-turn horizon). No claim
  of empirical validation, causal identification, release, or Lean
  verification is made here.

## Latch-on proposals (approve / edit / skip)

1. Census ACS API as bloc-demographic calibration anchor (public domain,
   free key — user jump-in needed for key). 
2. FEC API for money flows (free key; contributor-data terms check
   still pending from Dec 21 sweep).
3. FRED for macro flows (free key; primary terms check still pending).
4. SwingState / Polling Forecast downloads as untouched-holdout
   candidates for a future PoliSim gate — only if a vintage is frozen
   before fitting.

Social: skip recommended tonight — scenario inputs are guesses and the
election mapping comparability is low; publish online (locally until
push approved) including the overfit result. Draft held locally.
