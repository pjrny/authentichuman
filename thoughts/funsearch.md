---
title: FunSearch: The AI That Writes Programs to Invent New Math
slug: funsearch
date: 2026-12-08
tags: science; AI; math; interactive tool; How AI Invents New Math
summary: FunSearch does not ask an LLM to prove a theorem - it asks it to propose programs, then an exact evaluator kills almost everything. That loop found a 512-point cap set in 8D (beating 496) and a better bin-packing heuristic.
---

FunSearch does not ask an LLM to prove a theorem - it asks it to propose programs, then an exact evaluator kills almost everything. That loop found a 512-point cap set in 8D (beating 496) and a better bin-packing heuristic.

## What Is FunSearch?

FunSearch = searching in the function space. Introduced by Google DeepMind, published in Nature 2024 (Romera-Paredes et al.). It pairs a pre-trained, frozen LLM (Codey, PaLM 2 based) with a systematic evaluator in an evolutionary loop.

How it works:

- **Propose:** LLM writes candidate programs - Python functions inside a fixed skeleton - that construct solutions.
- **Evaluate:** An automated evaluator runs the program in a sandbox and scores it exactly. No vibes, no hallucination passes.
- **Evolve:** Best programs are fed back to the LLM as examples. Islands-model evolution keeps diversity. Repeat for thousands of iterations.
- **Keep:** Once a construction is found, it is deterministically verified and reusable without the model.

The LLM never sees the full problem statement in some setups - it just mutates a priority function. The evaluator is the truth.

## The Two Big Wins

1. **Cap Set Problem - Extremal Combinatorics.** Question: Largest set of vectors in n-dimensions where no three points form a straight line? FunSearch found a cap set of size 512 in 8 dimensions, beating the previous best-known 496. It also improved asymptotic lower bounds. Only 4 of 140 runs reached 512 - but once found, the construction is verifiable forever.

2. **Online Bin Packing.** Question: Pack items of varying sizes into minimum bins as they arrive sequentially. FunSearch found a new heuristic that beat human-designed baselines on standard benchmarks. Practical, not just theoretical.

## Why It Matters

LLMs hallucinate. FunSearch solves that by never trusting the LLM. The LLM is creative, the evaluator is strict. That split - generator + verifier - is now the pattern behind AlphaEvolve, OpenEvolve, and AI Scientist systems.

## Counter-Evidence

What FunSearch does NOT prove:

- **Needs a cheap, exact evaluator.** Works only where you can score a program quickly and exactly. Most math / science has no such evaluator.
- **Only 2 problem families in original paper.** Results are lower bounds, not proofs of optimality. 512 is better than 496, not proven maximal.
- **Low hit rate.** Only 4/140 cap-set runs hit 512. Needs large search budget, distributed samplers/evaluators.
- **Needs a good skeleton.** Human still designs the fixed program skeleton, the scoring function, and the problem encoding. The LLM does not invent the problem.
- **No transfer.** A program that solves cap sets does not transfer to other problems. No general mathematician.
- **Hallucination still in loop.** LLM still proposes nonsense - evaluator just filters it. Without evaluator, it would be useless.

Bottom line: FunSearch is not AI proving theorems alone. It is AI proposing + machine checking, at scale.

## Try It Yourself

Tool: [FunSearch Mini — Evolve It Yourself](../funsearch-mini/). In that tool, you evolve a scoring function for bin-packing and cap-set style placement. You set mutation, selection, and see the evaluator kill bad programs.

## Sources

- DeepMind Blog: FunSearch - Making new discoveries in mathematical sciences using LLMs
- Nature 2024: Mathematical discoveries from program search with large language models
- Wikipedia: FunSearch
