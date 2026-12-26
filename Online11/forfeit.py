def walkover(req,ask,ctx):
 import socket,json,time
 def join(i):
  c=ctx.wrap_socket(socket.create_connection(('127.0.0.1',18762),timeout=10),server_hostname='127.0.0.1')
  c.sendall(json.dumps(req(i,'join',Mode='ranked',Size=1)).encode()+b'\n')
  return c
 x=join(2);y=join(3)
 a=x.makefile('rb');b=y.makefile('rb')
 assert json.loads(a.readline())[0]==json.loads(b.readline())[0]
 def send(c,t):
  c.sendall(json.dumps(dict(Tick=t,Hash='a'*64)).encode()+b'\n')
 send(x,0);send(y,0)
 assert a.readline()==b.readline()
 before=time.monotonic();a.close();x.close()
 while True:
  row=json.loads(b.readline())
  if row[0]==-6:
   assert row[1] in (1,2)
   break
  assert row[0]<1350
  send(y,row[0]+1)
 elapsed=time.monotonic()-before
 assert 59.9<=elapsed<68,elapsed
 b.close();y.close()
 assert ask(req(2,'join',Mode='ranked',Size=1))==[-7]
 print("Forfeit after",round(elapsed,2),"s, ranked cooldown OK")
