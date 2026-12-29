---
title: Simulation Resources Roundup — Voter Dynamics, Economic Flows, Free Data APIs
slug: simulation-resources-roundup-20261221
date: 2026-12-21
tags: resources; data; free-api; simulation; political; economic
summary: Fourteen simulation resources in seven buckets — political, economic, generic, business, math of economic flows, math of political decision, and free APIs/datasets — for getting accurate numbers and pulling real data into simulators.
---

The first resource-hub roundup: tools, models, math, and free data sources for
building political-economic simulations on real numbers instead of placeholders.
Each item is catalogued in the Observatory (W346–W359) with verification pending
against primary sources.

## Political

- **Party Competition with Costly Voting** (JASSS 29(3)4, 2026-06-30) — voting
  costs push parties toward eccentricity.
- **electoral-sim** (Mesa + Polars) — proximity, valence, and retrospective
  voter models in one agent-based toolkit.

## Economic

- **Amor Fati SFC-ABM** (Poland, AGPL-3.0) — ledger-first stock-flow-consistent
  agent-based model; every flow accounted for. Copyleft — latch-on caution.
- **BeforeIT.jl** (Bank of Italy, Apache-2.0) — industry-grade macro ABM with
  stock-flow-consistent bank lending.

## Generic

- **MobileCity** — LLM urban mobility, 4,000+ agents.
- **Epydemix** — stochastic epidemic models with Bayesian calibration.

## Business

- **DeepBullwhip** — multi-tier bullwhip effect simulator.
- **ISOMORPH** (MIT, code 2026-12-20) — public digital twin of multi-echelon
  logistics.

## Math / economic flows

- **Leontief 1936** — input-output accounting, x = Ax + y.
- **Non-linear Leontief** (MPRA 74447, 2012) — price-sensitive coefficients.

## Math / political decision

- **Median Voter Theorem simulator** — Hotelling-Downs, u = -|x - v|; the
  median minimises sum |x - v_i| and two candidates converge there. Breaks in
  2D+, with valence, turnout costs, primaries, and 3+ candidates. To fit a
  real simulator: replace synthetic voters with real bloc distributions
  weighted by turnout, add valence and a turnout-cost threshold.
- **electoral-simulator** — plurality, RCV, approval, score, Condorcet, and PR
  against the geometric median.

## APIs / datasets (free)

- **FEC API** — campaign finance data.
- **FRED API** — 800k+ macro time series.

## Why this bucket exists

Simulation is only as honest as its calibration. These are the guts: voter
dynamics, economic flow accounting, and the free data feeds that let a
simulator be scored against reality instead of vibes. New roundups land daily,
each niche narrower than the last.
