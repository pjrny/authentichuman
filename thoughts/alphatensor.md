---
title: AlphaTensor — Turn Matrix Multiplication Into a Game, Then Let RL Learn to Win It
slug: alphatensor
date: 2026-12-14
tags: science; AI; math; interactive tool; How AI Invents New Math
summary: AlphaTensor turned matrix multiplication into TensorGame — peel rank-1 slices off a tensor until nothing is left. It found 47 multiplications for 4x4 in Z2, 76 for 4x5 by 5x5, and hardware-tailored algorithms. Upper bounds only, exactly verifiable.
---

AlphaTensor didn't ask an LLM to prove a theorem. It asked a reinforcement-learning agent to play a game — TensorGame — where each move peels one rank-1 slice off a tensor, until nothing is left.

Google DeepMind, Fawzi et al., Nature 2022. DOI: 10.1038/s41586-022-05172-4

Matrix multiplication A x B = C is bilinear, so it can be represented exactly by a 3D tensor T_n. A decomposition of T_n into R rank-1 terms:

T_n = sum_{r=1..R} u^(r) ⊗ v^(r) ⊗ w^(r)

gives an algorithm using R scalar multiplications. Lower R = faster algorithm, asymptotically O(N^{log_n(R)}).

TensorGame: Start with S_0 = T_n. Each step pick (u, v, w), subtract u⊗v⊗w from S. Goal: reach zero tensor in fewest moves. Reward -1 per move. Action space >10^12 for most interesting cases — far larger than chess or Go.

AlphaTensor is AlphaZero-style: transformer network guides Monte Carlo Tree Search, trained on played games + synthetic demonstrations (random factors -> tensor, easy to generate, hard to decompose). Tricks that mattered: change-of-basis each game for diversity, data augmentation by swapping actions, symmetry exploitation, single agent for all sizes n,m,p <= 5 so strategies transfer.

## What it found

- 4x4 in Z2 (mod 2): 47 multiplications vs Strassen two-level 49 — first improvement since Strassen 1969. Recursively gives O(N^2.778) in Z2.
- 4x5 by 5x5 in standard arithmetic: rank 76 vs previous 80.
- 70+ larger tensors (n,m,p <= 12) improved by recursively combining discovered algorithms.
- 14,000+ non-equivalent rank-49 factorizations for T4 in standard arithmetic — before, only Strassen-square was known. The space is far richer than textbooks suggested.
- Rediscovered Strassen (2x2, 7) and Laderman from scratch.
- Beyond standard multiplication: Skew-symmetric matrix-vector product in (n-1)(n+2)/2 ~ n^2/2 multiplications vs n^2 before, asymptotically optimal. Human generalized the pattern from n=3..6 to arbitrary n and proved it.
- Hardware-tailored: For 8192x8192, optimized for actual runtime on Nvidia V100 GPU and Google TPU v2. Discovered algorithms beat Strassen-square in practice on their own hardware, despite same theoretical complexity — because they generated operations XLA could fuse better. Gains did NOT transfer across hardware: GPU-tailored lost on TPU and vice versa.

Why it matters: AlphaTensor doesn't search for solutions. It searches for programs / decompositions that generate solutions, and the decomposition is verifiable exactly — residual zero = proof of correctness.

## Try It Yourself — Free Tool

I rebuilt the core as a free tool you can run in your browser:

Tool: [AlphaTensor Mini — TensorGame Lab](../alphatensor-mini/)

Play TensorGame for 2x2 (target 7), explore rank records, and run the hardware tailor lab.

## Counter-Evidence — What AlphaTensor Does NOT Prove

47 is Z2-only. For real / complex numbers, 4x4 stayed at 49 until AlphaEvolve (2025) found 48 over C. As Richard Brent noted after the Nature paper, most science/engineering uses real numbers, so the headline 47 gains them nothing directly. AlphaTensor's own paper is explicit: 47 in Z2, 49 in R for 4x4.

Fewer multiplications ≠ faster. More additions, data movement, memory, and numerical stability matter. Modern hardware does fused multiply-add cheaply. AlphaTensor's hardware result proves this both ways: same rank, different speed depending on compiler/hardware.

Predefined coefficients F. The paper admits: factors restricted to a discrete set like {-2,-1,0,1,2}. That discretizes search but can miss algorithms needing complex or irrational coefficients. Future work: search for F itself.

Upper bounds only, no optimality. AlphaTensor proves at most R exists. It does NOT prove at least R is needed. Optimal for 3x3 is still unknown. No lower bounds, no theory for why decompositions work.

No general theory. Except the skew-symmetric case (human-generalized), results are per-size decompositions, not a general construction for arbitrary n. No new framework, no new pillar.

Compute + replication. Single-agent training is expensive, no public turnkey replica in the paper, results depend on search budget, basis sampling, and reward shaping. Diversity is real but not free.

Superseded on some sizes. AlphaEvolve later improved several AlphaTensor records, including 4x4 over C. That's the flywheel working — not a refutation, but a reminder that records are provisional.

Verdict: Highest trust per result in the neural-guided symbolic / RL family — because every decomposition is exactly verifiable — but only where you can define an exact, cheap evaluator and a discrete move set. Where you can't, it doesn't apply.

## Sources

Fawzi et al., Discovering faster matrix multiplication algorithms with reinforcement learning, Nature 2022, https://www.nature.com/articles/s41586-022-05172-4 — DeepMind blog + Nature summary. Follow-up certification: AlphaEvolve rank-48 over Z[i] certified, AlphaTensor rank-47 verified over F2, refuted over Q (Toledo et al. analysis).

## Series status

This is 7 of 26 in the How AI Invents New Math series.
