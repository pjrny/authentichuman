// bearer-bond-ledger — collection endpoint for Bearer Bond workbench run ledgers.
//
// The workbench is a static page; every optimization run produces a small
// JSON "ledger" (settings snapshot, scenario variables, modalities, results,
// timestamps, workbench version — no personal data). This Worker is the
// collection point: the page POSTs ledgers here, they are stored one record
// per submission in a KV namespace, and the weekly human-review automation
// reads them back over an authenticated GET.
//
// Routes:
//   POST /submit                  store one ledger submission
//   GET  /submissions?since=<ISO> read submissions back (X-Review-Token required)
//   everything else               404
//
// Bindings (see wrangler.toml / README):
//   LEDGERS       KV namespace holding the submission records
//   REVIEW_TOKEN  secret; required header value for GET /submissions

const ALLOWED_ORIGINS = [
  "https://pjrny.github.io",
  "https://authentichuman.co",
];

const MAX_BODY_BYTES = 256 * 1024; // 256 KB submission cap
const MAX_RETURNED = 500; // most-recent cap for GET /submissions

// CORS headers, reflecting the Origin only when it is one of the two
// known workbench origins. Other origins get no CORS headers at all.
function corsHeaders(origin) {
  if (!origin || !ALLOWED_ORIGINS.includes(origin)) return {};
  return {
    "Access-Control-Allow-Origin": origin,
    "Access-Control-Allow-Methods": "POST, GET, OPTIONS",
    "Access-Control-Allow-Headers": "Content-Type, X-Review-Token",
    "Access-Control-Max-Age": "86400",
    Vary: "Origin",
  };
}

function jsonResponse(body, status, origin) {
  return new Response(JSON.stringify(body), {
    status,
    headers: { "Content-Type": "application/json", ...corsHeaders(origin) },
  });
}

function shortRandom() {
  const bytes = new Uint8Array(6);
  crypto.getRandomValues(bytes);
  return [...bytes].map((b) => b.toString(16).padStart(2, "0")).join("");
}

async function handleSubmit(request, env, origin) {
  const contentType = request.headers.get("Content-Type") || "";
  if (!contentType.includes("application/json")) {
    return jsonResponse(
      { ok: false, error: "Content-Type must be application/json" },
      400,
      origin,
    );
  }

  // Cheap early reject when the client declares a size up front.
  const declared = Number(request.headers.get("Content-Length") || 0);
  if (declared > MAX_BODY_BYTES) {
    return jsonResponse({ ok: false, error: "payload too large" }, 413, origin);
  }

  const text = await request.text();
  if (text.length > MAX_BODY_BYTES) {
    return jsonResponse({ ok: false, error: "payload too large" }, 413, origin);
  }

  let payload;
  try {
    payload = JSON.parse(text);
  } catch {
    return jsonResponse({ ok: false, error: "body is not valid JSON" }, 400, origin);
  }

  // Minimal shape validation: a ledger object, or { runs: [...] }.
  if (typeof payload !== "object" || payload === null || Array.isArray(payload)) {
    return jsonResponse(
      { ok: false, error: "payload must be a JSON object" },
      400,
      origin,
    );
  }
  if ("runs" in payload && !Array.isArray(payload.runs)) {
    return jsonResponse({ ok: false, error: "runs must be an array" }, 400, origin);
  }

  const receivedAt = new Date().toISOString();
  // Keys sort lexicographically by receive time, which keeps KV listings
  // chronological. The random suffix keeps same-millisecond posts distinct.
  const key = `sub/${receivedAt}/${shortRandom()}`;
  const record = { received_at: receivedAt, payload };
  // Country is coarse, non-identifying metadata; no IP is ever stored.
  const country = request.headers.get("CF-IPCountry");
  if (country) record.country = country;

  await env.LEDGERS.put(key, JSON.stringify(record));
  return jsonResponse({ ok: true, id: key }, 200, origin);
}

async function handleList(request, env, url, origin) {
  const token = request.headers.get("X-Review-Token");
  if (!env.REVIEW_TOKEN || !token || token !== env.REVIEW_TOKEN) {
    return jsonResponse({ ok: false, error: "unauthorized" }, 401, origin);
  }

  const since = url.searchParams.get("since"); // ISO 8601; compared as strings
  const submissions = [];

  // Page through the namespace. Keys begin "sub/<ISO timestamp>/...", so a
  // plain prefix listing walks submissions in receive order.
  let cursor;
  do {
    const page = await env.LEDGERS.list({ prefix: "sub/", cursor, limit: 1000 });
    for (const entry of page.keys) {
      const raw = await env.LEDGERS.get(entry.name);
      if (!raw) continue;
      let record;
      try {
        record = JSON.parse(raw);
      } catch {
        continue; // skip anything malformed rather than fail the whole read
      }
      if (since && record.received_at < since) continue;
      submissions.push({
        id: entry.name,
        received_at: record.received_at,
        payload: record.payload,
      });
    }
    cursor = page.list_complete ? undefined : page.cursor;
  } while (cursor);

  submissions.sort((a, b) =>
    a.received_at < b.received_at ? -1 : a.received_at > b.received_at ? 1 : 0,
  );

  return jsonResponse(
    { submissions: submissions.slice(-MAX_RETURNED) },
    200,
    origin,
  );
}

export default {
  async fetch(request, env) {
    const url = new URL(request.url);
    const origin = request.headers.get("Origin");

    // CORS preflight for the workbench page.
    if (request.method === "OPTIONS") {
      return new Response(null, { status: 204, headers: corsHeaders(origin) });
    }

    if (url.pathname === "/submit" && request.method === "POST") {
      return handleSubmit(request, env, origin);
    }
    if (url.pathname === "/submissions" && request.method === "GET") {
      return handleList(request, env, url, origin);
    }
    return jsonResponse({ ok: false, error: "not found" }, 404, origin);
  },
};
