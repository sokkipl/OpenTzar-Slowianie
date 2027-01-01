//! Public-client direct TLS transport. No local listener, server process,
//! process creation or executable download. This module owns only an outbound
//! TLS connection. The existing public server and application protocol stay unchanged.
use rustls::{ClientConfig, ClientConnection, RootCertStore, StreamOwned, pki_types::{CertificateDer, ServerName}};
use sha2::{Digest, Sha256};
use std::{io::{self, BufRead, BufReader, Read, Write}, net::{IpAddr, Ipv4Addr, SocketAddr, TcpStream}, sync::Arc, time::Duration};

const PUBLIC_ENDPOINT: SocketAddr = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(89,25,136,208)),18762);
const PUBLIC_PIN: [u8;32] = [0xb5,0xc1,0x68,0xd2,0x2a,0xc4,0x28,0xff,0x15,0xc7,0x43,0xb9,0x63,0x51,0x12,0x42,0xd7,0x87,0x29,0x35,0xa6,0x6f,0x9b,0x61,0x94,0x5e,0x27,0xb2,0x33,0x7b,0xf8,0x00];
const CONNECT_TIMEOUT: Duration = Duration::from_secs(8);
const MAX_PROOF: usize = 2_000_000;
const MAX_REQUEST: usize = 4_000_000;
const MAX_RESPONSE: usize = 220_000_000;

