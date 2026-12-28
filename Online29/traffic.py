"""TLS traffic envelope with protocol clients. No world simulation or ranked verdicts."""
import threading
from pathlib import Path
src=Path('Online26/load.py').read_text().split('def run(prefix,count,limit):')[0]
exec(src.replace('count=120','count=122'))
tokens=login()
end=threading.Event()
positions=[0]*120
phase=0
def send(s,q):s.sendall(json.dumps(q,separators=(',',':')).encode()+b'\n')
def connect(i):
    return ctx.wrap_socket(socket.create_connection(addr,timeout=12,source_address=(f'127.0.0.{i+2}',0)),server_hostname=addr[0])
def request(i,action,**kw):
    return dict(Nick=f'Test{i}',Session=tokens[i],Action=action,**kw)
def tv():
    return ask(request(80,'tv21'))
def run(i,size,match=None):
    with connect(i) as s,s.makefile('rb') as f:
        send(s,request(i,'spectate',Match=match,Size=size) if match else request(i,'join',Mode='normal',Size=size,Civ=i%4+1))
        while True:
            h=json.loads(f.readline())
            if h[0] not in (-20,-21):break
        assert len(h) in (6,8) and h[1]==2*size,(i,len(h),h[0])
        tick=0
        while not end.is_set():
            if match is None:
                # A burst of 64 individual orders per player every ten
                # seconds, then a separate sustained high-command workload.
                n=(64 if tick%200==40 else 0) if phase==0 else (16 if tick%10==i%10 else 0)
                orders=[dict(order='attack',selected=[i*64+k],target=k,cell=[123,127],origin=None,targets=[],waypoints=[],queued=False,cheat=None,formation=None) for k in range(n)]
                send(s,dict(Tick=tick,Hash='c'*64 if tick%20==0 else '',Orders=orders))
            line=f.readline()
            if match and line.startswith(b'[-21,'):continue
            assert line.startswith(('['+str(tick)+',').encode()),(i,tick,len(line))
            tick+=1
            positions[i]=tick
pool=cf.ThreadPoolExecutor(120)
jobs=[]
def check():
    for job in jobs:
        if job.done():job.result();raise RuntimeError('client ended early')
def meter():
    data=Path('/proc/net/dev').read_text().split('lo:')[1].splitlines()[0].split()
    return int(data[0]),time.monotonic()
try:
    for size,_ in layout:
        for j in range(2*size):
            jobs.append(pool.submit(run,len(jobs),size))
    for _ in range(30):
        time.sleep(.5);check()
        live=tv()
        if len(live)==16 and min(positions[:80])>10:break
    assert len(live)==16
    for i in range(80,120):
        game=live[(i-80)%16]
        jobs.append(pool.submit(run,i,game['Size'],game['Match']))
    for _ in range(15):
        time.sleep(1);check()
        if min(positions)>0 and sum(x['Viewers'] for x in tv())==40:break
    assert min(positions)>0 and sum(x['Viewers'] for x in tv())==40
    extra=[connect(i) for i in (120,121)]
    for i,s in enumerate(extra,120):send(s,request(i,'join',Mode='normal',Size=1,Civ=1))
    for s in extra:
        with s.makefile('rb') as f:assert json.loads(f.readline())[0]==-20
    print('QUEUE29 extra 1v1 queued at 80 playing, 40 live TV')
    for s in extra:s.close()
    for phase in range(2):
        before=positions[:]
        prev,t0=meter()
        start=t0
        rates=[]
        for _ in range(45):
            time.sleep(1);check()
            cur,t=meter()
            rates.append(8*(cur-prev)/(t-t0)/1e6)
            prev,t0=cur,t
        live=tv()
        assert len(live)==16 and sum(x['Viewers'] for x in live)==40
        hz=[round((a-b)/(t-start),2) for a,b in zip(positions,before)]
        print('BANDWIDTH29 phase',phase,'Mbps combined mean/p95/peak',round(statistics.mean(rates),2),percentile(rates,.95),round(max(rates),2),'slowest player/viewer Hz',min(hz[:80]),min(hz[80:]))
        assert min(hz)>18
    print('PASS29_NETWORK 80+40, 16 live games, 100 Mbit combined')
finally:
    end.set()
    pool.shutdown()
