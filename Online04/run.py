import os,subprocess,time,pathlib,sys
from pathlib import Path
suffix='.exe' if os.name=='nt' else ''
def run(control):
    tasks=[]
    try:
        for n in [3,4]:
            folder=Path(f'match{n}-{control}')
            folder.mkdir(exist_ok=True)
            for p in folder.glob('trace*.txt'):p.unlink()
            env=dict(os.environ,SIZE=str(n),OT_SERVER='127.0.0.1')
            env.pop("OT04_CONTROL",None)
            if control:env["OT04_CONTROL"]="1"
            for i in range(2*n):
                with open(folder/f'client{i}.log','w') as f:
                    tasks.append(subprocess.Popen([os.path.abspath('duel'+suffix),'ot04_duel','--nocapture','--test-threads=1'],cwd=folder,env=env,stdout=f,stderr=subprocess.STDOUT))
        codes=[p.wait(timeout=1500) for p in tasks]
    finally:
        for p in tasks:
            if p.poll() is None:p.kill()
        for n in [3,4]:
            for p in sorted(Path(f'match{n}-{control}').glob('client*.log')):
                for l in p.read_text(encoding='utf8',errors='replace').splitlines():
                    if 'ORDER ' in l and 'Err(' not in l:continue
                    if l.startswith('STATS') and 'slot=1 ' not in l and 'step=12001 ' not in l:continue
                    if l.strip():print(f'{n}v{n}',l)
    for n in [3,4]:
        traces=[(Path(f'match{n}-{control}')/f'trace{i}-{str(control).lower()}.txt').read_text().splitlines() for i in range(1,2*n+1)]
        for i,t in enumerate(traces):
            assert len(t)==(20 if control else 12001)
            if control and i==1:assert t[0]!=traces[0][0]
            elif t!=traces[0]:sys.exit(f'DESYNC {n}v{n} slot={i+1} step='+str(next(j for j,(a,b) in enumerate(zip(t,traces[0]),1) if a!=b)))
        print('CONTROL' if control else 'MATCHED',n,len(traces),traces[0][-1])
    assert not any(codes),codes
if __name__=='__main__':
    srv=subprocess.Popen([os.path.abspath('server'+suffix)])
    try:
        time.sleep(.6)
        assert srv.poll() is None
        run(False)
        for attempt in range(5):
            print("RETRY TEST",attempt+1,flush=True)
            run(True)
    finally:
        srv.terminate()
        srv.wait()
