package main
import (
 "bufio"
 "encoding/json"
 "fmt"
 "flag"
 "log"
 "net"
 "os"
 "os/exec"
 "path/filepath"
 "sync"
 "time"
 "math/rand/v2"
)
type player struct{ net.Conn; r *bufio.Reader; lines chan []byte; done chan struct{}; stop chan struct{} }
func (p *player) read(){
 defer close(p.done)
 for {
  line,err:=p.r.ReadSlice('\n')
  if err!=nil{return}
  select{case p.lines<-append([]byte(nil),line...): case <-p.stop:return; default:return}
 }
}
func(p *player) send(v any)error{
 p.SetWriteDeadline(time.Now().Add(5*time.Second))
 return json.NewEncoder(p.Conn).Encode(v)
}
func (p *player) close(){close(p.stop);p.Conn.Close()}
type lobby struct{sync.Mutex; q [10][]*player}
func (l *lobby) join(c net.Conn){
 p:=&player{c,bufio.NewReaderSize(c,131072),make(chan []byte,128),make(chan struct{}),make(chan struct{})}
 c.SetReadDeadline(time.Now().Add(8*time.Second))
 b,e:=p.r.ReadSlice('\n')
 var hello []json.RawMessage
 var version string
 var size int
 if e!=nil||json.Unmarshal(b,&hello)!=nil||len(hello)<2||json.Unmarshal(hello[0],&version)!=nil{p.close();return}
 if version=="resume09"{resume09(p,hello);return}
 if len(hello)!=2||(version!="OT176-02"&&version!="OT09")||json.Unmarshal(hello[1],&size)!=nil||size<1||size>4{p.close();return}
 c.SetReadDeadline(time.Time{})
 go p.read()
 l.Lock()
 key:=size;if version=="OT09"{key+=5}
 q:=l.q[key][:0]
 for _,a:=range l.q[key]{select{case <-a.done:a.close(); default:q=append(q,a)}}
 q=append(q,p)
 log.Printf("%dv%d: %d / %d",size,size,len(q),2*size)
 if len(q)==size*2{
  l.q[key]=nil
  l.Unlock()
  if version=="OT09"{play09(q)}else{play(q)}
  return
 }
 l.q[key]=q
 l.Unlock()
 select{case <-p.done:case <-time.After(5*time.Minute):case <-p.stop:return}
 l.Lock()
 defer l.Unlock()
 for i,a:=range l.q[key]{if a==p{l.q[key]=append(l.q[key][:i],l.q[key][i+1:]...);p.close();break}}
}
func play(q []*player){
 lost:=make(chan struct{},1)
 for _,p:=range q{
  go func(p *player){select{case <-p.done:select{case lost<-struct{}{}:default:};case <-p.stop:}}(p)
 }
 seed:=1+rand.IntN(999999999)
 defer func(){for _,p:=range q{p.close()};log.Print("Koniec meczu ",seed)}()
 for i,p:=range q{if p.send([]int{seed,len(q),i+1})!=nil{return}}
 log.Print("Start ",seed)
 var next time.Time
 for tick:=0;;tick++{
  timeout:=30*time.Second
  if tick==0{timeout=120*time.Second}
  deadline:=time.Now().Add(timeout)
  var hash string
  mismatch:=false
  batch:=make([]any,0)
  for i,p:=range q{
   var b []byte
   select{case b=<-p.lines:case <-lost:return;case <-p.done:return;case <-time.After(time.Until(deadline)):return}
   var parts []json.RawMessage
   var t int
   var h string
   var orders []json.RawMessage
   if json.Unmarshal(b,&parts)!=nil||len(parts)!=3||json.Unmarshal(parts[0],&t)!=nil||t!=tick||json.Unmarshal(parts[1],&h)!=nil||h==""||json.Unmarshal(parts[2],&orders)!=nil||orders==nil||len(orders)>64{return}
   if i>0&&h!=hash{mismatch=true}
   hash=h
   for _,o:=range orders{batch=append(batch,[]any{i+1,o})}
  }
  if mismatch {
   // Drain the entire turn first. A peer can still be writing when the
   // first two digests differ. Closing immediately can reset that socket.
   log.Print("Desync ",seed," krok ",tick)
   until:=time.Now().Add(3*time.Second)
   for _,a:=range q {
    a.SetDeadline(until)
    if err:=json.NewEncoder(a.Conn).Encode([]any{-1,[]any{}});err!=nil{
     log.Print("Desync notification failed: ",err)
    }
    if c,ok:=a.Conn.(*net.TCPConn);ok{c.CloseWrite()}
   }
   for _,a:=range q {<-a.done}
   return
  }
  time.Sleep(time.Until(next))
  next=time.Now().Add(50*time.Millisecond)
  for _,p:=range q{if p.send([]any{tick,batch})!=nil{return}}
 }
}
func serve(s net.Listener){
 l:=new(lobby)
 for{c,e:=s.Accept();if e!=nil{return};go l.join(c)}
}
func launch(folder string)error{
 exe,err:=os.Executable();if err!=nil{return err}
 base:=filepath.Dir(exe)
 source,err:=filepath.Abs(folder);if err!=nil{return err}
 if f,e:=os.Stat(source);e!=nil||!f.IsDir(){return fmt.Errorf("nie znaleziono folderu gry")}
 var games []*exec.Cmd
 for i:=1;i<=2;i++{
  root:=filepath.Join(base,fmt.Sprintf("Gracz%d",i))
  if err:=os.MkdirAll(root,0755);err!=nil{return err}
  cmd:=exec.Command(filepath.Join(base,"OpenTzar.exe"),"--skip-intro","--source",source,"--root",root,"--screen","Multiplayer")
  cmd.Dir=base
  cmd.Env=append(os.Environ(),"OT_SERVER=127.0.0.1")
  if err:=cmd.Start();err!=nil{return err}
  games=append(games,cmd)
 }
 fmt.Println("Wybierz 1v1 LAN w obu oknach gry. Nie zamykaj serwera.")
 var result error
 for _,cmd:=range games{if err:=cmd.Wait();err!=nil{result=err}}
 return result
}
func main(){
 host:=flag.String("bind","127.0.0.1","Prywatny adres IPv4")
 folder:=flag.String("duel","","Folder Tzara, start dwoch klientow")
 check:=flag.Bool("test",false,"Test lokalny")
 addr:=flag.String("secure","","TLS address");cert:=flag.String("cert","cert.pem","TLS certificate");key:=flag.String("key","key.pem","TLS key")
 remote:=flag.String("client","","TEST10 host:port");ca:=flag.String("ca","","CA");src:=flag.String("source",".","Game");harness:=flag.Bool("harness",false,"CI")
 local:=flag.Bool("local10",false,"TLS test")
 bridge:=flag.Bool("bridge",false,"Menu TLS")
 review:=flag.Bool("review",false,"Offline TEST12 moderation via stdin")
 flag.Parse()
 if *review{if err:=review12();err!=nil{log.Fatal(err)};return}
 if *bridge{bridge11();return}
 if *local{localMail=true;local10();return}
 if *remote!=""{client(*remote,*ca,*src,*harness);return}
 if *addr!=""{secure(*addr,*cert,*key);return}
 if *check{if e:=selftest();e!=nil{log.Fatal(e)};return}
 ip:=net.ParseIP(*host)
 if ip.To4()==nil||(!ip.IsLoopback()&&!ip.IsPrivate())||(*folder!=""&&*host!="127.0.0.1"){log.Fatal("Wymagany lokalny IPv4")}
 s,err:=net.Listen("tcp4",*host+":18761");if err!=nil{log.Fatal(err)}
 defer s.Close()
 log.Println("OpenTzar Server TEST09",s.Addr())
 if *folder!=""{go serve(s);if e:=launch(*folder);e!=nil{log.Fatal(e)}}else{serve(s)}
}
