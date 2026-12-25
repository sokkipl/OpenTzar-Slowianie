import asyncio,json,random,math

class Engine:
    """One trusted, headless arena child per game. JSONL stdin/stdout."""
    def __init__(self,path):
        self.path=path
        self.proc=None
    async def open(self,seed,count):
        self.proc=await asyncio.create_subprocess_exec(str(self.path),'--online-test',str(seed),str(count),
            stdin=asyncio.subprocess.PIPE,stdout=asyncio.subprocess.PIPE,limit=4194304)
        if await self.proc.stdout.readline()!=b'READY\n': raise RuntimeError('Brak READY')
    async def step(self,orders):
        self.proc.stdin.write(json.dumps(orders).encode()+b'\n')
        await self.proc.stdin.drain()
        return json.loads(await self.proc.stdout.readline())
    async def close(self):
        if self.proc and self.proc.returncode is None:
            self.proc.kill()
            await self.proc.wait()

class Trainer:
    """Synthetic network range, independent of OpenTzar rules/assets."""
    async def open(self,seed,count):
        self.s=count//2
        rng=random.Random(seed)
        self.units={}
        self.orders={}
        self.tick=0
        for i in range(count):
            for j in range(3):
                uid=i*3+j
                self.units[uid]=[uid,i+1,14+i//self.s*99+rng.randrange(-2,3),int((i%self.s+.5)*128/self.s)+6*(j-1),100,False]
    async def step(self,batch):
        self.tick+=1
        for cmd in batch:
            for uid in cmd['units']:
                if uid in self.units and self.units[uid][1]==cmd['slot']: self.orders[uid]=cmd
        hits={}
        if self.tick%2==0:
            for uid,c in list(self.orders.items()):
                u=self.units.get(uid)
                t=self.units.get(c['target'])
                if not u or c['action']=='stop' or (c['action']=='attack' and not t):
                    del self.orders[uid]
                    continue
                x,y=t[2:4] if t else (c['x'],c['y'])
                if t and math.hypot(x-u[2],y-u[3])<=5:
                    if self.tick%10==0: hits[t[0]]=hits.get(t[0],0)+10
                else:
                    for k,v in [(2,x),(3,y)]: u[k]+=(v>u[k])-(v<u[k])
            for i,h in hits.items():
                self.units[i][4]-=h
                if self.units[i][4]<=0: del self.units[i]
        sides={(u[1]-1)//self.s+1 for u in self.units.values()}
        return dict(units=list(self.units.values()),winner=next(iter(sides)) if len(sides)==1 else 0)
    async def close(self): pass
