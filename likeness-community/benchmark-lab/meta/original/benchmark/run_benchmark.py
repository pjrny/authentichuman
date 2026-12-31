#!/usr/bin/env python3
"""Benchmark harness: oracle timing, real-data validation, toolchain probes.

Stdlib only. Missing toolchains are recorded as skipped, never estimated.
Cargo and Rattle only run behind explicit flags: cargo writes dist/, and
building Rattle is expensive.
"""
import argparse, hashlib, json, pathlib, re, shutil, subprocess, sys, time
sys.path.insert(0, str(pathlib.Path(__file__).parent))
import reference as ref

HERE = pathlib.Path(__file__).parent


def inventory(root):
    counts, total_bytes, loc = {}, 0, {}
    for p in sorted(root.rglob("*")):
        if not p.is_file() or ".git" in p.parts or "dist" in p.parts:
            continue
        ext = p.suffix.lower() or "(none)"
        counts[ext] = counts.get(ext, 0) + 1
        total_bytes += p.stat().st_size
        if ext in (".rs", ".py", ".md", ".blood", ".rt", ".antt", ".tsv", ".yml", ".toml"):
            try:
                loc[ext] = loc.get(ext, 0) + len(p.read_text(errors="ignore").splitlines())
            except OSError:
                pass
    return {"files_by_ext": counts, "lines_by_ext": loc, "bytes_excl_git_dist": total_bytes}


def validate_observatory(root):
    path = root / "data" / "observatory.tsv"
    if not path.exists():
        return {"status": "absent", "path": "data/observatory.tsv"}
    lines = path.read_text(errors="ignore").splitlines()
    bad, rows = [], 0
    for i, line in enumerate(lines):
        if not line.strip():
            continue
        cells = line.split("\t")
        if i == 0 and cells[0] == "id":
            if cells != ref.OBSERVATORY_COLUMNS:
                bad.append({"line": 1, "error": "header differs from 21-column spec", "cells": len(cells)})
            continue
        rows += 1
        if len(cells) != 21:
            bad.append({"line": i + 1, "error": "column count", "cells": len(cells)})
            continue
        d = dict(zip(ref.OBSERVATORY_COLUMNS, cells))
        try:
            imp = int(d["importance"])
        except ValueError:
            imp = -1
        ok = ref.row_valid(ref.SECTION.get(d["section"], 0), ref.STATUS.get(d["status"], 0),
                           ref.STANCE.get(d["stance"], 0), ref.CONFIDENCE.get(d["confidence"], 0),
                           imp, ref.MISSION.get(d["mission_fit"], 0), len(cells))
        if not ok:
            bad.append({"line": i + 1, "id": d["id"], "error": "field outside spec",
                        "section": d["section"], "status": d["status"], "stance": d["stance"],
                        "confidence": d["confidence"], "importance": d["importance"],
                        "mission_fit": d["mission_fit"]})
        if d["keep_digging"] not in ("yes", "no"):
            bad.append({"line": i + 1, "id": d["id"], "error": "keep_digging not yes/no"})
        if ref.datasets_kind(d["datasets"]) == "invalid":
            bad.append({"line": i + 1, "id": d["id"], "error": "datasets not yes/no/unknown"})
    return {"status": "validated", "rows": rows, "problems": bad[:50], "problem_count": len(bad)}


def validate_thoughts(root):
    folder = root / "thoughts"
    if not folder.exists():
        return {"status": "absent", "path": "thoughts/"}
    posts, problems = [], []
    for p in sorted(folder.glob("*.md")):
        text = p.read_text(errors="ignore")
        m = re.match(r"---\n(.*?)\n---", text, re.S)
        if not m:
            problems.append({"file": p.name, "error": "no front matter"})
            continue
        fm = {}
        for line in m.group(1).splitlines():
            if ":" in line:
                k, v = line.split(":", 1)
                fm[k.strip()] = v.strip()
        for required in ("title", "slug", "date", "summary"):
            if not fm.get(required):
                problems.append({"file": p.name, "error": "missing " + required})
        tags = [t.strip() for t in fm.get("tags", "").split(";") if t.strip()]
        mask = ref.classify_thought(1 if "tool" in tags else 0,
                                    1 if "interactive tool" in tags else 0)
        posts.append({"file": p.name, "slug": fm.get("slug", ""), "filter_mask": mask})
    return {"status": "validated", "posts": len(posts),
            "thoughts_only": sum(1 for x in posts if x["filter_mask"] == 1),
            "tools_only": sum(1 for x in posts if x["filter_mask"] == 2),
            "both": sum(1 for x in posts if x["filter_mask"] == 3),
            "problems": problems[:50]}


