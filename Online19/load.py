import os,sys,time,json,subprocess as sp,ssl,socket,secrets,statistics,hashlib
from pathlib import Path
cg=Path(sys.argv[1])
cores=os.sched_getaffinity(0)-{int(sys.argv[2])}
assert cores
os.sched_setaffinity(0,cores)
root=Path.cwd()
tmp=root/'tmp19'
out=root/'metrics'
ctx=ssl.create_default_context(cafile=str(tmp/'cert.pem'))
pw=secrets.token_urlsafe(24)
addr=('127.0.0.1',18762)
def ask(q):
 with ctx.wrap_socket(socket.create_connection(addr,timeout=20),server_hostname=addr[0]) as c:
  c.sendall(json.dumps(q).encode()+b'\n')
  return json.loads(c.makefile('rb').readline())
def req(i,a,**kw):
 return dict(Nick=f'Test{i}',Password=pw,Action=a,**kw)
for i in range(40):
 email=f'test{i}@example.test'
 assert ask(req(i,'verify',Email=email))==[1]
 box=tmp/'skrzynka-testowa.txt'
 for _ in range(300):
  if box.exists() and len(box.read_text().splitlines())==i+1:break
  time.sleep(.02)
 mail,op,code=json.loads(box.read_text().splitlines()[-1])
 assert mail==email and ask(req(i,'register',Email=email,Code=code))==[]
print('TEST19 registered 40; client CPUs',sorted(cores))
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
  for i in range(count):
   j=i//8
   d=tmp/f'{prefix}{j}'
   d.mkdir(exist_ok=True)
   f=d/f'{i}.log'
   q=req(i,'join',Size=4,Mode='normal',Room=f'BenchRoom19_{prefix}_{j}',Team=i%2+1,Civ=i%4+1)
   with f.open('wb') as log:
    p=sp.Popen([str(root/'server'),'-client','127.0.0.1:18762','-ca',str(tmp/'cert.pem'),'-harness'],stdin=sp.PIPE,cwd=d,stdout=log,stderr=sp.STDOUT,env=dict(os.environ,OT_NET_TEST='1',OT_LIMIT=str(limit),OT10_END='1'),start_new_session=True)
   jobs.append((p,f))
   p.stdin.write(json.dumps(q).encode());p.stdin.close()
  start=time.monotonic()
  samples=[]
  ready=None;first_end=None
  nextlog=0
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
    if max(pos)==limit and first_end is None:first_end=prevsample
    prevsample=now
    if min(pos)>0 and ready is None:ready=now
    if not ready and dt>120:raise RuntimeError('start timeout')
    if dt>11700:raise RuntimeError('slow')
    if ready:samples.append(cpu)
    row=[round(dt,2),round(cpu,2),round(metric('memory.current')/1048576,2),min(pos),max(pos),cur.get('throttled_usec',0)]
    print(*row,sep=',',file=stream,flush=True)
    if dt>=nextlog:
     print(prefix,row);nextlog+=300
    if all(p.poll()==0 for p,_ in jobs):break
  print(prefix,'CPU mean p95 peak',round(statistics.mean(samples),2),percentile(samples,.95),round(max(samples),2),'MiB peak',round(metric('memory.peak')/1048576,2),'oom',stat('memory.events')['oom_kill'])
  starts=[];ends=[]
  for j in range(count//8):
   d=tmp/f'{prefix}{j}'
   traces=list(d.glob('trace*.txt'))
   assert len(traces)==8 and len({hashlib.sha256(f.read_bytes()).digest() for f in traces})==1
   assert len(traces[0].read_text().splitlines())==limit//20
   gaps=[];spans=[];orders=0;lat=[]
   for f in d.glob('*.log'):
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
        assert state==0
        if rtt:lat.append(rtt)
   print(prefix,j,'steps',limit,'seconds',round(max(spans),2),'orders',orders//8,'step p95/max',percentile(gaps,.95),round(max(gaps),2),'over200',sum(x>200 for x in gaps),'ack p50/p95',percentile(lat,.5),percentile(lat,.95),'sync 8/8')
   starts.append(max(spans));ends.append(min(spans))
  print(prefix,'conservative overlap seconds',round(first_end-ready,2))
 finally:
  for p,f in jobs:
   if p.poll() is None:
    try:os.killpg(p.pid,15)
    except ProcessLookupError:pass
run('smoke',8,200)
time.sleep(2)
run('full',40,145200)
time.sleep(1)
log=(tmp/'server.log').read_text().splitlines()
for line in log:
 if 'EXPIRY' in line or 'CONSENSUS' in line:print(line)
(out/'progress.txt').write_text('\n'.join(l for l in log if 'SAMPLE' in l or 'EXPIRY' in l))
db=json.loads((tmp/'accounts11.json').read_text())
assert len(db)==40 and all(v['History'][-1]['Steps']==145200 for v in db.values())
print('TEST19 finished 5 x 4v4 history 40/40; archived files including smoke',len(list((tmp/'replays16').glob('*.gz'))))