fn invalid(message: &'static str)->io::Error { io::Error::new(io::ErrorKind::InvalidData,message) }
fn config(cert: &[u8], pin: [u8;32])->io::Result<Arc<ClientConfig>> {
    // Pin the exact public certificate before using it as a narrowly scoped trust
    // anchor; no OS root store is changed. Standard WebPKI verification still
    // validates hostname/IP, time, certificate and handshake signatures.
    let actual: [u8;32] = Sha256::digest(cert).into();
    if actual != pin { return Err(invalid("Certificate pin does not match approved public server")); }
    let mut roots=RootCertStore::empty();
    roots.add(CertificateDer::from(cert.to_vec())).map_err(|_|invalid("Invalid trust anchor"))?;
    let provider=Arc::new(rustls::crypto::ring::default_provider());
    let cfg=ClientConfig::builder_with_provider(provider)
        .with_protocol_versions(&[&rustls::version::TLS13])
        .map_err(|_|invalid("TLS 1.3 unavailable"))?
        .with_root_certificates(roots).with_no_client_auth();
    Ok(Arc::new(cfg))
}

pub struct DirectStream(StreamOwned<ClientConnection,TcpStream>);
impl DirectStream {
    /// Abrupt socket close for disconnect handling, including local transport tests.
    pub fn shutdown(&self, how: std::net::Shutdown)->io::Result<()> {self.0.sock.shutdown(how)}
    pub fn set_nonblocking(&self, value: bool)->io::Result<()> {self.0.sock.set_nonblocking(value)}
    pub fn set_read_timeout(&self,value:Option<Duration>)->io::Result<()> {self.0.sock.set_read_timeout(value)}
    pub fn set_write_timeout(&self,value:Option<Duration>)->io::Result<()> {self.0.sock.set_write_timeout(value)}
}
impl Read for DirectStream {fn read(&mut self, buf:&mut[u8])->io::Result<usize>{self.0.read(buf)}}
impl Write for DirectStream {
    fn write(&mut self,buf:&[u8])->io::Result<usize>{ self.0.write(buf) }
    fn flush(&mut self)->io::Result<()> { self.0.flush() }
}
fn connect(addr:SocketAddr, cert:&[u8],pin:[u8;32])->io::Result<DirectStream> {
    let conf=config(cert,pin)?;
    let server_name=ServerName::IpAddress(addr.ip().into());
    let mut socket=TcpStream::connect_timeout(&addr,CONNECT_TIMEOUT)?;
    socket.set_nodelay(true)?;
    socket.set_read_timeout(Some(CONNECT_TIMEOUT))?;
    socket.set_write_timeout(Some(CONNECT_TIMEOUT))?;
    let mut conn=ClientConnection::new(conf,server_name).map_err(|_|invalid("TLS setup failed"))?;
    while conn.is_handshaking(){conn.complete_io(&mut socket)?;}
    if conn.protocol_version()!=Some(rustls::ProtocolVersion::TLSv1_3){return Err(invalid("TLS protocol mismatch"));}
    socket.set_read_timeout(Some(Duration::from_secs(155)))?;
    socket.set_write_timeout(Some(Duration::from_secs(15)))?;
    Ok(DirectStream(StreamOwned::new(conn,socket)))
}
/// Production entry point is fixed to our approved public endpoint and pinned
/// certificate. The certificate bytes are public and must be obtained and
/// independently verified before release; no unauthenticated fallback.
pub fn connect_public(public_cert_der:&[u8])->io::Result<DirectStream>{
    let now=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(|_|invalid("Invalid system time"))?.as_secs();
    if !(1798805605..1801397605).contains(&now){return Err(invalid("Pinned trust anchor is outside its validity interval"));}
    connect(PUBLIC_ENDPOINT,public_cert_der,PUBLIC_PIN)
}
fn query(mut stream:DirectStream,request:&[u8],proof:&[u8])->io::Result<Vec<u8>> {
    if request.is_empty() || request.len()>MAX_REQUEST || request.contains(&b'\n') || request.contains(&b'\r') || proof.len()>MAX_PROOF {
        return Err(invalid("Invalid application frame size"));
    }
    stream.write_all(request)?;
    stream.write_all(b"\n")?;
    stream.write_all(proof)?;
    stream.flush()?;
    let mut reader=BufReader::new(stream).take((MAX_RESPONSE+1) as u64);
    let mut result=Vec::new();
    if reader.read_until(b'\n',&mut result)?==0 || result.len()>MAX_RESPONSE || !result.ends_with(b"\n"){
        return Err(invalid("Incomplete or oversized server response"));
    }
    result.pop();
    Ok(result)
}
pub fn query_public(cert:&[u8],request:&[u8],proof:&[u8])->io::Result<Vec<u8>>{
    query(connect_public(cert)?,request,proof)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rustls::{ServerConfig,ServerConnection,pki_types::{PrivateKeyDer,PrivatePkcs8KeyDer}};
    use std::{net::TcpListener,thread};
    const CERT:&[u8]=include_bytes!("../tests/fixtures/cert.der");
    const KEY:&[u8]=include_bytes!("../tests/fixtures/key.der");
    fn fingerprint()->[u8;32]{Sha256::digest(CERT).into()}
    fn fixture(ip:Ipv4Addr)->(SocketAddr,thread::JoinHandle<io::Result<Vec<u8>>>) {
        let listener=TcpListener::bind((ip,0)).unwrap();
        let addr=listener.local_addr().unwrap();
        let cfg=Arc::new(ServerConfig::builder_with_provider(Arc::new(rustls::crypto::ring::default_provider()))
            .with_protocol_versions(&[&rustls::version::TLS13]).unwrap().with_no_client_auth()
            .with_single_cert(vec![CertificateDer::from(CERT.to_vec())],PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(KEY.to_vec()))).unwrap());
        (addr,thread::spawn(move||{
            let (sock,_)=listener.accept()?;
            sock.set_read_timeout(Some(Duration::from_secs(5)))?;
            sock.set_write_timeout(Some(Duration::from_secs(5)))?;
            let mut s=BufReader::new(StreamOwned::new(ServerConnection::new(cfg).map_err(|_|invalid("fixture config"))?,sock));
            let mut data=Vec::new();
            s.read_until(b'\n',&mut data)?;
            if data.is_empty(){return Err(invalid("No authenticated application data"));}
            let mut proof=[0;3];s.read_exact(&mut proof)?;data.extend(proof);
            s.get_mut().write_all(b"[1,2,3]\n")?;s.get_mut().flush()?;
            Ok(data)
        }))
    }
    #[test] fn exact_pin_tls13_and_authenticated_frame(){
        let (addr,t)=fixture(Ipv4Addr::LOCALHOST);
        let conn=connect(addr,CERT,fingerprint()).unwrap();
        assert_eq!(query(conn,b"{\"Action\":\"fixture\"}",b"abc").unwrap(),b"[1,2,3]");
        assert_eq!(t.join().unwrap().unwrap(),b"{\"Action\":\"fixture\"}\nabc");
    }
    #[test] fn rejects_wrong_pin_before_network(){
        let err=match connect(SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST),1),CERT,[0;32]){Ok(_)=>panic!("wrong pin accepted"),Err(e)=>e};
        assert_eq!(err.kind(),io::ErrorKind::InvalidData);
    }
    #[test] fn rejects_wrong_server_name_before_application_data(){
        let (addr,t)=fixture(Ipv4Addr::new(127,0,0,2));
        assert!(connect(addr,CERT,fingerprint()).is_err());
        assert!(t.join().unwrap().is_err());
    }
    #[test] fn rejects_plaintext_endpoint(){
        let listener=TcpListener::bind((Ipv4Addr::LOCALHOST,0)).unwrap();
        let addr=listener.local_addr().unwrap();
        let t=thread::spawn(move||{let (mut s,_)=listener.accept().unwrap();s.write_all(b"No TLS\n").unwrap();});
        assert!(connect(addr,CERT,fingerprint()).is_err());t.join().unwrap();
    }
}

