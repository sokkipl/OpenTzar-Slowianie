"""Run pre/post Rust kernels on identical scripted fights, on one runner."""
from pathlib import Path
import subprocess, sys
root=Path("build-editor/src/src")
files=["simulation.rs","gameplay/combat.rs","gameplay/movement.rs","online.rs"]
current={name:(root/name).read_bytes() for name in files}
def run():
    subprocess.run([sys.executable,"Online04/build.py"],check=True)
    subprocess.run([sys.executable,"Online24/tape.py"],check=True)
    return [Path(f"tape{i}.txt").read_bytes() for i in range(1,5)]

# Revert only the optimisation patch in the assembled code. The same
# assertions, fixture, compiler options and transcripts run in both builds.
print("BASELINE25",flush=True)
try:
    subprocess.run(["git","apply","-R","--directory="+str(root),"Online25/engine.patch"],check=True)
    p=root/"online.rs"
    s=p.read_text()
    old=''' let indices=sim.visibility_indices25(m);
 for k in 2..=count as u8{views.show(sim,m,k);sim.refresh_view25(m,None,&indices);}'''
    assert s.count(old)==1
    p.write_text(s.replace(old,' for k in 2..=count as u8{views.show(sim,m,k);sim.refresh_visibility(m,None);}'))
    before=run()
finally:
    for name,data in current.items():(root/name).write_bytes(data)
print("OPTIMIZED25",flush=True)
after=run()
for n,(a,b) in enumerate(zip(before,after),1):
    assert a==b, f'orders, state checks or outcome changed in {n}v{n}'
    lines=a.splitlines()
    checks=[int(row.split()[1]) for row in lines if row.startswith(b"CHECK24 ")]
    assert checks==list(range(0,12200,20))
    assert sum(row.startswith(b"END24 ") for row in lines)==1
    print("PARITY25",n,"610 state checks, orders, blows and verdict match")
