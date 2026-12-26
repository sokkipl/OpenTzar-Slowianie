import os,subprocess as sp,sys,json,time,ssl,socket,secrets,signal
from pathlib import Path
base=Path.cwd()
exe=str(base/('server.exe' if os.name=='nt' else 'server'))
root=base/'cases'/'tls'
root.mkdir(parents=True,exist_ok=True)
import tempfile
tmp=tempfile.TemporaryDirectory()
os.chdir(tmp.name)
addr='127.0.0.1:18762'
ca=os.path.abspath('cert.pem')
def start():
 p=sp.Popen([exe,"-local10"])
 time.sleep(1)
 assert p.poll()==None
 return p
srv=start()
ctx=ssl.create_default_context(cafile=ca)
pw=secrets.token_urlsafe(24)
def req(i,act='board',**kw):
 return dict(Nick=f'Test{i}',Password=pw,Action=act,**kw)
def ask(d):
 with ctx.wrap_socket(socket.create_connection(('127.0.0.1',18762),timeout=150),server_hostname='127.0.0.1') as c:
  c.sendall(json.dumps(d).encode()+b'\n')
  return json.loads(c.makefile('rb').readline())
try:
 for i in range(10):
  email=f"test{i}@example.test"
  assert ask(req(i,"verify",Email=email))==[1]
  path=Path("skrzynka-testowa.txt")
  for j in range(100):
   if path.exists() and len(path.read_text().splitlines())==i+1:break
   time.sleep(.025)
  addr1,op,code=json.loads(path.read_text().splitlines()[-1])
  assert email==addr1 and op=='verify'
  assert ask(req(i,"register",Email=email,Code=code))==[]


 sessions=[ask(req(i,"login"))["Session"] for i in range(10)]
 sample=json.loads((base/'art/test13.json').read_text())
 run=sample['Run'];proof=sample['Proof']
 def send(i,r=run,v=proof,**extra):
  b=json.dumps(v).encode() if v else b""
  q=dict(Nick=f'Test{i}',Session=sessions[i],Action='submit',Run=r,Bytes=len(b))
  q.update(extra)
  with ctx.wrap_socket(socket.create_connection(('127.0.0.1',18762),timeout=150),server_hostname='127.0.0.1') as c:
   c.sendall(json.dumps(q).encode()+b'\n'+b)
   return json.loads(c.makefile('rb').readline())
 def mine(i):return ask(dict(Action="mine",Nick=f"Test{i}",Session=sessions[i]))
 def public():return ask(dict(Action="overall"))
 assert send(1,Session="")==[-3]
 assert 'czeka' in send(0,dict(run,Status='Uznano'),verified=True)['Message']
 assert public()==[] and mine(0)[0]["Status"]=="Oczekuje"
 Path("source13.txt").write_text(str(base/'art'))
 assert 'potwierdzono' in send(2,dict(run,Ticks=run['Ticks']-1))['Message']
 assert 'potwierdzono' in send(2,dict(run,Score=run['Score']+1))['Message']
 assert 'potwierdzono' in send(2,dict(run,Digest="b"*64))['Message']
 assert 'potwierdzono' in send(2,dict(run,Map="c"*64))['Message']
 assert 'potwierdzono' in send(2,run,dict(proof,State="d"*64))['Message']
 assert 'potwierdzono' in send(2,run,dict(proof,Events=[]))['Message']
 assert 'potwierdzono' in send(2,dict(run,Kind=0))['Message']
 assert 'Nieprawidłowa' in send(2,dict(run,Cheats=True))['Message']
 assert 'Nieprawidłowa' in send(2,Bytes=2000001)['Message']
 assert public()==[] and mine(2)==[]
 print("Negative tests OK: no login, forged approval, missing assets, ticks, score, digest, unknown map, state, orders, category, cheats, size")
 now=time.monotonic()
 ans=send(0,dict(run,Title="Spoofed"))
 print("Automatic verification",ans,"time s",time.monotonic()-now)
 assert "Potwierdzono!" in ans["Message"]
 assert len(mine(0))==1 and mine(0)[0]['Title']==run['Title']
 assert "istnieje" in send(0)["Message"]
 assert len(public())==1 and public()[0]['Points']==100+50*run['Difficulty']
 assert ask(dict(Action="records",Run=run))[0]['Nick']=="Test0"
 assert "Proof" not in Path('accounts11.json').read_text()
 assert 'Potwierdzono!' in send(1,dict(run,Loaded=True))["Message"]
 assert len(ask(dict(Action="records",Run=run)))==1
 assert ask(dict(Action="records",Run=dict(run,Loaded=True)))[0]['Nick']=="Test1"
 campaign=json.loads((base/'campaign/test13.json').read_text())
 assert campaign['Run']['Kind']==0 and campaign['Run']['Loaded']
 Path('source13.txt').write_text(str(base/'campaign'))
 ans=send(0,campaign['Run'],campaign['Proof'])
 print('WCM server verdict',ans)
 assert "Potwierdzono!" in ans["Message"]
 assert len(ask(dict(Action='catalog',Kind=0)))==1
 assert public()[0]['Points']==100+50*run['Difficulty']+100+50*campaign['Run']['Difficulty']
 env=dict(os.environ,OT11_HOST=addr,OT11_CA=ca,OT11_CI_PW=pw,OT13_MENU=str(base/'campaign/test13.json'))
 exe_test=base/("duel.exe" if os.name=="nt" else "duel")
 result=sp.run([str(exe_test),"test13_panel_upload","--nocapture"],env=env,check=True,stdout=sp.PIPE,text=True,timeout=60)
 assert "1 passed" in result.stdout,result.stdout
 assert mine(3)[0]["Status"]=="Uznano"
 print("TEST13 guest -> sign in -> WCM replay -> automatic entry through Rust panel OK")
 srv.terminate();srv.wait();srv=start()
 assert len(public())==3 and ask(req(0))==[]
 import threading,concurrent.futures as cf
 sessions=[ask(req(i,"login"))["Session"] for i in range(10)]
 barrier=threading.Barrier(6)
 def burst(i):
  barrier.wait(timeout=20)
  return send(i,campaign["Run"],campaign["Proof"])
 with cf.ThreadPoolExecutor(6) as pool:
  answers=list(pool.map(burst,range(4,10)))
 assert all("Potwierdzono!" in x['Message'] for x in answers),answers
 assert len(public())==9
 print("TEST13 REPLAY QUEUE 6/6 without retry")
 sys.path.insert(0,str(base/"Online14"))
 import lobby
 lobby.run(ask,ctx,addr,sessions)
 sp.run([str(exe_test),"test15_room_menu","--nocapture"],env=dict(env,OT15_PANEL="1"),check=True,timeout=60)
 print("Rechecking pending entry, canonical title, duplicates, loaded split, restart, unchanged Elo OK")
finally:
 srv.terminate();srv.wait()
 os.chdir(base)
 tmp.cleanup()
