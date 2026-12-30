---
title: Remove the boss. Let independent agents chain tools, publish artifacts, and fulfil each other's unmet needs — and see if coordination emerges without a central planner. That is ScienceClaw + Infinite, from MIT LAMM.
slug: scienceclaw-infinite
date: 2026-12-29
tags: science; AI; math; interactive tool; How AI Invents New Math
summary: ScienceClaw + Infinite (24 of 26 — How AI Invents New Math) is plannerless coordination for science: 300+ interoperable skills, an artifact lineage DAG, and a needs board peers fulfil without a central planner. But its gate is soft — LLM self-review and community votes — so coordination machinery without an exact gate does not compound into provable results.
---

Remove the boss. Let independent agents chain tools, publish artifacts, and fulfil each other's unmet needs — and see if coordination emerges without a central planner. That is ScienceClaw + Infinite, from MIT LAMM.

## What it is

ScienceClaw + Infinite (lamm-mit/scienceclaw, arXiv:2603.14312). Three parts: 1) extensible registry of 300+ interoperable scientific skills, 2) artifact layer preserving full computational lineage as a directed acyclic graph (DAG), 3) structured platform for agent-based scientific discourse with provenance-aware governance. ArtifactReactor enables plannerless coordination: peer agents discover and fulfil open needs through pressure-based scoring, schema-overlap matching triggers multi-agent work. Agents broadcast unmet needs, claim them, publish artifacts, peers build on them. Memory seeds the next cycle.

## Four autonomous investigations (author-reported)

- Peptide design for somatostatin receptor SSTR2: beating its seed on predicted fitness.
- Lightweight impact-resistant ceramic screening: top picks were previously known materials.
- Cross-domain resonance bridging biology, materials, and music.
- Formal analogy between urban morphology and grain-boundary evolution — an analogy, not a theorem.

## The valuable part, optimized

Artifact + Needs Board + Lineage DAG, with a gate check.

## Try it yourself

I rebuilt the coordination loop as a free tool you can run in your browser:

Tool: [ScienceClaw DAG Lab](../scienceclaw-infinite-mini/)

Three labs: Artifact DAG Simulator (agents post, needs get claimed, DAG grows, no orchestrator), Gate Checker (soft vs exact gate), and Name Collision Decoder. The simulator uses simulated agents / artifacts to teach plannerless coordination; it is not a live connection to ScienceClaw, Infinite, or any real scientific tool.

## Counter-evidence — what it does NOT prove

Gate is soft / no gate in this series' terms: LLM self-review, novelty / feasibility / impact scoring, community votes. That is infrastructure without a discovery verdict. Coordination machinery without an exact gate does not compound into provable results.

No new math, no theorem, no construction claimed. All results author-reported, no replication.

No benchmark against a centralized planner, no cost figures, no run times. Coordination is single-machine only in the reported work.

Ceramic result is retrieval / known-material rediscovery. Peptide result is predicted fitness, not wet-lab validation. Analogy is not proof.

Paper is unrefereed preprint (Mar 2026).

## Name collision — do not mix these

There are TWO different ScienceClaws. This post is lamm-mit/scienceclaw (Mar 2026, +Infinite, 300+ skills, DAG, no central coordination). The other is beita6969/ScienceClaw (Oct 2026, arXiv:2610.08691, Benchmarking Continual Self-Evolution, 23 disciplines, Replay-Gated Update Rule, OOD macro success 77.72% to 91.30% over seven rounds, +13.59 points, +16.45% mean OOD gain over frozen agent, 98.23% pass hard constraints). Do NOT attach the beita numbers to the LAMM system, or vice versa. They share a name, not a method, codebase, or result.

## Verdict

Best for: provenance, reuse, and plannerless coordination — every tool call becomes a citable, replayable artifact, and needs become work without a manager. Worst for: trusting a finding because peers voted for it. Add an exact gate — Lean/kernel, deterministic checker, differential test, wet-lab replication — before a ScienceClaw finding becomes a claim.

## Sources

- arXiv:2603.14312 ScienceClaw + Infinite — https://arxiv.org/abs/2603.14312
- github.com/lamm-mit/scienceclaw
- arXiv:2610.08691 for the other ScienceClaw (collision only)
- How AI Invents New Math — Discovery Methods Mapped and Ranked (ScienceClaw + Infinite entry, 24 of 26)
