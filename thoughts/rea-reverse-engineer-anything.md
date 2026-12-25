---
title: See a feature you like in an app. Ask your coding agent how it works — inside the compiled app.
slug: rea-reverse-engineer-anything
date: 2026-12-24
tags: science; AI; math; interactive tool; How AI Invents New Math
summary: REA (Reverse Engineer Anything) is an MCP server + CLI that lets coding agents inspect compiled apps without source code through Ghidra, Hopper, IDA, Frida and others — evidence-carrying findings, differentially tested against the original binary as oracle. Exact-gate, medium branch potential; relevance to math is analogical.
---

See a feature you like in an app. Ask your coding agent how it works. REA lets it look inside the compiled app — without source code — explain the feature, show the evidence, and build a version for your project.

## What it is

REA (morluto/rea) is an MIT-licensed MCP server + CLI that connects coding agents to existing reverse-engineering tools: Ghidra, Hopper, IDA, Frida, JADX, Binwalk, and others. It covers native binaries, JavaScript and Electron apps, .NET assemblies, Android apps, firmware, websites, and recorded runtime / network activity.

It is NOT a new decompiler. It is a unified, agent-drivable interface plus evidence-carrying findings. Setup: npx rea-agents setup. Agents supported include Claude Code, Codex, Cursor, Gemini CLI, Windsurf, Devin, OpenCode, and others.

Loop: Agent asks a specific question → REA routes to the right tool → returns functions, module relationships, network requests, assembly, byte offsets → agent cites observations and calls out what remains unknown.

## Why it matters for invention

The valuable pattern is oracle-verified reconstruction. The agent hypothesizes a recovered formula. The original binary is the oracle. Reconstructions are differentially tested against its behaviour. In the strongest lane, the rebuild is compiled with a pinned toolchain and must match the original bytes. Mismatches send the agent back to the instructions.

Showcase evidence (project-reported):

- DX-Ball sound-pan: recovered formula matched the original on 3,205 test cases and reproduced all 63 compiled bytes under a pinned toolchain.
- Dinosaur game: speed starts at 6, grows by 0.001 per update, capped at 13 — rebuilt with a speed slider.
- Notion: traced copy from page through preload and main process to Electron clipboard.
- Aegis: rebuilt Android authenticator 6-digit login codes (30-second window).
- CTF: 26 masks → 26 equations → flag confirmed with the original program.
- TH04: recovered DOS bullet-ring spacing and aiming.

In the series ranking, REA is classified as exact-gate, medium branch potential. Relevance to math discovery is analogical: oracle-verified program synthesis as a template. The gate is the binary, not an LLM judge.

## Try it yourself

I rebuilt the loop as a free tool you can run in your browser:

Tool: [REA Evidence-First Lab](../rea-reverse-engineer-anything-mini/)

Three labs: Oracle Differential Tester, Evidence Record Builder, and Byte-Match Lane + Counter-evidence. The tester uses simulated oracle functions for the presets to teach differential testing; it is not a live connection to Ghidra / Hopper / IDA / Frida or to a real binary.

## Counter-evidence — what it does NOT prove

REA does no decompilation itself. Output is pseudocode / assembly from Ghidra / IDA / Hopper — not the vendor's original source. Variable names, comments, and file structure are lost in compilation and cannot be recovered.

Pseudocode can mislead. In DX-Ball, the first decompiler view hid the input to the function. The instructions revealed it. An agent trusting pseudocode alone can be confidently wrong.

Decompiler errors pass through as facts. Invented names, assumed struct layouts, fabricated call paths are documented failure modes when provenance is not strict.

One showcase audit found 58 still-unresolved unknowns in a result, with Ghidra names like param_1 / local_1c, explicitly labelled as decompiler output, not original source.

Exotic architectures, bare-metal ARM Cortex-M without symbols, big-endian MIPS, obfuscation, and anti-analysis protections break it. When input is ambiguous, LLMs hallucinate data structures and purposes that do not exist.

Real-time network protocol analysis is flagged experimental in the codebase.

Popularity is not proof. Star / fork counts are inconsistent across sources and trackers (repo page shows ~509,960 stars at time of checking, other trackers show far lower / different counts). Verification numbers come from the project's own ledger / case studies, not independent replication.

Native deep analysis needs a disassembler installed and configured. JS / .NET static work needs only Node, but native work does not.

Targets are pinned: exact versions and hashes. A new app release can change addresses and break a trace.

Legal gate: REA is for lawful research, education, interoperability, software preservation, and analysis of software you own or are authorized to examine. It grants no commercial tool licence (IDA / Hopper / JEB), no key, no activation. Cracked copies, stolen keys, and bypassing licence / technical controls are not authorized. Its own disclaimer says analysis output, including AI-assisted results, may be incomplete or wrong.

No new mathematics. REA recovers algorithms; it does not invent theorems.

## Verdict

Best for: evidence-first investigation of software you own — ask a narrow question, demand byte offsets / assembly / unknowns, then differentially test any rebuild against the original binary. Worst for: trusting a decompiler summary, cloning an app, or treating stars as verification.

## Sources

github.com/morluto/rea (README, Disclaimer, setup); rea.tools; How AI Invents New Math file, second-layer REA entry; independent REA reviews / explainers on limits, pseudocode misleading, unknowns, and hallucinated decompilation.

## Series status

19 of 26 — How AI Invents New Math.
