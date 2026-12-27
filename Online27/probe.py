import os,socket,time
if os.environ['NODE']=='0':
    with socket.create_server(('127.0.0.1',19000)) as s:
        s.settimeout(180)
        c,_=s.accept()
        with c:
            c.settimeout(20)
            f=c.makefile('rb')
            for n in range(25):
                assert f.readline()==(b'\1' if not n else b'')+b'probe\n'
                c.sendall(b'ok\n')
            assert f.readline()==b'done\n'
    print('Authenticated worker 1, all probes delivered')
else:
    for _ in range(120):
        if os.path.isfile('connected'):break
        time.sleep(1)
    for _ in range(15):
        try:
            with socket.create_connection(('127.0.0.1',19000),10) as c:
                f=c.makefile('rb')
                for i in range(25):
                    t=time.monotonic()
                    c.sendall(b'probe\n')
                    assert f.readline()==b'ok\n'
                    print('RTT_ms',round(1000*(time.monotonic()-t),2))
                    time.sleep(.5)
                c.sendall(b'done\n')
                time.sleep(2)
                break
        except (OSError,AssertionError):time.sleep(1)
    else: raise RuntimeError('No confirmed route')
