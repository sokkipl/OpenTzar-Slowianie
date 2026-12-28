"""Loopback-only checks with the unmodified Linux server, TLS and temporary accounts."""
import threading
import os, ssl, socket, time, subprocess, json, shutil, secrets, gzip
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor

path=Path('state29').resolve()
path.mkdir(mode=0o700)
addr=('127.0.0.1',18762)
exe=Path('server').resolve()
proc=None
pw=secrets.token_urlsafe(27)

def boot(local=False):
    global proc,ctx
    args=['-local10'] if local else ['-secure','127.0.0.1:18762']
    proc=subprocess.Popen([exe,*args],cwd=path)
    for _ in range(100):
        if proc.poll() is not None:raise RuntimeError('server not running')
        if (path/'cert.pem').exists():
            ctx=ssl.create_default_context(cafile=str(path/'cert.pem'))
            try:
                with connect() as s:
                    assert s.version()=='TLSv1.3'
                    return
            except ConnectionRefusedError:pass
        time.sleep(.05)
    raise RuntimeError('server startup')

def stop(crash=False):
    if proc.poll() is None:
        if crash:proc.kill()
        else:proc.terminate()
    proc.wait(timeout=10)

def connect():
    return ctx.wrap_socket(socket.create_connection(addr,timeout=10),server_hostname=addr[0])

def write(s,v):
    s.sendall(json.dumps(v).encode()+b'\n')

def read(f):
    b=f.readline()
    assert b,'unexpected EOF'
    return json.loads(b)

def request(i,action,**kw):
    with connect() as s:
        write(s,dict(Nick='Readiness'+str(i),Action=action,Password=pw,**kw))
        with s.makefile('rb') as f:return read(f)

def create():
    for i in range(16):
        mail=f'readiness{i}@example.test'
        assert request(i,'verify',Email=mail)==[1]
        box=path/'skrzynka-testowa.txt'
        for _ in range(100):
            if box.exists() and len(box.read_text().splitlines())==i+1:break
            time.sleep(.02)
        to,action,code=json.loads(box.read_text().splitlines()[-1])
        assert mail==to and request(i,'register',Email=mail,Code=code)==[]

class Seat:
    def __init__(self,i,size,action='join'):
        self.id=i
        self.s=connect()
        self.f=self.s.makefile('rb')
        write(self.s,dict(Action=action,Nick='Readiness'+str(i),Session=tokens[i],Size=size,Mode='ranked',Civ=1))
    def close(self):
        self.f.close()
        self.s.close()
    def ack(self,t):
        write(self.s,dict(Tick=t,Hash='a'*64 if t%20==0 else '',Orders=[]))
    def step(self):
        r=read(self.f)
        if r[0]>=0:self.ack(r[0]+1)
        return r

admission=threading.Lock()

def match(first,n):
    # Same-size public games use a common queue. Finish pairing each group
    # before any second group starts to enqueue.
    with admission:return admit(first,n)

def admit(first,n):
    seats=[Seat(i,n) for i in range(first,first+2*n)]
    for p in seats:
        p.h=read(p.f)
        while p.h[0]==-20:p.h=read(p.f)
        assert len(p.h) in (6,8) and p.h[1]==2*n and len(p.h[4])==2*n
        assert {entry[0] for entry in p.h[4]}=={'Readiness'+str(i) for i in range(first,first+2*n)}
        assert p.h[4][p.h[2]-1][0]=='Readiness'+str(p.id)
        p.ack(0)
    for p in seats:assert p.step()[0]==0
    return seats

def waiting(p):
    for _ in range(1650):
        r=p.step()
        if r[0]<0:return r
    raise RuntimeError('forfeit timeout')

