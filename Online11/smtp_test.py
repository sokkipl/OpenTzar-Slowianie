import ssl,socketserver,threading,queue,re,os,secrets
box=queue.Queue()
class SMTP(socketserver.StreamRequestHandler):
 def handle(self):
  def send(text):
   self.wfile.write(text.encode()+b'\r\n')
  send('220 localhost')
  while line:=self.rfile.readline():
   if line.startswith(b'EHLO'):send('250-localhost\r\n250 AUTH PLAIN')
   elif line.startswith(b'AUTH PLAIN'):send('235 accepted')
   elif line.startswith(b'RCPT TO:'):
    self.dest=re.search(rb'<(.*?)>',line)[1].decode()
    send('250 OK')
   elif line.startswith(b'DATA'):
    send('354 proceed')
    body=b''
    while (line:=self.rfile.readline()) not in (b'.\r\n',b''):body+=line
    code=re.search(rb'Kod: (\d{8})',body)[1].decode()
    box.put((self.dest,code));send('250 OK')
   elif line.startswith(b'QUIT'):send('221 bye');return
   else:send('250 OK')
def setup(ca):
 ctx=ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
 ctx.load_cert_chain(ca,'key.pem')
 listener=socketserver.ThreadingTCPServer(('127.0.0.1',0),SMTP)
 listener.socket=ctx.wrap_socket(listener.socket,server_side=True)
 threading.Thread(target=listener.serve_forever,daemon=True).start()
 os.environ.update(OT_SMTP_CA=ca,OT_SMTP_FROM='test@example.test',OT_SMTP_USER='ci',OT_SMTP_PASSWORD=secrets.token_urlsafe(20),OT_SMTP_ADDR='127.0.0.1:'+str(listener.server_address[1]))
 return listener
