"""Private installation smoke test, no data leaves the machine."""
import asyncio, time, os, sys, statistics
from pathlib import Path
from engine import Engine

async def game(path,n,seed):
    engine=Engine(path)
    try:
        start=time.perf_counter()
        await asyncio.wait_for(engine.open(seed,n),90)
        first=await engine.step([])
        assert first['winner']==0
        players=set(range(1,n+1))
        assert {u[1] for u in first['units']}==players
        armies={p:[u for u in first['units'] if u[1]==p and not u[5]] for p in players}
        assert all(armies.values()),'Missing mobile units'
        print(f'{n//2}v{n//2} seed={seed}, startup={time.perf_counter()-start:.2f}s, {len(first["units"])} objects', flush=True)
        commands=[dict(slot=p,units=[u[0] for u in army[:12]],action='move',x=64,y=64,target=None) for p,army in armies.items()]
        original={u[0]:u for u in first['units']}
        moved=set()
        durations=[]
        for k in range(160):
            orders=commands if k==0 else [dict(c,action='stop') for c in commands] if k==120 else []
            t=time.perf_counter()
            f=await engine.step(orders)
            durations.append((time.perf_counter()-t)*1000)
            assert not f['winner']
            for u in f['units']:
                if u[0] in original and not u[5] and original[u[0]][2:4]!=u[2:4]:
                    moved.add(u[1])
        print('Moved owners',sorted(moved),'median step (ms)',round(statistics.median(durations),2),flush=True)
        assert moved==players,('No movement observed for',players-moved)
    finally:
        await engine.close()

async def main():
    path=str(Path(os.environ['TEST_ARENA']).resolve(strict=True))
    root=Path(os.environ['OT_ASSETS'])
    assert (root/'Packs').is_dir() or (root/'DATA').is_dir(), 'Expected Packs or DATA'
    for n in (2,4,6,8):
        await asyncio.wait_for(game(path,n,47),150)
    print('Installation smoke test passed')

if __name__=='__main__': asyncio.run(main())
