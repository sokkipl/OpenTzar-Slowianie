package main
import(
 "bufio"
 "crypto/rand"
 "crypto/tls"
 "crypto/x509"
 "encoding/json"
 "io"
 "log"
 "net"
 "os"
 "time"
)
func bridge11(){
 host:=os.Getenv("OT11_HOST")
 ca:=os.Getenv("OT11_CA")
 if host==""{host="127.0.0.1:18762";ca="cert.pem"}
 cfg:=&tls.Config{MinVersion:tls.VersionTLS13}
 if ca!=""{
  b,e:=os.ReadFile(ca);cfg.RootCAs=x509.NewCertPool()
  if e!=nil||!cfg.RootCAs.AppendCertsFromPEM(b){log.Fatal("CA")}
 }
 l,e:=net.Listen("tcp4","127.0.0.1:0");if e!=nil{log.Fatal(e)}
 secret:=rand.Text()
 json.NewEncoder(os.Stdout).Encode([]any{l.Addr().(*net.TCPAddr).Port,secret})
 go func(){io.Copy(io.Discard,os.Stdin);l.Close()}()
 for{
  c,e:=l.Accept();if e!=nil{return}
  go func(){
   defer c.Close()
   c.SetReadDeadline(time.Now().Add(8*time.Second))
   r:=bufio.NewReader(c)
   k,e:=r.ReadSlice(10);if e!=nil||string(k)!=secret+"\n"{return}
   c.SetReadDeadline(time.Time{})
   remote,e:=tls.DialWithDialer(&net.Dialer{Timeout:8*time.Second},"tcp",host,cfg)
   if e!=nil{return}
   defer remote.Close()
   go func(){io.Copy(remote,r);remote.Close()}()
   io.Copy(c,remote)
  }()
 }
}
