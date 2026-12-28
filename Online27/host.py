"""One authoritative TEST26 relay, ten remote workers, common monotonic clock."""
from pathlib import Path
import socket, time, json, statistics, os, sys
from collections import defaultdict

# Reuse TEST26 registration, login, cgroup and post-match audit unchanged.
baseline=Path('Online26/load.py').read_text()
init=baseline.split('def run(prefix,count,limit):')[0]
init=init.replace('print("TEST26 server CPU",sys.argv[2],"players",players,"viewers",viewers)','print("TEST27 server CPU",sys.argv[2],"control CPUs",sorted(cores))')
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
def sample(drain):
    workers=sorted(conns)
    for n in workers:conns[n].sendall(b'drain\n' if drain else b'sample\n')
    reports={}
    for n in workers:
        line=streams[n].readline()
        assert line,('lost worker',n)
        row=json.loads(line)
        if 'results' in row:
            assert drain
            assert set(row['results'])=={q['Nick'][4:] for q in roster[n]}
            results.update({int(i):r for i,r in row['results'].items()})
            conns.pop(n).sendall(b'ack\n')
        else:
            if not drain:assert row['alive']==len(roster[n])
            reports[n]=row
    return reports

for _ in range(60):
    data=sample(False)
    if min(data[n]['low'] for n in range(1,9))>0:break
    time.sleep(.5)
else:raise RuntimeError('players not advancing')
print('BARRIER27 80 active players + 40 subscribed spectators on 10 workers')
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
        samples.append(cpu)
        for n,r in data.items():cpu_by_node[n].append(r['cpu'])
        names=[]
        for pid in (cg/'cgroup.procs').read_text().split():
            try:names.append((Path('/proc')/pid/'comm').read_text().strip())
            except (FileNotFoundError,ProcessLookupError):pass
        assert names.count('server')==1
        query=None
        if dt>=probe or dt>=610:
            t=time.monotonic()
            live=shows()
            query=round((time.monotonic()-t)*1000,2)
            assert len(live)==16 and sum(v['Viewers'] for v in live)==40
            probe=dt+6
        row=dict(seconds=round(dt,2),cpu=cpu,MiB=round(metric('memory.current')/1048576,2),
                 throttled_us=cur.get('throttled_usec',0),verifiers=names.count('duel'),query_ms=query,workers=data)
        print(json.dumps(row),file=stream,flush=True)
        if dt>=nextlog:
            print('SAMPLE27',round(dt),cpu,row['MiB'],row['verifiers'],[data[n]['low'] for n in sorted(data)])
            nextlog+=60
        if dt>=610:
            assert min(r['low'] for r in data.values())>0
            print('WINDOW27',dt)
            (tmp/'finish23').touch()
            break
while conns:
    assert time.monotonic()-start<1800
    time.sleep(2)
    sample(True)
print('CPU27 mean p95 max',round(statistics.mean(samples),2),percentile(samples,.95),max(samples),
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
    group=[results[i] for i in ids]
    ref=group[0]
    assert all(all(r[k]==ref[k] for k in ('steps','digest','field')) for r in group)
    side,water,trees,initial,*_=ref['field']
    assert side==256 and initial==64*len(group)
    seconds=max(r['seconds'] for r in group)
    assert seconds>=600
    row=dict(size=size,ranked=ranked,node=node,seconds=round(seconds,2),hz=round(ref['steps']/seconds,3),
             side=side,water=water,trees=trees,initial=initial)
    row.update({k:ref[k] for k in ('steps','p50_ack','p95_ack','min_army','strikes','damaged')})
    row.update({k:max(r[k] for r in group) for k in ('max_step','p95_step','work_us','stalls')})
    print('MATCH27',json.dumps(row))
    rows.append(row)
assert sum(x['initial'] for x in rows)==5120
assert sorted((x['size'],x['ranked']) for x in rows)==sorted(layout)
(out/'matches.json').write_text(json.dumps(rows))
exec(baseline.split('run(case,80,limit)\n',1)[1])
print('PASS27',dt,'seconds',len(results),'native clients',len(groups),'battles')
