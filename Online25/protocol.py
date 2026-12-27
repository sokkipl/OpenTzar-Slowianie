"""One real TLS relay with prerecorded engine inputs and live match verification."""
import asyncio as aio
from pathlib import Path
# Same synthetic accounts, login burst, affinity and cgroup metrics as TEST23.
exec(Path("Online23/load.py").read_text().split("def run(prefix,count,limit):")[0].replace("cores=os.sched_getaffinity(0)-{int(sys.argv[2])}", "cores=set(sorted(os.sched_getaffinity(0))[2:])").replace("assert len(cores)>=3","assert len(cores)>=2"))
cpus=len(sys.argv[2].split(','))
assert cores.isdisjoint(map(int,sys.argv[2].split(',')))
assert int((cg/'cpu.max').read_text().split()[0])==cpus*int((cg/'cpu.max').read_text().split()[1])
tokens=login()
N=12200
clock=time.monotonic
def tape(n):
    checks,orders,frames={},{},{}
    for line in Path(f'tape{n}.txt').read_text().splitlines():
        name,t,rest=line.split(' ',2)
        if name=='CHECK24':checks[int(t)]=rest
        if name=='SEND24':
            slot,batch=rest.split(' ',1)
            orders[int(t),int(slot)]=json.loads(batch)
            frames[int(t)+8]=[[int(slot),r] for r in orders[int(t),int(slot)]]
        if name=='END24':
            verdict=dict(Pending25=True,Tick=N,Winner=int(t),Hash=rest.split()[0])
    assert len(checks)==N//20 and len(orders)==len(frames)>0
    return checks,orders,frames,verdict
tapes={n:tape(n) for n in range(1,5)}
def encode(v):return json.dumps(v,separators=(',',':')).encode()+b'\n'
async def connect(i,action,**kw):
    reader,writer=await aio.open_connection(*addr,ssl=ctx,server_hostname=addr[0],
        limit=1200000,local_addr=(f'127.0.0.{i+2}',0))
    writer.write(encode(dict(Action=action,Nick=f'Test{i}',Session=tokens[i],**kw)))
    await writer.drain()
    return reader,writer
async def header(reader):
    while True:
        row=json.loads(await reader.readline())
        if row[0] not in [-20,-21]:return row
gate=aio.Event()
ready=set()
pos=[0]*80
first=[0]*80
last=[0]*80
accepted=[]
streams={}
metrics=[]
async def player(i,n,ranked):
    r,w=await connect(i,'join',Size=n,Mode='ranked' if ranked else 'normal',Civ=i%4+1)
    h=await header(r)
    assert h[:2]==[24000+n,n*2],(i,h[:2])
    slot=h[2]
    checks,orders,frames,vote=tapes[n]
    ready.add(i)
    await gate.wait()
    digest=hashlib.sha256()
    gaps=[];acks=[]
    for t in range(N):
        w.write(encode(dict(Tick=t,Hash=checks.get(t,''),Orders=orders.get((t,slot),[]))))
        await w.drain()
        line=await r.readline()
        now=clock()
        if t==0:first[i]=now
        else:gaps.append(round(1000*(now-last[i]),3))
        last[i]=now
        tick,batch,status=json.loads(line)
        assert tick==t and batch==frames.get(t,[]),(i,tick,t)
        assert status[slot-1][2]==0
        if t>0:acks.append(status[slot-1][0])
        digest.update(line)
        pos[i]=t+1
    w.write(encode(vote))
    await w.drain()
    reply=json.loads(await r.readline())
    assert reply==[-4] or (ranked and reply==[-25]),(i,reply)
    accepted.append(clock()-last[i])
    streams[f'test{i}']=digest.digest()
    metrics.append(dict(pending=reply==[-25],id=i,size=n,ranked=ranked,hz=round((N-1)/(last[i]-first[i]),4),
                    ack95=percentile(acks,.95),gap95=percentile(gaps,.95),max_gap=max(gaps),
                    finish=round(accepted[-1],3)))
    w.close()
watched=[]
async def viewer(i,v):
    r,w=await connect(i,'spectate',Match=v['Match'],Size=v['Size'])
    h=await header(r)
    assert h[3]=='watch' and h[0]==24000+v['Size']
    digest=hashlib.sha256()
    for _ in range(N):
        line=await r.readline()
        assert line
        digest.update(line)
    assert json.loads(await r.readline())==[-9]
    watched.append((v['Players'],digest.digest()))
    w.close()
