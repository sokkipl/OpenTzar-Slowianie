"""One independent native client process and trace per seat, no shared simulation."""
import hashlib, json, os, socket, statistics, subprocess as sp, time
from pathlib import Path
root=Path.cwd()
node=int(os.environ['NODE'])
import delay,outage,netem
interruptions={0:2,12:8,36:15,64:35}
links={}
loss={5:3,6:7}.get(node)
dropped=0
jobs={}
cuts={}
def mark(name):
    cuts[name]={i:last(f) for i,(_,f) in jobs.items()}
    if node==4:
        print('MARK28',name,cuts[name].get(72),delay.delayed)


def busy():
    v=list(map(int,Path('/proc/stat').read_text().splitlines()[0].split()[1:9]))
    return sum(v),sum(v)-v[3]-v[4]

def last(f):
    with f.open('rb') as b:
        b.seek(max(0,f.stat().st_size-65536))
        return next((int(l.split()[1]) for l in reversed(b.read().splitlines()) if l.startswith(b'CLOCK ')),0)

def pct(v,p=.95):
    return round(sorted(v)[int((len(v)-1)*p)],2)

def launch(config):
    cert=root/'server28.pem'
    cert.write_text(config['cert'])
    for q in config['requests']:
        i=int(q['Nick'][4:])
        d=root/'clients'/str(i)
        d.mkdir(parents=True)
        f=d/'battle.log'
        env=dict(os.environ,OT_NET_TEST='1',OT_LIMIT='20000',OT10_END='1',GOMAXPROCS='1')
        if i>=80:env['OT21_VIEW']='1'
        address=delay.endpoint() if i==72 else '127.0.0.1:18762'
        if i in interruptions:
            links[i]=outage.Link(i,interruptions[i])
            address=links[i].address
        with f.open('wb') as log:
            p=sp.Popen([root/'server','-client',address,'-ca',cert,'-harness'],stdin=sp.PIPE,cwd=d,stdout=log,stderr=sp.STDOUT,env=env,start_new_session=True)
        jobs[i]=(p,f)
        p.stdin.write(json.dumps(q).encode())
        p.stdin.close()
    print('node',node,'native processes',len(jobs),'cores',len(os.sched_getaffinity(0)))

def summarize(i,f):
    logs=f.read_text().splitlines()
    assert any('SERVER RETURN' in l for l in logs),i
    field=next(list(map(int,l.split()[1:])) for l in logs if l.startswith('FIELD23 '))
    assert field[0]==256
    traces=list(f.parent.glob('trace*.txt'))
    assert len(traces)==1
    trace=traces[0].read_bytes()
    ts=[int(l.split()[-1])/1000 for l in logs if l.startswith('CLOCK ')]
    assert last(f)==len(trace.splitlines())*20==len(ts)>0
    data=dict(field=field,steps=len(ts),digest=hashlib.sha256(trace).hexdigest())
    if i>=80:return data
    army=[list(map(int,l.split()[2:])) for l in logs if l.startswith('ARMY23 ')]
    work=[int(l.split()[2]) for l in logs if l.startswith('WORK22 ')]
    gaps=[b-a for a,b in zip(ts,ts[1:])]
    slot=next(int(l.split()[1]) for l in logs if l.startswith('SLOT28 '))-1
    assert 0<=slot<len(json.loads(next(l.split(' ',2)[2] for l in logs if l.startswith('NET '))))
    lo=cuts['start'][i]
    hi=cuts['fault'][i]
    stop=cuts['restore'][i]
    assert 0<lo<hi<stop<len(ts)
    ack=[];offline=0
    own=[[],[],[]]
    debt=[[],[],[]]
    for l in logs:
        if l.startswith('NET '):
            tick=int(l.split()[1])
            status=json.loads(l.split(' ',2)[2])
            for rtt,lead,state,seq in status:
                assert state in (0,1),(i,state)
                if state:assert hi-100<=tick<=stop+120,(i,tick,state)
                if lo<=tick<hi and rtt:ack.append(rtt)
            rtt,_,_,seq=status[slot]
            offline+=int(status[slot][2]==1)
            phase=0 if lo<=tick<hi else 1 if hi+60<=tick<stop else 2 if tick>=stop+80 else None
            if phase is not None and rtt:
                own[phase].append(rtt)
                debt[phase].append(tick-seq)
    def rate(a,b):return round(1000*(b-a)/(ts[b-1]-ts[a-1]),3)
    data.update(slot=slot+1,worker=node,baseline_hz=rate(lo,hi),fault_hz=rate(hi,stop),
                own_ack=[pct(v) for v in own],max_gap=[max(v) for v in debt],
                fault_step=pct(gaps[hi-1:stop-1]),delayed=delay.delayed if i==72 else 0)
    data.update(offline=offline,dropped=dropped,reopened=links[i].recovered if i in links else 0,
                max_pause_ms=round(max(gaps[hi-1:stop-1]),1),lost_ack=pct(own[1]))
    gaps=gaps[lo-1:hi-1]
    data.update(seconds=ts[-1]/1000,p95_ack=pct(ack),p50_ack=pct(ack,.5),p95_step=pct(gaps),max_step=round(max(gaps),2),
                stalls=sum(x>200 for x in gaps),work_us=pct(work),min_army=min(a[0] for a in army),
                damaged=max(a[1] for a in army),strikes=max(a[2] for a in army))
    return data

