import os,subprocess,time,pathlib,sys
def run(control=False):
    env=dict(os.environ,OT_SERVER='127.0.0.1')
    env.pop("OT04_CONTROL",None)
    if control:env["OT04_CONTROL"]="1"
    for i in [1,2,3,4]:pathlib.Path(f'trace{i}-{str(control).lower()}.txt').unlink(missing_ok=True)
    exe='.exe' if os.name=='nt' else ''
    srv=subprocess.Popen([os.path.abspath('server'+exe)],env=env)
    clients=[]
    try:
        time.sleep(.5)
        assert srv.poll() is None
        for i in [1,2,3,4]:
            with open(f'client{i}.log','w') as f:
                clients.append(subprocess.Popen([os.path.abspath('duel'+exe),'ot04_duel','--nocapture','--test-threads=1'],env=env,stdout=f,stderr=subprocess.STDOUT))
        codes=[p.wait(timeout=960) for p in clients]
    finally:
        for p in clients:
            if p.poll() is None:p.kill()
        srv.terminate()
        srv.wait()
        for i in [1,2,3,4]:
            p=pathlib.Path(f'client{i}.log')
            if p.exists():print('\n'.join(l for l in p.read_text(encoding='utf8',errors='replace').splitlines() if 'ORDER ' not in l or 'Err(' in l))
    a,b,c,d=[pathlib.Path(f'trace{i}-{str(control).lower()}.txt').read_text().splitlines() for i in [1,2,3,4]]
    if control:
        assert codes==[0]*4 and len(a)==len(b)==20 and a[0]!=b[0] and a==c==d,codes
        print("CONTROL divergent at step 1, relay stopped four at 20")
        return
    for i,(l,r) in enumerate(zip(a,b)):
        if l!=r:sys.exit(f'DESYNC {i+1}: {l} {r}')
    assert a==b==c==d and len(a)==12001, (len(a),len(b))
    print('MATCHED',len(a),'steps',a[-1])
    assert codes==[0]*4,codes
if __name__=='__main__':
    run()
    run(True)
