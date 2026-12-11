---
title: PatternBoost: Don't search harder. Learn what good looks like, then search again.
slug: patternboost
date: 2026-12-10
tags: science; AI; math; interactive tool; How AI Invents New Math
summary: PatternBoost didn't ask a transformer to prove a theorem. It asked it to look at good constructions and guess what the next good one should look like, then let cheap exact local search do the fixing — and it killed a 30-year conjecture with an 81-edge hypercube subgraph.
---

PatternBoost didn't ask a transformer to prove a theorem. It asked it to look at a pile of good constructions and guess what the next good one should look like — then let cheap, exact local search do the fixing.

By François Charton, Jordan Ellenberg, Adam Zsolt Wagner and Geordie Williamson — arXiv:2411.00566, Nov 2024 — PatternBoost is the most mathematician-friendly method in this whole series. No industry-scale compute. No proprietary model. A small transformer (Karpathy's Makemore, off the shelf) + a dumb greedy local search + a loop.

That loop is the whole idea:

1. Local → 2. Global → 3. Loop

LOCAL phase: Start from something — empty, random, or a known example. Run a simple greedy algorithm: delete elements that break the rule, then add elements randomly for as long as you can without breaking it. Do that thousands of times. Keep score exactly.

GLOBAL phase: Take the best 10-25% of what local search found. Train a transformer on those tokenized constructions. Ask it to sample new constructions that are "of the same kind" — not copies, but with the same motifs, symmetries, and density patterns.

LOOP: Use those samples as seeds for the next round of local search. Keep the new best. Retrain. Repeat.

Local search explores. The transformer generalizes. Together they compound.

Try it yourself — I rebuilt the core loop as a free tool you can run in your browser:

Tool: [PatternBoost Mini — Learn the Pattern, Boost the Search](../patternboost-mini/)

It has three live problems: C4-free graphs, triangle-free graphs, and no-isosceles-triangles point sets. Toggle Local Only vs PatternBoost (Local + Global), run generations, watch the best score climb, see the learned frequency heatmap, and export the best construction. The global model in the tool is a tiny frequency learner — a stand-in for the paper's transformer, so you can see the mechanism without a GPU.

## Why this matters
Most extremal combinatorics problems have the same shape: "How large / small can X be, subject to forbidding Y?" You can evaluate a candidate exactly and fast. You just can't search the space by hand — it's too big, and the best constructions often look weird, with no clean human description.

PatternBoost is built for exactly that shape. It doesn't need a theory. It needs:

A tokenization (adjacency matrix as a string, point list as integers, etc.)
A score function (edges - penalty * violations, permanent, points, etc.)
A local search (delete bad, add good, greedily)

Give it those three, and it will often beat pure local search by a lot — and sometimes beat humans.

The paper's own framing is humble and correct: "Whatever local search algorithm we have, PatternBoost can often make it better." It's an extra layer on top of any local search, not a replacement for mathematics.
## What it actually found
### 1. The 30-year counterexample — spanning subgraphs of the 6-cube
Question (Erdos-Hamburger-Pippert-Weakley, Graham-Harary, Bouabdallah-Delorme-Djelloul): What is the maximum number of edges you can delete from the d-dimensional hypercube without increasing its diameter?

Graham conjectured the obvious construction was optimal: at least 2^d + binom(d, floor(d/2)) - 2 edges.

For d=6, that is 64 + 20 - 2 = 82 edges.

PatternBoost found a spanning subgraph of the 6-cube with diameter 6 and 81 edges — one fewer. That disproves Graham's conjecture and marks the first progress on this problem in 30 years.

One edge. Thirty years. That's the power of a construction machine that doesn't care what humans think the pattern should be. The 81-edge example has several "blocking" vertices — vertices from which you can only go up or only go down — which the conjectured construction ruled out.
### 2. No 4-cycles (no-squares) — where it struggles, then wins with tuning
Problem: Max edges on n=33 vertices with no cycle of length 4. Known optimum: 96.

Pure local search, 50M tries: best 89 edges, only 5 graphs at 89.

PatternBoost, small transformer (2 layers, 16 dim), 50M local searches: best 91, 21 graphs at 89.

PatternBoost, better tokenizer (add delimiter at end of every row of adjacency matrix, so only 5-10% invalid vs ~33% invalid before) + larger model (128 dim, 4-6 layers): best 93, then 96 — the optimum — after 116.5M local searches.

Scaling: PatternBoost found best-known for all n ≤ 30 in <80M searches, and for n=33 after 116.5M. For larger n (34-55) it falls behind best-known — the problem gets harder faster than the loop scales.

Lesson: Tokenization matters more than model size at first. A delimiter that lets the model learn sequence length cut invalid outputs from ~1/3 to 5-10%.
### 3. 312-avoiding permanent — almost beats the humans
Problem (Brualdi-Cao): How large can the permanent of a binary n x n matrix be if it avoids pattern 312? For n=25.

Simple local search: best permanent 641,000 after 30,000 tries. Terrible.
PatternBoost (generic, almost nothing problem-specific): 5,101,230
Handcrafted human method (2 weeks, lots of problem-specific insight, tricks, ad-hoc intuitions): 5,200,384 — a slight win.

But: The top 10 constructions from the two methods were completely disjoint. And when the authors added the 1000 best human constructions to PatternBoost's training set, it immediately improved and found 41 new constructions in the 5.1-5.2M range that would have made the all-time top 10 — none beating the human high, but dozens the human method missed.

Translation: Humans got lucky on the single best. PatternBoost found the neighborhood of good.
### 4. No isosceles triangles — 108 → 110 → 160
Problem: Max points in n x n grid with no 3 forming an isosceles triangle (including flat).

For n=64: 3 months of problem-specific search found 108 points. One transformer loop on top, trained on ~1M maximal constructions with 104-108 points, found 110 points within a few days. Dozens more 110s, never better — even though the trend line suggested 112 might be possible.

For n=100: Standard search 154 points. PatternBoost: 160 points.

Same story again: the transformer doesn't invent a theory, it notices a pattern humans can't articulate, and local search polishes it.
### 5. No 5 on a sphere, saturated Sperner systems, and more
The paper also applies PatternBoost to: no 5 points on a sphere in n x n x n grid (SAT / LP die at n=6, PatternBoost goes to n=10 with GPU determinant checks + 48x symmetry augmentation), saturated Sperner systems, and others. The pattern is consistent: where evaluation is fast and exact, PatternBoost helps. Where evaluation is slow (determinants for sphere checks), you need GPUs + symmetry tricks to get enough examples.
### 6. The sequel that proves the point — Hadamard matrices
Williamson, Yacobi & Zinn-Justin (2026, arXiv:2604.11101) applied PatternBoost to Hadamard matrices: transformer + local search in the PatternBoost framework.

Result: For moderate n (100-200), once trained, it can produce large amounts of Hadamard matrices fast — thousands of inequivalent order-148 examples per hour on a single H100 in press coverage, and Goethals-Seidel type matrices up to order 252. In harder regimes where random-init local search gives up entirely, it still finds examples — e.g., first GS-type Hadamard at n=212 after ~6 hours in one run.

That's PatternBoost as infrastructure: train once, generate forever.
## Counter-evidence — what PatternBoost does NOT prove
This is the part the hype skips. The paper itself is honest about it:

1. It does not compete well with the best humans on some problems — by its own admission. The no-squares section opens: "The first problem is an example where our method, while it clearly outperforms the pure local search approach, does not compete well with the best human efforts." It needed 116.5M searches + better tokenizer + larger model just to match the known optimum at n=33, and it falls behind for n ≥ 34. For n=33, Ellenberg's blog notes PatternBoost finds the best squareless graph, but n=33 is actually the largest n where it does so.

2. Handcrafted search beat it on 312-permanent. 5,200,384 (human) vs 5,101,230 (PatternBoost). The authors' conclusion: "This shows that handcrafted specialized algorithms can still outperform generic ML methods." PatternBoost is generic — that's its strength and its ceiling.

3. No proofs, no optimality, no theory. Every result is a construction: "here is an example with score X." It does not prove X is optimal. It does not explain why the construction works. It does not produce a framework other results can build on. The 81-edge hypercube example disproves a conjecture, but it doesn't tell you what the true minimum is for large d, or whether the lower or upper bound is closer to truth — the paper leaves that open.

4. It needs a fast, exact evaluator — or it dies. The paper: "A proposed example in mathematics can often be evaluated mechanically, reliably, and quickly, and this is crucial for PatternBoost; in other domains, evaluation may pose more difficulties." For no-5-on-a-sphere, checking one new point needs binom(m,4) 5x5 determinants — prohibitively slow on CPU even for n=6-8. They needed GPU parallelization (10K constructions for n=4: 500 sec CPU vs 23 sec GPU) + symmetry augmentation to make it work at all.

5. Tokenization and model luck matter a lot. ~1/3 of model outputs were invalid with naive BPE tokenization. A simple delimiter fix cut that to 5-10%. And across 20 models with identical architecture but different initialization, two models learned dramatically faster — 50 generations vs 120-200 to reach the same quality — and were the only ones to find 92+ edge graphs. If you run one model once, you might conclude PatternBoost doesn't work. If you run many and keep the fastest learners, you get the breakthrough. That's not cheating, but it is variance you must budget for.

6. Overfitting / data augmentation risk, and no guarantee of novelty. Symmetry augmentation (1 construction → 48 for free via cube symmetries) helps, but the authors warn it can lead to overfitting. And the transformer is trained on your best examples — if your local search never visits a region, the transformer will never suggest it. PatternBoost amplifies what local search already finds; it doesn't teleport you to a completely different basin.

7. Performance varies wildly across problems. Abstract, verbatim: "The performance of PatternBoost varies across different problems, but there are many situations where its performance is quite impressive." That's not a cop-out — it's the honest summary. Some problems: dramatic improvement. Others: modest. The paper doesn't claim a universal solver.

Verdict: Best-in-series for democratized discovery. FunSearch and AlphaEvolve need industrial evaluators and infrastructure. PatternBoost runs on a laptop with Makemore and a greedy loop, and it still killed a 30-year conjecture. But it kills conjectures by example, not by proof — and on the hardest problems, a focused human with two weeks and a whiteboard still wins.
## How to use it yourself
Pick a problem where you can score a candidate in milliseconds.
Write the dumbest local search that works: delete bad, add good.
Tokenize your objects as strings.
Train a small transformer on your top 25%.
Sample, repair, repeat. Keep the fastest-learning seeds.

That's it. The tool above is that loop, stripped to its essentials.
## Sources
Charton, Ellenberg, Wagner, Williamson — PatternBoost: Constructions in Mathematics with a Little Help from AI — arXiv:2411.00566 — https://arxiv.org/abs/2411.00566 — Code: https://github.com/zawagner22/transformers_math_experiments
Williamson, Yacobi, Zinn-Justin — Generating Hadamard matrices with transformers — arXiv:2604.11101 (2026)
Ellenberg blog — PatternBoost (Yet Another Paper About Math and AI) — Dec 15, 2024 — notes n=33 is largest n where PatternBoost finds best squareless graph
Axplorer / PatternBoost follow-up — Towards Learning-Guided Discovery of Extremal Geometric Constructions — integrality gaps for MIS rectangles, stabbing squares, guillotine cutting
## Series status
3 of 26 done. Next up: #4 AlphaProof.
