# Bringing a business folder into AH/1

This separate experiment asks whether a folder supplies enough evidence for a **local licensing draft** about portrait AH-07. The required fields are the buyer, amount in USD cents, term in days and explicit training setting. The destination is a SQLite staging table. Nothing here grants permission, authenticates evidence or writes to a live service.

## Run

Use Python 3.10+ with ReportLab and the Poppler command `pdftotext` available on PATH. The local reference used Python 3.12.16, ReportLab 4.4.10 and Poppler 25.03.0. From the round-3 directory, pass a destination that does not exist.

```sh
python3 intake/run.py --out intake-trial
```

There is no input-directory flag. The test generates its own 18 fictional folders and makes no network requests. It needs no database server or cloud credential. It fails if a control regresses, a draft disagrees with the expected values, or replay inserts extra rows.

- `folders/` contains real PDF files with a text layer, HTML snapshots, single-row CSV exports, free-text notes and an opaque sample. English and German are represented. The fixture labels in `truth.json` are for scoring only.
- `results.json` records decisions and reasons for each folder, per-strategy summaries, sample times, trial environment and two detailed examples. Read `example` for a draft assembled from two sources and `conflict` for a late contradiction.
- `staging.sqlite` stores decisions, file fingerprints, quoted field-level evidence and extracted line numbers. The first two tables below include all comparison strategies. Only scoped results can stage drafts or request a reader.

```sql
SELECT strategy, case_id, state, reason FROM decision ORDER BY case_id, strategy;
SELECT field, value, name, extracted_line, quote, sha256
  FROM evidence WHERE strategy='scoped' AND case_id='I07';
SELECT * FROM draft;
SELECT * FROM tool_request JOIN tool_request_case USING (capability);
```

Extracted lines refer to the decoded text. CSV evidence uses a deterministic one-row text rendering. The source name and SHA-256 fingerprint lead back to the original fixture. Byte-identical copies with the same extension within one case contribute evidence once. The inventory and provenance still record each copy.

## What counts as enough evidence?

Every folder comes with a simulated trusted host inventory. It names the requested subject, source access, optional source scope, completeness and an optional candidate budget. Content does not grant access. In a real integration an adapter would have to establish these facts before any exclusion could be justified. Untrusted or absent source tags must travel through the unknown-scope path.

| Strategy | Work performed |
|---|---|
| full | Read every permitted source, honoring the explicit candidate cap. |
| scoped | Skip a file only when trusted metadata places it outside this subject. Read every allowed in-scope and untagged candidate within the cap, even after finding a complete record. |
| first | Deliberately unsafe negative control. Stop at the first complete record and miss later evidence or coverage gaps. |

The scoped test shrinks the set of bodies it needs to open. It does not halt on a score threshold. A complete set of values alone cannot establish that no conflicting correction or withdrawal remains. If a relevant file is unavailable, the inventory is incomplete, the budget expires or a reader is missing, the destination remains empty for that request. In these examples a withdrawal stops drafting and a contradiction goes to review. Only a single supported value for each field with adequate coverage can result in a staged draft.

A `.vxq` file demonstrates the missing-tool path. Two requests create one pending `read:.vxq` capability linked to two case IDs. This is a request queue only. Implementation, approval and reprocessing would be separate steps. No reader is automatically installed.

## Interpreting the measurement

Each timing sample covers all 18 folders. The clock includes loading the inventory, file I/O, parsing, launching `pdftotext`, fingerprinting, decision-making and collecting provenance. It excludes generating fixtures, scoring and staging. The run rotates strategy order over 21 measured batches after two warmups. Median and quartiles are order statistics. This is a small warm-file benchmark and includes process startup noise.

File counts and bytes count source bodies read by the collector. Every arm also reads the same manifests, reported separately in `inventoryBytes`. Fewer bytes need not improve elapsed time. A large unsegmented folder without trustworthy metadata can require scanning all permitted files. Case I18 exercises this condition.

Correctness requires the expected state and, if ready, every exact output field. Incorrect readiness is counted separately. The database key uses a synthetic immutable case ID. Replay reruns extraction and checks identical results before verifying zero changes. A real revision would need a new identity, invalidation rules and a new review.

## Limits

This is a controlled demonstration of orchestration and evidence coverage. The fixtures and short extraction grammar were designed together. They cannot measure general language understanding, real-world accuracy, document trust or reliable recognition of arbitrary corrections. Known subjects in the fixtures use explicit AH identifiers. The HTML parser ignores script, head and style content, and quoted instructions have no executable path. A sentence formatted like a fact can still fool a pattern matcher. Production intake would also need source authorization, revision lineage, context-aware extraction, protected storage, constrained parsers, error handling and independent human-reviewed cases. Scanned PDFs, OCR, dynamic sites, unrestricted uploads and live Drive ingestion are outside the test.
