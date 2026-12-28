"""Use an in-process SMTP test double. No connection leaves loopback."""
import re,queue,threading,socketserver
from pathlib import Path
exec(Path('Online29/lifecycle.py').read_text().split('def create():')[0])
inbox=queue.Queue()

class Mail(socketserver.StreamRequestHandler):
    def handle(self):
        def answer(msg):
            self.wfile.write(msg+b'\r\n')
        answer(b'220 localhost')
        while line:=self.rfile.readline():
            op=line.strip().split()[0]
            if op==b'EHLO':
                answer(b'250-localhost')
                answer(b'250 AUTH PLAIN')
            elif op==b'AUTH':answer(b'235 OK')
            elif op in (b'MAIL',b'RCPT'):
                assert b'example.test' in line
                answer(b'250 OK')
            elif op==b'DATA':
                answer(b'354 go')
                body=b''
                while True:
                    line=self.rfile.readline()
                    if line==b'.\r\n':break
                    assert line
                    body+=line
                assert b'To: qa@example.test' in body
                code=re.search(rb'Kod: ([0-9]{8})',body).group(1).decode()
                answer(b'250 accepted')
                inbox.put(code)
            elif op==b'QUIT':
                answer(b'221 closing')
                return
            else:raise RuntimeError('unexpected SMTP verb')

class LocalMail(socketserver.TCPServer):
    def get_request(self):
        conn,addr=super().get_request()
        conn.settimeout(8)
        return smtp.wrap_socket(conn,server_side=True),addr

try:
    boot(True)
    stop()
    smtp=ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
    smtp.load_cert_chain(str(path/'cert.pem'),str(path/'key.pem'))
    with LocalMail(('127.0.0.1',0),Mail) as mail:
        threading.Thread(target=mail.serve_forever,daemon=True).start()
        os.environ.update(OT_SMTP_USER='test',OT_SMTP_PASSWORD=secrets.token_urlsafe(24),
            OT_SMTP_FROM='mail@example.test',OT_SMTP_CA=str(path/'cert.pem'),
            OT_SMTP_ADDR='127.0.0.1:'+str(mail.server_address[1]))
        boot()
        email='qa@example.test'
        assert request(0,'verify',Email=email)==[1]
        assert request(0,'register',Email=email,Code=inbox.get(timeout=10))==[]
        old=request(0,'login')['Session']
        print('SMTP29 email verification and login via local TLS mailbox')
        assert request(0,'forgot',Email=email)==[1]
        pw=secrets.token_urlsafe(28)
        code=inbox.get(timeout=10)
        assert request(0,'reset',Email=email,Code=code)==[]
        assert request(0,'board',Session=old)==[-3]
        assert request(0,'reset',Email=email,Code=code)==[-3]
        assert request(0,'login')['Session']!=old
        stop()
        boot()
        assert request(0,'login')['Session']
        assert not (path/'skrzynka-testowa.txt').exists()
        mail.shutdown()
        print('PASS29_MAIL reset, single use, session invalidation, login after restart')
finally:
    if proc is not None:stop()
