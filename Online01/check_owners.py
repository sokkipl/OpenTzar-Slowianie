"""Probe command isolation on a fixed WDT map using two identical initial states."""
import os, asyncio
from engine import Engine

async def run(n):
    left,right=Engine(os.environ['TEST_ARENA']),Engine(os.environ['TEST_ARENA'])
    try:
        await asyncio.gather(left.open(47,n),right.open(47,n))
        def units(frame):
            return {u[0]:u for u in frame['units'] if not u[5]}
        base,control=await asyncio.gather(left.step([]),right.step([]))
        assert base==control
        squads={i:[u[0] for u in units(base).values() if u[1]==i] for i in range(1,n+1)}
        assert all(squads.values())
        moves=[dict(slot=i,units=ids,action='move',x=64,y=64,target=None) for i,ids in squads.items()]
        forged=[dict(c,slot=c['slot']%n+1) for c in moves]
        for k in range(80):
            a,b=await asyncio.gather(left.step(forged if k==0 else []),right.step([]))
            assert a==b,('spoof or state divergence',n,k)
        for k in range(100):
            a,b=await asyncio.gather(left.step(moves if k==0 else []),right.step(moves if k==0 else []))
            assert a==b,('movement divergence',n,k)
        for k in range(45):
            a,b=await asyncio.gather(left.step([dict(c,action='stop') for c in moves] if k==0 else []),right.step([]))
        stopped=units(a)
        for k in range(70):
            a,b=await asyncio.gather(left.step([]),right.step([]))
        live=units(a)
        changed={u[1] for i,u in units(b).items() if i in live and u[2:4]!=live[i][2:4]}
        drift={u[1] for i,u in stopped.items() if i in live and u[2:4]!=live[i][2:4]}
        print(n,'slots, no spoof effect, control differs',sorted(changed),'moving after stop',sorted(drift),flush=True)
        assert not drift and changed==set(squads), (n,changed,drift)
    finally:
        await asyncio.gather(left.close(),right.close())
async def main():
    for n in (2,4,6,8): await asyncio.wait_for(run(n),60)
asyncio.run(main())
