import os,subprocess as sp,sys,json,time,ssl,socket,secrets,signal
from pathlib import Path
base=Path.cwd()
exe=str(base/('server.exe' if os.name=='nt' else 'server'))
root=base/'cases'/'tls'
root.mkdir(parents=True,exist_ok=True)
import tempfile
tmp=tempfile.TemporaryDirectory()
os.chdir(tmp.name)
sp.run(['openssl','req','-x509','-newkey','rsa:2048','-keyout','key.pem','-out','cert.pem','-days','1','-nodes','-subj','/CN=localhost','-addext','subjectAltName=IP:127.0.0.1'],check=True,stderr=sp.DEVNULL)
addr='127.0.0.1:18762'
ca=os.path.abspath('cert.pem')
ctx=ssl.create_default_context(cafile=ca)
def start():
 p=sp.Popen([exe,'-secure',addr])
 time.sleep(.5)
 assert p.poll()==None
 return p
import smtp_test,forfeit
mailserver=smtp_test.setup(ca)
srv=start()
pw=secrets.token_urlsafe(24)
def req(i,act='board',**kw):
 return dict(Nick=f'Test{i}',Password=pw,Action=act,**kw)
def ask(d):
 with ctx.wrap_socket(socket.create_connection(('127.0.0.1',18762),timeout=10),server_hostname='127.0.0.1') as c:
  c.sendall(json.dumps(d).encode()+b'\n')
  return json.loads(c.makefile('rb').readline())
children=[]
def game(n,mode,room='',restart=False):
 limit=1800 if restart else 200
 folder=root/(mode+str(n))
 folder.mkdir(exist_ok=True)
 def spawn(i,back=False):
  f=folder/(str(i)+('b' if back else '')+'.log')
  with f.open('w') as log:
   p=sp.Popen([exe,'-client',addr,'-ca',ca,'-harness'],stdin=sp.PIPE,cwd=folder,stdout=log,stderr=sp.STDOUT,env=dict(os.environ,OT_NET_TEST='1',OT_LIMIT=str(limit),OT10_END='1'))
   children.append(p)
   p.stdin.write(json.dumps(req(i,'back' if back else 'join',Size=n,Mode=mode,Room=room,Civ=i%4+1,Team=(i%2+1 if room else 0))).encode())
   p.stdin.close()
  return p,f
 group=[]
 for i in range(2*n):
  group.append(spawn(i))
  time.sleep(.15)
 if restart:
  p,f=group[0]
  deadline=time.monotonic()+115
  while 'CLOCK 1560 ' not in f.read_text():
   assert time.monotonic()<deadline and p.poll()==None,f.read_text()[-500:]
   time.sleep(.05)
  pid=int(f.read_text().split('PID ')[1].split()[0])
  os.kill(pid,signal.SIGTERM)
  assert p.wait(timeout=5)!=0
  time.sleep(1)
  group[0]=spawn(0,True)
 for p,f in group:
  assert p.wait(timeout=45)==0,f.read_text()[-800:]
  assert 'TEAM ' in f.read_text()
  if room:
   row=next(l for l in f.read_text().splitlines() if 'TEAM ' in l)
   for i in range(2*n):assert f'(Some("Test{i}"), {i%2+1}, Some({i%4+1}))' in row,row
 traces=[p.read_bytes() for p in folder.glob('trace*-false.txt')]
 assert len(traces)==2*n and len(set(traces))==1 and len(traces[0].splitlines())==limit
 print(mode,n,limit,'restart',restart,'traces',len(traces),'OK')
 time.sleep(.5)
