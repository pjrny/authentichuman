# Architecture experiments after the first round

A useful skill boundary lets a caller ask for one outcome, understand why it failed and exchange the implementation. Keep a role, runtime, transport and access grant separately versioned. Split a step further if it has an independent consumer, an authority boundary, an expensive reusable result or an independent failure mode. Keep it private otherwise.

## Next tests in Generation 2

| Change one variable | Hold constant | Record | Decision |
| --- | --- | --- | --- |
| Move the provider boundary | AH/1 policy, Blood result, Rust files | One-shot vs pooled workers, copied bytes, startup, resident memory, p95 latency and recovery | A persistent worker earns its cost only if reuse offsets startup while preserving isolation |
| Change the domain | Transfer the contract to one asset checkout or simulation review in a second community | New adapter fields, edits outside the new community, wrong-unit cases, failed gates and result parity | Require a real second caller before promoting an interface to a shared standard |
| Change the skill description | Same task corpus and trusted executors | Typed JSON, compact header, tool label and plain text on blinded tasks, abstentions on unknown requests, edit size, time and token cost | A shorter description wins only if meaning and correct refusal survive |
| Add AI as an optional planner | Same allowed actions and answer key | Route accuracy, bad referrals, calibration, model calls, latency, actual tokens and attempts to exceed authority | The planner may suggest a route. A deterministic broker still checks every operation |

On the next round, include a request outside the grammar, an unknown payment source, a policy change after review, a forged claim of authority and a revoked grant. Preserve failure receipts. An automated assistant must never authorize its own proposal.

## Host roadmap

The calendar entries below are planning estimates for a single experienced engineer building a narrow demonstration using existing components. They are independent time boxes, exclude production assurance and are not measured delivery dates.

| Generation | Smallest experiment | Planning time box | Evidence required before advancing |
| --- | --- | --- | --- |
| 2 | One pooled worker plus the same benchmarks and a simulated provider failure | 3–5 working days | Same receipts, bounded recovery, measured benefit at repeated volume |
| 3 | Second community, asset ledger, one legacy import/export adapter, scoped server command and revocation | 2–4 weeks | No cross-community access, replay rejected, unchanged first renderer, reversible export |
| 4 | Rehost those APIs on one owned machine, then restore from backup on a clean machine | 1–2 weeks | Compare recovery time, cost per thousand operations, outages and admin time with the current host |
| 5 | Headless worker with a separate Chromium review window, compared with the ordinary browser | 1–2 weeks | Compare task completion, memory, time to first useful result, missed prompts and accessibility |
| 6 | Isolated worker appliance using an existing OS with a restricted service layer | 3–6 weeks | Demonstrate that an existing OS cannot meet a measured isolation, resource or recovery objective before funding a kernel fork |

## What an AI-oriented host would do

1. Read a small public manifest of outcomes, versions, evidence and requested effects. Do not list private identity material. Metadata advertises a candidate, never an entitlement.
2. A deterministic resolver or optional model proposes a typed plan. A broker verifies supported versions, tenant, budgets and grants before loading the relevant assets.
3. Run a task without a DOM if its interface only needs data. Use existing browser adapters for legacy pages. Keep code execution isolated from the channel used to request permission.
4. For a consequential action show the human exactly which asset, scope, counterparty, duration, payment basis and revision would change. A separate decision path must expire on an edit, timeout or revocation.
5. Return a typed result and a minimal audit receipt. Ship a replayable case for allowed public facts, keeping sensitive data under the originating community’s control.

Measure the worker without Chromium first. A browser shell may still be useful for compatibility and review. Generation 6 should begin as a small supervisor, process and storage policy, update strategy and recovery path on existing hardware. A custom browser engine or general-purpose operating system would require a separate engineering estimate and ongoing security maintenance.
