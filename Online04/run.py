import os,subprocess,time,pathlib,sys
def run():
    env=dict(os.environ,OT_SERVER='127.0.0.1')
    exe='.exe' if os.name=='nt' else ''
    srv=subprocess.Popen([os.path.abspath('server'+exe)],env=env)
    clients=[]
    try:
        time.sleep(.5)
        assert srv.poll() is None
        for i in [1,2]:
            with open(f'client{i}.log','w') as f:
                clients.append(subprocess.Popen([os.path.abspath('duel'+exe),'ot04_duel','--nocapture','--test-threads=1'],env=env,stdout=f,stderr=subprocess.STDOUT))
        codes=[p.wait(timeout=200) for p in clients]
    finally:
        for p in clients:
            if p.poll() is None:p.kill()
        srv.terminate()
        srv.wait()
        for i in [1,2]:
            p=pathlib.Path(f'client{i}.log')
            if p.exists():print(p.read_text(encoding='utf8',errors='replace')[-3000:])
    a,b=[pathlib.Path(f'trace{i}.txt').read_text().splitlines() for i in [1,2]]
    for i,(l,r) in enumerate(zip(a,b)):
        if l!=r:sys.exit(f'DESYNC {i+1}: {l} {r}')
    assert len(a)==len(b) and a, (len(a),len(b))
    print('MATCHED',len(a),'steps',a[-1])
    assert codes==[0,0],codes
if __name__=='__main__':run()