try:
 def code(i,op):
  email=f'test{i}@example.test'
  assert ask(dict(req(i,op),Email=email))==[1]
  dest,v=smtp_test.box.get(timeout=10)
  assert dest==email
  return dict(Email=email,Code=v)
 for i in range(40):
  data=code(i,'verify')
  assert ask(dict(req(i,'register'),**data))==[]
 import concurrent.futures as cf,threading
 barrier=threading.Barrier(40)
 def burst(i):
  barrier.wait(timeout=20)
  starttime=time.monotonic()
  assert ask(req(i,"login"))["Session"]
  return time.monotonic()-starttime
 with cf.ThreadPoolExecutor(40) as pool:
  times=sorted(pool.map(burst,range(40)))
 print("BURST 40/40 login seconds median p95 max",times[19],times[37],times[-1])
 old=ask(req(7,'login'))['Session']
 newpw=secrets.token_urlsafe(25)
 reset=dict(req(7,'reset'),**code(7,'forgot'),Password=newpw)
 assert ask(dict(reset,Code='invalid'))==[-3]
 assert ask(reset)==[] and ask(reset)==[-3]
 assert ask(req(7))==[-3] and ask(dict(req(7),Session=old))==[-3]
 assert ask(dict(req(7),Password=newpw))==[]
 assert ask(dict(req(7,'reset'),**code(7,'forgot')))==[]
 print("Verified mail via SMTP TLS; wrong, reused codes, old password and session rejected")
 os.environ.update(OT11_HOST=addr,OT11_CA=ca,OT11_CI_PW=pw)
 sp.run([str(base/('duel.exe' if os.name=='nt' else 'duel')),'panel11::tests::','--test-threads=1','--nocapture'],check=True,timeout=45)
 sp.run([str(base/('duel.exe' if os.name=='nt' else 'duel')),'panel11::tests12::','--test-threads=1','--nocapture'],check=True,timeout=60)
 assert ask(dict(Action="overall"))==[]
 assert ask(dict(Action="submit"))==[-3]
 del os.environ['OT11_CI_PW']
 for a in [dict(req(0,'register'),Nick='tEsT0'),dict(req(0),Password=pw+'!'),req(1,'join',Mode='ranked',Room='private123456',Size=1),req(1,'join',Size=5,Mode='normal'),req(2,'back')]:
  assert ask(a)==[-3]
 print('Duplicate, wrong password, private ranked, 5v5 and stale resume rejected')
 game(2,'normal','PrivateInvite123')
 assert ask(req(3))==[]
 game(3,'normal')
 assert ask(req(4))==[]
 game(1,'ranked')
 token=ask(req(0,"login"))["Session"]
 history=ask(dict(Nick="Test0",Action="history",Session=token))
 assert history[0]["Replay"] and history[0]["Ranked"]
 with ctx.wrap_socket(socket.create_connection(("127.0.0.1",18762),timeout=10),server_hostname="127.0.0.1") as replay:
  replay.sendall(json.dumps(dict(Action="watch",Nick="Test0",Session=token,Match=history[0]["Match"])).encode()+b"\n")
  rows=[json.loads(x) for x in replay.makefile("rb")]
  assert rows[0][3]=="watch" and rows[-1]==[-9] and len(rows)==202
 print("TEST16 authenticated replay 200 frames OK")
 board=ask(req(4))
 print(board)
 assert sorted(x['Elo'] for x in board)==[984,1016]
 game(4,'ranked',restart=True)
 board=ask(req(5));print(board)
 assert len(board)==8 and sum(x['W'] for x in board)==sum(x['L'] for x in board)==5 and sum(x['Elo'] for x in board)==8000
 assert pw not in Path('accounts11.json').read_text()
 pair=[]
 for nick in ("Test5","Test6"):
  pair.append(sp.Popen([str(base/("duel.exe" if os.name=="nt" else "duel")),"menu11_extra::pair11","--nocapture","--test-threads=1"],stdout=sp.PIPE,env=dict(os.environ,OT11_PLAYER=nick,OT11_CI_PW=pw),text=True))
 starts=[]
 for client in pair:
  output=client.communicate(timeout=50)[0]
  assert client.returncode==0 and "PAIR11 " in output,output
  starts.append(output.split('PAIR11 ')[1].splitlines()[0].split())
 assert starts[0][0]==starts[1][0] and sorted(x[1] for x in starts)==['1','2']
 print("Menu login, TOP 100 paging, both players entered same seed",starts)
 forfeit.walkover(req,ask,ctx)
 new=ask(req(6))
 for nick,field in [('Test2','L'),('Test3','W')]:
  def score(rows):return next(r[field] for r in rows if r['Nick']==nick)
  assert score(new)==score(board)+1
 board=new
 srv.terminate();srv.wait()
 run=json.loads(Path('accounts11.json').read_text())['test8']['Solo'][0]
 sp.run([exe,'-review'],input=json.dumps(dict(Action='approve',Nick='Test8',ID=run['ID'],Digest=run['Digest'])),text=True,check=True)
 srv=start()
 assert ask(dict(Action="overall"))[0]['Points']==200
 assert ask(dict(Action="records",Run=run))[0]['Score']==123
 assert ask(dict(Action="catalog",Kind=0))[0]['Title']=='Kasztel'
 print('SOLO public read after approval OK')
 assert ask(req(2,'join',Mode='ranked',Size=1))==[-7]
 assert board==ask(req(6))
 print('PERSISTENCE OK')
finally:
 for p in children:
  if p.poll()==None:p.kill()
 srv.terminate();srv.wait()
 os.chdir(base)
 tmp.cleanup()