def timed(fn, repeats):
    best, result = None, None
    for _ in range(repeats):
        t0 = time.perf_counter()
        result = fn()
        dt = time.perf_counter() - t0
        best = dt if best is None else min(best, dt)
    return result, best


def probe(name, argv, cwd, timeout=600):
    exe = shutil.which(argv[0])
    if not exe:
        return {"build": name, "status": "skipped_toolchain_absent", "command": " ".join(argv)}
    t0 = time.perf_counter()
    try:
        proc = subprocess.run(argv, cwd=cwd, capture_output=True, text=True, timeout=timeout)
        return {"build": name, "status": "ran", "exit_code": proc.returncode,
                "wall_seconds": round(time.perf_counter() - t0, 4),
                "stdout_tail": proc.stdout.strip().splitlines()[-5:],
                "stderr_tail": proc.stderr.strip().splitlines()[-5:]}
    except subprocess.TimeoutExpired:
        return {"build": name, "status": "timeout", "timeout_seconds": timeout}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--root", default=".")
    ap.add_argument("--repeats", type=int, default=5)
    ap.add_argument("--run-cargo", action="store_true", help="time cargo run --release (writes dist/)")
    ap.add_argument("--run-rattle", action="store_true", help="attempt the Rattle bazel build/run")
    args = ap.parse_args()
    root = pathlib.Path(args.root).resolve()
    vectors = json.loads((HERE / "vectors.json").read_text())

    checksum, best = timed(ref.checksum, args.repeats)
    gate = "pass" if checksum == vectors["expected_checksum"] else "FAIL"

    builds = [{"build": "reference-oracle", "status": "ran", "checksum": checksum,
               "correctness_gate": gate, "best_wall_seconds": round(best, 6),
               "repeats": args.repeats,
               "workload": "168000 exhaustive rows + classify + sort keys"}]
    blood_dir = root / "blood"
    if blood_dir.exists():
        builds.append(probe("blood-test", ["blood", "test"], blood_dir))
        run = probe("blood-run", ["blood", "run"], blood_dir)
        if run["status"] == "ran" and run["stdout_tail"]:
            try:
                run["checksum"] = int(run["stdout_tail"][-1].strip())
                run["correctness_gate"] = "pass" if run["checksum"] == checksum else "FAIL"
            except ValueError:
                run["correctness_gate"] = "unparsed_stdout"
        builds.append(run)
    if args.run_cargo:
        builds.append(probe("rust-baseline", ["cargo", "run", "--release"], root))
    else:
        builds.append({"build": "rust-baseline", "status": "skipped_not_requested",
                       "note": "pass --run-cargo; it writes dist/"})
    if args.run_rattle:
        builds.append(probe("rattle-kernel",
                            ["bazel", "run", "//rattle:authentichuman_benchmark_kernel"], root))
    else:
        builds.append({"build": "rattle-kernel", "status": "skipped_not_requested",
                       "note": "pass --run-rattle on x86-64 Linux with a Rattle checkout vendored"})

    result = {
        "benchmark_id": "authentichuman/community-likeness/rattle-blood/v1",
        "root": str(root),
        "inventory": inventory(root),
        "observatory": validate_observatory(root),
        "thoughts": validate_thoughts(root),
        "builds": builds,
        "vectors_sha256": hashlib.sha256((HERE / "vectors.json").read_bytes()).hexdigest(),
    }
    (HERE / "results.json").write_text(json.dumps(result, indent=2) + "\n")
    lines = ["# Benchmark results", "",
             "Benchmark: `authentichuman/community-likeness/rattle-blood/v1`", "",
             "| Build | Status | Checksum | Gate | Best wall (s) |",
             "| --- | --- | --- | --- | --- |"]
    for b in builds:
        lines.append("| %s | %s | %s | %s | %s |" % (
            b["build"], b["status"], b.get("checksum", ""), b.get("correctness_gate", ""),
            b.get("best_wall_seconds", b.get("wall_seconds", ""))))
    lines += ["", "Observatory: `%s` (%s rows, %s problems)" % (
        result["observatory"]["status"], result["observatory"].get("rows", "-"),
        result["observatory"].get("problem_count", "-")),
        "Thoughts: `%s` (%s posts)" % (result["thoughts"]["status"],
                                       result["thoughts"].get("posts", "-")), ""]
    (HERE / "RESULTS.md").write_text("\n".join(lines))
    print(json.dumps({"checksum": checksum, "gate": gate, "best_wall_seconds": round(best, 6),
                      "builds": [(b["build"], b["status"]) for b in builds]}, indent=2))
    return 0 if gate == "pass" else 1


if __name__ == "__main__":
    raise SystemExit(main())
