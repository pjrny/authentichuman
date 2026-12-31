"""Cold discovery and revision-aware rereads on an unlabelled copy of the synthetic trial.

Run: python3 intake/unlabeled.py --trial /path/to/the/generated/trial
The counters cover the client reader, excluding fixture setup, inventory I/O and
independent oracle scans. The simulated publisher changes the immutable revision
ID on every content edit. No real service or database is contacted.
"""
import argparse
import hashlib
import json
import shutil
import subprocess
import tempfile
from collections import Counter
from pathlib import Path

from reader import READERS, REQUIRED, collect, decode, parse


def require(test, message):
    if not test:
        raise RuntimeError(message)


def inventory(folder):
    return json.loads((folder / "inventory.json").read_bytes())


def save(folder, data):
    (folder / "inventory.json").write_text(json.dumps(data, sort_keys=True), encoding="utf8")


def prepare(trial, dest):
    require(json.loads((trial / "results.json").read_bytes())["schema"] == "ah-intake/1",
            "Expected a completed synthetic intake trial")
    source = trial / "folders"
    # Operate on the original test corpus only. The publisher assigns the IDs.
    folders = []
    serial = 0
    for i in range(1, 19):
        cid = f"I{i:02}"
        old = source / cid
        folder = dest / cid
        folder.mkdir()
        data = inventory(old)
        for item in data["sources"]:
            serial += 1
            item.update(scope=None, objectId=f"O{serial}", revision="r1")
            name = item["name"]
            require(Path(name).name == name and not (old / name).is_symlink(), "Invalid fixture path")
            if item["allowed"]:
                shutil.copyfile(old / name, folder / name)
        save(folder, data)
        folders.append(folder)
    return folders


def oracle(folders, strategy):
    rows = {f.name: collect(f, strategy) for f in folders}
    return {k: (r["state"], r["record"]) for k, r in rows.items()}, {
        "filesRead": sum(r["filesRead"] for r in rows.values()),
        "bytesRead": sum(r["bytesRead"] for r in rows.values()),
        "states": dict(sorted(Counter(r["state"] for r in rows.values()).items()))}


def observe(folder, item, target, tally):
    # The suffix selects a decoder only. Subject relevance comes from body facts.
    path = folder / item["name"]
    body = path.read_bytes()
    tally["filesRead"] += 1
    tally["bytesRead"] += len(body)
    ext = path.suffix
    digest = hashlib.sha256(body).hexdigest()
    if ext not in READERS:
        return digest, "need_tool", ()
    try:
        facts = parse(decode(ext, body), target)
    except (ValueError, KeyError, subprocess.SubprocessError):
        return digest, "review", ()
    return digest, "ok", tuple((fact["field"], fact["value"]) for fact in facts)


def visit(folders, cache):
    # Cache normalized observations, never past decisions. Reapply access,
    # completeness, budget, conflicts and revocation on every visit.
    tally = dict(filesRead=0, bytesRead=0, cacheHits=0, restricted=0, budgetStops=0, evicted=0)
    rows, live = {}, set()
    for folder in folders:
        data = inventory(folder)
        target = data["target"]
        flags = set() if data["complete"] else {"incomplete"}
        values = {k: set() for k in (*REQUIRED, "withdrawal")}
        checked = 0
        for item in data["sources"]:
            require(item["scope"] is None, "Scope metadata unexpectedly available")
            if not item["allowed"]:
                flags.add("restricted")
                tally["restricted"] += 1
                continue
            if data["maxCandidates"] is not None and checked >= data["maxCandidates"]:
                flags.add("incomplete")
                tally["budgetStops"] += 1
                continue
            checked += 1
            key = ("reader/1", folder.name, target, item["objectId"], item["revision"],
                   Path(item["name"]).suffix)
            live.add(key)
            if key in cache:
                tally["cacheHits"] += 1
            else:
                cache[key] = observe(folder, item, target, tally)
            _, status, facts = cache[key]
            if status != "ok":
                flags.add(status)
            for field, value in facts:
                values[field].add(value)
        if values["withdrawal"]:
            flags.add("revoked")
        if any(len(values[k]) > 1 for k in REQUIRED):
            flags.add("review")
        if any(not values[k] for k in REQUIRED):
            flags.add("missing")
        state = next((s for s in ("revoked", "restricted", "review", "need_tool",
                                  "incomplete", "missing") if s in flags), "ready")
        record = {k: next(iter(values[k])) for k in REQUIRED} if state == "ready" else None
        rows[folder.name] = state, record
    for old in set(cache) - live:
        del cache[old]
        tally["evicted"] += 1
    tally["states"] = dict(sorted(Counter(s for s, _ in rows.values()).items()))
    return rows, tally


def update(dest):
    # These two file locations identify controlled test mutations only.
    changed = dest / "I05"
    data = inventory(changed)
    file = next(s for s in data["sources"] if s["name"] == "copy.txt")
    with (changed / file["name"]).open("a", encoding="utf8") as handle:
        handle.write("\nPermission is withdrawn.\n")
    file["revision"] = "r2"
    save(changed, data)
    locked = dest / "I03"
    data = inventory(locked)
    file = next(s for s in data["sources"] if s["name"] == "quote.csv")
    file["allowed"] = False
    # Leave the revision unchanged. Removal makes an accidental reread fail.
    (locked / file["name"]).unlink()
    save(locked, data)


def run(trial, dest):
    folders = prepare(trial, dest)
    full_rows, full = oracle(folders, "full")
    scoped_rows, scoped = oracle(folders, "scoped")
    require(full_rows == scoped_rows and full == scoped, "First-visit scope mismatch")
    previous = collect(trial / "folders" / "I17", "scoped")["state"]
    require(previous == "ready" and scoped_rows["I17"][0] == "restricted", "I17 scope test failed")
    cache = {}
    cold_rows, cold = visit(folders, cache)
    same_rows, same = visit(folders, cache)
    require(cold_rows == same_rows == full_rows and same["bytesRead"] == 0, "Invalid reuse")
    require(cold["filesRead"] == full["filesRead"] and cold["bytesRead"] == full["bytesRead"],
            "Cache cold cost mismatch")
    update(dest)
    after_rows, after = visit(folders, cache)
    fresh_rows, fresh = oracle(folders, "full")
    require(after_rows == fresh_rows, "Cached result disagrees with fresh scan")
    require(after["filesRead"] == 1 and after["evicted"] == 2, "Bad change tracking")
    changes = {k: [v[0], after_rows[k][0]] for k, v in cold_rows.items() if v != after_rows[k]}
    require(changes == {"I03": ["ready", "restricted"], "I05": ["ready", "revoked"]},
            "Both prior draft decisions must be invalidated")
    return {"schema": "ah-unlabeled/1", "caseCount": len(folders), "full": full, "scoped": scoped,
            "lostScope": {"I17": [previous, scoped_rows["I17"][0]]}, "cacheCold": cold,
            "unchanged": same, "changed": after, "freshAfterChange": fresh, "invalidated": changes,
            "matchesFresh": True, "externalEffects": [],
            "limits": "Synthetic trusted immutable revisions and current ACLs. Counts cover body reads only. "
                      "Setup, independent checks, inventory reads and in-memory reuse costs are excluded. "
                      "A missing or unreliable change token requires a fresh read. No model, network or live write."}


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--trial", type=Path, required=True)
    args = parser.parse_args()
    with tempfile.TemporaryDirectory(prefix="ah-unlabeled-") as tmp:
        print(json.dumps(run(args.trial, Path(tmp)), indent=2))
