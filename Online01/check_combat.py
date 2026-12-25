import os,asyncio
from engine import Engine

async def run():
    for count in (2,8):
        e=Engine(os.environ['TEST_ARENA'])
        try:
            await e.open(47,count)
            f=await e.step([])
            attackers=[u for u in f['units'] if not u[5] and u[1]==count]
            def dist(t):
                return min((a[2]-t[2])**2+(a[3]-t[3])**2 for a in attackers)
            target=min((u for u in f['units'] if not u[5] and u[1]<=count//2),key=dist)
            cmd=dict(slot=count,units=[a[0] for a in attackers],action='attack',x=target[2],y=target[3],target=target[0])
            print(count,'target',target,'attackers',attackers,flush=True)
            for k in range(4000):
                frame=await e.step([cmd] if k==0 else [])
                hp=next((u[4] for u in frame['units'] if u[0]==target[0]),0)
                if hp<target[4]:
                    print(count,'hit after',k+1,'ticks, hp',hp,flush=True)
                    break
            else:
                print(count,'no hit',frame['units'][-4:],flush=True)
                raise AssertionError('no hit')
        finally: await e.close()

asyncio.run(asyncio.wait_for(run(),60))
