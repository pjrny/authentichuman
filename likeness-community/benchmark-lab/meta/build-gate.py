"""Compile Meta's actual row_valid into a local stdin filter. Only the entry point changes."""
import os, shutil, tempfile, subprocess, sys, time
from pathlib import Path
base=Path(__file__).resolve().parent
out=Path(sys.argv[1]).resolve()
with tempfile.TemporaryDirectory() as t:
    package=Path(t)/"blood"
    shutil.copytree(base/"original/blood",package)
    f=package/"main.blood"
    source=f.read_text()
    assert source.count("pub fn main()")==1 and source.count("let mut ")==2
    f.write_text(source.split("pub fn main()")[0].replace("let mut ","let ")+(base/"gate.blood").read_text())
    start=time.perf_counter()
    subprocess.run(["blood","build","-o",out],cwd=package,check=True)
    elapsed=(time.perf_counter()-start)*1000
    print(f"Meta Blood validator compiled in {elapsed:.3f} ms",flush=True)
    good=bytes([1,2,3,2,5,3,21])*350
    def check(payload, accept):
        p=subprocess.run([out],input=payload,capture_output=True,timeout=10)
        if accept:
            assert p.returncode==0 and p.stdout==b"valid 350\n"
        else:
            assert p.returncode!=0 and not p.stdout
    check(good,True)
    for j,bad in enumerate([7,5,4,4,6,4,20]):
        x=bytearray(good)
        x[-7+j]=bad
        check(x,False)
    check(good[:-1],False)
    print("Blood gate passed one valid stream, seven invalid final fields and a short input")
    if os.environ.get("GITHUB_ENV"):
        with open(os.environ["GITHUB_ENV"],"a") as f:
            print("AH_BLOOD_GATE="+str(out),file=f)
            print("AH_GATE_BUILD_MS="+str(round(elapsed,3)),file=f)
