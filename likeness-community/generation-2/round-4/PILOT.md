# Two-site pilot handoff

Start the next thread with [Benchmark 4](README.md) on the community-likeness-gen2 branch of pjrny/authentichuman. The current scope is a website, a few tools and up to two API integrations. All examples use fictional inventory. Neither business is connected. No live site was created or changed.

## Keep business data separate from application updates

| Part | Working example | What the pilot still needs |
| --- | --- | --- |
| Shared skill runtime | [AH/1](../../generation-1/src/language.js) with interpreted and prepared execution | Pin a tested commit. Keep application functions separate from business rules. |
| Site settings | [Two independent configurations](sites.json) | Confirm brands, domains, approved messaging, accessibility, URLs and redirects. |
| Python worker | [Intake](ingest.py) and [scope removal](blind.py) | Isolated private staging, approved export formats and sources of truth, bounded parsing, OCR or manual review. |
| Product records | Site plus SKU, display title, USD cents, minimum quantity | Confirm variants, units, currencies, territories, price visibility and source revision. Treat price as private until approved. |
| Browser application | [Product selector, sample subtotal and AH/1 review](catalog.cjs) | Confirm the actual tools and subject-matter review. No engineering compatibility claims are inferred from a part number. |
| Worker interface | In-process GET /api/catalog and GET /api/estimate with revision, sku and units | Choose hosting and approved systems, read scopes, identity, rate limits, secrets storage, availability and logging. No outbound integration exists. |
| Release review | [Rehearsal](check.cjs) and [browser tests](ui-test.cjs) | Independent approval bound to site, content revision, shared code, settings and build. A hash alone cannot identify an approver. |

## What to prepare when real requirements arrive

1. Capture a read-only WordPress export, approved spreadsheet samples, representative public PDFs and separately redacted emails in an authorized private workspace. Keep originals, source revisions, product relationships and access labels. Keep business exports and secrets out of this demonstration repo and public CI.
2. Confirm one authoritative source for each field and site. Record what is public, unavailable, withheld or disputed. A sales email may flag a dispute. It cannot authorize prices, trigger an order or publish a product. Confirm who can correct evidence and approve website changes.
3. Set aside independently labeled examples before tuning readers. Include a duplicated SKU across both sites, variants and bundles, obsolete pages, missing images, conflicting quantities, private pricing, wrong units, late withdrawals, a scan and a malformed export. Measure correct fields, wrong-site assignments, private exposure, false clearance, unnecessary holds and minutes of human review.
4. Start with a private preview. Compare against the current URLs, content, assets, links, redirect map and offline error behavior. Select one real read-only integration before adding a second. Obtain separate approval for DNS, publishing or any external write.

## How to push an update

Change the shared code once on a review branch. Rebuild AH/1 with Node from generation-1, regenerate its standalone index.html from dist/index.html and run its tests. Run the [full pilot workflow](../../../.github/workflows/likeness-gen2-round4.yml) on the working branch. The current workflow runs on pushes to community-likeness-gen2. New branches can run the documented commands locally. The original Rust and split controls are pinned to 9528ffbb750cc40d13ec9deb2566b490a74b9343. Their output hashes remain unchanged.

Build one candidate per site from a reviewed core plus the site's settings and latest permitted public facts. Compare the old and new manifests. Run the same browser and API cases against both candidates. Review each site independently. Promote only against the expected previous release and current data revision. If another writer wins, regenerate the candidate. For rollback, rebuild the earlier **code** against **current evidence**. Recheck eligibility on the server for any action that could have consequences.

The rehearsal updates both sites, rejects stale estimates, applies a change to an existing notice and removes DX-40 only from Connectors. It rejects the earlier two-product release after the withdrawal. Rolling back the code keeps one product on Connectors and two on IKT. Reapplying the new core reproduces a clean rebuild. The eight rendered pages passed offline. Thirteen negative activation or schema checks passed.

The release pointer and API are simulated in a single process. The test has no distributed locking, real permission service, authenticated operator, durable release store, external worker or CDN invalidation. A saved static file can retain old data. An actual release must address cache policy and withdrawal handling before a public launch.

## What goes back into AH/1

For each future benchmark, retain the old code and held-out cases, compare full and incremental builds, document changed decisions and failures, and run at least one rollback. Integrate only the general change supported by the evidence. Keep customer-specific rules in the site configuration or reader. This round integrated shared evaluation and dynamic tool counts. Business data permissions, publishing and unsupported-reader admission stay with the human reviewer.
