"""One authoritative TEST26 relay, ten remote workers, common monotonic clock."""
from pathlib import Path
import socket, time, json, statistics, os, sys
from collections import defaultdict

# Reuse TEST26 registration, login, cgroup and post-match audit unchanged.
baseline=Path('Online26/load.py').read_text()
init=baseline.split('def run(prefix,count,limit):')[0]
init=init.replace('print("TEST26 server CPU",sys.argv[2],"players",players,"viewers",viewers)','print("TEST28 server CPU",sys.argv[2],"control CPUs",sorted(cores))')
exec(init)
tokens=login()
def shows():
    return ask(dict(Action="tv21",Nick="Test80",Session=tokens[80])) or []
conns={}
streams={}
with socket.create_server(('127.0.0.1',19000),backlog=32) as listener:
    listener.settimeout(180)
    while len(conns)<10:
        s,_=listener.accept()
        s.settimeout(60)
        f=s.makefile('rb')
        n=int.from_bytes(f.read(1),'big')
        assert 1<=n<=10 and n not in conns and f.readline()==b'READY\n'
        s.sendall(b'HOST\n')
        conns[n]=s
        streams[n]=f
        print('Ready',n)
# The preflight relay is only for discovery. Do not send battle traffic
# through a shared test relay when direct connectivity has failed.
def direct_ready():
    info={}
    for l in Path('bridge.log').read_text().splitlines():
        if l.startswith('PATH28 '):
            fields=dict(part.split('=') for part in l.split()[1:])
            info[int(fields['worker'])]=fields['relay']
    return len(info)==10 and set(info.values())=={'false'}
for _ in range(25):
    if direct_ready():break
    time.sleep(1)
else:raise RuntimeError('No direct paths to all ten workers')
print('DIRECT28 all 10 paths direct before admission')
cert=(tmp/'cert.pem').read_text()
roster=defaultdict(list)
flat=[]
for j,(size,ranked) in enumerate(layout):
    node=1+j%4+(4 if size==4 else 0)
    for k in range(2*size):
        i=len(flat)
        flat.append((size,ranked,node))
        roster[node].append(dict(Nick=f'Test{i}',Action='join',Size=size,Mode='ranked' if ranked else 'normal',
                                 Room='',Team=0,Civ=i%4+1,Session=tokens[i]))
# Keep the normal games in the same admission wave but exchange a single
# seat between workers 4 and 8. The impaired player shares no tunnel with
# the seven unaffected participants of that 4v4.
roster[4][-1],roster[8][0]=roster[8][0],roster[4][-1]
assert roster[4][-1]['Nick']=='Test72' and roster[8][0]['Nick']=='Test47'
def launch(n):
    conns[n].sendall(json.dumps(dict(cert=cert,requests=roster[n])).encode()+b'\n')
# Admit each cohort separately so a ranked queue cannot mix workers.
for j in range(4):
    launch(1+j)
    launch(5+j)
    for _ in range(80):
        live=shows()
        if len(live)==4*(j+1) and min(v['Steps'] for v in live)>0:break
        time.sleep(.5)
    else:raise RuntimeError(('admission',j,len(live)))
    print('Games online',len(live))
