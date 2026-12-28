"""One independent native client process and trace per seat, no shared simulation."""
import hashlib, json, os, socket, statistics, subprocess as sp, time
from pathlib import Path
root=Path.cwd()
node=int(os.environ['NODE'])
jobs={}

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
    cert=root/'server27.pem'
    cert.write_text(config['cert'])
    for q in config['requests']:
        i=int(q['Nick'][4:])
        d=root/'clients'/str(i)
        d.mkdir(parents=True)
        f=d/'battle.log'
        env=dict(os.environ,OT_NET_TEST='1',OT_LIMIT='20000',OT10_END='1',GOMAXPROCS='1')
        if i>=80:env['OT21_VIEW']='1'
        with f.open('wb') as log:
            p=sp.Popen([root/'server','-client','127.0.0.1:18762','-ca',cert,'-harness'],stdin=sp.PIPE,cwd=d,stdout=log,stderr=sp.STDOUT,env=env,start_new_session=True)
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
    ack=[]
    for l in logs:
        if l.startswith('NET '):
            for rtt,lead,state,seq in json.loads(l.split(' ',2)[2]):
                assert state==0,(i,state)
                if rtt:ack.append(rtt)
    data.update(seconds=ts[-1]/1000,p95_ack=pct(ack),p50_ack=pct(ack,.5),p95_step=pct(gaps),max_step=round(max(gaps),2),
                stalls=sum(x>200 for x in gaps),work_us=pct(work),min_army=min(a[0] for a in army),
                damaged=max(a[1] for a in army),strikes=max(a[2] for a in army))
    return data

def work():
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
        assert command in (b'sample\n',b'drain\n'),command
        for i,(p,f) in jobs.items():
            code=p.poll()
            if code is not None and (code!=0 or command==b'sample\n'):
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
