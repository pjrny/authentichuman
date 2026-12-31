"""Run the imported v1 kernel separately from the Chromium comparison."""
from collections import Counter
from pathlib import Path
from time import perf_counter_ns
from statistics import median
import json, hashlib, math, os, platform, shutil, subprocess, sys, tempfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
ORIG = HERE / "original"
BENCH = ORIG / "benchmark"
sys.dont_write_bytecode = True
sys.path.insert(0, str(BENCH))
import run_benchmark as supplied
import reference as ref

EXPECTED = 261877425
VECTORS = BENCH / "vectors.json"

def require(test, why):
    if not test:
        raise RuntimeError(why)

def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def vectors():
    require(sha(VECTORS) == "6f69403baa5b5905f12197fbfebb62633b2cfd27b957929c3667920999b25181", "vector drift")
    v = json.loads(VECTORS.read_text())
    require(v["expected_checksum"] == EXPECTED, "unexpected checksum")
    n = math.prod(b-a+1 for a,b in v["exhaustive_ranges"].values())
    require(n == 168000, "wrong domain")
    for c in v["cases"]:
        for name, f, expected in [("row",ref.row_valid,"valid"), ("keep_digging",ref.keep_digging,"keep"), ("classify",ref.classify_thought,"mask")]:
            if name in c:
                require(f(*c[name]) == c[expected], c["name"])
        if "sort_keys" in c:
            a, b = [ref.sort_key(*args) for args in c["sort_keys"]]
            require((a>b) == c["first_wins"], c["name"])
    return dict(rows=n, vectors=len(v["cases"]), vectorsSHA256=sha(VECTORS), registry=v["registry_invariants"])

def inspect_catalog(root):
    path = root/"data/observatory.tsv"
    strict = supplied.validate_observatory(root)
    cols, *records = path.read_text(encoding="utf-8").splitlines()
    require(cols.split("\t")==ref.OBSERVATORY_COLUMNS, "TSV header")
    issues, flagged, known = Counter(), set(), set()
    for line in records:
        if not line.strip():
            continue
        values = line.split("\t")
        require(len(values)==21,"column drift")
        row = dict(zip(ref.OBSERVATORY_COLUMNS,values))
        key = row["id"]
        require(key not in known, "duplicate record ID")
        known.add(key)
        checks = {field:row[field] in allowed for field, allowed in [
            ("section",ref.SECTION),("status",ref.STATUS),("stance",ref.STANCE),
            ("confidence",ref.CONFIDENCE),("mission_fit",ref.MISSION),("keep_digging",("yes","no"))]}
        checks["importance"] = row["importance"] in list("12345")
        checks["datasets"] = ref.datasets_kind(row["datasets"]) != "invalid"
        for field, ok in checks.items():
            if not ok:
                issues[field]+=1
                flagged.add(key)
    require(len(known)==strict["rows"] and sum(issues.values())==strict["problem_count"], "validator mismatch")
    return dict(rows=len(known), sha256=sha(path), flaggedRows=len(flagged), issues=dict(issues),
                strictPass=not bool(flagged), fieldsPerRow=21)

def inspect_data(tmp):
    full = inspect_catalog(ROOT)
    folder = tmp / "subset/data"
    folder.mkdir(parents=True)
    shutil.copyfile(ROOT/"likeness-community/data/observatory-likeness.tsv",folder/"observatory.tsv")
    subset = inspect_catalog(folder.parent)
    require(subset["rows"]==350, "wrong Generation 1 data")
    thoughts = supplied.validate_thoughts(ROOT)
    require(thoughts.get("posts",0)>0,"no Thoughts")
    return dict(repository=full, generation1=subset, thoughts=thoughts)

def call(args, cwd=HERE):
    start=perf_counter_ns()
    result=subprocess.run(args,cwd=cwd,stdout=subprocess.PIPE,text=True,check=True,timeout=180)
    return result.stdout.strip(),round((perf_counter_ns()-start)/1e6,5)

def measured(fn):
    def one():
        value,ms=fn()
        require(value==str(EXPECTED),"unexpected kernel output "+repr(value)[:100])
        return ms
    one()
    times=[one() for _ in range(21)]
    return dict(checksum=EXPECTED, medianMs=median(times), samplesMs=times)

def legacy(tmp):
    # The original generator cleans dist/. Confine it to an isolated copy.
    target=tmp/"full"
    shutil.copytree(ROOT,target,ignore=shutil.ignore_patterns(".git","dist","target","node_modules","__pycache__"))
    _,compile_ms=call(["cargo","build","--release","--locked","--offline"],target)
    result,wall=call(["cargo","run","--release","--locked","--offline"],target)
    require((target/"dist/index.html").is_file(),"no home page produced")
    def digest():
        outputs=sorted(p for p in (target/"dist").rglob("*") if p.is_file())
        records=[(p.relative_to(target).as_posix(),sha(p)) for p in outputs]
        return len(outputs),hashlib.sha256(json.dumps(records).encode()).hexdigest()
    first=digest()
    second,ms=call([target/"target/release/authentichuman-site"],target)
    require(first==digest() and second==result,"different whole-site rebuild")
    return dict(coldBuildMs=compile_ms,warmCargoRunMs=wall,executableMs=ms,
                summary=result.splitlines()[-1],files=first[0],treeSHA256=first[1],repeated=True)

def run():
    with tempfile.TemporaryDirectory() as t:
        tmp=Path(t)
        info=dict(id=json.loads((BENCH/"benchmark.json").read_text())["benchmark_id"],
                  commit=os.getenv("GITHUB_SHA"),run=os.getenv("GITHUB_RUN_ID"),
                  python=platform.python_version(),rust=call(["rustc","--version"])[0],
                  workload=vectors(),data=inspect_data(tmp))
        oracle,best=supplied.timed(ref.checksum,5)
        require(oracle==EXPECTED,"reference failed")
        info["oracle"]={"checksum":oracle,"repeats":5,"bestInternalMs":round(best*1000,5)}
        print("VALIDATION",json.dumps(info),flush=True)
        exe=tmp/"native"
        _,info["rustCompileMs"]=call(["rustc","--edition=2021","-O","kernel.rs","-o",exe])
        programs={"rust":[exe],"python":[sys.executable,BENCH/"reference.py"]}
        if os.getenv("AH_BLOOD"):
            work=tmp/"blood"
            shutil.copytree(ORIG/"blood",work)
            source=work/"main.blood"
            text=source.read_text()
            require(text.count("let mut ")==2, "unexpected Blood binding count")
            source.write_text(text.replace("let mut ","let "))
            info["bloodVersion"]=call(["blood","--version"],work)[0]
            print(info["bloodVersion"],flush=True)
            tests,info["bloodTestMs"]=call(["blood","test","--release"],work)
            print(tests[-900:],flush=True)
            _,info["bloodCompileMs"]=call(["blood","build","-o",tmp/"blood-bin"],work)
            programs["blood"]=[tmp/"blood-bin"]
        info["process"]={key:measured(lambda:call(command)) for key,command in programs.items()}
        info["rattle"]={"status":"unproved","reason":"v1 sort fixture calls importance 6 outside precondition <=5. No verified Rattle toolchain in this job."}
        if "--legacy" in sys.argv:
            info["originalRustSite"]=legacy(tmp)
        print("META_RECEIPT "+json.dumps(info,separators=(",",":")))

if __name__=="__main__":
    run()
