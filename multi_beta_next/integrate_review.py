"""Generate exact-baseline public-only integration for evaluation; not a release."""
from pathlib import Path
import base64, hashlib, shutil, sys
root=Path(__file__).resolve().parent
repo=root.parent
engine=repo/'build-editor/src'
sha=lambda p: hashlib.sha256(p.read_bytes()).hexdigest()
def load(p,h):
    raw=p.read_bytes().replace(b'\r\n',b'\n')
    assert hashlib.sha256(raw).hexdigest()==h,(p,sha(p))
    return raw.decode('utf-8-sig')
def replace(s,a,b):
    assert s.count(a)==1,(a[:120],s.count(a))
    return s.replace(a,b)
pin='b5c168d22ac428ff15c743b963511242d7872935a66f9b61945e27b2337bf800'
cert=base64.b64decode((root/'public_cert.b64').read_text(),validate=False)
assert hashlib.sha256(cert).hexdigest()==pin
(root/'net/public-ca.der').write_bytes(cert)
p=engine/'Cargo.toml'
s=load(p,'e776a0179e41da5329c970453d2fecede0c59bd755483967398eadfe198b7419')
s=replace(s,'[dependencies]\n','[dependencies]\nopentzar-direct-transport = { path = "../../multi_beta_next/net", features = ["public-cert"] }\n')
p.write_text(s,encoding='utf-8')
p=engine/'src/online.rs'
s=load(p,'8917fb6f67462b64b83bb74ba7cfe9cf44130d24d7f5f10d5252928c6642f601')
s=s.replace('Receiver<Result<TcpStream,String>>','Receiver<Result<NetStream,String>>').replace('socket:Option<TcpStream>','socket:Option<NetStream>')
a=s.index('pub fn bridge()->crate::Result<TcpStream>{');b=s.index('fn connect_after',a)
s=s[:a]+'''pub enum NetStream {
    Plain(TcpStream),
    Direct(opentzar_direct_transport::DirectStream),
}
impl Read for NetStream {
    fn read(&mut self,buf:&mut[u8])->std::io::Result<usize>{match self{Self::Plain(s)=>s.read(buf),Self::Direct(s)=>s.read(buf)}}
}
impl Write for NetStream {
    fn write(&mut self,buf:&[u8])->std::io::Result<usize>{match self{Self::Plain(s)=>s.write(buf),Self::Direct(s)=>s.write(buf)}}
    fn flush(&mut self)->std::io::Result<()>{match self{Self::Plain(s)=>s.flush(),Self::Direct(s)=>s.flush()}}
}
impl NetStream {
    fn shutdown(&self,how:std::net::Shutdown)->std::io::Result<()>{match self{Self::Plain(s)=>s.shutdown(how),Self::Direct(s)=>s.shutdown(how)}}
    fn set_nonblocking(&self,b:bool)->std::io::Result<()>{match self{Self::Plain(s)=>s.set_nonblocking(b),Self::Direct(s)=>s.set_nonblocking(b)}}
    pub fn set_read_timeout(&self,d:Option<Duration>)->std::io::Result<()>{match self{Self::Plain(s)=>s.set_read_timeout(d),Self::Direct(s)=>s.set_read_timeout(d)}}
    pub fn set_write_timeout(&self,d:Option<Duration>)->std::io::Result<()>{match self{Self::Plain(s)=>s.set_write_timeout(d),Self::Direct(s)=>s.set_write_timeout(d)}}
}
// Public Internet transport is authenticated directly, without a helper process.
pub fn bridge()->crate::Result<NetStream>{
    Ok(NetStream::Direct(opentzar_direct_transport::connect_public(opentzar_direct_transport::PUBLIC_CA_DER)?))
}
'''+s[b:]
s=replace(s,'let result=(||->crate::Result<TcpStream>{','let result=(||->crate::Result<NetStream>{')
s=replace(s,'            Ok(stream)\n','            Ok(NetStream::Plain(stream))\n')
s=replace(s,'    let mut tmp=[0;8192];','''    // TLS Write may accept application bytes before encrypted bytes reach the
    // socket. Retry flush on subsequent frames, without losing accepted data.
    match stream.flush(){
        Ok(())=>{},
        Err(e) if e.kind()==std::io::ErrorKind::WouldBlock=>return Ok(None),
        Err(e)=>return Err(e.into()),
    }
    let mut tmp=[0;8192];''')
assert 'server.exe' not in s and '.spawn()?' not in s
p.write_text(s,encoding='utf-8')
# Panel's blocking writes must flush before waiting for a response.
p=engine/'src/panel11.rs'
s=load(p,'6903ea17f3926acb37e4f3d1e15900439dbb193bc0a175a2b6da45ebfac11c0e')
s=replace(s,'let _=writeln!(c,"{req}");','let _=writeln!(c,"{req}");let _=c.flush();')
s=replace(s,'writeln!(c,"{req}")?;\n    let mut line','writeln!(c,"{req}")?; c.flush()?;\n    let mut line')
s=replace(s,'c.write_all(&bytes)?;','c.write_all(&bytes)?; c.flush()?;')
p.write_text(s,encoding='utf-8')
# Only public launcher files are generated; do not touch private P1 server.
p=repo/'rc42/Portal.cs';s=load(p,'06df761030c1ccb09013046bb9d26dcd72a3611b8040e21556bdfc6061d2f41b')
s=replace(s,'Process service30,proxy30,client30;\n int port30;\n string secret30,token30,nick30;','Process client30;\n string token30,nick30;')
s=replace(s,'  if(Active30(proxy30))proxy30.StandardInput.Close();\n  End30(service30);','  // No local service or proxy process in the public launcher.')
a=s.index(' void Connect30(){');b=s.index(' static JavaScriptSerializer Serializer30',a)
s=s[:a]+''' void Connect30(){
  if(Environment.GetEnvironmentVariable("OT_PUBLIC_BETA")!="1")throw new IOException("Uruchom multiplayer z publicznego launchera.");
  NativeDirect.Probe();
  Directory.CreateDirectory(Data30);
 }
'''+s[b:]
a=s.index(' object Ask30(string data,byte[] proof){');b=s.index(' void CheckGame30()',a)
s=s[:a]+''' object Ask30(string data,byte[] proof){
  var answer=NativeDirect.Query(data,proof);
  if(answer=="[-42]")throw new IOException("Niezgodna wersja gry lub profil modów serwera.");
  if(answer=="[-3]")throw new IOException("Serwer odrzucił żądanie. Sprawdź dane i ważność sesji.");
  return Serializer30().Deserialize<object>(answer);
 }
'''+s[b:]
s=replace(s,'   if(String.IsNullOrEmpty(Host30)){p.EnvironmentVariables["OT11_HOST"]="127.0.0.1:18762";p.EnvironmentVariables["OT11_CA"]=CA30;}','   if(Environment.GetEnvironmentVariable("OT_PUBLIC_BETA")!="1")throw new IOException("Brak publicznego profilu multiplayer.");')
assert 'server.exe' not in s and '-bridge' not in s
out=repo/'package/src';out.mkdir(parents=True,exist_ok=True)
(out/'Portal.cs').write_text(s,encoding='utf-8-sig')
shutil.copyfile(root/'PairPublic.cs',out/'Pair.cs')
shutil.copyfile(root/'NativeDirect.cs',out/'NativeDirect.cs')
shutil.copyfile(root/'PublicBeta.cs',out/'PublicBeta.cs')
print("Generated public-only direct connection source; no server or executable payload packaged")
