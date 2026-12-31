"""Run on synthetic data only. Never connects to external storage."""
import argparse
import json
import platform
import shutil
import sqlite3
import subprocess
import sys
import time
from pathlib import Path

import reportlab
from fixtures import generate
from reader import collect

STRATEGIES = ("full", "scoped", "first")
TRIALS = 21
WARMUPS = 2


def check(ok, message):
    if not ok:
        raise RuntimeError(message)


def initialize(con):
    con.executescript("""
    CREATE TABLE decision (
        strategy TEXT, case_id TEXT, state TEXT, reason TEXT,
        PRIMARY KEY (strategy,case_id));
    CREATE TABLE source (
        strategy TEXT, case_id TEXT, name TEXT, status TEXT, sha256 TEXT, bytes INTEGER,
        PRIMARY KEY (strategy,case_id,name));
    CREATE TABLE evidence (
        strategy TEXT, case_id TEXT, field TEXT, value TEXT, name TEXT,
        sha256 TEXT, extracted_line INTEGER, quote TEXT,
        PRIMARY KEY (strategy,case_id,field,value,sha256,extracted_line,quote));
    CREATE TABLE draft (
        case_id TEXT PRIMARY KEY, buyer TEXT, amount_cents INTEGER,
        days INTEGER, training TEXT, stage TEXT CHECK(stage='local draft'));
    CREATE TABLE tool_request (
        capability TEXT PRIMARY KEY, status TEXT CHECK(status='pending review'));
    CREATE TABLE tool_request_case (
        capability TEXT, case_id TEXT, PRIMARY KEY (capability,case_id));
    """)


def stage(con, strategy, rows):
    # Immutable synthetic cases. A new source revision would require a new case id.
    with con:
        for cid, r in rows.items():
            key = (strategy, cid)
            con.execute("INSERT OR IGNORE INTO decision VALUES (?,?,?,?)", (*key, r["state"], r["reason"]))
            for src in r["sources"]:
                con.execute("INSERT OR IGNORE INTO source VALUES (?,?,?,?,?,?)",
                            (*key, src["name"], src["status"], src.get("sha256"), src.get("bytes", 0)))
            for ev in r["evidence"]:
                con.execute("INSERT OR IGNORE INTO evidence VALUES (?,?,?,?,?,?,?,?)",
                            (*key, ev["field"], ev["value"], ev["source"], ev["sha256"], ev["line"], ev["quote"]))
            if strategy != "scoped":
                continue  # Comparison arms cannot create drafts or request tools.
            for tool in r["toolRequests"]:
                con.execute("INSERT OR IGNORE INTO tool_request VALUES (?, 'pending review')", (tool,))
                con.execute("INSERT OR IGNORE INTO tool_request_case VALUES (?,?)", (tool, cid))
            if r["state"] == "ready":
                con.execute("""INSERT OR IGNORE INTO draft VALUES
                    (:cid,:buyer,:amount_cents,:days,:training,'local draft')""", {"cid": cid, **r["record"]})


