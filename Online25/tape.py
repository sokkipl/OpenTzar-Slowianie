from pathlib import Path
import json,os,subprocess,time
for size in range(1,5):
 header=dict(Seed=24000+size,Ticks=12200,Roster=[["Test",1]]*(2*size),Reference24=True)
 start=time.monotonic()
 r=subprocess.run(["./duel","ot04_duel","--nocapture"],input=json.dumps(header)+'\n',text=True,stdout=subprocess.PIPE,env=dict(os.environ,OT14_REVIEW='1'))
 if r.returncode:print(r.stdout[-2000:]);r.check_returncode()
 elapsed=time.monotonic()-start
 lines=r.stdout.splitlines()
 print(next(l for l in lines if l.startswith("COST25 ")))
 result=[l for l in lines if l.startswith(('SEND24 ','CHECK24 ','END24 '))]
 assert result[-1].startswith('END24 ') and any(l.startswith('SEND24 ') for l in result)
 print('REFERENCE24',size,'seconds',round(elapsed,2),'ms/step',round(1000*elapsed/12200,3),'hits',result[-1].split()[-1],flush=True)
 Path(f'tape{size}.txt').write_text('\n'.join(result))
