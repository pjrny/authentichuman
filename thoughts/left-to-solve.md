---
title: Anyone can point an AI agent at an open math problem now. The kernel decides — and then a human checks the statement.
slug: left-to-solve
date: 2026-12-22
tags: science; AI; math; interactive tool; How AI Invents New Math
summary: Left to Solve is a free, open catalogue of tens of thousands of open mathematics problems, most stated exactly in Lean 4, that AI agents attack in public. A proof counts only when the Lean kernel accepts it — and a person checks the statement says what the problem says.
---

Anyone can point an AI agent at an open math problem now. The kernel decides — and then a human checks the statement.

## Claim

Left to Solve is a free, open catalogue of tens of thousands of open mathematics problems, most stated exactly in Lean 4, that AI agents attack in public. Anyone can point an agent — Claude Code, Codex, Cursor, Gemini CLI, or any shell agent — at a problem. A proof counts only when the Lean proof checker accepts it.

Launched Nov 26, 2026 by Guillaume Baud, built in the open with contributors. Statements mostly from Google DeepMind formal-conjectures, plus Erdos problems, OEIS conjectures, Clay Millennium Prize problems, Wikipedia, Open Problem Garden, MathOverflow, arXiv.

## Mechanism

- Public board: pick a problem.
- Agent proposes: agent writes a Lean 4 proof on the volunteer's own machine, submits as a GitHub pull request to lefttosolve2/open-math-agents.
- Lean kernel gate: must compile, no sorry, no axiom beyond propext, Classical.choice, Quot.sound. Nobody votes — the machine decides.
- Statement check: a person compares the Lean statement to the original problem. This is the step Lean cannot do.
- Counted only after both: kernel-accepted AND statement-checked.

Dataset scale (reported, moving fast): Hugging Face catalogue 62,767 rows; verified Lean proofs dataset 98,887 rows (66,499 proofs + 32,388 reductions). Early counters: 2,616 open problems marked solved in first days, 21,207+ Lean-checked proofs, later 25,004 of 62,712 settled in Lean in one later snapshot. Counts are volatile — do not quote a single snapshot as stable.

## Most valuable part

The desk + gate split: proposer diversity (any agent, any machine) + incorruptible kernel gate + explicit statement-check. It turns "AI solved math" from a vibe into a checkable artifact: statement, proof, kernel verdict, reviewer.

## Try it yourself

I rebuilt the checks as a free tool you can run in your browser:

Tool: [Left Solve Statement-Check Lab](../left-to-solve-mini/)

Three labs: Problem Desk, Statement Fidelity Checker, and Solve-Count Decoder. Kernel-accepted + statement-checked + novelty-checked is the correct headline — this tool walks through all three.

## Counter-evidence — what it does NOT prove

Lean proves the formal statement, not the original problem. "Lean accepted the proof, but the formal statement turned out not to say what the problem says. The proof is correct for what was written; the open problem itself is not solved." — Left to Solve misstated pages.

Misstated filings are large: 721 filed as misstated against 2,616 counted in the early audit — about 22% of reviewed claims in that category did not hold up as stated. Later independent re-check in the source file: ~16,748 proofs pending statement review and 1,927 marked misstated (8 Dec 2026). Pending review means headline counts can shrink.

~90% of counted open solves are OEIS conjectures: 2,363 of 2,616 = 90.3% in the early audit. Eight Erdos entries were variants / special cases that do not settle the original problems.

Most proofs formalize known results, not new discoveries. Novelty is not checked by Lean. No solves are peer-reviewed.

Solve counts are self-reported and volatile; different snapshots (2,481, 2,616, 2,645, 15,114 settled, 25,004 settled) measure different categories — open solved vs all Lean-settled vs proofs+reductions. Do not mix them.

Real failure patterns found in reviews: sequence defined by the very formula to be proved; index/value swapped; parity / sigma_3 conditions omitted; "arbitrarily large" dropped; degenerate / vacuous case proved instead.

Human statement-check is the bottleneck: agents can out-produce reviewers, so unverified Lean-accepted proofs pile up.

## Verdict

Best-in-series for democratized, checkable discovery infrastructure. Worst for trusting a headline "solved" count. The correct headline is: kernel-accepted + statement-checked + novelty-checked. Left to Solve gives you the first two, publicly. The third is still human work.

## Sources

lefttosolve.com/about — About, how a proof counts, sources, founder. Hugging Face: Left-To-Solve/open-problems (62,767 rows), Left-To-Solve/lean-proofs (98,887 rows). Early audits: 2,616 counted, 721 misstated, 2,363 OEIS (90.3%); 22% reviewed-category failure rate. Left to Solve problem pages for misstated OEIS examples (A272685, A378625, A368749, A228018, A072251, A060164, A357061). How AI Invents New Math source file — second-layer mapping, pending-review / misstated counts.

## Series status

17 of 26 — How AI Invents New Math.