// Production callers link this same transport statically in the game and use
// the small native library interface in the managed launcher. Neither starts
// a local server or listens on a local port.
#[cfg(feature="public-cert")]
pub const PUBLIC_CA_DER:&[u8]=include_bytes!("../public-ca.der");

#[cfg(feature="public-cert")]
pub fn public_probe()->io::Result<()> {
    connect_public(PUBLIC_CA_DER).map(|_|())
}

#[cfg(feature="public-cert")]
mod ffi {
    use super::*;
    use std::{panic::{catch_unwind,AssertUnwindSafe},ptr,slice};
    // Return codes: 0 OK, 1 invalid argument, 2 authenticated transport error,
    // 3 unexpected panic. No private request contents are logged.
    #[unsafe(no_mangle)]
    pub extern "C" fn otnet_probe()->i32 {
        match catch_unwind(public_probe) { Ok(Ok(()))=>0,Ok(Err(_))=>2,Err(_)=>3 }
    }
    /// The caller owns valid buffers for the specified lengths for the
    /// duration of the call; release non-null result only with otnet_free.
    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn otnet_query(request:*const u8,request_len:usize,proof:*const u8,proof_len:usize,out:*mut *mut u8,out_len:*mut usize)->i32 {
        if out.is_null() || out_len.is_null(){return 1;}
        unsafe{*out=ptr::null_mut();*out_len=0;}
        if request.is_null() || request_len==0 || request_len>MAX_REQUEST || proof_len>MAX_PROOF || (proof_len!=0 && proof.is_null()){return 1;}
        let ret=catch_unwind(AssertUnwindSafe(||{
            let request=unsafe{slice::from_raw_parts(request,request_len)};
            let proof=if proof_len==0 {&[][..]}else{unsafe{slice::from_raw_parts(proof,proof_len)}};
            query_public(PUBLIC_CA_DER,request,proof)
        }));
        match ret {
            Ok(Ok(bytes))=>{
                let mut owned=bytes.into_boxed_slice();
                unsafe{*out_len=owned.len();*out=owned.as_mut_ptr();}
                std::mem::forget(owned);0
            },
            Ok(Err(_))=>2,Err(_)=>3,
        }
    }
    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn otnet_free(data:*mut u8,len:usize) {
        if !data.is_null() {unsafe{drop(Box::from_raw(ptr::slice_from_raw_parts_mut(data,len)));}}
    }
}
