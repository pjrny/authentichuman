"""Run on Linux with Blood 0.0.28, Python 3, Rust, Clang and GCC. No network access in this script."""
import json, os, random, shutil, subprocess as sp, sys, tempfile, time
from pathlib import Path
from statistics import median
here = Path(__file__).resolve().parent
g2 = here.parents[1]
meta = g2.parent / "benchmark-lab/meta"
original = meta / "original"
sys.path.insert(0,str(original / "benchmark"))
sys.dont_write_bytecode = True
import reference

def check(test, why):
    if not test:
        raise RuntimeError(why)

def compile_programs(out):
    build = {}
    def run(key,args,dir=here):
        t = time.perf_counter_ns()
        sp.run(args,cwd=dir,timeout=90,check=True)
        build[key] = round((time.perf_counter_ns()-t)/1e6,3)
    def blood(key,template,src):
        folder=out/(key+"-source")
        folder.mkdir()
        shutil.copy(template/"package.blood",folder)
        (folder/"main.blood").write_text(src)
        run(key,["blood","build","-o",out/key],folder)
    template=original/"blood"
    src=(template/"main.blood").read_text().replace("let mut ","let ")
    blood("fixedBlood",template,src)
    src=src.split("pub fn main()")[0].replace("fn checksum()","fn checksum(seed: u64)").replace("let acc: u64 = 7","let acc: u64 = seed")
    check("let acc: u64 = seed" in src,"unexpected baseline")
    blood("blood",template,src+(here/"entry.blood").read_text())
    blood("desk",g2/"decision",(g2/"decision/main.blood").read_text())
    blood("transport",g2/"decision",(here/"transport.blood").read_text())
    for k in ("fixedRust","rust","mixed"):
        run(k,["rustc","--edition=2021","-O",meta/"kernel.rs" if k=="fixedRust" else here/"matched.rs",
               *(["--cfg","mixed"] if k=="mixed" else []),"-o",out/k])
    for cc in ("clang","gcc"):
        run(cc,[cc,"-std=c17","-O3",here/"matched.c","-o",out/cc])
    return build

def call(exe,data):
    t=time.perf_counter_ns()
    p=sp.run([exe],input=data,capture_output=True,timeout=10,check=True)
    return round((time.perf_counter_ns()-t)/1e6,6),p.stdout

def quant(a):
    s=sorted(a)
    return [round(s[i],6) for i in (7,15,23)]

def run(out):
    compiles=compile_programs(out)
    n=168000+4+28+3
    # Replaying the Python fixture gives the intercept. Its fixed recurrence
    # propagates a seed difference by 31 once per mixed value.
    checksum=reference.checksum()
    check(checksum==261877425,"original reference mismatch")
    def want(count,seed):
        k=pow(31,n,reference.MOD)
        for _ in range(count):
            seed=(checksum+(seed-7)*k)%reference.MOD
        return (str(seed)+"\n").encode()
    ds=bytes([1,1,0,0,1,0,0,1,1,0,0,1,0,0,1,2,0])
    masks=bytes((a!=0)+2*(b!=0)+4*(c>=2)+8*(d!=0)+16*(e==2)
        for a in range(3) for b in range(3) for c in range(4) for d in range(3) for e in range(3))
    jobs={"fixedBlood":("fixedBlood",b"",want(1,7)), "fixedRust":("fixedRust",b"",want(1,7)),
          "launch":("transport",b"",b""),"transfer":("transport",ds,b"\x01"*324),"desk":("desk",ds,masks)}
    native=["blood","rust","mixed","gcc","clang"]
    for key in native:
        for count in (0,1,24):
            jobs[key+str(count)]=(key,bytes([count,7]),want(count,7))
        for count,seed in [(2,89),(5,255),(0,42)]:
            check(call(out/key,bytes([count,seed]))[1]==want(count,seed),key+" seed mismatch")
    t={key:[] for key in jobs}
    rng=random.Random(726401)
    for i in range(-3,31):
        keys=list(jobs)
        rng.shuffle(keys)
        for key in keys:
            exe,data,expected=jobs[key]
            ms,actual=call(out/exe,data)
            check(actual==expected,"wrong output "+key)
            if i>=0:
                t[key].append(ms)
    # Same binary, same pipes, unequal work. Deltas are estimates, never pure CPU time.
    delta=lambda a,b,d=1:[(x-y)/d for x,y in zip(t[a],t[b])]
    estimates={k:quant(delta(k+"24",k+"0",24)) for k in native}
    version={k:sp.check_output([k,"--version"],text=True).splitlines()[0] for k in ("blood","rustc","clang","gcc")}
    data=dict(run=os.getenv("GITHUB_RUN_ID"),commit=os.getenv("GITHUB_SHA"),compiler=version,
              cpu=next(x.split(":",1)[1].strip() for x in Path("/proc/cpuinfo").read_text().splitlines() if "model name" in x),
              checksum=checksum,rows=168000,mixes=n,batch=24,repeats=31,warmups=3,orderSeed=726401,
              units="milliseconds",summary=["q1","median","q3"],compileMs=compiles,
              wall={k:quant(a) for k,a in t.items()},perPass=estimates,
              transferDelta=quant(delta("transfer","launch")),deskDelta=quant(delta("desk","transfer")),
              samples=t)
    print("NATIVE_BEGIN")
    for k,v in data.items():
        print(json.dumps([k,v],separators=(",",":")))
    print("NATIVE_END")

if __name__=="__main__":
    with tempfile.TemporaryDirectory() as tmp:
        run(Path(tmp))
