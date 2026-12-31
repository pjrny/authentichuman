#!/usr/bin/env python3
"""Packet compiler prototype — likeness community.
Pure compiling: one source packet, deterministic projections to a ceiling.
Steps: parse/schema-validate -> gate evaluation -> ceiling meet -> projection -> emit+hash+manifest.
Fail-closed: invalid packet raises naming packet+field; gate-failed capability is absent, not greyed.
No network, no clock, no randomness inside the compiler.
"""
import json, hashlib, pathlib, sys

COMPILER_VERSION = "0.1.0"
CEILINGS = {"public": 0, "member": 1, "operator": 2}
KINDS = {"service", "tool", "thought", "resource", "internal", "observatory-row", "reality", "contact-route"}
CAPABILITIES = {"live-link", "quote", "login", "request-access", "none",
                "verify-origin", "seal-for-duration", "license-likeness"}
REQUIRED = ["id", "kind", "title", "summary", "icon", "segments", "domains",
            "capability", "ceiling", "status", "provenance", "blocks"]

class GateError(Exception):
    pass

def canonical(obj) -> bytes:
    return json.dumps(obj, sort_keys=True, separators=(",", ":"), ensure_ascii=False).encode()

def packet_hash(p) -> str:
    return hashlib.sha256(canonical(p)).hexdigest()

def validate(p):
    for f in REQUIRED:
        if f not in p:
            raise GateError(f"{p.get('id','<no-id>')}: missing required field '{f}'")
    if p["kind"] not in KINDS:
        raise GateError(f"{p['id']}: unknown kind '{p['kind']}'")
    if p["capability"] not in CAPABILITIES:
        raise GateError(f"{p['id']}: unknown capability '{p['capability']}'")
    if p["ceiling"] not in CEILINGS:
        raise GateError(f"{p['id']}: unknown ceiling '{p['ceiling']}'")
    if not isinstance(p["blocks"], list) or not p["blocks"]:
        raise GateError(f"{p['id']}: blocks must be a non-empty list (typed blocks)")
    for b in p["blocks"]:
        if "type" not in b:
            raise GateError(f"{p['id']}: block missing 'type'")
    return p

def gates(p, ceiling):
    """Pure predicates. Returns set of granted capabilities (fail-closed)."""
    granted = set()
    # schema gate already passed in validate()
    # ceiling gate: packet above audience ceiling -> name+icon only, no capability
    if CEILINGS[p["ceiling"]] > CEILINGS[ceiling]:
        return granted
    # status gate: watch-skip never renders capability publicly
    if p["status"] == "watch-skip" and ceiling == "public":
        return granted
    # licence gate: no licence in provenance -> no public capability embedding asset
    if ceiling == "public" and not p["provenance"].get("licence"):
        return granted
    # capability gate: live-link/skill needs a target; quote needs none (sales-engineer CTA)
    cap = p["capability"]
    if cap in ("live-link", "verify-origin", "seal-for-duration", "license-likeness"):
        if p.get("capability_target"):
            granted.add(cap)
        elif cap == "license-likeness":
            granted.add("quote")  # no live link -> sales-engineer quote, compiled not hand-written
    elif cap in ("quote", "login", "request-access"):
        granted.add(cap)
    return granted

def project(p, ceiling="public", surface="card"):
    validate(p)
    granted = gates(p, ceiling)
    above = CEILINGS[p["ceiling"]] > CEILINGS[ceiling]
    out = {"id": p["id"], "kind": p["kind"], "title": p["title"], "icon": p["icon"],
           "surface": surface, "ceiling": ceiling,
           "flagged": p["status"] == "watch-pending",  # catalogue != endorsement
           "capabilities": sorted(granted)}
    if surface == "menu":
        pass  # title+icon only
    elif above:
        out["summary"] = None  # name+icon only above ceiling
    elif surface == "card":
        out["summary"] = p["summary"][:240]
        out["segments"] = p["segments"]
    elif surface in ("detail", "observatory-row"):
        out["summary"] = p["summary"]
        out["blocks"] = p["blocks"]
        out["provenance"] = p["provenance"]
        if granted:
            out["capability_target"] = p.get("capability_target", "")
    else:
        raise GateError(f"unknown surface '{surface}'")
    out["packet_hash"] = packet_hash(p)
    out["output_hash"] = hashlib.sha256(canonical({k: v for k, v in out.items()})).hexdigest()
    return out

def compile_dir(packet_dir, ceiling="public", surfaces=("menu", "card", "detail")):
    manifest = []
    for f in sorted(pathlib.Path(packet_dir).glob("*.json")):
        p = json.loads(f.read_text())
        for s in surfaces:
            o = project(p, ceiling, s)
            manifest.append({"packet": p["id"], "packet_hash": o["packet_hash"],
                             "ceiling": ceiling, "surface": s,
                             "compiler": COMPILER_VERSION, "output_hash": o["output_hash"],
                             "capabilities": o["capabilities"], "flagged": o["flagged"]})
    return manifest

if __name__ == "__main__":
    d = sys.argv[1] if len(sys.argv) > 1 else "packets"
    m = compile_dir(d)
    print(json.dumps({"compiler": COMPILER_VERSION, "projections": len(m),
                      "manifest_hash": hashlib.sha256(canonical(m)).hexdigest()}, indent=1))
