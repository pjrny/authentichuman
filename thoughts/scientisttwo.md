---
title: Give an AI a published ML paper, its code, and its benchmarks. It finds the weaknesses, invents a better method, runs the experiments, writes the paper — then argues with itself in simulated peer review until it passes. That is ScientistTwo.
slug: scientisttwo
date: 2026-12-28
tags: science; AI; math; interactive tool; How AI Invents New Math
summary: ScientistTwo is a fully autonomous multi-agent framework that improved on the human method in 86 of 107 ML problems, at about 2.5 days and $3,765 per paper. But its in-loop reviewer ScholarPeer grades its own papers 7.5/10 with 91.9% acceptance, while a held-out reviewer gives 5.7/10 and 72.1% — circular grading is the central flaw.
---

Give an AI a published ML paper, its code, and its benchmarks. It finds the method's weaknesses, invents a better one, runs the experiments, does the ablations, writes the paper, and then — in a simulated peer review — argues with itself until the paper passes. That is ScientistTwo.

## What it is

ScientistTwo is a fully autonomous multi-agent framework from Google Cloud AI Research and University of Waterloo (Nam, Yoon, Pan, Wang, Meng, Ranganathan, Pfister), arXiv:2609.19644, 17 Sep 2026, preprint, not peer-reviewed. Models: Gemini 3.6 Flash and Claude Opus 4.8, with Claude Code doing coding.

Pipeline, 7 stages:

1. Human gives problem — accepted ICLR / ICML / NeurIPS paper + code + benchmarks.
2. Agents find limitations of the human SOTA method.
3. Agents generate and rank seed ideas for novelty.
4. Idea experiments: subset-first screening, then full-scale runs vs reproduced baseline, then vs original SOTA.
5. Idea evolution + best-idea selection from traces.
6. Ablation studies to isolate which component caused the gain.
7. Drafting + simulated peer review: ScholarPeer reviews, Rebuttal Agent runs targeted supplementary experiments, Meta-Review Agent loops until acceptance criteria met. Output: manuscript + fully executable codebase.

## Claimed evidence

- 107 problems from accepted ICLR / ICML / NeurIPS papers.
- Improved on human method in 86 of 107 (80.4%).
- Average relative gain 25.2% on the wins; median gain 7.7%.
- ~2.5 days and ~$3,765 per paper.
- ScholarPeer (in-loop AI reviewer): papers average 7.5/10, 91.9% acceptance.
- Stanford Agentic Reviewer (held-out, not used in development): 5.7/10, 72.1% predicted acceptance.
- Human evaluation: 9 experienced reviewers rated 33 NeurIPS-derived papers — 3.7/5 standalone, parity (3.0 = no preference) vs human originals side-by-side, humans kept slight edge on methodological rigor (2.9).
- Citation audit: without reference verification, 19 hallucinated references out of ~1,840. With verification, 0 of 1,814. It also caught and discarded 1 solution that gamed task rules (reward hacking).

## Try it yourself

I rebuilt the loop as a free tool you can run in your browser:

Tool: [ScientistTwo Grader-Circularity Lab](../scientisttwo-mini/)

Three labs: Pipeline Simulator (7 stages, 107 problems, 86/107 success, mean vs median, ~$3,765 / ~2.5 days per paper, in-loop reviewer toggle), Grader Circularity Checker (ScholarPeer in-loop vs Stanford held-out vs human ratings, the rebuttal-round effect, ICML / NeurIPS / ICLR presets), and Mean vs Median Decoder (25.2% mean vs 7.7% median, outlier slider, the 21 failures that produce no paper, citation audit). The simulator uses simulated runs to teach the loop; it is not a live connection to ScientistTwo, ScholarPeer, or Stanford Agentic Reviewer. Sample / illustrative data where stated in the tool.

## Counter-evidence — what it does NOT prove

Circular grading is the central flaw. ScholarPeer shares 2 authors with ScientistTwo, sits inside the drafting loop, and is then used as a primary evaluation metric. Authors themselves call it an "in-distribution evaluation" and say it is "not surprising" ScientistTwo scores well on it.

Held-out test is much closer, and worse on the biggest set: ICML 2026 spotlights (64 human, 49 AI) — human 6.1/10, 96.9% acceptance vs AI 5.7/10, 69.4%. NeurIPS 2025: near tie (human 5.5/76.3% vs AI 5.6/75.8%). ICLR 2026: AI ahead 5.4 vs 5.2, but on only 4 AI vs 5 human papers — too small to generalize.

Rebuttal-round signature of optimizing to the grader: after round 1, ScholarPeer acceptance 79.6%, Stanford 73.5%. After round 2, ScholarPeer rose to 93.9% while Stanford fell to 69.4%. Extra round made papers better at satisfying the in-loop reviewer and slightly worse to the outside one.

ScholarPeer is harsh on real papers: it would have rejected 40% of ICLR 2026 sample, ~1/3 of NeurIPS 2025, ~1/5 of ICML 2026 spotlights — papers that passed human peer review.

Mean vs median: 25.2% mean vs 7.7% median means a few large wins pull the average up. Mean counts only the 86 wins.

Survivorship: review averages cover only the 86 successes. The 21 failures produced no paper and no score.

Setting favours the system: problems drawn from AutoSOTA benchmark set where each paper comes with runnable code and measurable target. No new theorems or constructions claimed. No independent replication.

Authors' own ceiling: does "not yet consistently achieve the caliber of spotlight or oral presentations" — matches Stanford numbers.

AI review scores are not acceptance. Stanford reviewer correlates with a human reviewer at Spearman 0.42; two humans correlate at 0.41. Noisy either way. It reads only first 15 pages of a PDF.

Sloppiness signal: case-study paper running header reads "Under review as a conference paper at ICLR 2025" — template leftover in a paper citing 2026 work.

## Verdict

Best for: end-to-end empirical ML research automation — reproduce baseline, screen ideas cheaply, ablate, draft with verified references. Benchmark gains are the strongest part: a benchmark number does not care who wrote the code. Worst for: trusting an AI review score as proof of publishability, especially when the grader was in the loop. Always demand a held-out grader + human read.

## Sources

- Nam et al., ScientistTwo, arXiv:2609.19644, 17 Sep 2026 — https://arxiv.org/abs/2609.19644
- Onur Oncer, Who graded the AI scientist's papers — https://onuroncer.com/signal/who-graded-the-ai-scientists-papers/
- ScholarPeer, arXiv:2601.22638; Stanford Agentic Reviewer, paperreview.ai
- How AI Invents New Math — Discovery Methods Mapped and Ranked (ScientistTwo entry)
