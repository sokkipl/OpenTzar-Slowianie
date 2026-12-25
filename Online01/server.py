"""OpenTzar Online TEST01. Private local harness. One event loop owns the queue and SQLite."""
import ssl, asyncio, json, os, re, secrets, sqlite3, time, itertools, contextlib, argparse
from pathlib import Path
from aiohttp import web, WSMsgType
from engine import Engine, Trainer

def check(ok, msg='Nieprawidłowe dane'):
    if not ok:
        raise ValueError(msg)

class Lobby:
    def __init__(self, path, arena=None, grace=30, capacity=5):
        self.arena, self.grace, self.capacity = arena, grace, capacity
        self.db = sqlite3.connect(path)
        self.db.executescript("""
        CREATE TABLE IF NOT EXISTS users(n TEXT PRIMARY KEY COLLATE NOCASE,token TEXT UNIQUE);
        CREATE TABLE IF NOT EXISTS score(n TEXT, size INT, elo INT DEFAULT 1000,w INT DEFAULT 0,l INT DEFAULT 0,
            PRIMARY KEY(n,size));
        CREATE TABLE IF NOT EXISTS history(id TEXT PRIMARY KEY,stamp INT,size INT,ranked INT,
            roster TEXT,result INT,reason TEXT,seed INT,ticks INT);
        """)
        self.clients, self.groups, self.code, self.queue, self.games, self.active = {}, {}, {}, {}, {}, {}
        self.tasks=set()
        self.stopping=False

    def send(self,n,event,**data):
        if n in self.clients:
            ws,q=self.clients[n]
            if q.full():
                ws.force_close()
                self.spawn(ws.close())
                return
            q.put_nowait(json.dumps(dict(event=event,**data),ensure_ascii=False,separators=(',',':')))

    def spawn(self,job):
        task=asyncio.create_task(job)
        self.tasks.add(task)
        task.add_done_callback(self.tasks.discard)
        return task

    def notify(self,c):
        for n in self.groups.get(c,[]):
            self.send(n,'party',code=c,people=self.groups[c],queue=self.queue.get(c))

    def solo(self,n):
        c=secrets.token_hex(4).upper()
        while c in self.groups:
            c=secrets.token_hex(4).upper()
        self.groups[c]=[n]
        self.code[n]=c
        self.notify(c)

    def leave(self,n):
        c=self.code.pop(n,None)
        if c:
            self.queue.pop(c,None)
            self.groups[c].remove(n)
            if self.groups[c]:
                self.notify(c)
            else:
                del self.groups[c]

    def login(self,d,ws,q):
        name=d.get('name')
        check(isinstance(name,str) and re.fullmatch('[a-zA-Z0-9_]{2,18}', name),'Nick 2–18 znaków A–Z, 0–9 lub _')
        row=self.db.execute('SELECT n,token FROM users WHERE n=?',(name,)).fetchone()
        if row:
            name,token=row
            check(d.get('token')==token,'Ten nick ma już klucz na innym urządzeniu')
        else:
            token=secrets.token_urlsafe(32)
            with self.db:
                self.db.execute('INSERT INTO users VALUES(?,?)',(name,token))
        check(name not in self.clients,'Gracz jest już połączony')
        self.clients[name]=(ws,q)
        self.send(name,'hello',name=name,token=token,engine=bool(self.arena),grace=self.grace)
        if name in self.active:
            game=self.active[name]
            game.missing.pop(name,None)
            game.start_for(name)
            game.status()
        else:
            self.solo(name)
        return name

    def rating(self,n,s):
        row=self.db.execute('SELECT elo FROM score WHERE n=? AND size=?',(n,s)).fetchone()
        return row[0] if row else 1000

    def match(self):
        for s,rank in list(dict.fromkeys(self.queue.values())):
            while len(self.games)<self.capacity:
                pool=[c for c in self.queue if self.queue[c]==(s,rank)]
                if sum(len(self.groups[c]) for c in pool)<2*s:
                    break
                # Bounded subset search, preserves parties. Pick oldest feasible groups first.
                states={(0,0):([],[])}
                for c in pool:
                    z=len(self.groups[c])
                    for (a,b),(x,y) in list(states.items()):
                        if a+z<=s: states.setdefault((a+z,b),(x+[c],y))
                        if b+z<=s: states.setdefault((a,b+z),(x,y+[c]))
                    if (s,s) in states: break
                if (s,s) not in states: break
                x,y=states[s,s]
                both=x+y
                def names(cs):
                    return [n for c in cs for n in self.groups[c]]
                if rank:
                    points={c:sum(self.rating(n,s) for n in self.groups[c]) for c in both}
                    ways=(v for k in range(1,len(both)) for v in itertools.combinations(both,k) if len(names(v))==s)
                    x=min(ways,key=lambda v:abs(2*sum(points[c] for c in v)-sum(points.values())))
                    y=[c for c in both if c not in x]
                for c in both: del self.queue[c]
                g=Game(self,names(x)+names(y),rank)
                self.games[g.id]=g
                for n in g.names:
                    self.active[n]=g
                    g.start_for(n)
                self.spawn(g.run())

    def handle(self,n,d):
        op=d.get('op')
        if op=='ping':
            self.send(n,'pong',t=d.get('t'))
            return
        if op=='board':
            s=d.get('size')
            check(type(s)==int and 1<=s<=4)
            rows=self.db.execute('SELECT n,elo,w,l FROM score WHERE size=? ORDER BY elo DESC,w DESC,n LIMIT 100',(s,)).fetchall()
            last=self.db.execute('SELECT roster,result,reason,ranked,size FROM history WHERE instr(roster,?)>0 ORDER BY rowid DESC LIMIT 10',(json.dumps(n),)).fetchall()
            self.send(n,'board',rows=rows,last=last,size=s)
            return
        if n in self.active:
            g=self.active[n]
            check(d.get('id')==g.id,'Nieaktualny mecz')
            g.input(n,d)
            return
        c=self.code[n]
        if op=='practice':
            s=d.get('size')
            check(type(s)==int and 1<=s<=4 and not self.arena and len(self.groups[c])==1 and c not in self.queue and len(self.games)<self.capacity,'Trening wymaga wolnego miejsca i gry solo')
            g=Game(self,[n]+[f'Bot-{i}' for i in range(2,2*s+1)],False)
            g.training=True
            self.games[g.id]=g
            self.active[n]=g
            g.start_for(n)
            self.spawn(g.run())
        elif op=='join':
            dest=d.get('code')
            check(c not in self.queue and len(self.groups[c])==1 and isinstance(dest,str) and dest in self.groups and dest!=c and dest not in self.queue and len(self.groups[dest])<4 and not any(p in self.active for p in self.groups[dest]),'Grupa niedostępna')
            self.leave(n)
            self.groups[dest].append(n)
            self.code[n]=dest
            self.notify(dest)
        elif op=='leave':
            self.leave(n)
            self.solo(n)
        elif op=='queue':
            s,r=d.get('size'),d.get('ranked')
            check(type(s)==int and len(self.groups[c])<=s<=4 and type(r)==bool,'Wybierz format od wielkości grupy do 4v4')
            check(self.groups[c][0]==n and c not in self.queue,'Tylko lider może rozpocząć wyszukiwanie')
            self.queue[c]=(s,r)
            self.notify(c)
            self.match()
        elif op=='cancel':
            self.queue.pop(c,None)
            self.notify(c)
        else: raise ValueError('Nieznana operacja')

    def disconnect(self,n):
        self.clients.pop(n,None)
        if n in self.active:
            g=self.active[n]
            g.missing[n]=time.monotonic()
            g.status()
        else: self.leave(n)

