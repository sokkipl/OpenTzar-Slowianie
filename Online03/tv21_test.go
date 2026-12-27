package main
import("testing";"time";"crypto/sha256";"encoding/json";"net";"bufio";"strings";"path/filepath")
func TestDelay21(t *testing.T){
 for _,d:=range []int{-5,0,120,600}{
  g:=&game10{side:128,ranked:true,delay21:d,ids:[]string{"red","blue"}}
  g.open21()
  f:=g.feed
  if f.Delay!=300{t.Fatal("ranked delay")}
  at:=time.Now();f.cuts=[]cut21{{12,at.Add(300*time.Second),20}}
  if f.eligible(at.Add(300*time.Second-1),0)||!f.eligible(at.Add(300*time.Second),0){t.Fatal("cut")}
  if strings.Contains(string(f.header),"red")||!strings.Contains(string(f.header),"watch"){t.Fatal("header")}
  g.publish21(true)
 }
}
func TestPrivate21(t *testing.T){
 f:=feed21{show21:show21{Private:true},pin:sha256.Sum256([]byte("private password")),invite:map[string]bool{"ally":true}}
 if f.allowed("stranger","")||!f.allowed("ally","")||!f.allowed("other","private password"){t.Fatal("private")}
}
func TestReadOnly21(t *testing.T){
 old:=db.path;db.path=filepath.Join(t.TempDir(),"state")
 defer func(){db.path=old}()
 g:=&game10{side:128,ranked:true,ids:[]string{"red","blue"}}
 g.open21();defer g.spool.close();defer g.publish21(true)
 for i:=0;i<20;i++{if e:=g.spool.write([]byte("[0,[],[]]\n"));e!=nil{t.Fatal(e)}}
 g.publish21(false)
 h:=hub{busy:map[string]bool{}}
 a,b:=net.Pipe();defer b.Close()
 b.SetDeadline(time.Now().Add(3*time.Second))
 p:=&player{a,bufio.NewReader(a),make(chan []byte,2),make(chan struct{}),make(chan struct{})}
 done:=make(chan struct{})
 go func(){h.view21("guest",login{Match:g.feed.Match},p);close(done)}()
 var status []int
 if e:=json.NewDecoder(b).Decode(&status);e!=nil||len(status)!=2||status[0]!=-21{t.Fatal(status,e)}
 if _,e:=b.Write([]byte("{\"Tick\":1,\"Orders\":[1],\"Winner\":2}\n"));e!=nil{t.Fatal(e)}
 select{case <-done:case <-time.After(2*time.Second):t.Fatal("command accepted")}
 if h.busy["guest"]||g.feed.Viewers!=0||g.settled{t.Fatal("viewer cleanup")}
}
