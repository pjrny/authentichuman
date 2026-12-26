---
title: If every statute were a commit and every country a repository, we could diff, blame, roll back, and lint the law itself.
slug: global-law
date: 2026-12-25
tags: science; AI; math; law; interactive tool; How AI Invents New Math
summary: lexifina/global-law puts the world's law in git — each body of law its own repository, every commit one law taking effect — so you can show, diff, blame, and lint legislation like software. The exact-gate pattern re-derived outside math; counts are project-reported and it is not an official source.
---

If every statute were a commit and every country a repository, we could finally diff, blame, roll back, and lint the law itself. That is what Lexifina built — in one day, starting 28 Oct 2026.

## What it is

lexifina/global-law: The world's law in git. Each body of law is its own repository — a country's law, a state's or city's, or a court's decisions — joined as submodules in one global history. In a dated history, every commit is one law taking effect, written by that law; in case law, one decision on the day it was decided. Tools order versions by In-force date, which matters where a record was not committed in that order.

Questions as commands (from the repo README):

- Every change to 11 U.S.C. §1182, with the law that made each: `python3 tools/law.py log united-states/federal/usc/title-11/1182.md`
- Which law wrote each line of it today? `python3 tools/law.py blame 2026-01-01 united-states/federal/usc/title-11/1182.md`
- §1182 as in force on 1 May 2022: `python3 tools/law.py show 2022-05-01 united-states/federal/usc/title-11/1182.md`
- What changed between two dates: `python3 tools/law.py diff 2022-05-01 2022-07-01 united-states/federal/usc/title-11/1182.md`
- The last law in force in every country on a day: `python3 tools/law.py world 1990-10-03`

Also: REST API and read-only MCP server, no key. Host it yourself with git + Python. Tools are CC0. Law text sits in each country's repository under that repository's own terms.

## The exact-gate pattern, re-derived outside math

From the How AI Invents New Math file: global-law is grouped with the exact-gate sources — Lean kernel, deterministic checker, oracle binary, immutable scalar metric. Its loop: deterministic detectors mine versioned corpora for candidate drafting errors; language models filter ~74,000 flags; humans check survivors against official gazettes; selected findings are kernel-checked in Lean (lean-proofs restates findings as Lean 4 theorems). No evidence verifier results retrain the proposers.

A vulnerabilities section lints legislation like software.

## Evidence — project-reported

No new math theorems — formal results about law: dead and phantom references, rules in force before publication, empty periods, tax models. Largest flag categories (project-reported): lapsed time limits 20,770; repeal gaps 15,876; dead currencies 8,394. Scale in the source file: 726 legislation and 97 case-law repos per the org page. Repo itself (checked Dec 2026): created 2026-10-28, 348,677 commits, 2,583 stars, 246 forks, 15,545 tags.

## Try it yourself

I rebuilt the loop as a free tool you can run in your browser:

Tool: [Git for Global Law Lab](../global-law-mini/)

Three labs: Time-Travel Provision Reader, Blame Lab, and Vulnerabilities Linter + Triage. The tool uses sample illustrative versions and simulated detectors to teach the workflow; it is not a live connection to the global-law repos, MCP server, or a real statute database.

## Counter-evidence — what it does NOT prove

Counts are self-reported, no independent verification.

The repo's own FAQ admits most flags turn out lawful, cured, intended, or corpus errors — a flag is a candidate, not a bug.

None has been tested in court.

Coverage is very uneven, acknowledged by the project and independent review. Where a publisher keeps only today's text, or each law as first enacted, the corpus says so (history in manifest.json) — time-travel only works where the record covers it.

It is not an official source. Verify against the official gazette before relying on it.

Lean proofs are about formal restatements of findings, not the law itself. A kernel-checked theorem about a restated rule does not make the restatement the law.

CC0 covers the tools, not necessarily the law text in each per-country repo.

Not legal advice.

## Verdict

Most valuable part: versioned law as queryable infrastructure — show / diff / blame / world-on-a-date — plus lint-then-triage as a discipline. The Lean-gate pattern re-derived in a non-math domain is its value for this series. Worst for: treating a flag count as a defect count, or treating a git corpus as an official gazette.

## Sources

github.com/lexifina/global-law (README, checked Dec 2026); How AI Invents New Math file, §10 global-law entry.

## Series status

20 of 26 — How AI Invents New Math.
