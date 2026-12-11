---
title: AlphaEvolve: Evolve Whole Programs, Let the Evaluator Decide
slug: alphaevolve
date: 2026-12-09
tags: science; AI; math; interactive tool; How AI Invents New Math
summary: AlphaEvolve didn't ask an LLM to solve the problem. It asked it to rewrite the program that solves it — then let the evaluator decide. That loop found a 48-multiplication decomposition for 4x4 complex matrices, beating Strassen's 49 after 56 years.
---

AlphaEvolve didn't ask an LLM to solve the problem. It asked it to rewrite the program that solves it — then let the evaluator decide.

FunSearch (Day 1) evolved one function, 10-20 lines, inside a fixed skeleton. AlphaEvolve is the generalization: evolve entire code files, hundreds of lines, in any language, with multiple objectives, with rich context.

Google DeepMind, Novikov et al., White Paper May 2025 / arXiv:2506.13131. Gemini 2.0 Flash + Pro ensemble, thousands of LLM samples (not millions), evaluation cascade from cheap to expensive.

## The Loop

Human defines WHAT — evaluation criteria, initial program, EVOLVE blocks marked with `# EVOLVE-BLOCK-START` / `# EVOLVE-BLOCK-END`.

AlphaEvolve figures out HOW:

- Prompt sampler picks parent program + inspirations from Program Database
- LLMs propose a DIFF, not a full rewrite
- Evaluator executes child program, returns dict of scalar metrics
- Database adds child + scores, resurfaces useful programs as parents

Propose -> Exact Gate -> Fast Feedback -> Archive & Reuse. Same flywheel as FunSearch, but the unit of evolution is a whole codebase.

## What It Actually Did

- **Matrix multiplication:** Improved SOTA for 14 matrix multiplication algorithms. Most famous: 4x4 complex matrices in 48 scalar multiplications, vs 49 from applying Strassen (1969) recursively. First improvement in this setting in 56 years.
- **Open math:** Applied to 50+ open problems. Matched best-known construction on ~75%, surpassed SOTA on ~20%. Includes improved Minimum Overlap (Erdos) and Kissing Numbers in 11D: 593 spheres vs previous 592.
- **Borg scheduling:** New heuristic for Google's cluster manager recovered on average 0.7% of fleet-wide compute.
- **Gemini kernel:** 23% faster matrix-multiplication kernel, ~1% reduction in total Gemini training time.
- **TPU circuits + FlashAttention:** Functionally equivalent simplification in TPU arithmetic circuit, up to 32.5% speedup reported for FlashAttention kernel in some summaries.

Why this matters: The program is the discovery. A 48-multiplication decomposition is not just a number — it's a reusable algorithm. A scheduling heuristic is deployed code. Evolution in code space compounds because survivors become infrastructure.

## Try It — Free Tool

Tool: [AlphaEvolve Mini — Evolve Whole Programs](../alphaevolve-mini/)

What the tool does:

- Tab 1 Borg Scheduler: Evolve 3 blocks together (score + tie-break + aging), multi-metric scoring, live chart, diff view, program database hall of fame.
- Tab 2 Matrix Multiply 2x2: Evolve a search algorithm to find rank-7 decomposition (naive 8, Strassen 7). Shows attempts, reconstruction error, multiplications used.
- Tab 3 Kissing Numbers 11D: Co-evolve constructor + search, 2D projection of sphere centers, min distance, count.

How to use it like AlphaEvolve: 1) Mark EVOLVE blocks, 2) Write evaluator first, 3) Let evolution run, 4) Human checks best program before deploying.

## Counter-Evidence — What AlphaEvolve Does NOT Prove

Read this before you hype it:

- **Needs an automated evaluator.** That's the whole game. Authors state it directly: tasks requiring manual experimentation are out of scope. If you can't grade it automatically, the loop can't run. This excludes much of experimental natural science.
- **Evaluator = ceiling.** Results are never better than the scoring function. Optimize too hard against a proxy and you get reward hacking / overoptimization — the true objective can go down while the proxy goes up.
- **No cost / failure ledger.** White paper does not disclose complete cost, failed trials, model, or human intervention ledgers for every application. 0.7%, 23%, 48 are best reported, not average across all runs.
- **Plateaus without new knowledge.** Follow-up work (Augmenting AlphaEvolve with Deep Research) finds pure algorithm evolution depends only on LLM internal knowledge and quickly plateaus in complex domains. Deep research alone proposes unimplementable ideas. You need both.
- **20% beat, 75% match is not domination.** On 50+ problems, most were matched, not beaten. Many matched constructions were likely already optimal. The 20% is real, but it's not "AI solves math."
- **48 vs 49 is narrow, and complex-only.** The 4x4 improvement is for complex-valued matrices, with a specific decomposition found by search. It does not overturn Strassen in general, does not prove optimality, and does not produce theory explaining WHY 48 works.
- **Human in the loop is load-bearing.** Human defines WHAT, writes evaluator, marks EVOLVE blocks, picks abstraction (constructor vs search vs co-evolve), and vets final program. AlphaEvolve automates HOW, not WHAT or WHY.
- **No understanding, no pillars.** Like FunSearch, it produces constructions and heuristics, not frameworks like schemes, category theory, or information theory. No new pillar with 30-year half-life yet.

Verdict: Strongest demonstrated case for industrialized discovery where grading is automatable and cheap-to-expensive cascade exists. Still not a theory-builder. Automate evaluation before you automate work — or you're just rehearsing.

## Sources

- Novikov et al., AlphaEvolve: A coding agent for scientific and algorithmic discovery, Google DeepMind White Paper May 2025, arXiv:2506.13131
- DeepMind Blog + PDF, May 14, 2025
- FunSearch comparison Table 1 in AlphaEvolve paper
- Follow-up: Scientific Algorithm Discovery by Augmenting AlphaEvolve with Deep Research
