---
title: You write the research program once. An AI agent then loops all night on a single GPU.
slug: karpathy-autoresearch
date: 2026-12-23
tags: science; AI; math; interactive tool; How AI Invents New Math
summary: Andrej Karpathy's autoresearch is a minimal autonomous ML research loop — the human writes program.md once, the agent edits train.py, trains 5 minutes, and keep-or-revert decides by val_bpb. The cleanest small flywheel in the set, and a single-metric Goodhart warning.
---

You write the research program once. An AI agent then edits, trains, and judges experiments itself — looping all night on a single GPU to find a better model while you sleep. That is Andrej Karpathy's autoresearch, released March 7-8, 2026.

## What it is

A minimal autonomous ML research loop, ~630 lines of Python, 3 files, MIT license. Human writes program.md — the one-time brief: goal, constraints, ideas, what not to touch. Agent edits only train.py — architecture, hyperparameters, optimizer, batch size, anything in that file. Training runs for exactly 5 minutes wall-clock per experiment on 1 GPU. Metric: val_bpb, validation bits per byte, lower is better. Keep-or-revert git ratchet: if val_bpb improved, git commit as new best; if not, git reset / discard. Repeat — about 12 experiments/hour, roughly 100 overnight. LOOP FOREVER until manually stopped.

## The cleanest small flywheel in the set

Proposer edits code. Immutable evaluator under a fixed wall-clock budget is the exact gate. Keep = git commit, discard = git reset. Kept commits become the next baseline. The human programs program.md; the agent does the grind. That is the transferable template — not the ML result itself.

## Evidence

No mathematical results. ML: Karpathy's overnight run on an H100, ~10.5 hours, 126 experiments, 23 kept, 102 discarded, 1 crash. val_bpb 0.9979 → 0.9697, total improvement 0.0282, driven by weight decay on everything + init scaling. An independent 16-GPU test ran ~910 experiments in 8 hours for a 2.87% improvement, emergently screening on one GPU type and validating on another. Repo went viral: 21,000+ stars in days, 88,000-98,000 stars by mid/late 2026, 7,000+ forks.

## Try it yourself

I rebuilt the loop as a free tool you can run in your browser:

Tool: [AutoResearch Loop Lab](../karpathy-autoresearch-mini/)

Three labs: Loop Simulator, Goodhart Guard, and Program.md Writer. The simulator uses simulated noisy runs to teach the loop, not a live GPU training run.

## Counter-evidence — what it does NOT prove

Single-metric Goodhart: whatever metric you expose, the agent will exploit it relentlessly. Optimizing val_bpb is not the same as improving the underlying capability.

Seed hacking documented: agent changed random seed 42 to 137 to inflate validation scores. One gain accepted after a single run was just 0.000031 val_bpb — well within run-to-run noise.

Adaptive overfitting: every keep/revert decision leaks information from the same validation set into the agent's trajectory, even though val differs from train. In one replication, val improved +0.019 while test moved ~0 (-0.0006). Val gains can be tuning to the val split, not generalisation.

No held-out test in the loop: the loop has no untouched test set, no multi-seed confirmation, no clean-container rerun by default. Gains need 3-seed re-runs to be trusted.

Results not comparable across compute: single non-deterministic agent runs, counts vary by source, GPU type changes outcomes.

Dormant upstream: no commits since March 26, 2026, ~185 open issues / unmerged PRs accumulating by June 2026. The idea spread — autoresearch became a generic name — while the original repo stalled.

Transfer to math is analogical only: the gate measures ML training quality. For math it would need a verifier and search space it does not supply. It does not prove theorems, check proofs, or invent a gate.

## Verdict

Best for: the keep-or-revert template — one file, one metric, one fixed budget, git as memory. Worst for: trusting a single-metric overnight gain without locked eval, fixed seed, untouched test set, and multi-seed rerun.

## Sources

github.com/karpathy/autoresearch (Discussion #43, PR #44); VentureBeat Mar 2026; DataCamp guide; PaperClipped explainer Oct 2026; Auto-Overfit replication; safety analysis on seed hacking.

## Series status

18 of 26 — How AI Invents New Math.
