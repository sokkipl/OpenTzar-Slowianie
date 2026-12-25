import asyncio,unittest,os,tempfile,time,statistics
from aiohttp.test_utils import TestServer,TestClient
from server import Lobby,app

class TestOnline(unittest.IsolatedAsyncioTestCase):
    async def asyncSetUp(self):
        self.temp=tempfile.TemporaryDirectory()
        self.l=Lobby(self.temp.name+'/test.db',os.getenv('TEST_ARENA'),grace=.35)
        self.client=TestClient(TestServer(app(self.l)))
        await self.client.start_server()
        self.keys={}

    async def asyncTearDown(self):
        await self.client.close()
        self.temp.cleanup()

    async def get(self,w,event):
        async with asyncio.timeout(10 if os.getenv('ONLINE_CI') else 65 if os.getenv('TEST_ARENA') else 5):
            while True:
                d=await w.receive_json()
                if d['event']==event: return d
                if d['event']=='error' or (event=='frame' and d['event']=='end'): self.fail(d)

    async def login(self,i,back=False):
        w=await self.client.ws_connect('/ws')
        await w.send_json(dict(op='hello',name='Test'+str(i),token=self.keys.get(i)))
        self.keys[i]=(await self.get(w,'hello'))['token']
        if not back: w.code=(await self.get(w,'party'))['code']
        return w

    async def queue(self,w,size,rank=True):
        await w.send_json(dict(op='queue',size=size,ranked=rank))

    async def play(self,s,rank=True,base=0):
        ws=[await self.login(base+i) for i in range(2*s)]
        for w in ws: await self.queue(w,s,rank)
        starts=[await self.get(w,'start') for w in ws]
        self.assertEqual(len(set(d['id'] for d in starts)),1)
        self.assertEqual(sorted(d['slot'] for d in starts),list(range(1,2*s+1)))
        for w,d in zip(ws,starts):
            w.slot=d['slot']
            w.mid=d['id']
            w.units=(await self.get(w,'frame'))['units']
        return sorted(ws,key=lambda w:w.slot)

    async def test_sizes_and_results(self):
        for s in range(1,5):
            ws=await self.play(s,True,10*s)
            for w in ws[:s]: await w.send_json(dict(op='resign',id=w.mid))
            self.assertEqual((await self.get(ws[-1],'end'))['winner'],2)
            await ws[-1].send_json(dict(op='board',size=s))
            rows=(await self.get(ws[-1],'board'))['rows']
            self.assertEqual(len(rows),2*s)
            self.assertEqual(rows[0][1:],[1016,1,0])
            self.assertEqual(rows[-1][1:],[984,0,1])

    async def test_rules(self):
        a,b=await self.play(1,False)
        enemy=next(u for u in a.units if u[1]==2 and not u[5])
        own=next(u for u in a.units if u[1]==1 and not u[5])
        for bogus in [dict(op='result',winner=1),dict(op='order',units=[enemy[0]],action='move'),dict(op='order',units=[own[0]],action='move',x=128)]:
            await a.send_json(dict(id=a.mid,**bogus))
            await self.get(a,'error')
        for w in (a,b):
            mine=[u[0] for u in a.units if u[1]==w.slot and not u[5]]
            await w.send_json(dict(id=w.mid,op='order',units=mine,action='move',x=64,y=64))
        for _ in range(25):
            units=(await self.get(a,'frame'))['units']
            if all(any(v[1]==slot and not v[5] and v[2:4]!=old[2:4] for v,old in zip(units,a.units)) for slot in (1,2)): break
        else: self.fail('Brak ruchu')
        await b.send_json(dict(op='resign',id=b.mid))
        await self.get(a,'end')
        self.assertEqual(self.l.db.execute('select count(*) from score').fetchone()[0],0)

    async def test_groups(self):
        a,b,c,d=[await self.login(i) for i in range(4)]
        await b.send_json(dict(op='join',code=a.code))
        self.assertEqual(len((await self.get(a,'party'))['people']),2)
        for size in (1,5,True):
            await self.queue(a,size)
            await self.get(a,'error')
        await self.queue(c,2,False)
        await self.queue(a,2)
        await self.queue(d,2)
        await self.get(d,'party')
        self.assertFalse(self.l.games)
        await c.send_json(dict(op='cancel'))
        await self.queue(c,2)
        slots=[(await self.get(w,'start'))['slot'] for w in [a,b]]
        self.assertEqual((slots[0]-1)//2,(slots[1]-1)//2)

    async def test_reconnect(self):
        a,b=await self.play(1)
        i=int(self.l.games[a.mid].names[0][4:])
        await a.close()
        await self.get(b,'status')
        w=await self.login(i,True)
        self.assertEqual((await self.get(w,'start'))['id'],a.mid)
        await self.get(w,'frame')
        await w.close()
        self.assertEqual((await self.get(b,'end'))['winner'],2)

    async def test_login(self):
        w=await self.login(0)
        z=await self.client.ws_connect('/ws')
        await z.send_json(dict(op='hello',name='test0',token='fake'))
        await self.get(z,'error')
        await w.close()

    async def test_capacity(self):
        self.l.capacity=1
        a,b=await self.play(1)
        c,d=await self.login(2),await self.login(3)
        for w in [c,d]: await self.queue(w,1)
        await self.get(d,'party')
        self.assertEqual(len(self.l.games),1)
        await a.send_json(dict(op='resign',id=a.mid))
        await self.get(b,'end')
        self.assertNotEqual((await self.get(c,'start'))['id'],a.mid)

    @unittest.skipIf(os.getenv('TEST_ARENA'),'trainer only')
    async def test_practice(self):
        w=await self.login(5)
        await w.send_json(dict(op='practice',size=4,ranked=True))
        d=await self.get(w,'start')
        self.assertFalse(d['ranked'])
        self.assertEqual(len(d['roster']),8)
        f=await self.get(w,'frame')
        for _ in range(8): nxt=await self.get(w,'frame')
        self.assertNotEqual(f['units'][3],nxt['units'][3])
        await w.send_json(dict(op='resign',id=d['id']))
        await self.get(w,'end')
        self.assertFalse(self.l.db.execute('SELECT * FROM score').fetchall())

    @unittest.skipIf(os.getenv('TEST_ARENA'),'trainer only')
    async def test_elimination(self):
        from engine import Trainer
        e=Trainer()
        await e.open(17,2)
        for t in (3,4,5):
            for i in range(300):
                d=await e.step([dict(slot=1,units=[0,1,2],action='attack',target=t)] if i==0 else [])
                if t not in e.units: break
            self.assertNotIn(t,e.units)
        self.assertEqual(d['winner'],1)

    async def test_partial_votes(self):
        a,b,c,d=await self.play(2)
        for _ in range(2):
            await a.send_json(dict(op='resign',id=a.mid))
            self.assertEqual(len((await self.get(b,'status'))['votes']),1)
        self.assertIn(a.mid,self.l.games)
        await b.send_json(dict(op='resign',id=b.mid))
        await self.get(c,'end')
        self.assertEqual(self.l.db.execute('SELECT count(*) FROM history').fetchone()[0],1)

    async def test_board_persistence(self):
        a,b=await self.play(1)
        await a.send_json(dict(op='resign',id=a.mid))
        await self.get(b,'end')
        other=Lobby(self.temp.name+'/test.db')
        self.assertEqual(other.rating('Test0',1)+other.rating('Test1',1),2000)
        self.assertEqual(other.rating('Test0',4),1000)
        self.assertNotEqual(other.rating('Test0',1),1000)
        other.db.close()

if __name__=='__main__': unittest.main(verbosity=2)
