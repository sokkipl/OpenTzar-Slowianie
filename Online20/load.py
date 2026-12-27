import os,sys,time,json,subprocess as sp,ssl,socket,secrets,statistics,hashlib
from pathlib import Path
cg=Path(sys.argv[1])
cores=os.sched_getaffinity(0)-{int(sys.argv[2])}
assert cores
os.sched_setaffinity(0,cores)
root=Path.cwd()
tmp=root/'tmp20'
out=root/'metrics'
ctx=ssl.create_default_context(cafile=str(tmp/'cert.pem'))
pw=secrets.token_urlsafe(24)
addr=('127.0.0.1',18762)
def ask(q):
 with ctx.wrap_socket(socket.create_connection(addr,timeout=100,source_address=(f"127.0.0.{int(q['Nick'][4:])+2}",0)),server_hostname=addr[0]) as c:
  c.sendall(json.dumps(q).encode()+b'\n')
  return json.loads(c.makefile('rb').readline())
def req(i,a,**kw):
 return dict(Nick=f'Test{i}',Password=pw,Action=a,**kw)
case=sys.argv[3]
normal,limit={'smoke':(1,1800),'base':(1,145200),'plus':(2,73200),'peak':(3,73200),'finish':(0,6000),'login':(0,0),'long':(1,432000)}[case]
layout=[(n,j<3) for n in range(1,5) for j in range(3+normal)]
count=150 if case=='login' else sum(n*2 for n,_ in layout)
for i in range(count):
 email=f'test{i}@example.test'
 assert ask(req(i,'verify',Email=email))==[1]
 box=tmp/'skrzynka-testowa.txt'
 for _ in range(300):
  if box.exists() and len(box.read_text().splitlines())==i+1:break
  time.sleep(.02)
 mail,op,code=json.loads(box.read_text().splitlines()[-1])
 assert mail==email and ask(req(i,'register',Email=email,Code=code))==[]
print(case,'registered',count,'client CPUs',sorted(cores))
import concurrent.futures as cf
def auth(i):
 start=time.monotonic()
 v=ask(req(i,'login'))
 assert isinstance(v,dict) and v['Session'],i
 return v['Session'],time.monotonic()-start
def login():
 t=time.monotonic()
 with cf.ThreadPoolExecutor(count) as pool:
  results=list(pool.map(auth,range(count)))
 times=sorted(t for _,t in results)
 print('login count, batch seconds, p50 p95 max',count,round(time.monotonic()-t,2),percentile(times,.5),percentile(times,.95),round(max(times),2))
 return [token for token,_ in results]
def metric(name):return int((cg/name).read_text())
def stat(name):return {k:int(v) for k,v in (l.split() for l in (cg/name).read_text().splitlines())}
def last(f):
 with f.open('rb') as b:
  b.seek(max(0,f.stat().st_size-32768))
  return next((int(l.split()[1]) for l in reversed(b.read().splitlines()) if l.startswith(b'CLOCK ')),0)
def percentile(x,p):
 return round(sorted(x)[int((len(x)-1)*p)],2)