async def listing():
    return await aio.to_thread(ask,dict(Action='tv21',Nick='Test80',Session=tokens[80]))
async def main():
    async with aio.TaskGroup() as group:
        flat=[(n,r) for n,r in layout for _ in range(2*n)]
        for i,(n,r) in enumerate(flat):group.create_task(player(i,n,r))
        async with aio.timeout(55):
            while len(ready)<80:await aio.sleep(.1)
            live=sorted(await listing(),key=lambda v:(v['Size'],v['Ranked'],v['Match']))
            assert len(live)==16 and sum(v['Ranked'] for v in live)==12
            for i in range(40):group.create_task(viewer(i+80,live[i%16]))
            while sum(v['Viewers'] for v in await listing())<40:await aio.sleep(.4)
        print('READY24 80 players 40 viewers')
        prev=stat('cpu.stat')
        start=before=clock()
        gate.set()
        samples=[];nextlog=0
        with (out/'server.csv').open('w') as f:
            print('seconds,cpu,MiB,min,max,throttled_us',file=f)
            while min(pos)<N:
                await aio.sleep(2)
                cur=stat('cpu.stat')
                now=clock();dt=now-start
                cpu=round((cur['usage_usec']-prev['usage_usec'])/(now-before)/10000,2)
                before=now;prev=cur
                row=[round(dt,2),cpu,round(metric('memory.current')/1048576,2),min(pos),max(pos),cur.get('throttled_usec',0)]
                print(*row,sep=',',file=f,flush=True)
                if max(pos)<N:samples.append(cpu)
                if dt>=nextlog:
                    if max(pos)<N-100:
                        live=await listing()
                        assert len(live)==16 and sum(v['Viewers'] for v in live)==40
                    print('PROGRESS24',row);nextlog+=60
        print('OVERLAP24',min(last)-max(first),'CPU24',round(statistics.mean(samples),2),percentile(samples,.95),max(samples))
        assert min(last)-max(first)>=600
    for ids,digest in watched:assert all(streams[i.lower()]==digest for i in ids)
    assert len(watched)==40 and len(streams)==80
    print('MATCH24 all 40 TV streams equal their players')
    print('MEMORY24 MiB',round(metric('memory.peak')/1048576,2),'OOM',stat('memory.events')['oom_kill'])
    print('RETURN25',cpus,sum(r['pending'] for r in metrics),max(accepted))
    (out/'sessions.json').write_text(json.dumps(metrics))
    for n in range(1,5):
        rows=[r for r in metrics if r['size']==n]
        print('FORMAT24',n,{k:(min(r[k] for r in rows),max(r[k] for r in rows)) for k in ('hz','ack95','gap95','max_gap','finish')})
aio.run(main())
time.sleep(2)
db=json.loads((tmp/'accounts11.json').read_text())
for i in range(120):
    u=db[f'test{i}']
    if i>=80:assert not u.get('History')
    else:
        assert len(u['History'])==1 and u['History'][0]['Steps']==N
        assert u['Score']['W']+u['Score']['L']==int(u['History'][0]['Ranked'])
log=(tmp/'server.log').read_text().splitlines()
for line in log:
    if any(w in line for w in ('REVIEW','accepted=','CONSENSUS','FINAL25','PENDING25')):print(line)
assert sum('FINAL25' in l for l in log)==16
assert sum('accepted=true' in l for l in log)==12
assert sum('saved=true' in l and 'CONSENSUS' in l for l in log)==16
assert len(list((tmp/'replays16').glob('*.gz')))==16
assert not any(w in l for l in log for w in ('DESYNC','EXPIRY','CONFLICT','LATE24'))
records=[dict(pair.split('=') for pair in line.split('TV21 ')[1].split()) for line in log if 'TV21 ranked=' in line]
assert len(records)==40 and min(int(r['live_frames']) for r in records)>0
delays=[int(r['min_ms']) for r in records if r['ranked']=='true']
print('DELAY24',len(delays),min(delays))
assert len(delays)==30 and min(delays)>=300000
(out/'delays.json').write_text(json.dumps(records))
