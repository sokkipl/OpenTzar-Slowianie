"""Two independent native game instances vs two AI seats on a local TLS test server."""
from pathlib import Path
import tempfile,subprocess as sp,os,json,ssl,socket,secrets,time
base=Path.cwd()
with tempfile.TemporaryDirectory() as d:
 p=Path(d)
 server=sp.Popen([base/'server','-local10'],cwd=d)
 clients=[]
 try:
  time.sleep(1)
  ca=str(p/'cert.pem')
  ctx=ssl.create_default_context(cafile=ca)
  keys={}
  def query(i,a,**kw):
   with ctx.wrap_socket(socket.create_connection(('127.0.0.1',18762),timeout=15),server_hostname='127.0.0.1') as c:
    req=dict(Nick=f'Guest{i}',Action=a,Session=keys.get(i,''),**kw)
    c.sendall(json.dumps(req).encode()+b'\n')
    return json.loads(c.makefile('rb').readline())
  pw=secrets.token_urlsafe(27)
  for i in range(3):
   email=f'guest{i}@example.test'
   assert query(i,'verify',Email=email)==[1]
   time.sleep(.15)
   code=json.loads((p/'skrzynka-testowa.txt').read_text().splitlines()[-1])[2]
   assert query(i,'register',Email=email,Password=pw,Code=code)==[]
   keys[i]=query(i,'login',Password=pw)['Session']
  settings=dict(Players=4,Pop=150,Fog=True,Cliffs=True,Shape=3,Limit=30,Level=2,Resources=1,Terrain=1)
  room=query(0,'create',Side=192,Room=secrets.token_urlsafe(18),Config=settings)['ID']
  assert 'Message' in query(1,'enter',Match=room)
  query(0,'invite',Match=room,Target='Guest1')
  assert query(1,'rooms')[0]['Invited'] and not query(2,'rooms')[0]['Invited']
  query(1,'enter',Match=room)
  query(0,'chat',Match=room,Target='Gotowi?')
  assert query(1,'poll',Match=room)['Chat']==['guest0 • Gotowi?']
  query(1,'friend',Target='Guest0')
  assert query(1,'contacts')[0]['Nick']=='Guest0'
  query(1,'ignore',Target='Guest2')
  query(2,'hall',Target='test')
  assert query(1,'hall')==[] and len(query(0,'hall'))==1
  settings['Bots']=[dict(Team=2,Civ=3,AI=2),dict(Team=2,Civ=4,AI=1)]
  assert query(0,'change',Kind=4,Side=192,Config=settings,Match=room)['Config']['Bots']==settings['Bots']
  for i in range(2):assert query(i,'ready',Match=room)['Start']==bool(i)
  for i in range(2):
   work=p/str(i);work.mkdir()
   env=dict(os.environ,OT11_HOST='127.0.0.1:18762',OT11_CA=ca,OT10_PORT='1',SIZE='2',OT_NET_TEST='1',OT_LIMIT='200',OT10_END='1')
   proc=sp.Popen([base/'duel','ot04_duel','--nocapture'],env=env,cwd=work,stdin=sp.PIPE,stdout=open(work/'log','wb'),stderr=sp.STDOUT)
   proc.stdin.write(json.dumps(dict(Nick=f'Guest{i}',Action='join',Mode='normal',Match=room,Size=2,Session=keys[i])).encode()+b'\n')
   proc.stdin.close(); clients.append(proc)
  for i,proc in enumerate(clients):
   status=proc.wait(timeout=55)
   log=(p/str(i)/'log').read_text()
   assert status==0 and 'SERVER CONFIRMED' in log and 'TAKEOVER 0 3 true' in log and 'TAKEOVER 0 4 true' in log, log[-1550:]
  assert next((p/'0').glob('trace*')).read_bytes()==next((p/'1').glob('trace*')).read_bytes()
  assert query(1,'board')==[] and query(0,'glory')==[]
  assert query(1,'history')[0]['Replay']
  assert query(2,'tv21')==[]
  print('PASS31 TLS, invitation, chat, blocking, friends, map options, AI 2v2, identical states, replay and ranking isolation')
 finally:
  for c in clients:
   if c.poll() is None:c.kill()
  server.terminate();server.wait()
