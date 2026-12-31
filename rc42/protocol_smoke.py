from pathlib import Path
import tempfile,subprocess,ssl,socket,time,json,sys
exe=Path(sys.argv[1]).resolve()
for mode in ('0','255'):
 with tempfile.TemporaryDirectory() as d:
  import os
  env=dict(os.environ,OT_MULTI_PROFILE=mode)
  server=subprocess.Popen([str(exe),'-local10'],cwd=d,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
  try:
   cert=Path(d)/'cert.pem'
   for _ in range(100):
    if server.poll() is not None:raise RuntimeError(server.communicate()[0].decode())
    if cert.exists():
     try:
      ctx=ssl.create_default_context(cafile=str(cert))
      with socket.create_connection(('127.0.0.1',18762),timeout=1) as tcp:
       with ctx.wrap_socket(tcp,server_hostname='127.0.0.1'):pass
      break
     except OSError:pass
    time.sleep(.1)
   else:raise RuntimeError('No TLS server')
   for req in [
    {'Action':'join','Build':'OT-OLD','Profile':int(mode)},
    {'Action':'spectate','Build':'OT-1728-MULTI-RC1','Profile':int(mode)^1},
    ['resume09','nonexistent',0],
    ['resume09','nonexistent',0,'OT-1728-MULTI-RC1',int(mode)^1],
   ]:
    with socket.create_connection(('127.0.0.1',18762),timeout=3) as tcp:
     with ctx.wrap_socket(tcp,server_hostname='127.0.0.1') as tls:
      tls.sendall((json.dumps(req)+'\n').encode())
      response=json.loads(tls.makefile('rb').readline())
      assert response==[-42],(mode,req,response)
   print('TLS profile',mode,'negative checks PASS')
  finally:
   server.terminate()
   server.wait(timeout=10)
