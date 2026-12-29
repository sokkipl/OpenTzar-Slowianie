from pathlib import Path
import math,sys,ast,statistics as st,runpy,types,os
root=Path.cwd()
exec(Path('Online29/lifecycle.py').read_text().split('\ntry:\n    boot(True)')[0])
delay=types.ModuleType('delay')
exec(Path('Online29/delay.py').read_text().replace('1.35 if lag','0.18 if lag'),delay.__dict__)
hz=os.sysconf('SC_CLK_TCK')
def sample(pid):
 try:
  cols=Path(f'/proc/{pid}/stat').read_text().split()
  return (int(cols[13])+int(cols[14]))/hz,int(cols[23])*os.sysconf('SC_PAGE_SIZE')/1048576
 except (OSError,IndexError):return 0,0
def pct(a,q=.95):return round(sorted(a)[math.ceil(len(a)*q)-1],2)
def run(name,exe39,stride,groups=(4,),watch=0,lag=False,tls=False,limit=200):
 global proc
 case=root/name;case.mkdir()
 print('BEGIN39',name,flush=True)
 if not tls:
  proc=subprocess.Popen([exe],cwd=case)
  time.sleep(.4)
 assert proc.poll() is None
 tasks=[];start=time.monotonic();base=sample(proc.pid)[0]
 def launch(n,i,viewer=None):
  folder=case/f'{n}_{i}';folder.mkdir()
  env=dict(os.environ,SIZE=str(n),OT_NET_TEST='1',OT_LIMIT=str(limit),STRIDE39=str(stride))
  if tls:
   req=dict(Nick='Readiness'+str(i),Session=tokens[i],Action='join',Mode='normal',Size=n,Civ=i%4+1)
   if viewer:req.update(Action='spectate',Match=viewer)
   else:env['OT10_END']='1'
   endpoint=delay.endpoint() if i==0 and lag else '127.0.0.1:18762'
   env.update(REQUEST39=json.dumps(req),OT11_HOST=endpoint,OT11_CA=str(path/'cert.pem'))
  with open(folder/'out','w') as f:
   c=subprocess.Popen([root/exe39,'ot04_duel','--nocapture'],cwd=folder,env=env,stdout=f,stderr=subprocess.STDOUT)
  tasks.append(dict(c=c,n=n,i=i,dir=folder,viewer=bool(viewer),cpu=0,mem=0))
 try:
  for n in groups:
   for i in range(2*n):launch(n,i)
  if watch:
   for _ in range(100):
    rows=request(15,'tv21',Session=tokens[15])
    if len(rows)==1:break
    time.sleep(.1)
   assert len(rows)==1,rows
   for i in range(8,8+watch):launch(4,i,rows[0]['Match'])
  serverRSS=peak=0;elapsed=0;window=5
  while True:
   elapsed=time.monotonic()-start
   assert elapsed<110,name
   if lag and 2<elapsed<8:delay.slow.set()
   else:delay.slow.clear()
   rss=0;alive=0
   for t in tasks:
    c=t['c']
    if c.poll() is None:
     a,b=sample(c.pid);alive+=1;rss+=b
     t['cpu']=max(t['cpu'],a);t['mem']=max(t['mem'],b)
   peak=max(peak,rss)
   sc,sm=sample(proc.pid);serverRSS=max(serverRSS,sm)
   if elapsed>=window:
    print("MEM40",name,window,alive,round(sm,1),round(rss,1))
    window+=5
   if not alive:break
   time.sleep(.05)
  for t in tasks:
   lines=(t['dir']/'out').read_text().splitlines()
   assert t['c'].returncode==0,(t['dir'],lines[-12:])
   t['clock']=[int(l.split()[2])/1000 for l in lines if l.startswith('CLOCK ')]
   assert len(t['clock'])==limit
   t['cost']=[int(l.split()[2])/1000 for l in lines if l.startswith('COST39 ')]
   t['diag']=[int(l.split()[3])/1000 for l in lines if l.startswith('COST39 ')]
   t['states']=next(t['dir'].glob('trace*')).read_text().splitlines()
   assert len(t['states'])==limit//stride
   if tls and not t['viewer']:assert 'SERVER CONFIRMED' in '\n'.join(lines)
  for n in groups:
   players=[t for t in tasks if t['n']==n and not t['viewer']]
   ref=players[0]['states']
   for t in players:assert t['states']==ref,(name,n,t['i'],'sync')
   for t in tasks:
    if t['viewer']:assert t['states'][:-1]==ref[:-1],('viewer',t['i'])
   for kind,subset in [('players',players),('tv',[t for t in tasks if t['viewer']])]:
    if not subset:continue
    intervals=[b-a for t in subset for a,b in zip(t['clock'],t['clock'][1:])]
    cost=[x for t in subset for x in t['cost']]
    diag=[x for t in subset for x in t['diag']]
    ms=max(t['clock'][-1]-t['clock'][0] for t in subset)
    print('RESULT39',name,n,kind,'steps',limit,'samples',len(ref),'hz',round(1000*(limit-1)/ms,2),'gap95',pct(intervals),'max',pct(intervals,1),'over100',sum(v>100 for v in intervals),'frame95',pct(cost),'diagMean',round(st.mean(diag),3),'CPUcores',round(sum(t['cpu'] for t in subset)/elapsed,3),'rssMax',round(max(t['mem'] for t in subset),1))
  print('HOST39',name,'wall',round(elapsed,2),'serverCPUcores',round((sc-base)/elapsed,3),'serverMiB',round(serverRSS,1),'clientMiB',round(peak,1),'delayed',delay.delayed if lag else 0)
  if lag:assert delay.delayed>25
 finally:
  delay.slow.clear()
  for t in tasks:
   c=t['c']
   if c.poll() is None:c.kill();c.wait()
  if not tls:stop()
  time.sleep(.7)
print('HOST39 cpu',len(os.sched_getaffinity(0)))
trial=run
failures=[]
def run(*a,**kw):
 try:trial(*a,**kw)
 except Exception:
  import traceback
  traceback.print_exc()
  failures.append(a[0])
  for f in (root/a[0]).glob("*/out"):
   if 'test result: ok.' not in f.read_text(): print(f,f.read_text()[-450:])
  if kw.get("tls"):
   stop();boot(True)
   tokens[:]=[request(i,'login')['Session'] for i in range(16)]
run('parallel40','fast39',20,(2,3,4),limit=1200)
try:
 boot(True);create()
 tokens=[request(i,'login')['Session'] for i in range(16)]
 for i in range(6):
  run('loop40_'+str(i),'fast39',20,watch=4,lag=i==2,tls=True,limit=400)
  print('IDLE40',i,round(sample(proc.pid)[1],2),len(list(Path('/proc/%s/fd'%proc.pid).iterdir())))
finally:
 if proc is not None:stop()
assert not failures,failures
print("PASS40")
