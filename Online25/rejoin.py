"""Start a new private session before either forced replay has settled."""
import contextlib, json, socket, time

def check(tokens,ctx,addr,tmp,jobs):
    ids=(2,3) # two accounts in the 2v2 that lost its live verifier
    def pending():
        db=json.loads((tmp/'accounts11.json').read_text())
        assert all(not db[f"test{i}"].get('History') for i in ids)
    pending()
    assert all("PENDING25" in jobs[i][1].read_text() for i in ids)
    start=time.monotonic()
    with contextlib.ExitStack() as stack:
        sockets=[]
        for i in ids:
            c=stack.enter_context(ctx.wrap_socket(socket.create_connection(addr,timeout=10),server_hostname=addr[0]))
            q=dict(Action="join",Nick=f"Test{i}",Session=tokens[i],Size=1,Mode="normal",Room="PrivateProbe25")
            c.sendall(json.dumps(q).encode()+b'\n')
            sockets.append((c,stack.enter_context(c.makefile('rb'))))
        for c,r in sockets:
            while True:
                row=json.loads(r.readline())
                if row[0]!=-20:break
            assert row[0]>0 and row[1]==2
        for t in range(20):
            for c,_ in sockets:
                c.sendall(json.dumps(dict(Tick=t,Hash="a"*64,Orders=[])).encode()+b'\n')
            frames=[r.readline() for _,r in sockets]
            assert frames[0]==frames[1] and json.loads(frames[0])[0]==t
        pending()
        print('REJOIN25 verified 20 frames on same sessions before Elo commit',round(time.monotonic()-start,3))