def work():
    global dropped
    for _ in range(120):
        if Path('connected').exists():break
        time.sleep(1)
    for _ in range(180):
        try:
            s=socket.create_connection(('127.0.0.1',19000),10)
            s.settimeout(210)
            r=s.makefile('rb')
            s.sendall(b'READY\n')
            if r.readline()==b'HOST\n':break
        except OSError:pass
        time.sleep(2)
    else:raise RuntimeError('No host')
    launch(json.loads(r.readline()))
    a,b=busy()
    nextlog=start=time.monotonic()
    while True:
        command=r.readline()
        assert command in (b'sample\n',b'start\n',b'fault\n',b'restore\n',b'drain\n'),command
        if command in (b'start\n',b'fault\n',b'restore\n'):
            mark(command.decode().strip())
            if command==b'fault\n':delay.slow.set()
            if command.startswith(b'fault'):
                for link in links.values():link.cut()
                if loss:sp.run(['sudo','bash','Online29/loss.sh',str(loss)],check=True)
            if command.startswith(b'restore') and loss:
                stats=sp.check_output(['sudo','bash','Online29/loss.sh','stop'],text=True)
                print('LOSS29',loss,stats)
                sent,dropped=netem.loss_stats(stats)
                print('NETEM29 sent/dropped',sent,dropped)
                assert dropped>0
            if command==b'restore\n':delay.slow.clear()
        for i,(p,f) in jobs.items():
            code=p.poll()
            if code is not None and (code!=0 or command!=b'drain\n'):
                print('Unexpected exit',i,code,f.read_text()[-700:])
                raise RuntimeError(i)
        if command==b'drain\n' and all(p.poll()==0 for p,_ in jobs.values()):
            results={i:summarize(i,f) for i,(_,f) in jobs.items()}
            s.sendall(json.dumps(dict(results=results)).encode()+b'\n')
            assert r.readline()==b'ack\n'
            print('VERIFIED',len(results))
            return
        c,d=busy()
        pos=[last(f) for _,f in jobs.values()]
        report=dict(cpu=round(100*(d-b)/max(1,c-a),2),low=min(pos),high=max(pos),alive=sum(p.poll() is None for p,f in jobs.values()))
        a,b=c,d
        s.sendall(json.dumps(report).encode()+b'\n')
        if time.monotonic()>=nextlog:
            print(round(time.monotonic()-start),report)
            nextlog+=60

try:work()
finally:
    for p,f in jobs.values():
        if p.poll() is None:
            try:os.killpg(p.pid,15)
            except ProcessLookupError:pass

