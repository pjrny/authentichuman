"""Record one-time executable builds separately from website generation."""
import sys, time, json, subprocess
from pathlib import Path

out = Path(sys.argv[1]).resolve()
out.mkdir(parents=True,exist_ok=True)
timing = {}
for label,folder,command in [
    ("blood","decision",["blood","build","-o",out/"decide"]),
    ("rustGen1",".",["rustc","--edition=2021","-O","../benchmark-lab/rust.rs","-o",out/"site-g1"]),
    ("rustGen2",".",["cargo","build","--release","--locked"])
]:
    t = time.perf_counter()
    subprocess.run(command,cwd=folder,check=True)
    timing[label]=round((time.perf_counter()-t)*1000,3)
(out/"compile.json").write_text(json.dumps(timing)+"\n")