assert sorted((v['Size'],v['Ranked']) for v in live)==sorted(layout)
assert all(v['Delay']==(300 if v['Ranked'] else 0) for v in live)
watched={}
for i in range(80,120):
    v=sorted(live,key=lambda m:(m['Size'],m['Ranked'],m['Match']))[(i-80)%16]
    watched[i]=v['Match']
    roster[9+(i-80)//20].append(dict(Nick=f'Test{i}',Action='spectate',Match=v['Match'],Size=v['Size'],Session=tokens[i]))
launch(9)
launch(10)
for _ in range(60):
    live=shows()
    if sum(v['Viewers'] for v in live)==40:break
    time.sleep(.5)
else:raise RuntimeError('missing viewers')
assert len(live)==16
assert sum(v['Viewers'] for v in live if v['Ranked'])==30
print('Admitted',list(map(len,[roster[n] for n in range(1,11)])))
results={}
from concurrent.futures import ThreadPoolExecutor
pool28=ThreadPoolExecutor(10)
rtts=defaultdict(list)
def exchange(n,command):
    t=time.monotonic()
    conns[n].sendall(command)
    return streams[n].readline(),round(1000*(time.monotonic()-t),2)
def sample(drain,cmd=b'sample\n'):
    workers=sorted(conns)
    pending={n:pool28.submit(exchange,n,b'drain\n' if drain else cmd) for n in workers}
    reports={}
    for n in workers:
        line,ms=pending[n].result()
        assert line,('lost worker',n)
        row=json.loads(line)
        if 'results' in row:
            assert drain
            assert set(row['results'])=={q['Nick'][4:] for q in roster[n]}
            results.update({int(i):r for i,r in row['results'].items()})
            conns.pop(n).sendall(b'ack\n')
        else:
            if not drain:assert row['alive']==len(roster[n])
            row['probe_ms']=ms
            if not drain:rtts[n].append(ms)
            reports[n]=row
    return reports

for _ in range(60):
    data=sample(False)
    if min(data[n]['low'] for n in range(1,9))>0:break
    time.sleep(.5)
else:raise RuntimeError('players not advancing')
print('BARRIER29 80 active players + 40 subscribed spectators on 10 workers')
sample(False,b'start\n')
window=restored=None
samples=[]
cpu_by_node=defaultdict(list)
prev=stat('cpu.stat')
start=prevtime=time.monotonic()
nextlog=0
probe=0
with (out/'measurements.jsonl').open('w') as stream:
    while True:
        time.sleep(2)
        data=sample(False)
        now=time.monotonic()
        dt=now-start
        cur=stat('cpu.stat')
        cpu=round((cur['usage_usec']-prev['usage_usec'])/(now-prevtime)/10000,2)
        prev,prevtime=cur,now
        if window is None:samples.append(cpu)
        for n,r in data.items():cpu_by_node[n].append(r['cpu'])
        names=[]
        for pid in (cg/'cgroup.procs').read_text().split():
            try:names.append((Path('/proc')/pid/'comm').read_text().strip())
            except (FileNotFoundError,ProcessLookupError):pass
        assert names.count('server')==1
        query=None
        if dt>=probe or (dt>=610 and window is None):
            t=time.monotonic()
            live=shows()
            query=round((time.monotonic()-t)*1000,2)
            assert len(live)==16 and sum(v['Viewers'] for v in live)==40
            probe=dt+6
        row=dict(seconds=round(dt,2),cpu=cpu,MiB=round(metric('memory.current')/1048576,2),
                 throttled_us=cur.get('throttled_usec',0),verifiers=names.count('duel'),query_ms=query,workers=data)
        print(json.dumps(row),file=stream,flush=True)
        if dt>=nextlog:
            print('SAMPLE29',round(dt),cpu,row['MiB'],row['verifiers'],[data[n]['low'] for n in sorted(data)])
            nextlog+=60
        if dt>=610 and window is None:
            assert min(r['low'] for r in data.values())>0
            print('WINDOW29',dt)
            window=dt
            sample(False,b'fault\n')
            print('INJECT29',dt,'cuts 2/8/15/35s, loss 3/7%, delay 1350ms')
        elif window is not None and dt-window>=75 and restored is None:
            sample(False,b'restore\n')
            restored=dt
            print('RESTORE29',dt)
        elif restored is not None and dt-restored>=32:
            assert sum(v['Viewers'] for v in shows())==40
            (tmp/'finish23').touch()
            break
while conns:
    assert time.monotonic()-start<1800
    time.sleep(2)
    sample(True)
pool28.shutdown()
for n in sorted(rtts):
    v=rtts[n]
    print('PROBE29',n,'p50 p95 max',percentile(v,.5),percentile(v,.95),max(v))
print('CPU29 mean p95 max',round(statistics.mean(samples),2),percentile(samples,.95),max(samples),
      'peak MiB',round(metric('memory.peak')/1048576,2),'worker averages',[round(statistics.mean(cpu_by_node[n]),2) for n in sorted(cpu_by_node)])
assert len(results)==120
(out/'clients.json').write_text(json.dumps(results))
for _ in range(120):
    if (tmp/'server.log').read_text().count('FINAL25')==16:break
    time.sleep(1)
time.sleep(2)
db=json.loads((tmp/'accounts11.json').read_text())
groups=defaultdict(list)
for i,(size,ranked,node) in enumerate(flat):
    u=db[f'test{i}']
    assert len(u['History'])==1
    h=u['History'][0]
    assert h['Steps']==results[i]['steps'] and h['Ranked']==ranked
    assert u['Score']['W']+u['Score']['L']==int(ranked)
    assert u.get('Leaves',0)==0 and u.get('BanUntil',0)==0
    assert u['Score']['Elo']==1000+16*(u['Score']['W']-u['Score']['L'])
    groups[h['Match']].append(i)
assert len(groups)==len(layout)
for i,m in watched.items():
    assert not db[f'test{i}'].get('History')
    ref=results[groups[m][0]]
    assert all(results[i][k]==ref[k] for k in ('steps','digest','field')),i
print('Verified all 40 spectator traces, no spectator results')
rows=[]
for ids in groups.values():
    size,ranked,node=flat[ids[0]]
    assert len(ids)==2*size and all(flat[i]==flat[ids[0]] for i in ids)
    assert sum(db[f'test{i}']['Score']['Elo'] for i in ids)==1000*len(ids)
    group=[results[i] for i in ids]
    ref=group[0]
    assert all(all(r[k]==ref[k] for k in ('steps','digest','field')) for r in group)
    side,water,trees,initial,*_=ref['field']
    assert side==256 and initial==64*len(group)
    seconds=max(r['seconds'] for r in group)
    assert seconds>=600
    row=dict(size=size,ranked=ranked,node=node,seconds=round(seconds,2),hz=round(ref['steps']/seconds,3),
             side=side,water=water,trees=trees,initial=initial)
    row.update(workers=sorted(set(r['worker'] for r in group)),baseline_hz=min(r['baseline_hz'] for r in group))
    row.update({k:ref[k] for k in ('steps','p50_ack','p95_ack','min_army','strikes','damaged')})
    row.update({k:max(r[k] for r in group) for k in ('max_step','p95_step','work_us','stalls')})
    print('MATCH29',json.dumps(row))
    rows.append(row)
assert sum(x['initial'] for x in rows)==5120
assert sorted((x['size'],x['ranked']) for x in rows)==sorted(layout)
(out/'matches.json').write_text(json.dumps(rows))
affected={0:2,12:8,36:15,64:35}
for i,delay in affected.items():
    r=results[i]
    group=next(ids for ids in groups.values() if i in ids)
    print('RECOVERY29',i,delay,r['reopened'],r['offline'],r['max_pause_ms'],r['own_ack'],
          'peers Hz',min(results[k]['fault_hz'] for k in group if k!=i))
    assert r['reopened']>=delay and r['offline']>0 and r['max_gap'][2]<20
assert {i for i in range(80) if results[i]['offline']}==set(affected)
for node in (5,6):
    batch=[r for r in results.values() if r.get('worker')==node]
    assert len(batch)==8 and batch[0]['dropped']>0
    print('DROPS29',node,batch[0]['dropped'],'min Hz',min(r['fault_hz'] for r in batch),
          'max p95 ACK',max(r['lost_ack'] for r in batch),'max gap ms',max(r['max_pause_ms'] for r in batch))
for i in range(72,80):
    r=results[i]
    print('IMPACT29 player',i,'worker',r['worker'],'p95 ACK before/during/after',r['own_ack'],
          'gap',r['max_gap'],'Hz',r['baseline_hz'],r['fault_hz'],'fault step p95',r['fault_step'])
for i in range(80):
    if results[i]['worker']==4:
        print('NODE4 player',i,results[i]['own_ack'],results[i]['work_us'],results[i]['stalls'])
log28=(tmp/'server.log').read_text().splitlines()
for line in log28:
    if 'PACE28' in line:print(line)
assert window>=600 and results[72]['delayed']>0 and results[72]['own_ack'][1]>=1200
assert results[72]['max_gap'][1]>20
assert all(results[i]['worker']==8 for i in range(73,80))
assert sum('RESUME slot=' in line for line in log28)==4
assert not any('RESTART slot=' in line for line in log28)
baseline=baseline.replace("or 'RESUME ' in l or", "or")
exec(baseline.split('run(case,80,limit)\n',1)[1])
print('PASS29',window,'baseline seconds, total',dt,'seconds',len(results),'native clients',len(groups),'battles')

