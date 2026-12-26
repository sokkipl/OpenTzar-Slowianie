"""Private LAN test relay. No public listener by default."""
import asyncio,json,secrets,time,argparse
pools={i:[] for i in range(1,5)}
async def recv(r,timeout):
    line=await asyncio.wait_for(r.readline(),timeout)
    if not line:raise ConnectionError('EOF')
    return json.loads(line)
async def emit(w,obj):
    w.write(json.dumps(obj,separators=(',',':'),allow_nan=False).encode()+b'\n')
    await asyncio.wait_for(w.drain(),5)
async def play(group):
    seed=secrets.randbelow(999999999)+1
    print('start',seed,len(group),flush=True)
    try:
        for i,(_,w) in enumerate(group):await emit(w,[seed,len(group),i+1])
        due=time.monotonic()
        tick=0
        while True:
            msgs=await asyncio.gather(*(recv(r,120 if not tick else 30) for r,w in group))
            if any(not isinstance(m,list) or len(m)!=3 or m[0]!=tick or not isinstance(m[2],list) or len(m[2])>64 for m in msgs):raise ValueError('frame')
            if any(m[1]!=msgs[0][1] for m in msgs):
                print('desync',seed,tick,flush=True)
                for _,w in group:await emit(w,[-1,[]])
                break
            orders=[[i+1,o] for i,m in enumerate(msgs) for o in m[2]]
            if not tick:due=time.monotonic()
            await asyncio.sleep(max(0,due-time.monotonic()))
            for _,w in group:await emit(w,[tick,orders])
            tick+=1
            due=max(due+.05,time.monotonic())
    except Exception as e:print('end',seed,repr(e),flush=True)
    finally:
        for _,w in group:w.close()
async def accept(r,w):
    try:
        version,size=await recv(r,8)
        if version!='OT176-02' or type(size)!=int or size not in pools:raise ValueError()
        q=pools[size]
        q[:]=[(a,b) for a,b in q if not a.at_eof() and not b.is_closing()]
        q.append((r,w))
        print('queue',size,len(q),flush=True)
        if len(q)==size*2:
            group=q[:]
            q.clear()
            await play(group)
        else:
            def expire():
                if (r,w) in q:q.remove((r,w));w.close()
            asyncio.get_running_loop().call_later(300,expire)
    except Exception:w.close()
async def main():
    p=argparse.ArgumentParser()
    p.add_argument('--bind',default='127.0.0.1')
    a=p.parse_args()
    srv=await asyncio.start_server(accept,a.bind,18761,limit=131072)
    print('OpenTzar TEST02',a.bind,18761,flush=True)
    async with srv:await srv.serve_forever()
if __name__=='__main__':asyncio.run(main())
