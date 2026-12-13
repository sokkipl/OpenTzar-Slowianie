"""Run with the WMP 162 and WMP 163 arena builds, original WDT files only on local storage."""
import os,subprocess,re,json,statistics,csv
from pathlib import Path
cases=[
 (128,7,3,4,0,0,0,0,1),
 (192,31,4,5,0,1,1,0,1),
 (256,117,6,6,1,0,1,1,0),
 (384,5,8,10,1,1,0,0,0),
 (512,87,8,30,1,1,1,1,0),
 (512,42,6,26,1,1,1,1,0),
 (512,42,6,26,1,1,0,0,0),
 (512,87,8,15,0,0,1,1,0),
 (512,87,8,15,1,0,1,1,0),
 (512,87,8,15,0,1,1,1,0)]
def run(j,bin):
    side,seed,n,t,nf,exp,pf,form,verify=cases[j]
    env=os.environ.copy()
    for flag,value in [('NO_FOG',nf),('EXPLORED',exp)]:
        env.pop(flag,None)
        if value:env[flag]='1'
    env.update(OT_PF_MOD=str(pf),OT_FORMATIONS=str(form))
    tag='verify163-%d-%s'%(j,bin)
    cmd=['./'+bin,'--random',f'{side}:{seed}','--players',str(n),'--minutes',str(t),'--out',tag,'--jobs','1']
    if verify:cmd.append('--verify')
    result=Path(tag,'partite.jsonl')
    if not result.exists() or not result.stat().st_size:
        with open(tag+'.log','w') as f:subprocess.run(cmd,env=env,stdout=f,stderr=f,check=True)
    d=json.loads(result.read_text())
    assert not d['error'] and not d['divergence'],(tag,d['error'],d['divergence'])
    txt=Path(tag+'.log').read_text()
    h=re.search('state=([a-f0-9]{64})',txt)[1]
    batch={int(k):int(dt)/1000 for k,dt in re.findall(r'BATCH (\d+) (\d+)',txt.split('seconds=')[0])}
    assert len(batch)*20==d['ticks'] and d['ticks']==1200*t
    row=dict(case=j,variant=bin,side=side,seed=seed,players=n,minutes=t,no_fog=nf,explored=exp,pf=pf,formations=form,reload=verify,seconds=round(d['seconds'],4),last3s=round(sum(list(batch.values())[-180:])/1000,4),p99ms=sorted(batch.values())[int(len(batch)*.99)],over100=sum(k>100 for k in batch.values()),maxms=max(batch.values()),ms1445=batch.get(17700,''),ms2352=batch.get(28640,''),hash=h)
    print(tag,row['seconds'],row['last3s'],row['over100'],row['maxms'],h[:13],flush=True)
    return (d['series'],h,d['ticks'],d['players'],d.get('over')),row
if __name__=='__main__':
    rows=[]
    for j in [0,1,2,3,4,5,6,7,8,9]:
        variants=['game163','game162']
        if j%2: variants.reverse()
        (a,x),(b,y)=[run(j,v) for v in variants]
        assert a==b, (j,a[1],b[1])
        print('MATCH',j,flush=True)
        rows.extend([x,y])
        with open('results163.csv','w') as f:
            w=csv.DictWriter(f,fieldnames=rows[0],lineterminator='\n'); w.writeheader();w.writerows(rows)
