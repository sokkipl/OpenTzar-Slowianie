"""Estimate TEST27 control-path delay from original samples. Includes processing."""
import json, statistics
from pathlib import Path
a=[json.loads(l) for l in Path('old/measurements.jsonl').read_text().splitlines()]
v=[round((y['seconds']-x['seconds']-2)*1000-(x['query_ms'] or 0),1) for x,y in zip(a,a[1:])]
print('TEST27 aggregate sample overhead ms (all jobs) n/median/p95/max',len(v),statistics.median(v),sorted(v)[int(len(v)*.95)],max(v))
for n in range(1,9):
    p=[r['workers'][str(n)] for r in a]
    span=a[-1]['seconds']-a[0]['seconds']
    print('TEST27 node',n,'Hz',round((p[-1]['low']-p[0]['low'])/span,3),'CPU avg/max',round(statistics.mean(r['cpu'] for r in p),2),max(r['cpu'] for r in p))
