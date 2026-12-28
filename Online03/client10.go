package main
import (
 "bufio"
 "crypto/rand"
 "crypto/tls"
 "crypto/x509"
 "encoding/json"
 "fmt"
 "io"
 "log"
 "net"
 "os"
 "os/exec"
 "path/filepath"
 "strings"
 "time"
)
func client(host,ca,source string,harness bool){
 var a login
 if json.NewDecoder(os.Stdin).Decode(&a)!=nil{log.Fatal("Błędne dane")}
 cfg:=&tls.Config{MinVersion:tls.VersionTLS13}
 if ca!=""{b,e:=os.ReadFile(ca);cfg.RootCAs=x509.NewCertPool();if e!=nil||!cfg.RootCAs.AppendCertsFromPEM(b){log.Fatal("CA")}}
 dial:=func()net.Conn{
 c,e:=tls.DialWithDialer(&net.Dialer{Timeout:8*time.Second},"tcp",host,cfg)
 if e!=nil{log.Fatal(e)}
 return c
 }
 if !harness&&(a.Action=="join"||a.Action=="back"){ c:=dial();check:=a;check.Action="board";c.SetDeadline(time.Now().Add(90*time.Second));json.NewEncoder(c).Encode(check);var rows []score;if json.NewDecoder(c).Decode(&rows)!=nil{log.Fatal("Odmowa logowania")};c.Close() }
 if a.Action=="register"||a.Action=="board"{
  c:=dial();defer c.Close()
  c.SetDeadline(time.Now().Add(90*time.Second))
  json.NewEncoder(c).Encode(a)
  var rows []score
  if json.NewDecoder(c).Decode(&rows)!=nil{log.Fatal("Odmowa. Sprawdź nick i hasło lub spróbuj później.")}
  fmt.Println("TOP 100    Elo  W  L")
  for i,r:=range rows{fmt.Println(i+1,r.Nick,r.Elo,r.W,r.L)}
  return
 }
 l,e:=net.Listen("tcp4","127.0.0.1:0");if e!=nil{log.Fatal(e)}
 defer l.Close()
 secret:=rand.Text()
 go func(){for{
  c,e:=l.Accept();if e!=nil{return}
  go func(){
   defer c.Close()
   c.SetReadDeadline(time.Now().Add(8*time.Second))
   r:=bufio.NewReader(c)
   k,e:=r.ReadSlice(10);if e!=nil||string(k)!=secret+"\n"{return}
   b,e:=r.ReadSlice(10);if e!=nil{return}
   c.SetReadDeadline(time.Time{})
   // Match the desktop bridge. A failed TLS retry must not terminate the
   // client process: closing this connection triggers the existing retry timer.
   remote,err:=tls.DialWithDialer(&net.Dialer{Timeout:8*time.Second},"tcp",host,cfg)
   if err!=nil{return}
   defer remote.Close()
   if string(b)==fmt.Sprintf("[\"OT09\",%d]\n",a.Size){
    if json.NewEncoder(remote).Encode(a)!=nil{return}
   }else if strings.HasPrefix(string(b),"[\"resume09\","){remote.Write(b)}else{return}
   go func(){io.Copy(remote,r);remote.Close()}()
   io.Copy(c,remote)
  }()
 }}()
 base,_:=os.Executable()
 base=filepath.Dir(base)
 cmd:=exec.Command(filepath.Join(base,"OpenTzar.exe"),"--skip-intro","--source",source,"--root",filepath.Join(base,"OT10-"+strings.ToLower(a.Nick)),"--screen","Multiplayer")
 if !harness{if e:=os.MkdirAll(filepath.Join(base,"OT10-"+strings.ToLower(a.Nick)),0700);e!=nil{log.Fatal(e)}}
 if harness{cmd=exec.Command(filepath.Join(base,"duel"),"ot04_duel","--nocapture","--test-threads=1")}
 cmd.Env=append(os.Environ(),fmt.Sprint("OT10_PORT=",l.Addr().(*net.TCPAddr).Port),"OT10_LOCAL="+secret,fmt.Sprint("SIZE=",a.Size))
 cmd.Stdout=os.Stdout;cmd.Stderr=os.Stderr
 if e:=cmd.Start();e!=nil{log.Fatal(e)}
 fmt.Println("PID",cmd.Process.Pid)
 if e:=cmd.Wait();e!=nil{log.Fatal(e)}
}
