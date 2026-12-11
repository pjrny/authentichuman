# bearer-bond-ledger — workbench run-ledger collector

A small, dependency-free Cloudflare Worker that collects run ledgers from
the Authentic Human "Bearer Bond" workbench page
(`https://pjrny.github.io/authentichuman/services/likeness-agent/bearer-bond/`,
later `https://authentichuman.co/...`).

The workbench is static, so it cannot store anything itself. Each time a
visitor runs the tool and presses **Submit run ledger**, the page POSTs the
run's ledger JSON here. Submissions are stored in Cloudflare KV, and the
weekly review automation reads them back to draft paper-change proposals
for human review. This Worker is only the collection point — it never
edits the paper or the site.

This folder is build tooling; the site generator does not publish it.

## API

### `POST /submit`

- Requires `Content-Type: application/json`; body ≤ 256 KB; must parse as
  JSON.
- Accepts a single ledger object, or `{ "runs": [ ... ] }`.
- Stores one KV record per submission under the key
  `sub/<received-at ISO>/<short random>` with value
  `{ "received_at": ..., "payload": ... }` (plus the Cloudflare country
  header when present — no IP addresses are stored).
- Responds `200 {"ok": true, "id": "<key>"}`.
- Invalid or oversized bodies get `400` / `413` with a short JSON error.
- CORS: the `Origin` is reflected in `Access-Control-Allow-Origin` only
  for `https://pjrny.github.io` and `https://authentichuman.co`;
  `OPTIONS` preflight is handled.

### `GET /submissions?since=<ISO 8601>`

- Requires header `X-Review-Token` matching the `REVIEW_TOKEN` secret;
  otherwise `401`.
- Returns `{"submissions": [{"id", "received_at", "payload"}, ...]}` for
  records received at/after `since` (default: all), capped at the 500 most
  recent.

Everything else returns `404`.

## Storage

One KV namespace, binding **`LEDGERS`**. Keys sort chronologically
because they embed the ISO receive timestamp, so listings come back in
receive order.

## Review token

The token value is generated once and kept ONLY in:

```
~/workspace/goals/ai-agency-offer-and-product-roadmap/hidden_files/workbench-ledger-review-token.txt
```

It is set on the Worker as the `REVIEW_TOKEN` secret (never in source,
never in `wrangler.toml`, never in git). Anyone holding it can read all
submissions, so treat the file like a password.

## Deploy (one-time setup)

Prerequisite: Wrangler authenticated against the Cloudflare account that
owns the `message-0ad.workers.dev` subdomain — either `npx wrangler login`
in a browser session, or a `CLOUDFLARE_API_TOKEN` with Workers + KV edit
permissions supplied through the secure credential flow.

```sh
cd ~/workspace/authentichuman-site/tools/ledger-worker

# 1. Create the KV namespace (once), then paste the printed id into
#    wrangler.toml and uncomment the [[kv_namespaces]] block.
npx wrangler kv namespace create LEDGERS

# 2. Set the review token as a secret (paste the value from the token
#    file named above when prompted).
npx wrangler secret put REVIEW_TOKEN

# 3. Deploy.
npx wrangler deploy
```

The Worker lands at `https://bearer-bond-ledger.message-0ad.workers.dev`
(assuming the account's workers.dev subdomain is `message-0ad.workers.dev`,
as the existing `events-patronjourney` worker suggests). After deploying,
point the workbench page's Submit button at
`https://bearer-bond-ledger.message-0ad.workers.dev/submit`.

## Redeploy

```sh
cd ~/workspace/authentichuman-site/tools/ledger-worker
npx wrangler deploy
```

Code changes only; the KV namespace and the secret persist across deploys.

## How the weekly review reads submissions

```sh
TOKEN=$(cat ~/workspace/goals/ai-agency-offer-and-product-roadmap/hidden_files/workbench-ledger-review-token.txt)
curl -s "https://bearer-bond-ledger.message-0ad.workers.dev/submissions?since=2026-12-05T00:00:00.000Z" \
  -H "X-Review-Token: $TOKEN"
```

The review keeps a watermark of the last `received_at` it processed and
passes it as `since` on the next run, so each submission is reviewed once.

## Quick smoke test after deploy

```sh
# Submit a sample ledger
curl -s -X POST https://bearer-bond-ledger.message-0ad.workers.dev/submit \
  -H 'Content-Type: application/json' \
  -H 'Origin: https://pjrny.github.io' \
  -d '{"test": true, "runs": []}'
# → {"ok": true, "id": "sub/..."}

# Read it back (with token, as above) and confirm the sample appears;
# without the header the same GET must return 401.
# Delete the test record afterwards:
npx wrangler kv key delete --binding LEDGERS "sub/<id from the POST response>"
```