def abandoned(first,n):
    seats=match(first,n)
    absent=seats[0]
    winner=2 if absent.h[2]<=n else 1
    print('SEATS29',first,[(p.id,p.h[2]) for p in seats],'expected winner',winner)
    t=time.monotonic()
    absent.close()
    with ThreadPoolExecutor(8) as pool:
        for result in pool.map(waiting,seats[1:]):assert result==[-6,winner],result
    dt=time.monotonic()-t
    assert 59<=dt<76,dt
    for p in seats[1:]:p.close()
    print('FORFEIT29 size, elapsed',n,round(dt,2))
    return {p.id:(1 if p.h[2]<=n else 2)==winner for p in seats}

def snapshot():
    return json.loads((path/'accounts11.json').read_text())

def check_db(expected):
    d=snapshot()
    assert len(d)==16
    for i in range(16):
        u=d['readiness'+str(i)]
        score=u['Score']
        history=u.get('History') or []
        assert len(history)==int(i in expected)
        if i not in expected:
            assert score['W']==score['L']==0 and score['Elo']==1000
        else:
            assert (score['W'],score['L'],score['Elo'])==((1,0,1016) if expected[i] else (0,1,984))
            assert history[0]['Ranked'] and history[0]['Won']==expected[i]
        assert u['Leaves']==int(i in (0,2)) and (u['BanUntil']>time.time())==(i in (0,2))

def check_replays():
    files=list((path/'replays16').glob('*.gz'))
    assert len(files)==2,len(files)
    for f in files:
        with gzip.open(f,'rb') as g:
            h=json.loads(g.readline())
            frames=[json.loads(line)[0] for line in g]
            assert len(frames)>=1100 and frames==list(range(h[5]))
    print('ARCHIVES29 2 complete, consecutive frame sequences')

try:
    boot(True)
    create()
    stop()
    boot()
    tokens=[request(i,'login')['Session'] for i in range(16)]
    print('LOGIN29 16 verified accounts, TLS 1.3, server -secure')
    # A missing production verifier source must not award any points.
    pair=match(10,1)
    for p in pair:write(p.s,dict(Tick=1,Winner=1,Hash='b'*64))
    for p in pair:
        final=waiting(p)
        assert final==[-8],final
        p.close()
    print('NO_SOURCE29 refused unverified verdict')
    with ThreadPoolExecutor(2) as pool:
        a=pool.submit(abandoned,0,1)
        b=pool.submit(abandoned,2,4)
        both=match(12,1)
        for p in both:p.close()
        expected={**a.result(),**b.result()}
    time.sleep(2)
    check_db(expected)
    check_replays()
    print('RANK29 10 single outcomes, 2 leavers, 2 simultaneous exits without penalty')
    assert request(0,'join',Mode='ranked',Size=1,Civ=1)==[-7]
    assert request(2,'join',Mode='ranked',Size=4,Civ=1)==[-7]
    print('COOLDOWN29 both leavers refused ranked re-entry')
    pair=match(14,1)
    for _ in range(40):
        for p in pair:p.step()
    pair[0].close()
    for _ in range(22):pair[1].step()
    back=Seat(14,1,'back')
    h=read(back.f)
    assert h[0:3]==pair[0].h[0:3] and h[5]>=60
    for t in range(h[5]):
        r=read(back.f)
        assert r[0]==t
    print('BACK29 same player, seed, slot and full replay prefix',h[5])
    stop(True)
    pair[1].close()
    back.close()
    boot()
    assert len(request(1,'board'))==10
    check_db(expected)
    check_replays()
    print('CRASH29 completed results retained, interrupted game unrated')
    stop()
    fresh=path.parent/'restored29'
    fresh.mkdir(mode=0o700)
    for file in ('accounts11.json','key.pem','cert.pem'):shutil.copy2(path/file,fresh/file)
    shutil.copytree(path/'replays16',fresh/'replays16')
    path=fresh
    boot()
    check_db(expected)
    check_replays()
    assert len(request(1,'board'))==10
    assert request(1,'login')['Session']!=tokens[1]
    print('PASS29_RESTORE fresh data directory, 16 accounts, 10 ranked outcomes, 2 replay archives')
finally:
    if proc is not None:stop()
