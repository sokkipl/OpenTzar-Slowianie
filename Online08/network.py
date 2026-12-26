import os,sys,subprocess as sp,time,statistics as st,hashlib
from pathlib import Path
name=sys.argv[1]
srv=sp.Popen([os.path.abspath("server")])
groups={}
def clocks(f):
 return [int(l.split()[-1]) for l in f.read_text().splitlines() if l.startswith('CLOCK ') and len(l.split())==3]
try:
 time.sleep(.25)
 assert srv.poll() is None
 for n in ([4,3] if name=='drop' else [4]):
  folder=Path("cases")/name/str(n)
  folder.mkdir(parents=True,exist_ok=True)
  group=groups[n]=[]
  for i in range(2*n):
   with open(folder/f'{i}.log','w') as f:
    group.append(sp.Popen([os.path.abspath('duel'),'ot04_duel','--nocapture','--test-threads=1'],cwd=folder,stdout=f,stderr=sp.STDOUT,env=dict(os.environ,SIZE=str(n),OT_NET_TEST='1')))
 if name=='drop':
  deadline=time.monotonic()+25
  while len(clocks(Path("cases/drop/4/0.log")))<60:
   assert time.monotonic()<deadline
   time.sleep(.01)
  start=time.monotonic()
  groups[4][0].kill()
  codes=[p.wait(timeout=35) for p in groups[4]]
  print('DROP',codes,'elapsed_ms',round(1000*(time.monotonic()-start)))
  assert all(codes)
 for n,g in groups.items():
  if name=='drop' and n==4:continue
  folder=Path("cases")/name/str(n)
  codes=[p.wait(timeout=300) for p in g]
  assert not any(codes),codes
  traces=[(folder/f'trace{i+1}-false.txt').read_bytes() for i in range(len(g))]
  assert len(set(traces))==1 and len(traces[0].splitlines())==200
  c=[clocks(folder/f'{i}.log') for i in range(len(g))]
  assert all(len(t)==200 for t in c)
  # Each process has its own initial timestamp. Measure intervals on one client.
  t=c[0]
  dt=sorted((b-a)/1000 for a,b in zip(t,t[1:]))
  print("MEASURE",name,n,round(199e6/(t[-1]-t[0]),3),round(st.median(dt),2),round(dt[189],2),round(max(dt),2),len([x for x in dt if x>200]),hashlib.sha256(traces[0]).hexdigest())
finally:
 for g in groups.values():
  for p in g:
   if p.poll() is None:p.kill()
 srv.terminate()
 srv.wait()
