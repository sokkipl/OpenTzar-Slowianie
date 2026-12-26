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
    group.append(sp.Popen([os.path.abspath('duel'),'ot04_duel','--nocapture','--test-threads=1'],cwd=folder,stdout=f,stderr=sp.STDOUT,env=dict(os.environ,SIZE=str(n),OT_NET_TEST='1',OT_LIMIT='1400' if name=='drop' and n==4 else '200',**({'OT_OFFLINE':'55000'} if name=='drop' and n==4 and i==1 else {}),**({'OT_OFFLINE':'3000'} if name=='resume' and i==0 else {}))))
 if name=='drop':
  deadline=time.monotonic()+25
  while len(clocks(Path("cases/drop/4/0.log")))<60:
   assert time.monotonic()<deadline
   time.sleep(.01)
  start=time.monotonic()
  groups[4][0].kill()
  print("DROP killed",groups[4][0].wait(timeout=5))
 for n,g in groups.items():
  killed=name=='drop' and n==4
  if killed:g=g[1:]
  folder=Path("cases")/name/str(n)
  codes=[p.wait(timeout=300) for p in g]
  assert not any(codes),codes
  limit=1400 if killed else 200
  traces=[p.read_bytes() for p in folder.glob('trace*-false.txt') if len(p.read_bytes().splitlines())==limit]
  assert len(traces)==len(g)
  logs=[(folder/f'{i}.log').read_text() for i in range(int(killed),2*n)]
  if killed:
   assert all('TAKEOVER ' in l and ' true' in l for l in logs)
   assert 'CUT ' in logs[0]
   print('RECOVERED55',len(traces),'clients',next(l for l in logs[0].splitlines() if l.startswith('TAKEOVER')))
  if name=='resume':assert 'CUT ' in logs[0]
  assert len(set(traces))==1 and len(traces[0].splitlines())==limit
  c=[clocks(folder/f'{i}.log') for i in range(int(killed),2*n)]
  assert all(len(t)==limit for t in c)
  # Each process has its own initial timestamp. Measure intervals on one client.
  if killed:continue
  t=c[-1]
  ticks=[int(l.split()[1]) for l in logs[-1].splitlines() if l.startswith('ORDER ') and ' attack ' in l]
  assert ticks
  print("EXEC",name,"attack_count",len(ticks),"min_max_tick",min(ticks),max(ticks),"delay_ms",round((t[max(ticks)]-t[39])/1000,1))
  print("RTT",name,[l for l in logs[-1].splitlines() if l.startswith('NET ')][-1])
  dt=sorted((b-a)/1000 for a,b in zip(t,t[1:]))
  print("MEASURE",name,n,round(199e6/(t[-1]-t[0]),3),round(st.median(dt),2),round(dt[189],2),round(max(dt),2),len([x for x in dt if x>200]),hashlib.sha256(traces[0]).hexdigest())
finally:
 for g in groups.values():
  for p in g:
   if p.poll() is None:p.kill()
 srv.terminate()
 srv.wait()
