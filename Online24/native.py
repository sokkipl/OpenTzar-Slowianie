"""Partition TEST23 into independent games, each group with its own local relay."""
from pathlib import Path
import runpy, os, sys
shard=int(os.environ["SHARD"])
assert 0<=shard<8
large=shard>=4
games=[(4,shard!=7)] if large else [(n,shard!=3) for n in (1,2,3)]
players=sum(2*n for n,_ in games)
watching=players//2
if len(sys.argv)==1:
 runpy.run_path("Online23/fixture.py")
 if shard==0:
  # Stop exactly two actual child processes. Give the normal stream code
  # time to detect EOF, then let confirm() recover from the immutable spool.
  p=Path("Online03/stream22.go")
  s=p.read_text()
  assert s.count("if cmd.Start() != nil { return }")==1
  p.write_text(s.replace("if cmd.Start() != nil { return }",'''if cmd.Start() != nil { return }
        if len(g.roster)>=4 {
            go func(){
                select {
                case <-ctx.Done(): return
                case <-time.After(480*time.Second):
                    if cmd.Process.Kill()==nil {log.Printf("FAULT24 slots=%d",len(g.roster))}
                }
            }()
        }'''))
  p=Path("Online03/referee14.go")
  s=p.read_text()
  assert s.count(' log.Printf("REVIEW20')==1
  p.write_text(s.replace(' log.Printf("REVIEW20',' log.Printf("RESERVED24 slots=%d",len(replaySlots))\n log.Printf("REVIEW20'))
 sys.exit(0)
s=Path("Online23/load.py").read_text()
def sub(a,b):
 global s
 assert a in s,a
 s=s.replace(a,b)
sub("layout=[(n,j<3) for n in range(1,5) for j in range(4)]",f"layout={games!r}")
sub("count=120",f"count={players+watching}")
sub('"Test80",Session=tokens[80]',f'"Test{players}",Session=tokens[{players}]')
sub('range(80,120)',f'range({players},{players+watching})')
sub('(i-80)%16',f'(i-{players})%len(layout)')
sub('jobs[:80]',f'jobs[:{players}]')
sub('jobs[80:]',f'jobs[{players}:]')
sub("run(case,80,limit)",f"run(case,{players},limit)")
sub('==16','==len(layout)')
sub('==12','==sum(r for _,r in layout)')
sub('==40',f'=={watching}')
sub('all 40 spectator',f'all {watching} spectator')
sub('==5120',f'=={players*64}')
sub('[(0,8),(8,24),(24,48),(48,80)]','[(0,8)]' if large else '[(0,2),(2,6),(6,12)]')
sub(" assert min(int(r['live_frames'])",''' assert len(subset)==sum(r==(ranked=="true") for _,r in layout)*len(records)//len(layout)
 if not subset:continue
 assert min(int(r['live_frames'])''')
sub('print("WINDOW23",','print("UTC24",time.time()-now+max(viewerstart,ready),time.time());print("WINDOW23",')
sub("print('live reviews'",'''print("RECOVERY24", [l for l in log if "FAULT24" in l or "RESERVED24" in l])
assert sum("FAULT24" in l for l in log)==(2 if shard==0 else 0)
assert sum("REVIEW22 offline" in l for l in log)>=(2 if shard==0 else 0)
print('live reviews' ''')
sub('TEST23 CPU','TEST24 CPU')
exec(compile(s,'partition24','exec'))