class Game:
    def __init__(self,l,names,rank):
        self.l,self.names,self.rank=l,names,rank
        self.id,self.seed=secrets.token_hex(10),secrets.randbelow(2**31)
        self.s=len(names)//2
        self.tick=0
        self.pending={}
        self.votes=set()
        self.missing={}
        self.end=None
        self.last=None
        self.ready=False
        self.training=False

    def start_for(self,n):
        self.l.send(n,'start',id=self.id,roster=self.names,ranked=self.rank,seed=self.seed,slot=self.names.index(n)+1)
        if self.last: self.l.send(n,'frame',**self.last)

    def all(self,event,**data):
        for n in self.names: self.l.send(n,event,**data)

    def status(self):
        self.all('status',missing=list(self.missing),votes=sorted(self.votes))

    def input(self,n,d):
        check(not self.end)
        i=self.names.index(n)
        if d['op']=='resign':
            self.votes.add(n)
            self.status()
            side=i//self.s
            if self.training or set(self.names[side*self.s:(side+1)*self.s])<=self.votes:
                self.end=(2-side,'poddanie')
            return
        check(d['op']=='order' and self.ready and not self.missing and n not in self.votes,'Rozkaz niedostępny')
        action=d.get('action')
        check(action in ('move','stop','attack'))
        ids=d.get('units')
        check(isinstance(ids,list) and 1<=len(ids)<=64 and all(type(x)==int and 0<=x<1000000 for x in ids))
        owned={u[0] for u in self.last['units'] if u[1]==i+1 and not u[5]}
        check(set(ids)<=owned,'Nie kontrolujesz tych jednostek')
        x,y=d.get('x',0),d.get('y',0)
        check(all(type(p)==int and 0<=p<128 for p in (x,y)))
        target=d.get('target')
        if action=='attack':
            check(type(target)==int and any(u[0]==target and (u[1]-1)//self.s!=i//self.s for u in self.last['units']))
        else: target=None
        self.pending[i]=dict(slot=i+1,units=sorted(set(ids)),action=action,x=x,y=y,target=target)

    async def run(self):
        eng=Engine(self.l.arena) if self.l.arena else Trainer()
        try:
            await asyncio.wait_for(eng.open(self.seed,2*self.s),60)
            due=time.monotonic()
            while not self.end:
                if self.missing:
                    sides={self.names.index(n)//self.s for n,t in self.missing.items() if time.monotonic()-t>=self.l.grace}
                    if sides:
                        self.end=(0 if len(sides)>1 or not self.ready else 2-min(sides),'rozłączenie')
                        break
                    await asyncio.sleep(.05)
                    due=time.monotonic()
                    continue
                if self.training and self.last and self.tick%10==0:
                    units=self.last['units']
                    for j in range(1,2*self.s):
                        own=[u for u in units if u[1]==j+1]
                        enemies=[u for u in units if (u[1]-1)//self.s!=j//self.s]
                        if own and enemies:
                            target=min(enemies,key=lambda u:(u[2]-own[0][2])**2+(u[3]-own[0][3])**2)
                            self.pending[j]=dict(slot=j+1,units=[u[0] for u in own],target=target[0],x=0,y=0,action='attack')
                batch=[self.pending[k] for k in sorted(self.pending)]
                self.pending.clear()
                frame=await asyncio.wait_for(eng.step(batch),5)
                self.tick+=1
                self.ready=True
                if not self.end and not frame["units"]:
                    self.end=(0,"remis")
                if not self.end and frame["winner"]:
                    self.end=(frame['winner'],'eliminacja')
                if self.tick%2==1 or self.end:
                    self.last=dict(tick=self.tick,units=frame['units'])
                    self.all('frame',**self.last)
                due=max(due+.05,time.monotonic())
                await asyncio.sleep(max(0,due-time.monotonic()))
                if self.tick>=72000 and not self.end: self.end=(0,'limit czasu')
        except Exception as e:
            print('Błąd symulacji:',repr(e),flush=True)
            self.end=(0,'błąd silnika')
        finally:
            try: await eng.close()
            finally:
                self.finish(*(self.end or (0,'przerwano')))

    def finish(self,winner,reason):
        l=self.l
        if not self.ready: winner=0
        if self.training: reason="trening / "+reason
        with l.db:
            l.db.execute('INSERT INTO history VALUES(?,?,?,?,?,?,?,?,?)',(self.id,int(time.time()),self.s,self.rank,json.dumps(self.names),winner,reason,self.seed,self.tick))
            if self.rank and winner:
                pts=[l.rating(n,self.s) for n in self.names]
                diff=(sum(pts[self.s:])-sum(pts[:self.s]))/self.s
                delta=round(32*((winner==1)-1/(1+10**(diff/400))))
                for i,n in enumerate(self.names):
                    won=int(i//self.s+1==winner)
                    l.db.execute('INSERT OR IGNORE INTO score(n,size) VALUES(?,?)',(n,self.s))
                    l.db.execute('UPDATE score SET elo=elo+?,w=w+?,l=l+? WHERE n=? AND size=?',(delta if i<self.s else -delta,won,1-won,n,self.s))
        self.all('end',winner=winner,reason=reason)
        del l.games[self.id]
        for n in self.names:
            l.active.pop(n,None)
            if n not in l.clients: l.leave(n)
        for c in {l.code[n] for n in self.names if n in l.code}: l.notify(c)
        if not l.stopping: l.match()

def app(l,access=None):
    a=web.Application()
    async def index(req):
        if access and req.cookies.get('ot_access')!=access:
            return web.Response(text='<meta charset=utf-8><title>OpenTzar</title><form method=post action=/enter>OpenTzar TEST01 · Kod sesji <input type=password name=key required><button>Wejdź</button></form>',content_type='text/html')
        return web.FileResponse(Path(__file__).with_name('index.html'))

    async def enter(req):
        if not access: raise web.HTTPNotFound()
        posted=await req.post()
        if posted.get('key')!=access: raise web.HTTPForbidden()
        resp=web.HTTPFound('/')
        resp.set_cookie('ot_access',access,secure=True,httponly=True,samesite='Strict')
        raise resp

    async def socket(req):
        if access and req.headers.get('Authorization') != 'Bearer '+access and req.cookies.get('ot_access')!=access:
            raise web.HTTPForbidden()
        if req.headers.get('Origin') not in (None,'http://'+req.host,'https://'+req.host):
            raise web.HTTPForbidden()
        ws=web.WebSocketResponse(heartbeat=10,max_msg_size=8192,compress=False)
        await ws.prepare(req)
        q=asyncio.Queue(64)
        async def write():
            try:
                while True: await asyncio.wait_for(ws.send_str(await q.get()),5)
            finally: await ws.close()
        writer=asyncio.create_task(write())
        name=None
        tokens=50
        last=time.monotonic()
        try:
            while True:
                msg=await ws.receive(timeout=20 if not name else 60)
                if msg.type!=WSMsgType.TEXT: break
                now=time.monotonic()
                tokens=min(50,tokens+(now-last)*30)-1
                last=now
                if tokens<0: break
                try:
                    d=json.loads(msg.data)
                    check(isinstance(d,dict) and isinstance(d.get('op'),str))
                    if name: l.handle(name,d)
                    else:
                        check(d['op']=='hello')
                        name=l.login(d,ws,q)
                except (ValueError,RecursionError) as e:
                    await ws.send_json(dict(event='error',msg=str(e)[:120]))
        except (TimeoutError,ConnectionError): pass
        finally:
            if name: l.disconnect(name)
            writer.cancel()
            with contextlib.suppress(asyncio.CancelledError,ConnectionError,TimeoutError): await writer
            await ws.close()
        return ws

    async def shutdown(app):
        l.stopping=True
        for ws,_ in list(l.clients.values()): await ws.close()
        jobs=list(l.tasks)
        for t in jobs: t.cancel()
        await asyncio.gather(*jobs,return_exceptions=True)
        l.db.close()
    a.on_shutdown.append(shutdown)
    a.add_routes([web.post('/enter',enter),web.get('/',index),web.get('/ws',socket)])
    return a

if __name__=='__main__':
    p=argparse.ArgumentParser()
    p.add_argument('--arena',type=Path)
    p.add_argument('--port',type=int,default=8790)
    p.add_argument('--browser',action='store_true')
    p.add_argument('--tls',nargs=2,metavar=('CERT','KEY'))
    p.add_argument('--bind',default='127.0.0.1')
    args=p.parse_args()
    if args.bind!='127.0.0.1' and not args.tls: p.error('Połączenia zdalne wymagają --tls CERT KEY')
    tls=access=None
    if args.tls:
        if args.browser: p.error('Otwórz adres HTTPS pasujący do certyfikatu')
        tls=ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
        tls.load_cert_chain(*args.tls)
        access=secrets.token_urlsafe(24)
        print('Kod prywatnego testu (nie publikuj):',access,flush=True)
    if args.arena and not args.arena.is_file(): p.error('Brak pliku silnika')
    base=Path(__file__).parent
    os.umask(0o077)
    lobby=Lobby(base/('arena.db' if args.arena else 'trening.db'),args.arena.resolve() if args.arena else None)
    if args.browser:
        import threading,webbrowser
        threading.Timer(1,webbrowser.open,args=(f'http://127.0.0.1:{args.port}',)).start()
    web.run_app(app(lobby,access),host=args.bind,port=args.port,ssl_context=tls)
