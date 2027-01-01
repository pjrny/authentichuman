---
title: Don't train a new science model. Give the coding agent you already have 100+ reusable, testable recipes — and let it run atomistic simulations itself.
slug: atomisticskills
date: 2026-12-31
tags: science; AI; math; interactive tool; How AI Invents New Math
summary: AtomisticSkills (26 of 26 — How AI Invents New Math, series finale) turns a general coding agent into a computational materials assistant with workflows, SKILL.md recipes and MCP tools. Its gate is empirical, not exact — DFT-stable is not synthesizable, and nothing is experimentally validated yet.
---

Don't train a new science model. Give the coding agent you already have 100+ reusable, testable recipes — and let it run atomistic simulations itself.

## What it is

AtomisticSkills, from Rafael Gómez-Bombarelli's Learning Matter group at MIT, with co-authors at Harvard, Kookmin University and Shell. Open-source, MIT License. Paper: arXiv:2605.24002, May 2026, unrefereed. Repo: github.com/learningmatter-mit/AtomisticSkills.

Three layers:

- **Workflows** — reusable end-to-end pipelines for a research goal
- **Skills** — middle recipes, each a SKILL.md folder with scripts + tests: how, well
- **Tools** — bottom via MCP: fixed inputs/outputs, ASE, pymatgen, LAMMPS, MLIPs (MACE, CHGNet), DFT (VASP / QE via Atomate2), Materials Project, databases

Installs as a plugin for Claude Code, Codex, Cursor, Antigravity, Hermes and other coding agents. v2.0.0 (Oct 6, 2026): 133 skills, 9 workflows, 49 MCP tools, 10 tool servers in one count; site copy says 95+ skills / 46 tools — counts are version-dependent.

## Campaigns

Generative design of Li-ion solid-state electrolytes, high-throughput MOF screening for CO2 capture, autonomous MLIP benchmarking and fine-tuning, multi-stage structure-based virtual screening for drug design (CDK2 docking), Fe-oxide OER catalysts, multimodal X-ray diffraction.

Headline materials claim: screening 500 generated halide candidates yielded two previously unreported predicted Li-ion electrolytes, LiErCl4 and LiErBr4, DFT-stable with predicted conductivities 63.4 and 4.5 mS/cm.

Benchmark (separate leaderboard, not in paper): 31 tasks, 7 models, average pass rate 74.0% without skills → 92.0% with skills. Qwen3.8-27B gained most, +25.8 points. Literature coverage via LLM text-mining: 56.2% materials science, 44.9% chemistry, 62.4% drug discovery.

## Try it yourself

I rebuilt the idea as a free tool you can run in your browser:

Tool: [AtomisticSkills Skill Composer Lab](../atomisticskills-mini/)

Three labs: Skill Composer (goal → Workflow → Skills → Tools chain), Electrolyte Screening Simulator (500 halide candidates, hull / temperature / MD sliders, LiErCl4 and LiErBr4 as paper-reported screening metrics), and Gate & Counter-evidence Decoder (31-task benchmark, literature coverage, DFT vs MLIP tradeoff, the missing synthesizability gate). The simulator uses simulated candidate data to teach the screening loop; it is not a live connection to AtomisticSkills, VASP, LAMMPS, or Materials Project.

## Counter-evidence — what it does NOT prove

Authors state the conductivities are screening metrics from short simulations with human-reviewed thresholds, not rigorously converged values for experimental validation. Nothing experimentally validated.

Benchmark caveats: tasks written by same team, most models single trial (k=1), table labeled preliminary in secondary coverage, benchmark not in the paper itself.

Coverage figures rest on LLM text-mining of papers — a coverage estimate, not a measured reproduction rate.

Gate is empirical / approximate, not exact: DFT is functional-dependent, MLIPs extrapolate, short MD can rank wrong. DFT-stable ≠ synthesizable, ≠ functional. Synthesizability / function is the second gate nobody has — feedback is still contested experimental judgement.

Skills are human-curated, not evolved from successful runs. Partial flywheel: agent composes plan, human approves, simulations run. No new math, no theorem, no proof claimed.

Count drift: 100+ skills in paper, 133 in v2.0.0, 95+ on site, 30 in one index — always check version/date.

## Verdict

Best for: turning a general coding agent into a competent computational materials assistant, with reusable recipes and a real numerical gate (DFT / MLIP + quantitative filters). Worst for: trusting a screening conductivity as an experimental value, or counting benchmark / coverage numbers without their caveats.

Series close: 26 of 26 done. The pattern across all 26: every high-ranked method pairs an exact, cheap verifier with a hub problem; every low-ranked one lacks an exact gate. AtomisticSkills sits in the middle — empirical gate, high throughput, real infrastructure — and its missing second gate (synthesizability + function) is exactly where the next branch could spawn.

## Sources

- github.com/learningmatter-mit/AtomisticSkills
- arXiv:2605.24002
- AtomisticSkillsBenchmark leaderboard
- How AI Invents New Math file
