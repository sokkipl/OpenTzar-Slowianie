import os,sys,time,json,subprocess as sp,ssl,socket,secrets,statistics,hashlib
from pathlib import Path
cg=Path(sys.argv[1])
cores=os.sched_getaffinity(0)-{int(sys.argv[2])}
assert len(cores)>=3,cores
players=viewers=sorted(cores)
def pin(cpus):
 return ['taskset','-c',','.join(map(str,cpus))]
print("TEST26 server CPU",sys.argv[2],"players",players,"viewers",viewers)
def ticks22():
 data={}
 for line in Path('/proc/stat').read_text().splitlines():
  if line.startswith("cpu") and line[3:4].isdigit():
   name,*values=line.split()
   v=list(map(int,values[:8]))
   data[int(name[3:])]=(sum(v),sum(v)-v[3]-v[4])
 return data
def usage22(old,new,pool):
 return round(100*sum(new[c][1]-old[c][1] for c in pool)/max(1,sum(new[c][0]-old[c][0] for c in pool)),2)
os.sched_setaffinity(0,cores)
root=Path.cwd()
tmp=root/'tmp20'
clients=root/'clients'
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
case='tv'
limit=20000  # watchdog only, server closes games on the wall clock
layout=[(n,j<3) for n in range(1,5) for j in range(4)]
count=120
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
   d=clients/f'player{i}'
   d.mkdir()
   f=d/f'{i}.log'
   q=req(i,'join',Size=n,Mode='ranked' if ranked else 'normal',Room='',Team=0,Civ=i%4+1,Session=tokens[i])
   del q['Password']
   with f.open('wb') as log:
    p=sp.Popen(pin(players)+[str(root/'server'),'-client','127.0.0.1:18762','-ca',str(tmp/'cert.pem'),'-harness'],stdin=sp.PIPE,cwd=d,stdout=log,stderr=sp.STDOUT,env=dict(os.environ,OT_NET_TEST='1',OT_LIMIT=str(limit),OT10_END='1',GOMAXPROCS='1'),start_new_session=True)
   jobs.append((p,f))
   p.stdin.write(json.dumps(q).encode());p.stdin.close()
  start=time.monotonic()
  def shows():
   return ask(dict(Action="tv21",Nick="Test80",Session=tokens[80]))
  for _ in range(34):
   for pp,ff in jobs:
    if pp.poll() is not None:
     print("CLIENT EXIT",ff.name,ff.read_text()[-1600:])
     raise RuntimeError("client left before TV admission")
   listing=shows()
   if len(listing)==16 and min(v['Steps'] for v in listing)>0:break
   time.sleep(.5)
  assert len(listing)==16, len(listing)
  assert sum(v["Ranked"] for v in listing)==12
  assert all(v["Delay"]==(300 if v["Ranked"] else 0) for v in listing)
  watched={}
  for i in range(80,120):
   v=sorted(listing,key=lambda m:(m['Size'],m['Ranked'],m['Match']))[(i-80)%16]
   d=clients/f'viewer{i}'
   d.mkdir()
   f=d/f'{i}.log'
   q=dict(Nick=f'Test{i}',Action='spectate',Match=v["Match"],Size=v["Size"],Session=tokens[i])
   watched[d]=v
   with f.open('wb') as log:
    p=sp.Popen(pin(viewers)+jobs[0][0].args[3:],stdin=sp.PIPE,cwd=d,stdout=log,stderr=sp.STDOUT,env=dict(os.environ,OT_NET_TEST='1',OT_LIMIT=str(limit),OT10_END='1',GOMAXPROCS='1',OT21_VIEW='1'),start_new_session=True)
   jobs.append((p,f))
   p.stdin.write(json.dumps(q).encode());p.stdin.close()
  for _ in range(12):
   time.sleep(1)
   if sum(v['Viewers'] for v in shows())==40:break
  else:raise RuntimeError('missing spectators')
  viewerstart=time.monotonic()
  print('TV21 subscribers',len(watched),'ranked',sum(v['Ranked'] for v in watched.values()),'simultaneous',viewerstart-start)
  samples=[]
  ready=None;first_end=None
  nextlog=0;restarted=False;barrier=None
  with (out/(prefix+'.csv')).open('w') as stream:
   print('elapsed,cpu_percent,MiB,lowest_step,highest_step,throttled_us,client_pool_busy,live_verifiers,tv_query_ms',file=stream)
   cores0=ticks22()
   probe=0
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
    pos=[last(f) for _,f in jobs[:80]]
    cores1=ticks22()
    processes=[]
    for pid in (cg/'cgroup.procs').read_text().split():
     try:processes.append((Path('/proc')/pid/'comm').read_text().strip())
     except (FileNotFoundError,ProcessLookupError):pass
    if first_end is None:assert processes.count('server')==1,processes
    busy=[usage22(cores0,cores1,players),processes.count('duel')]
    cores0=cores1
    query=''
    if dt>=probe and dt<=610 and first_end is None:
     q0=time.monotonic()
     listing=shows()
     assert sum(v['Viewers'] for v in listing)==40
     query=round((time.monotonic()-q0)*1000,2)
     probe=dt+5
    if ready and first_end is None:
     assert all(p.poll() is None for p,f in jobs)
    if dt<290:
     assert all(last(f)==0 for (_,f),v in zip(jobs[80:],watched.values()) if v["Ranked"])
    if dt>=nextlog and dt<605:
     live=shows()
     assert sum(v['Viewers'] for v in live)==40
     print("TV22 check",round(dt),sum(v["Viewers"] for v in live),min(last(f) for _,f in jobs[80:]))
    if ready and first_end is None and now-max(viewerstart,ready)>=610:
     live=shows()
     assert len(live)==16 and sum(v['Viewers'] for v in live)==40
     assert all(p.poll() is None for p,f in jobs)
     first_end=now
     assert all(last(f)>0 for _,f in jobs[80:])
     print("WINDOW26",first_end-max(viewerstart,ready),min(pos),max(pos))
     (tmp/'finish23').touch()
    prevsample=now
    if min(pos)>0 and ready is None:
     assert len(jobs)==120 and len(watched)==40
     assert len({p.pid for p,f in jobs})==120
     assert sum(len(list(d.glob("*.log"))) for d in clients.iterdir())==120
     ready=now
     print("BARRIER26 all 80 players advancing, 40 TV connections, one relay",min(pos),max(pos))
    if not ready and dt>120:raise RuntimeError('start timeout')
    if dt>2100:raise RuntimeError('slow')
    if ready and first_end is None:samples.append(cpu)
    row=[round(dt,2),round(cpu,2),round(metric('memory.current')/1048576,2),min(pos),max(pos),cur.get('throttled_usec',0),*busy,query]
    print(*row,sep=',',file=stream,flush=True)
    if dt>=nextlog:
     print(prefix,row);nextlog+=60
     audit=[]
     for pp,ff in jobs[:80]:
      with ff.open("rb") as part:
       part.seek(max(0,ff.stat().st_size-262144))
       ar=next((x.decode().split() for x in reversed(part.read().splitlines()) if x.startswith(b'ARMY23 ')),None)
      audit.append([last(ff),*(list(map(int,ar[2:])) if ar else [])])
     with (out/"active.jsonl").open("a") as summary:
      print(json.dumps([round(dt,1),audit]),file=summary)
     print("CLIENT23 positions by format",[(min(pos[a:b]),max(pos[a:b])) for a,b in [(0,8),(8,24),(24,48),(48,80)]])
    if all(p.poll()==0 for p,_ in jobs):break
  (out/"timing.txt").write_text(f"{ready-start} {first_end-start} {now-start}\n")
  print("TV21 overlap",first_end-viewerstart)
  assert first_end-max(ready,viewerstart)>=600
  print(prefix,'CPU mean p95 peak',round(statistics.mean(samples),2),percentile(samples,.95),round(max(samples),2),'MiB peak',round(metric('memory.peak')/1048576,2),'oom',stat('memory.events')['oom_kill'])
  time.sleep(2)
  db=json.loads((tmp/'accounts11.json').read_text())
  groups={}
  for i in range(count):
   u=db[f'test{i}']
   assert len(u['History'])==1 and u['History'][0]['Steps']>0
   h=u['History'][0]
   assert h['Ranked']==flat[i][2] and u['Score']['W']+u['Score']['L']==int(h['Ranked'])
   groups.setdefault(h['Match'],[]).append(clients/f'player{i}')
  assert len(groups)==len(layout)
  for d,v in watched.items():
   f=next(d.glob('*.log'))
   assert "SERVER RETURN" in f.read_text()
   assert "FIELD23 256 " in f.read_text()
   reference=next(groups[v['Match']][0].glob('trace*.txt'))
   assert next(d.glob('trace*.txt')).read_bytes()==reference.read_bytes(),d
   assert last(f)==len(reference.read_text().splitlines())*20
  assert all(not db[f"test{i}"].get("History") for i in range(80,120))
  print("TV21 verified all 40 spectator traces, no spectator results")
  starts=[];ends=[]
  results=[]
  for j,dirs in enumerate(groups.values()):
   limit=db['test'+dirs[0].name[6:]]['History'][0]['Steps']
   assert limit%20==0
   field=[];alive=[];hits=[]
   traces=[f for d in dirs for f in d.glob('trace*.txt')]
   assert len(traces)==len(dirs) and len({hashlib.sha256(f.read_bytes()).digest() for f in traces})==1
   assert len(traces[0].read_text().splitlines())==limit//20
   gaps=[];spans=[];orders=0;lat=[];phases=[[],[]];work=[]
   for f in (f for d in dirs for f in d.glob('*.log')):
    lines=f.read_text().splitlines()
    assert any('SERVER RETURN' in l for l in lines)
    field.append(next(list(map(int,l.split()[1:])) for l in lines if l.startswith('FIELD23 ')))
    assert field[-1][0]==256 and field[-1][3]==64*len(dirs) and field[-1]==field[0]
    if not alive:
     alive=[int(l.split()[2]) for l in lines if l.startswith('ARMY23 ')]
     hits=[int(l.split()[3]) for l in lines if l.startswith('ARMY23 ')]
     strikes=max(int(l.split()[4]) for l in lines if l.startswith('ARMY23 '))
    ts=[int(l.split()[-1])/1000 for l in lines if l.startswith('CLOCK ')]
    assert len(ts)==limit
    spans.append(ts[-1]/1000)
    gaps.extend(b-a for a,b in zip(ts,ts[1:]))
    orders+=sum(l.startswith('ORDER ') for l in lines)
    work.extend(int(l.split()[2]) for l in lines if l.startswith('WORK22 '))
    if not lat:
     for line in lines:
      if line.startswith('NET '):
       for rtt,lead,state,seq in json.loads(line.split(' ',2)[2]):
        assert state==0 or case=='long' and state==1
        if rtt:
         lat.append(rtt)
         phases[int(int(line.split()[1])>=limit//2)].append(rtt)
   print(prefix,j,'steps',limit,'seconds',round(max(spans),2),'orders',orders//len(dirs),'step p95/max',percentile(gaps,.95),round(max(gaps),2),'over200',sum(x>200 for x in gaps),'ack p50/p95',percentile(lat,.5),percentile(lat,.95),'sync',len(dirs))
   row=dict(size=len(dirs)//2,ranked=layout[j][1],p95_first=percentile(phases[0],.95),p95_second=percentile(phases[1],.95),p95_ack=percentile(lat,.95),p95_step=percentile(gaps,.95),max_step=round(max(gaps),2),frame_us_p95_windows=percentile(work,.95),seconds=round(max(spans),2))
   row.update(steps=limit,hz=round(limit/max(spans),3),side=field[0][0],water=field[0][1],trees=field[0][2],initial=field[0][3],min_army=min(alive),end_army=alive[-1],damaged=max(hits),strikes=strikes)
   results.append(row)
   print('MATCH26',json.dumps(row))
   starts.append(max(spans));ends.append(min(spans))
  assert sum(x['initial'] for x in results)==5120
  assert sorted((x['size'],x['ranked']) for x in results)==sorted(layout)
  assert all(x['seconds']>=600 and x['steps']>0 for x in results)
  print('COUNTS26',sum(x['initial'] for x in results),sum(x['strikes'] for x in results),sum(x['steps'] for x in results))
  (out/'matches.json').write_text(json.dumps(results))
  print(prefix,'conservative overlap seconds',round(first_end-ready,2))
 finally:
  for p,f in jobs:
   if p.poll() is None:
    try:os.killpg(p.pid,15)
    except ProcessLookupError:pass
run(case,80,limit)
log=(tmp/'server.log').read_text().splitlines()
for line in log:
 if any(word in line for word in ('EXPIRY','CONSENSUS','REVIEW20','REVIEW22','PENDING25','FINAL25','accepted=','RESUME','RESTART')):print(line)
(out/'progress.txt').write_text('\n'.join(l for l in log if 'SAMPLE' in l or 'EXPIRY' in l))
times=[int(l.split('finish_ms=')[1]) for l in log if 'REVIEW22 live=' in l]
print('live reviews',len(times),'durations ms',sorted(times))
(out/'reviews.json').write_text(json.dumps(times))
assert sum('CONSENSUS' in l and 'saved=true' in l for l in log)==16
assert sum('FINAL25' in l for l in log)==16
assert not any('AI slot=' in l or 'FORFEIT' in l or 'RESUME ' in l or 'CONFLICT' in l for l in log)
assert stat('memory.events')['oom_kill']==0
assert sum('accepted=true' in l for l in log)==12
assert not any('EXPIRY' in l or 'DESYNC' in l for l in log)
if case=='long':assert all(any(word in l for l in log) for word in ('RESUME','RESTART'))
files=list((tmp/'replays16').glob('*.gz'))
print('archived',len(files),'gzip bytes',sum(f.stat().st_size for f in files),'DB bytes',(tmp/'accounts11.json').stat().st_size)
assert len(files)==len(layout)

records=[dict(pair.split('=') for pair in line.split('TV21 ')[1].split()) for line in log if 'TV21 ranked=' in line]
assert len(records)==40,len(records)
for ranked in ('true','false'):
 subset=[r for r in records if r['ranked']==ranked]
 assert len(subset)==(30 if ranked=='true' else 10)
 assert min(int(r['live_frames']) for r in subset)>0
 age=min(int(r['min_ms']) for r in subset)
 print("TV21 ranked",ranked,"viewers",len(subset),"minimum age ms",age,"min live frames",min(int(r['live_frames']) for r in subset))
 if ranked=='true':assert age>=300000
(out/'delays.json').write_text(json.dumps(records))
battles=json.loads((out/'matches.json').read_text())
print('BATTLE23 blows per match',[r['strikes'] for r in battles])
assert all(r['strikes']>0 and (r['damaged']>0 or r['min_army']<r['initial']) for r in battles)

