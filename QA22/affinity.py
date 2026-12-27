"""Isolate scheduler effects with 4 x 60 s on the same runner, same sockets
and 16 ordinary matches. Ranked delay and rating paths remain untouched."""
from pathlib import Path
src=Path('Online22/load.py').read_text()
def edit(a,b):
 global src
 assert src.count(a)==1,a
 src=src.replace(a,b)
edit("Team=0 if ranked else k%2+1","Team=0")
edit("limit=12800","limit=4800")
edit(">=6000)].append(rtt)",">=2400)].append(rtt)")
edit("layout=[(n,j<3)","layout=[(n,False)")
edit('sum(v["Ranked"] for v in listing)==12','sum(v["Ranked"] for v in listing)==0')
edit('dt<=615','dt<=225')
edit('dt<605','dt<225')
edit('first_end-max(ready,viewerstart)>=600','first_end-max(ready,viewerstart)>=220')
edit('    cur=stat(\'cpu.stat\')','''    phase=int(dt//60)
    if phase!=barrier and phase<4:
     barrier=phase
     shared=phase%2==0
     for i,(p,f) in enumerate(jobs):
      mask=cores if shared else players if i<80 else viewers
      children={int(pid) for fn in Path(f'/proc/{p.pid}/task').glob('*/children') if fn.exists() for pid in fn.read_text().split()}
      assert len(children)==1 and os.getsid(next(iter(children)))==p.pid,(i,p.pid,children)
      for pid in (p.pid,*children):
       for task in Path(f'/proc/{pid}/task').iterdir():
        try:os.sched_setaffinity(int(task.name),mask)
        except ProcessLookupError:pass
     print("AFFINITY",dt,"shared",shared)
    cur=stat('cpu.stat')''')
edit('    if dt<290:', '''    if dt<=225:
     # RTT on each active seat, read once per match from TV-neutral player logs.
     acks=[[] for _ in range(4)]
     for idx,(_,f) in enumerate(jobs[:80]):
      with f.open('rb') as stream22:
       stream22.seek(max(0,f.stat().st_size-32768))
       net=next((x for x in reversed(stream22.read().splitlines()) if x.startswith(b'NET ')),None)
      if not net:continue
      # Keep each player's own seat even if the matchmaking order changed.
      if idx not in seat22:
       trace=next(f.parent.glob("trace*-*.txt"),None)
       if trace is None:continue
       seat22[idx]=int(trace.name.split('-')[0][5:])-1
      rows=json.loads(net.split(b' ',2)[2])
      acks[len(rows)//2-1].append(rows[seat22[idx]][0])
     if dt%60>10 and all(acks):
      windows22[phase].append([round(dt,2),round(cpu,2),*busy,*acks])
    if dt<290:''')
edit('  samples=[]','  samples=[];seat22={};windows22=[[] for _ in range(4)]')
edit("  print(prefix,'conservative", """  (out/'affinity.json').write_text(json.dumps(windows22))
  assert all(windows22)
  for i,w in enumerate(windows22):
   print("AB22",i,"shared",i%2==0,"p95 ACK",[percentile([v for row in w for v in row[col]],.95) for col in range(4,8)])
  print(prefix,'conservative""")
edit("sum('accepted=true' in l for l in log)==12","sum('accepted=true' in l for l in log)==0")
edit("for ranked in ('true','false'):","for ranked in ('false',):")
compile(src,"affinity22","exec")
Path('Online22/experiment.py').write_text(src)
p=Path('Online22/run.sh')
p.write_text(p.read_text().replace('Online22/load.py','Online22/experiment.py'))
