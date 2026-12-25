import os,asyncio
from engine import Engine

async def run():
    for count in (2,4,6,8):
        e=Engine(os.environ['TEST_ARENA'])
        try:
            await e.open(47,count)
            f=await e.step([])
            assert [u[1] for u in f['units']]==list(range(1,count+1)), f
            orders=[dict(slot=i+1,units=[i],action='move',x=64,y=u[3],target=None) for i,u in enumerate(f['units'])]
            # Spoof an order for the last player's footman.
            for k in range(20):
                frame=await e.step([dict(orders[-1],slot=1)] if k==0 else [])
            assert frame['units'][-1][2:4]==f['units'][-1][2:4], frame
            for k in range(60):
                frame=await e.step(orders if k==0 else [])
            for a,b in zip(f['units'],frame['units'],strict=True):
                assert a[0:2]==b[0:2] and abs(b[2]-64)<abs(a[2]-64),(a,b)
            for k in range(20):
                frame=await e.step([dict(o,action='stop') for o in orders] if k==0 else [])
            still=frame['units']
            for k in range(20): frame=await e.step([])
            assert [o[2:4] for o in still]==[o[2:4] for o in frame['units']]
            print(f'{count//2}v{count//2}: {count} owners, spoof rejected, move/stop OK',flush=True)
        finally: await e.close()

asyncio.run(asyncio.wait_for(run(),90))
