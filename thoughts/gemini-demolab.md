---
title: Don't write one giant prompt. Load skills. That is Gemini DemoLab, a library of agent skills from the Gemini team.
slug: gemini-demolab
date: 2026-12-30
tags: science; AI; math; interactive tool; How AI Invents New Math
summary: Gemini DemoLab (25 of 26 — How AI Invents New Math) is skills as reviewable, versioned, swappable craft: load only what the task needs instead of cramming one giant prompt. But its gate is soft — judge preference, self-reported with Gemini judges — and preference is not truth.
---

Don't write one giant prompt. Load skills.

## What it is

Gemini DemoLab is a library of creative, frontend, and experimental agent skills from the Gemini team. Repository: google-gemini/demolab. Created Oct 20, 2026. Apache-2.0. 12,116 stars, 752 forks at check time. Skills are a lightweight, open technique for giving a coding agent reusable craft, design direction, and workflow guidance right when a task needs them — without bloating every prompt.

Four skills:

- **deep-research:** Conduct deep, multi-agent research on complex topics by spawning parallel subagents that independently search, verify primary sources, and synthesize cited reports.
- **gemini-frontend-design:** Design and build polished websites and web apps tailored to the brief. Covers opening screen format, layout, color, typography, custom imagery, copy, and motion.
- **nano-banana-parallax:** Build scroll-driven 4K multi-plane 2.5D parallax storytelling websites using Gemini Nano Banana 3's native transparency, a Node.js + sharp RGBA pipeline, and Playwright pixel-contrast QA.
- **research-visuals:** Companion to deep-research that turns verified evidence into subtractive charts, diagrams, hardware cutaways, editorial or science illustrations, and maps using HTML/SVG and Gemini Nano Banana 3, keeping tables native.

Install: `npx skills add google-gemini/demolab --skill deep-research` (and similarly for the other three), or via Context7, Antigravity, Claude Code, Cursor, OpenAI Codex.

## Claim / mechanism

Proposer: agent loads only the skill(s) the task needs. Gate: in DemoLab's own terms, preference / judge evaluation — not an exact verifier. Feedback: preference scores. Reuse: skills are versioned, swappable, reviewable — one card at a time, not copy-paste forever.

## Evidence — project-reported

- deep-research: Tested across hundreds of blind evaluations with Gemini 4 models, judges preferred output generated with this skill more than 90% of the time.
- gemini-frontend-design: Users prefer designs with this skill 67% of the time over no skills, and 75% of the time against popular third-party frontend design skills.
- research-visuals: In a 40-topic blind multimodal AI-judge evaluation with Gemini 4 models, pairing deep-research with research-visuals beat deep-research alone with rendered Mermaid diagrams in 78 of 80 directed comparisons (38-0-2 in swapped pairs, 97.5% win rate) and beat an earlier 57-line version 54-17-7 across 39 matched topics, while keeping DeepSearchQA subset accuracy at 5/5 (100%) and emitting 0 visuals on explicit text-only prompts.
- nano-banana-parallax: Tested extensively for layout consistency, unobstructed subjects, WCAG contrast, and automated Playwright QA.

## Try it yourself

I rebuilt the idea as a free tool you can run in your browser:

Tool: [Gemini DemoLab Skill Lab](../gemini-demolab-mini/)

Three labs: Skill Composer (pick a task, load only the skills it needs, compare against one giant prompt), Preference vs Truth Checker (preference score separated from a verifiability checklist), and Counter-evidence Decoder (how each headline shrinks, plus install commands). It uses the package's reported numbers to teach the distinction; it is not a live connection to DemoLab or any Gemini model.

## Counter-evidence — what it does NOT prove

Preference is not truth. A judge that picks what looks better can reward fluent, pretty answers even when they are wrong. Keep verification separate from taste.

All performance numbers are self-reported by the Gemini team, using Gemini 4 models and Gemini / AI judges. No independent replication, no paper, no external benchmark.

Judge-preference evaluations are in-distribution: same model family judging its own skill outputs. That inflates preference.

No new math, no theorem, no construction claimed. In this series' gate terms: soft / no gate. Tool-runs-as-described checks, votes, preference judgements. Infrastructure without a discovery verdict.

Disclaimer in the repo itself: This is not an officially supported Google product. Not eligible for the Google Open Source Software Vulnerability Rewards Program.

Small, young repo: 12 commits at check time. Star count is volatile and is not evidence of correctness.

Skills can also encode a house style and lock in one taste. A skill that makes every demo look polished can hide a weak claim behind good typography.

DeepSearchQA subset accuracy 5/5 is a tiny subset — do not read it as general factual accuracy.

## Verdict

Most valuable part: skills as reviewable, versioned, swappable craft — compose, don't cram. That is genuinely reusable. Worst reading: treating a 90%+ judge-preference win as proof the research is right. Preference measures preference. Verification still needs a primary source, a citation that opens, a number that matches, and a method you can rerun.

## Sources

- github.com/google-gemini/demolab (README, checked Dec 30, 2026)
- How AI Invents New Math — Discovery Methods Mapped and Ranked (Gemini DemoLab entry, 25 of 26)
