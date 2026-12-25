"""Loopback only. 40 scripted WebSocket users, no original game assets."""
import asyncio, time, statistics, sys
from aiohttp.test_utils import TestServer,TestClient
from server import Lobby,app

async def run(seconds):
    l=Lobby(':memory:')
    client=TestClient(TestServer(app(l)))
    await client.start_server()
    ready=asyncio.Barrier(40)
    async def one(i):
        w=await client.ws_connect('/ws')
        await w.send_json(dict(op='hello',name=f'Load{i}'))
        await w.send_json(dict(op='queue',size=4,ranked=False))
        while True:
            d=await w.receive_json()
            if d['event']=='start': break
        await ready.wait()
        end=time.perf_counter()+seconds
        frames=0
        times=[]
        while time.perf_counter()<end:
            msg=await w.receive_json(timeout=4)
            assert msg['event'] not in ['error','end'],msg
            if msg['event']=='frame':
                frames+=1
                ids=[u[0] for u in msg['units'] if u[1]==d['slot']]
                if frames%5==1:
                    await w.send_json(dict(op='order',action='move',id=d['id'],units=ids,x=(i*7+frames)%128,y=64))
                    await w.send_json(dict(op='ping',t=time.perf_counter()))
            if msg['event']=='pong': times.append(1000*(time.perf_counter()-msg['t']))
        return frames,times
    try:
        results=await asyncio.wait_for(asyncio.gather(*(one(i) for i in range(40))),seconds+15)
        assert len(l.games)==5
        a=sorted(t for _,times in results for t in times)
        print('5 x 4v4 | 40 WebSocket | trainer | loopback |',seconds,'s')
        print('Frames/client min-max:',min(x for x,_ in results),max(x for x,_ in results))
        print('Pong:',len(a),'RTT median/p95/max (ms):',*(round(x,2) for x in [statistics.median(a),a[int(len(a)*.95)],max(a)]))
    finally: await client.close()
if __name__=='__main__': asyncio.run(run(int(sys.argv[1]) if len(sys.argv)>1 else 30))
