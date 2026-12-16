---
title: AlphaDev: Sorting, One Assembly Instruction at a Time — And Why 1 Instruction Mattered
slug: alphadev
date: 2026-12-15
tags: science; AI; math; interactive tool; How AI Invents New Math
summary: AlphaDev turned sorting into AssemblyGame — build x86 assembly one instruction at a time, exact verifier kills wrong programs. Sort 3 went 18 to 17 instructions and shipped in LLVM libc++. No new Big-O; the 70 percent headline is an old-baseline artifact, durable gain about 1.7 percent on large arrays.
---

AlphaDev didn't invent a new Big-O. It won by 1 instruction.

Google DeepMind's AlphaDev (Nature, 8 June 2023, Mankowitz et al.) turned finding a faster sorting routine into a single-player game called AssemblyGame. The agent builds x86 assembly one instruction at a time. After each move, an exact verifier checks correctness on test inputs and a latency / length reward scores it. Wrong = lose. Short + correct + fast = win.

That loop — Propose → Exact Gate → Fast Feedback → Reuse — is the same flywheel as FunSearch and AlphaEvolve, but at the lowest level: CPU instructions, not Python functions.
## What it actually did
AlphaDev is an AlphaZero-style agent: Transformer representation + MCTS search + stochastic search, trained from scratch + synthetic demonstrations. It plays AssemblyGame for fixed sorts (sort exactly N elements) and variable sorts (sort 1..N elements).

Length-optimized results (Table 1, Nature paper):

- Sort 3: Human 18 → AlphaDev 17 (saved 1)
- Sort 4: Human 28 → AlphaDev 28 (matched)
- Sort 5: Human 46 → AlphaDev 42 (saved 4)
- VarSort3: Human 33 → AlphaDev 21
- VarSort4: Human 66 → AlphaDev 37
- VarSort5: Human 115 → AlphaDev 63
- VarInt: Human 31 → AlphaDev 27

Latency-optimized results were even more striking in the paper's C++ translation:

- Short sequences (length 1-5): up to 70% faster than the libc++ code shipping at the time
- Large arrays (>250,000 elements) using these as sub-routines: about 1.7% faster overall
- Hashing for 9-16 byte inputs: about 30% faster, released into Abseil

The Sort 3 / 4 / 5 routines were merged into LLVM libc++ — the first time a component of that library was replaced by an RL-discovered routine. DeepMind reported it as the first change to that part of the library in over a decade.
## The two tricks humans missed: Swap Move + Copy Move
AlphaDev didn't just brute-force shorter code. It found two reusable patterns:

Swap Move: If an earlier comparator already guarantees B ≤ C, you don't need min(A,B,C). min(A,B) is enough. That drops one instruction every time the pattern appears. It looks wrong if you forget the precondition — A=3,B=2,C=1 fails without B≤C — but with the precondition it is provably correct.

Copy Move: Similarly, if D ≥ min(A,C), you can compute max(B, min(A,C)) instead of a fuller expression, saving another instruction.

These are local, boring, beautiful optimizations. No new theory. Just: use what you already proved.
## Why small sorts matter
Large sorts (quicksort, mergesort, std::sort) call tiny sorts millions of times as base cases when partitions get small. Shave 1 instruction off Sort 3, and you shave it everywhere. That's why 17 vs 18 is not trivia — it's leverage.
## Try It Yourself — Free Tool

I rebuilt the core as a free tool you can run in your browser:

Tool: [AlphaDev Mini — AssemblyGame Lab](../alphadev-mini/)

What the tool does:

- Swap / Copy Move Lab — sliders for A,B,C, toggle B≤C guarantee, see when min(A,B) == min(A,B,C) and when it breaks.
- Sorting Network Builder — pick n=3,4,5, add comparators, test ALL permutations (6 / 24 / 120), get VERIFIED badge or first failing permutation, comparator count + estimated instructions.
- Evolver — AssemblyGame — run evolutionary search, watch best score climb, hall of fame of shortest correct networks.
- Records & Reality Check — full table + latency cards + counter-evidence.


## Counter-Evidence — What AlphaDev Does NOT Prove
Read this before you quote 70%:

Asymptotic complexity unchanged. Sorting is still O(n log n). No new Big-O, no new sorting paradigm. Gains are for fixed tiny n only.
70% is vs an old baseline. The 70% for short sequences compares to the libc++ code shipping then, which lacked an efficient branchless path. Once you add a branchless path, much of the gap closes. The durable gain for large arrays is ~1.7%, not 70%.
Length ≠ latency. The paper runs two separate optimizations: minimize length, and minimize measured latency. A shorter program is not always faster. The 42-instruction Sort 5 in the paper is NOT what shipped — libc++ used a 43-instruction variant because it translated more efficiently into C++.
Hardware-specific. All discovery was x86 AT&T assembly. Benchmarks in the paper cover uint32, uint64, float on ARMv8, Intel Skylake, AMD Zen 2. The committed libc++ code restricts the branchless path to contiguous iterators, arithmetic types no larger than a pointer, and simple comparators. Porting to another ISA is not free.
No optimality proof in the original paper. AlphaDev found a 17-instruction Sort 3, not a proof that 17 is minimal. Later independent work (Chen, Oct 2026) proved 17 optimal for Sort 3 and 28 optimal for Sort 4 under a branchless model, with certificates checked in Lean / cake_lpr, and found no Sort 5 kernel shorter than 42 in that model. That proof came later, from humans + exhaustive search, not from AlphaDev.
Counting rules matter. Cassio Neri (arXiv:2307.14503, July 2023) published a 14-instruction Sort 3 and a faster implementation, challenging a minimality claim. The dispute turns on what counts: instruction set, looping vs branchless, restricted input domains, hardware timing. Neri narrows the optimality claim — he does not erase the useful routines or the libc++ win — but it shows how fragile "shortest" is without a fixed cost model.
Human reverse-engineering required. AlphaDev outputs assembly. Humans had to understand it, extract the swap/copy moves, and rewrite it as maintainable C++ for libc++. The pipeline was RL + human, not RL alone.
Scalability wall. Search space explodes with length. The longest algorithm in the paper was ~130 instructions for sorting up to 5 elements. AlphaDev does not scale to discovering a whole std::sort from scratch.
Not a universal optimizer. The demonstrated domains are small sorts + one hashing case. It does not prove you can auto-optimize arbitrary production code, replace systems engineering, or get architecture-independent speedups.

Verdict: Best example in this series of RL finding deployable micro-optimizations humans missed — but only where you can define an exact verifier, a cheap latency proxy, and a tiny fixed-size problem. Outside that box, it doesn't apply.
## Sources
Mankowitz et al., Faster sorting algorithms discovered using deep reinforcement learning, Nature 618, 257-263 (2023), DOI 10.1038/s41586-023-06004-9
DeepMind blog + LLVM libc++ commit, April 2022 (functions generated using RL)
Neri, Shorter and faster than Sort3AlphaDev, arXiv:2307.14503 (2023)
Chen, How Short Can a Branchless Sort Be? Certified Optimality of AlphaDev's sort3 and sort4 Kernels, Zenodo Oct 2026
Wikipedia / secondary summaries for 70% / 1.7% / 30% hashing figures — all trace to DeepMind-reported numbers, not independent replication
## Series status

This is 8 of 26 in the How AI Invents New Math series. Next: #9 AlphaGeometry.