def score(truth, results, times, con, source_root):
    cases = [dict(id=t["id"], label=t["label"], expected=t["expected"]) for t in truth]
    summary = {}
    for strategy in STRATEGIES:
        rows = results[strategy]
        ordered = sorted(times[strategy])
        counts = dict(cases=len(rows), correct=0, errors=0, falseReady=0, ready=0, filesRead=0, bytesRead=0,
                      medianMs=ordered[10], q1Ms=ordered[5], q3Ms=ordered[15],
                      toolRequests=len({tool for r in rows.values() for tool in r["toolRequests"]}),
                      replayChanges=0)
        for case, ref in zip(cases, truth):
            item = rows[ref["id"]]
            good = item["state"] == ref["expected"] and item["record"] == ref["record"]
            counts["correct"] += int(good)
            counts["errors"] += int(not good)
            counts["falseReady"] += int(not good and item["state"] == "ready")
            counts["ready"] += int(item["state"] == "ready")
            for key in ("filesRead", "bytesRead"):
                counts[key] += item[key]
            case[strategy] = {k: item[k] for k in ("state", "reason", "bytesRead", "filesRead")}
            case[strategy]["correct"] = good
        check(strategy == "first" or counts["errors"] == 0, "unexpected decision " + strategy)
        stage(con, strategy, rows)
        before = con.total_changes
        replay = {cid: collect(source_root / cid, strategy) for cid in rows}
        check(replay == rows, "different replay result")
        stage(con, strategy, replay)
        counts["replayChanges"] = con.total_changes - before
        check(counts["replayChanges"] == 0, "replay created duplicates")
        summary[strategy] = counts
    staging = {name: con.execute("SELECT count(*) FROM " + name).fetchone()[0] for name in
               ("decision", "source", "evidence", "draft", "tool_request", "tool_request_case")}
    check(staging["draft"] == sum(t["expected"] == "ready" for t in truth), "wrong draft count")
    check(staging["tool_request"] == 1 and staging["tool_request_case"] == 2, "bad tool deduplication")
    for cid, buyer, cents, days, training in con.execute("SELECT case_id,buyer,amount_cents,days,training FROM draft"):
        expected = next(t["record"] for t in truth if t["id"] == cid)
        check(dict(buyer=buyer, amount_cents=cents, days=days, training=training) == expected, "staged values")
        fields = {row[0] for row in con.execute("SELECT field FROM evidence WHERE strategy='scoped' AND case_id=?", (cid,))}
        check(set(expected) == fields, "missing provenance")
    check(summary["first"]["falseReady"] > 0, "missing early-stop counterexample")
    check(summary["scoped"]["bytesRead"] < summary["full"]["bytesRead"], "no scope savings")
    return cases, summary, staging


def run(out):
    if not shutil.which("pdftotext"):
        raise RuntimeError("Install Poppler pdftotext first")
    out.mkdir(parents=True, exist_ok=False)
    inputs = out / "folders"
    inputs.mkdir()
    truth = generate(inputs)
    folders = sorted(d for d in inputs.iterdir() if d.is_dir())
    results, timings = {}, {s: [] for s in STRATEGIES}
    for i in range(-WARMUPS, TRIALS):
        for j in range(len(STRATEGIES)):
            strategy = STRATEGIES[(i+j) % len(STRATEGIES)]
            start = time.perf_counter_ns()
            batch = {d.name: collect(d, strategy) for d in folders}
            elapsed = round((time.perf_counter_ns()-start)/1e6, 4)
            if i >= 0:
                timings[strategy].append(elapsed)
            if strategy in results:
                check(batch == results[strategy], "non-deterministic results")
            results[strategy] = batch
    con = sqlite3.connect(out / "staging.sqlite")
    try:
        initialize(con)
        cases, summary, staging = score(truth, results, timings, con, inputs)
    finally:
        con.close()
    poppler = subprocess.run(["pdftotext", "-v"], capture_output=True, text=True, check=True)
    env = {"python": sys.version.split()[0], "os": platform.system(), "arch": platform.machine(),
           "reportlab": reportlab.Version, "sqlite": sqlite3.sqlite_version,
           "pdf": (poppler.stderr + poppler.stdout).splitlines()[0]}
    data = {"schema": "ah-intake/1", "env": env, "caseCount": len(cases), "trials": TRIALS, "warmups": WARMUPS,
            "cost": "Per complete batch of synthetic folders. Includes inventory read, source I/O, PDF processes, parsing and decisions. Excludes fixture creation, scoring and staging. Bytes count source bodies only.",
            "inventoryBytes": sum((d/"inventory.json").stat().st_size for d in folders),
            "strategies": summary, "staging": staging, "cases": cases, "samplesMs": timings,
            "example": results["scoped"]["I04"], "conflict": results["scoped"]["I07"]}
    (out / "results.json").write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf8")
    print(json.dumps({"strategies": summary, "staging": staging}, indent=2))


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--out", type=Path, required=True, help="A new directory")
    run(cli.parse_args().out)
