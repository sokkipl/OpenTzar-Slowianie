// Test-only transport. One authenticated endpoint per Actions job.
// No remote destinations or commands are accepted from the network.
use iroh::{Endpoint, EndpointAddr, endpoint::presets};
use tokio::{net::{TcpListener,TcpStream},io::{AsyncReadExt,AsyncWriteExt},time::{sleep,timeout,Duration}};
use std::{path::Path, fs};
const ALPN:&[u8]=b"open-tzar-test28/1";
const GAME:&str="127.0.0.1:18762";
const CONTROL:&str="127.0.0.1:19000";
macro_rules! pump {
    ($sock:ident,$send:ident,$recv:ident) => {{
        let _=$sock.set_nodelay(true);
        let (mut r,mut w)=$sock.into_split();
        tokio::join!(async {
            let _=tokio::io::copy(&mut r,&mut $send).await;
            let _=$send.finish();
        },async {
            let _=tokio::io::copy(&mut $recv,&mut w).await;
            let _=w.shutdown().await;
        });
    }}
}
#[tokio::main(worker_threads=2)]
async fn main() {
    let node:usize=std::env::args().nth(1).unwrap().parse().unwrap();
    let count:usize=std::env::args().nth(2).unwrap().parse().unwrap();
    let ep=Endpoint::builder(presets::N0).clear_address_lookup().alpns(vec![ALPN.to_vec()]).bind().await.unwrap();
    timeout(Duration::from_secs(60),ep.online()).await.unwrap();
    let url=ep.addr().relay_urls().next().unwrap().to_string();
    fs::write("identity.tmp",format!("{}\n{}\n",ep.id(),url)).unwrap();
    fs::rename("identity.tmp",format!("public/peer{node}")).unwrap();
    while !Path::new("peers/ready").exists(){sleep(Duration::from_millis(100)).await;}
    let peers:Vec<_>=(0..count).map(|i|{
        let p=fs::read_to_string(format!("peers/peer{i}")).unwrap();
        let mut lines=p.lines();
        EndpointAddr::new(lines.next().unwrap().parse().unwrap()).with_relay_url(lines.next().unwrap().parse().unwrap())
    }).collect();
    if node==0 {
        while let Some(incoming)=ep.accept().await {
            let peers=peers.clone();
            tokio::spawn(async move {
                let Ok(c)=incoming.await else{return};
                let Some(i)=peers.iter().position(|p|p.id==c.remote_id()) else{return};
                if i==0 {return;}
                println!("authenticated worker {i}");
                let monitor=c.clone();
                tokio::spawn(async move {
                    loop {
                        for path in monitor.paths().iter() {
                            if path.is_selected() {
                                println!("PATH28 worker={} relay={} rtt_us={}", i,path.is_relay(),path.rtt().as_micros());
                            }
                        }
                        tokio::select! {
                            _=monitor.closed()=>break,
                            _=sleep(Duration::from_secs(5))=>(),
                        }
                    }
                });
                while let Ok((mut tx,mut rx))=c.accept_bi().await{
                    tokio::spawn(async move{
                        let Ok(port)=rx.read_u8().await else{return};
                        let dest=match port {0=>GAME,1=>CONTROL,_=>return};
                        let Ok(mut sock)=TcpStream::connect(dest).await else{return};
                        if port==1 {sock.write_all(&[i as u8]).await.unwrap();}
                        pump!(sock,tx,rx);
                    });
                }
                println!("disconnected {i}");
            });
        }
    } else {
        let c=timeout(Duration::from_secs(100),ep.connect(peers[0].clone(),ALPN)).await.unwrap().unwrap();
        let game=TcpListener::bind(GAME).await.unwrap();
        let ctrl=TcpListener::bind(CONTROL).await.unwrap();
        fs::write("connected","ok").unwrap();
        loop {
            let (sock,p)=tokio::select!{
                a=game.accept()=>(a.unwrap().0,0u8),
                a=ctrl.accept()=>(a.unwrap().0,1u8),
                _=c.closed()=>break,
            };
            let c=c.clone();
            tokio::spawn(async move{
                let (mut tx,mut rx)=c.open_bi().await.unwrap();
                tx.write_all(&[p]).await.unwrap();
                pump!(sock,tx,rx);
            });
        }
    }
}