def run(prefix,count,limit):
 jobs=[]
 try:
  tokens=login()
  flat=[(j,n,ranked,k) for j,(n,ranked) in enumerate(layout) for k in range(2*n)]
  for i,(j,n,ranked,k) in enumerate(flat):
   d=tmp/f'player{i}'
   d.mkdir()
   f=d/f'{i}.log'
   q=req(i,'join',Size=n,Mode='ranked' if ranked else 'normal',Room='' if ranked else f'BenchRoom20_{prefix}_{j}',Team=0 if ranked else k%2+1,Civ=i%4+1,Session=tokens[i])
   del q['Password']
   with f.open('wb') as log:
    p=sp.Popen([str(root/'server'),'-client','127.0.0.1:18762','-ca',str(tmp/'cert.pem'),'-harness'],stdin=sp.PIPE,cwd=d,stdout=log,stderr=sp.STDOUT,env=dict(os.environ,OT_NET_TEST='1',OT_LIMIT=str(limit),OT10_END='1',GOMAXPROCS='1',**({'OT_OFFLINE':'1200'} if case=="long" and i==79 else {})),start_new_session=True)
   jobs.append((p,f))
   p.stdin.write(json.dumps(q).encode());p.stdin.close()
  start=time.monotonic()
  samples=[]
  ready=None;first_end=None
  nextlog=0;restarted=False;barrier=None
  with (out/(prefix+'.csv')).open('w') as stream:
   print('elapsed,cpu_percent,MiB,lowest_step,highest_step,throttled_us',file=stream)
   prev=stat('cpu.stat')
   prevsample=prevtime=start
   while True:
    time.sleep(2)
    for p,f in jobs:
     if p.poll() not in (0,None):
      print('FAILED',f.name,f.read_text()[-600:]);raise RuntimeError('client exited')
    now=time.monotonic();dt=now-start
    cur=stat('cpu.stat')
    cpu=(cur['usage_usec']-prev['usage_usec'])/(now-prevtime)/10000
    prev,prevtime=cur,now
    pos=[last(f) for _,f in jobs]
    if case=='finish' and barrier is None and len(list(tmp.glob('player*/ready20')))==count:
     barrier=now
     (tmp/'go20').touch()
     print('released simultaneous finish',count,dt)
    if case=='long' and not restarted and pos[6]>=200000:
     restarted=True
     old,f=jobs[6]
     os.killpg(old.pid,15);old.wait(timeout=10)
     q=dict(Nick='Test6',Action='back',Session=tokens[6],Size=1)
     with f.open('wb') as log:
      p=sp.Popen(old.args,stdin=sp.PIPE,cwd=f.parent,stdout=log,stderr=sp.STDOUT,env=dict(os.environ,OT_NET_TEST='1',OT_LIMIT=str(limit),OT10_END='1',GOMAXPROCS='1'),start_new_session=True)
     jobs[6]=(p,f)
     p.stdin.write(json.dumps(q).encode());p.stdin.close()
     print('cold restart at step',pos[6])
    if case=='long' and restarted and pos[6]+10>=pos[7] and pos[6]>201000 and barrier is None:
     barrier=now;print('caught up at',pos[6],dt)
    if max(pos)==limit and first_end is None:first_end=prevsample
    prevsample=now
    if min(pos)>0 and ready is None:ready=now
    if not ready and dt>120:raise RuntimeError('start timeout')
    if dt>limit*.054+3700:raise RuntimeError('slow')
    if ready:samples.append(cpu)
    row=[round(dt,2),round(cpu,2),round(metric('memory.current')/1048576,2),min(pos),max(pos),cur.get('throttled_usec',0)]
    print(*row,sep=',',file=stream,flush=True)
    if dt>=nextlog:
     print(prefix,row);nextlog+=300
    if all(p.poll()==0 for p,_ in jobs):break
  (out/"timing.txt").write_text(f"{ready-start} {first_end-start} {now-start}\n")
  if case=='finish':print('all confirmed within seconds',now-barrier)
  print(prefix,'CPU mean p95 peak',round(statistics.mean(samples),2),percentile(samples,.95),round(max(samples),2),'MiB peak',round(metric('memory.peak')/1048576,2),'oom',stat('memory.events')['oom_kill'])
  time.sleep(2)
  db=json.loads((tmp/'accounts11.json').read_text())
  groups={}
  for i in range(count):
   u=db[f'test{i}']
   assert len(u['History'])==1 and u['History'][0]['Steps']==limit
   h=u['History'][0]
   assert h['Ranked']==flat[i][2] and u['Score']['W']+u['Score']['L']==int(h['Ranked'])
   groups.setdefault(h['Match'],[]).append(tmp/f'player{i}')
  assert len(groups)==len(layout)
  starts=[];ends=[]
  for j,dirs in enumerate(groups.values()):
   traces=[f for d in dirs for f in d.glob('trace*.txt')]
   assert len(traces)==len(dirs) and len({hashlib.sha256(f.read_bytes()).digest() for f in traces})==1
   assert len(traces[0].read_text().splitlines())==limit//20
   gaps=[];spans=[];orders=0;lat=[]
   for f in (f for d in dirs for f in d.glob('*.log')):
    lines=f.read_text().splitlines()
    assert any('SERVER CONFIRMED' in l for l in lines)
    ts=[int(l.split()[-1])/1000 for l in lines if l.startswith('CLOCK ')]
    assert len(ts)==limit
    spans.append(ts[-1]/1000)
    gaps.extend(b-a for a,b in zip(ts,ts[1:]))
    orders+=sum(l.startswith('ORDER ') for l in lines)
    if not lat:
     for line in lines:
      if line.startswith('NET '):
       for rtt,lead,state,seq in json.loads(line.split(' ',2)[2]):
        assert state==0 or case=='long' and state==1
        if rtt:lat.append(rtt)
   print(prefix,j,'steps',limit,'seconds',round(max(spans),2),'orders',orders//len(dirs),'step p95/max',percentile(gaps,.95),round(max(gaps),2),'over200',sum(x>200 for x in gaps),'ack p50/p95',percentile(lat,.5),percentile(lat,.95),'sync',len(dirs))
   starts.append(max(spans));ends.append(min(spans))
  print(prefix,'conservative overlap seconds',round(first_end-ready,2))
 finally:
  for p,f in jobs:
   if p.poll() is None:
    try:os.killpg(p.pid,15)
    except ProcessLookupError:pass
if case=='login':
 t=time.monotonic()
 k=0
 while True:
  login()
  k+=1
  if time.monotonic()-t>=900:break
  time.sleep(min(60,max(0,900-(time.monotonic()-t))))
 print('successful logins',count*k,'peak MiB',metric('memory.peak')/1048576)
 sys.exit(0)
run(case,count,limit)
log=(tmp/'server.log').read_text().splitlines()
for line in log:
 if any(word in line for word in ('EXPIRY','CONSENSUS','REVIEW20','accepted=','RESUME','RESTART')):print(line)
(out/'progress.txt').write_text('\n'.join(l for l in log if 'SAMPLE' in l or 'EXPIRY' in l))
assert sum('accepted=true' in l for l in log)==12
assert not any('EXPIRY' in l or 'DESYNC' in l for l in log)
if case=='long':assert all(any(word in l for l in log) for word in ('RESUME','RESTART'))
files=list((tmp/'replays16').glob('*.gz'))
print('archived',len(files),'gzip bytes',sum(f.stat().st_size for f in files),'DB bytes',(tmp/'accounts11.json').stat().st_size)
assert len(files)==len(layout)
