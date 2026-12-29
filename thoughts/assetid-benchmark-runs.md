---
title: AssetID Benchmark Runs — Can We Still Read Who Owns It?
slug: assetid-benchmark-runs
date: 2026-12-29
tags: assetid; benchmark; likeness; provenance
summary: Journal of AssetID benchmark runs by asset type, pipeline stage and copy generation (G0-G5, G-clone, G-context, G1000). Scenarios give emotion to the logic; reports cache here, not in the paper.
---

# AssetID Benchmark Runs

The scenarios exist to give emotion to the logic. A creator uploads a picture. A platform strips it, a stranger screenshots it, someone clones it, it appears inside somebody else's photo. At every generation we ask one question: can we still read who owns it, confidently enough to notify the owner their asset is being used?

Soft binding recovers a candidate, never auto-assigns ownership. Similarity is not registration. Signatures authenticate records, not identity or consent.

## Run 1 — 2026-12-29, picture, synthetic
- Watermark ownership read: G0-G5, 10/10 at every generation, confidence ~0.999. Synthetic noise/quantization proxies; real JPEG/resize/crop next.
- Multi-hash matcher v2: same-image 0.98-1.00 vs different-image max 0.75 across brightness, noise, quantize, resize. Full-frame crop fails; region variants exist for crops.
- PDQ baseline: separates, thinner margin than v2 on this set. Real photos decide.
- C2PA soft-binding registry: 87 algorithms checked; ours not listed yet, private soft bindings for now.

## Next runs
G-clone (synthetic clone), G-context (asset inside other uploaded content, owner searching), G1000 (1000-generation lineage, strict synthetic corpus, ground truth and lineage persisted). Beta catalog: /protect/assetid-beta/
