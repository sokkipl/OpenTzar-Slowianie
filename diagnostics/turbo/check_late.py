"""Run locally with WDT installed. All official data stays on this computer."""
import subprocess,os,json,re,sys
from pathlib import Path
bins=sys.argv[1:3]
assert len(bins)==2 and Path("Packs/data.wdt").is_file()
cases=[
# side, seed, players, minutes, no_fog, explored, smart, formations, save/reload
 (128,7,3,4,0,0,0,0,1),
 (192,31,4,5,0,1,1,0,1),
 (256,117,6,6,1,0,1,1,0),
 (384,5,8,10,1,1,0,0,0),
 (512,87,8,15,1,1,1,1,0),
 (512,42,6,26,1,1,0,0,0),
 (512,42,6,26,1,1,1,0,0)]
for j,(side,seed,n,t,nf,exp,pf,form,verify) in enumerate(cases):
    env=os.environ.copy()
    for flag,value in [('NO_FOG',nf),('EXPLORED',exp)]:
        env.pop(flag,None)
        if value:env[flag]='1'
    env.update(OT_PF_MOD=str(pf),OT_FORMATIONS=str(form))
    runs=[]
    for i in [j%2,1-j%2]:
        tag='compare-%d-%d'%(j,i)
        cmd=[str(Path(bins[i]).resolve()),'--random',f'{side}:{seed}','--players',str(n),'--minutes',str(t),'--out',tag,'--jobs','1']
        if verify:cmd.append('--verify')
        with open(tag+'.log','w') as f:subprocess.run(cmd,env=env,stdout=f,stderr=f,check=True)
        d=json.loads(Path(tag,'partite.jsonl').read_text())
        assert not d['error'] and not d['divergence'],(tag,d['error'],d['divergence'])
        h=re.search('state=([a-f0-9]{64})',Path(tag+'.log').read_text())[1]
        print(j,i,side,seed,n,d['minutes'],d['ticks'],round(d['seconds'],3),h[:12],flush=True)
        runs.append((d['series'],h,d['ticks'],d['players'],d.get('over')))
    assert runs[0]==runs[1],j
    print('MATCH',j,flush=True)
