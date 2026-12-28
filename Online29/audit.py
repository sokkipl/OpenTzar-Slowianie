"""Recompute the complete test window including impairments from stored samples."""
import json,statistics
from pathlib import Path
from netem import loss_stats

root=Path('metrics')
samples=[json.loads(line) for line in (root/'measurements.jsonl').read_text().splitlines()]
clients=json.loads((root/'clients.json').read_text())
matches=json.loads((root/'matches.json').read_text())
assert len(clients)==120 and len(matches)==16
assert samples[-1]['seconds']>=715
assert all(len(row['workers'])==10 and sum(w['alive'] for w in row['workers'].values())==120 for row in samples)
assert {int(i) for i,r in clients.items() if r.get('offline')}=={0,12,36,64}
for node in (5,6):
    sent,lost=loss_stats(Path(f'tc{node}.txt').read_text())
    assert sent>0 and lost>0
    rows=[r for r in clients.values() if r.get('worker')==node]
    assert len(rows)==8 and all(r['dropped']==2*lost for r in rows)
    print('Corrected from raw tc counters',node,'sent',sent,'lost',lost,'percent',round(100*lost/(lost+sent),2))
for a,b in [(0,611.24),(611.24,686.54),(686.54,999),(0,999)]:
    rows=[r for r in samples if a<r['seconds']<=b]
    cpu=sorted(r['cpu'] for r in rows)
    print('CPU29 range',a,b,'mean/p95/max',round(statistics.mean(cpu),2),cpu[int(.95*(len(cpu)-1))],max(cpu))
print('Samples, duration, max sampled MiB',len(samples),samples[-1]['seconds'],max(r['MiB'] for r in samples))
