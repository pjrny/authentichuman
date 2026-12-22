---
title: The kernel checks every proof. That is not the same as checking the translation.
slug: formal-papers-paperlib
date: 2026-12-21
tags: science; AI; math; interactive tool; How AI Invents New Math
summary: Google DeepMind quietly dropped 27,939 papers translated into Lean 4 — no blog post, no paper. Formal Papers / PaperLib kernel-checks every proof, with honest megatheorem axiom accounting. That is not the same as checking the translation.
---

The kernel checks every proof. That is not the same as checking the translation.

Google DeepMind quietly dropped 27,939 papers translated into Lean 4 — no blog post, no paper.
## What it is
Formal Papers is an open collection of machine-checked math + CS formalizations in Lean 4, built on PaperLib, a shared library of reusable definitions, structures, and theorems. PaperLib builds on Mathlib, TauCeti, cslib, cslib-frontier. It is broader and less curated by DeepMind's own description. Papers live in 42 period-sharded repos. Each work is a standalone Lake package, no sorry (warn.sorry = true as error), with formalization.yaml metadata.

Independent count (i10X, Dec 5, 2026): 27,939 papers, 27,286 named Gemini 4, 27,782 from arXiv, 13,744 math-first, 5,386 CS, 733 quantum physics. 94% published 2020 or later. Oldest formalized works 2004 — 19 of 42 period repos (pre-1500 through 2003) contain only README + licence. PaperLib alone: ~85,809 Lean files vs ~8,754 in Mathlib main folder (file count, not content measure).
## The megatheorem mechanism — the most valuable part
When a paper invokes a well-known theorem whose proof would need substantial missing theory, PaperLib states it as a megatheorem: tagged @[megatheorem], backed by a private Lean axiom, transitive dependents tagged @[megatheorem_corollary]. Because the axiom is visible to Lean's kernel, lake exe axioms / #print axioms track exact dependencies per paper. When a megatheorem is later proved, its axiom is discharged and downstream theorems automatically drop the dependency. Only 27 papers rely on extra megatheorem axioms beyond Lean's three standard ones. That is honest axiom accounting — the opposite of hiding assumptions.
## Try it yourself
I rebuilt the checks as a free tool you can run in your browser:

Tool: [Formal Papers Statement-Fidelity Lab](../formal-papers-paperlib-mini/)

Three labs: Statement Fidelity Checker, Axiom / Megatheorem Auditor, and Refuted Results Triage. Kernel-checked ≠ paper-checked. Check the translation, the axioms, and the version.
## Counter-evidence — what it does NOT prove
Kernel-checked ≠ paper-checked. DeepMind: "we expect there to be mistakes" — definitions and theorem statements can misstate, oversimplify, specialize, or diverge from intended informal math. Proof checking does not catch a mistranslated statement.

Megatheorem statements are NOT proof-checked. Any misformulation in a megatheorem is not caught by proof checking and can affect downstream results.

Refuted Key Results are leads, not findings. 1,109 papers (4.0%) carry a Refuted Key Results section — 2.1% math, 5.9% CS. DeepMind warns notes frequently stem from omitted conventions, hidden assumptions, or AI translation mistakes, and "should not be read as claims of errors in the source papers."

Version skew: in 920 of 1,109 flagged papers where both versions were comparable, ~24% had already posted a newer arXiv version than the one formalized. Some flagged problems may already be fixed.

Zero human review in metadata: review status agent-reviewed for all 27,939, author endorsement not-contacted for all 27,939. No human reviewer recorded, original authors not involved.

Selection / compute undisclosed: DeepMind has not said how papers were selected, how much compute, or whether authors will be contacted. Only permissively licensed works formalized, papers themselves not redistributed.

Scale ≠ curation: PaperLib is broader and less curated, will shrink as Mathlib covers it. File counts overstate content.
## How to use it safely
Find your paper by arXiv ID under arxiv/ in its year repo. Read notes before reacting. Check formalized arXiv version first, compare Lean statement to what you meant. Check axioms: #print axioms. Check megatheorem dependencies. Use issue template for discrepancy / author notes. Treat as unreviewed scaffolding. Cite carefully: "Formalized by DeepMind" means kernel-checked against an AI-written statement, not peer-reviewed.
## Sources
DeepMind Formal Papers README — github.com/google-deepmind/formal-papers; i10X independent count Dec 5, 2026 — i10x.ai; How AI Invents New Math file.

## Series status

16 of 26 — How AI Invents New Math.
