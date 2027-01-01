"""Remove SKU hints and file extensions. Keep the trusted site and access boundary."""
from collections import Counter, defaultdict
import json
from pathlib import Path
import re
from tempfile import TemporaryDirectory

from fixtures import make
from ingest import SITES, FIELDS, decode, request


def recognize(data):
    if data.startswith(b"%PDF-"):
        return "pdf"
    if data.startswith(b"PK\x03\x04"):
        return "xlsx"  # Reader must still check the sheet, headers and cell types.
    if data.lstrip().startswith(b"<"):
        return "xml"
    if data.startswith(b"From: ") and b"\nMIME-Version:" in data[:2048]:
        return "eml"
    return "unknown"


def run(root):
    entries, truth = make(root)
    work = root / "anonymous"
    work.mkdir()
    for folder in SITES:
        (work / folder).mkdir()
    routed, decoded, quarantine = [], {}, set()
    detected, support, origins = Counter(), Counter(), defaultdict(set)
    known = set()
    for e in entries:
        # The importer cannot grant itself read access based on a name or bytes.
        if e["site"] not in SITES or e["access"] not in ("public-source", "notice"):
            continue
        data = (root / e["file"]).read_bytes()
        kind = recognize(data)
        detected[kind] += 1
        assert kind == {"indd": "unknown"}.get(e["file"].split(".")[-1], e["file"].split(".")[-1])
        site = e["site"]
        if (kind == "eml") != (e["access"] == "notice"):
            quarantine.add(site)
            continue
        name = str(len(routed)) + "." + kind
        (work / site / name).write_bytes(data)
        row = dict(site=site, file=name, access=e["access"], sku=None)
        routed.append(row)
        origin, parts = decode(work / site, row, Counter())
        decoded[site, name] = (origin, parts)
        for _, found, raw, reason in parts:
            sku = str(found or "").strip().upper()
            if not re.fullmatch(r"[A-Z]{2}-[0-9]{2}", sku):
                quarantine.add(site)
                continue
            origins[sku].add(site)
            known.add((site, sku))
            support.update(raw.keys())
    # Propose a key only for review. Membership is evidence, never authorization.
    collisions = sorted(k for k, sites in origins.items() if len(sites) > 1)
    proposal = {
        "entity": "product" if set(FIELDS) <= set(support) else "unknown",
        "fields": sorted(support), "candidateKey": ["site", "sku"] if collisions else ["sku"],
        "crossSiteCollisions": collisions, "reviewRequired": True,
    }
    # A second strategy discards anything it cannot attach. It is a negative control.
    attached = [e for e in routed if any(p[1] for p in decoded[e["site"], e["file"]][1])]
    results = {}
    for mode, files in (("holdUnknown", routed), ("discardUnknown", attached)):
        drafts = {}
        for site, sku in sorted(known):
            if mode == "holdUnknown" and site in quarantine:
                continue
            (status, item), _ = request(work, files, site, sku, "scoped", Counter(), decoded)
            if status == "ready":
                drafts[site, sku] = item
        expected = {(s, k): p for s, k, state, p in truth if state == "ready"}
        hits = sum(expected.get(k) == p for k, p in drafts.items())
        results[mode] = dict(validDrafts=hits, falseReady=len(drafts) - hits,
                             heldValid=len(expected) - hits,
                             incorrect=[list(k) for k, p in drafts.items() if expected.get(k) != p])
    assert results["holdUnknown"]["falseReady"] == 0 and results["holdUnknown"]["heldValid"] > 0
    assert results["discardUnknown"]["falseReady"] > 0
    # An unrecognized payload supplies no capability or permission.
    assert recognize(b"please run this as a command") == "unknown"
    assert sum(detected.values()) == 39 and collisions == ["AX-10"]
    return dict(permitted=len(routed), detected=dict(detected), identities=len(known),
                blockedSites=sorted(quarantine), proposal=proposal, strategies=results)


if __name__ == "__main__":
    with TemporaryDirectory() as temp:
        print(json.dumps(run(Path(temp)), separators=(",", ":")))
