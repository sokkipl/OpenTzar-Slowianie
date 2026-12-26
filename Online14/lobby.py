def run(ask,ctx,addr,sessions):
 import socket,json
 def req(i,act,**kw):return dict(Action=act,Session=sessions[i],Nick=f'Test{i}',**kw)
 def a(i,op,**kw):return ask(req(i,op,**kw))
 r=a(0,"create",Room="Private123456",Side=192,Size=1,Civ=4)
 k=r["ID"]
 assert "Private123456" not in str(a(1,"rooms"))
 assert "Message" in a(1,"enter",Match=k)
 a(0,"invite",Target="Test1",Match=k)
 assert len(a(1,"enter",Match=k,Civ=2)["Players"])==2
 assert "Test".lower() in a(1,"chat",Target="hello",Match=k)["Chat"][0]
 assert not a(1,"ready",Match=k)["Start"]
 assert a(0,"ready",Match=k)["Start"]
 clients=[]
 for i in [0,1]:
  c=ctx.wrap_socket(socket.create_connection(('127.0.0.1',18762),timeout=10),server_hostname='127.0.0.1')
  c.sendall(json.dumps(req(i,"join",Mode="normal",Size=1,Match=k)).encode()+b'\n')
  clients.append(c)
 rows=[json.loads(c.makefile('rb').readline()) for c in clients]
 assert rows[0][0]==rows[1][0] and rows[0][6]==192 and rows[0][7]==rows[1][7] and all(x[7][x[2]-1]==i+1 for i,x in enumerate(rows)),rows[0][6:]
 for c in clients:c.close()
 print("TEST15 private invite, chat, ready, colors and start OK")
 a(3,'friend',Target="Test2")
 assert a(3,'contacts')[0]['Nick']=='Test2'
 a(3,'portrait')
 assert a(3,'stats')[0]['Avatar']==1
 print("TEST16 contacts and portrait OK")
