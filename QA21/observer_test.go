package main

import(
 "testing"
 "time"
 "path/filepath"
 "net"
 "bufio"
 "encoding/json"
 "fmt"
 "strings"
 "io"
)

type probe21 struct{net.Conn;r *bufio.Reader;done chan struct{}}
func probeTV21(h *hub,f *feed21,id string)probe21{
 a,b:=net.Pipe()
 b.SetDeadline(time.Now().Add(10*time.Second))
 c:=probe21{b,bufio.NewReader(b),make(chan struct{})}
 p:=&player{a,bufio.NewReader(a),make(chan []byte,8),make(chan struct{}),make(chan struct{})}
 go func(){h.view21(id,login{Match:f.Match},p);close(c.done)}()
 return c
}
func(c probe21)read(t *testing.T)string{
 t.Helper()
 l,e:=c.r.ReadString(10);if e!=nil{t.Fatal(e)}
 return strings.TrimSpace(l)
}
func(c probe21)stop(){c.Close();<-c.done}
func TestQueues21(t *testing.T){
 h:=hub{busy:map[string]bool{}}
 games:=make([]game10,3)
 for i:=range games{
  g:=&games[i]
  g.side=128;g.ids=[]string{"a","b"};g.ranked=true;g.open21();defer g.publish21(true)
 }
 var seats []probe21
 for i:=0;i<40;i++{
  v:=probeTV21(&h,games[i/15].feed,fmt.Sprintf("viewer%d",i))
  if !strings.HasPrefix(v.read(t),"[-21,"){t.Fatal("failed admission",i)}
  seats=append(seats,v)
 }
 extra:=probeTV21(&h,games[0].feed,"extra")
 if extra.read(t)!="[-20,1]"{t.Fatal("match queue")}
 other:=probeTV21(&h,games[2].feed,"other")
 if other.read(t)!="[-20,1]"{t.Fatal("global queue")}
 seats[31].stop()
 if !strings.HasPrefix(other.read(t),"[-21,"){t.Fatal("available match blocked")}
 seats[0].stop()
 if !strings.HasPrefix(extra.read(t),"[-21,"){t.Fatal("match slot")}
 for i,v:=range seats{if i!=0&&i!=31{v.stop()}}
 other.stop();extra.stop()
 if len(h.busy)+len(tv21.active)+len(tv21.queue)!=0{t.Fatal("leaks")}
}
func TestTVChat21(t *testing.T){
 old:=db.path;db.path=filepath.Join(t.TempDir(),"state")
 defer func(){db.path=old}()
 h:=hub{busy:map[string]bool{}}
 g:=game10{side:128,ids:[]string{"a","b"},colors:[]int{1,2}}
 g.open21();defer g.spool.close();defer g.publish21(true)
 for i:=0;i<20;i++{if e:=g.spool.write([]byte(fmt.Sprintf("[%d,[],[]]\n",i)));e!=nil{t.Fatal(e)}}
 g.publish21(false)
 // TestQueues21 covers concurrent admission. Finish each handshake here
 // so neither chat reader can observe a transient queue position first.
 join:=func(id string)probe21{
  v:=probeTV21(&h,g.feed,id)
  // Close the probes before the replay is sealed and removed.
  if line:=v.read(t);!strings.Contains(line,"watch"){t.Fatalf("header %s: %q",id,line)}
  for i:=0;i<20;i++{if v.read(t)!=fmt.Sprintf("[%d,[],[]]",i){t.Fatal(i)}}
  return v
 }
 first:=join("one");defer first.stop()
 second:=join("two");defer second.stop()
 if e:=json.NewEncoder(first).Encode(map[string]string{"Chat":"test"});e!=nil{t.Fatal(e)}
 for _,v:=range []probe21{first,second}{
  if !strings.Contains(v.read(t),"one • test"){t.Fatal("chat delivery")}
 }
 r,e:=g.spool.snapshot(20);if e!=nil{t.Fatal(e)};defer r.Close()
 data,e:=io.ReadAll(r);if e!=nil||strings.Contains(string(data),"test"){t.Fatal("chat in replay")}
}
func TestTVModes21(t *testing.T){
 h:=hub{users:map[string]account{"one":{Score:score{Nick:"One"}},"two":{Score:score{Nick:"Two"}}}}
 create:=h.rooms15("one",login{Action:"create",Size:1,Side:128,Room:"a-long-secret"}).(room15)
 if create.TV!=-1{t.Fatal("default visibility")}
 h.rooms15("two",login{Action:"enter",Match:create.ID,Room:"a-long-secret"})
 edit:=login{Action:"change",Match:create.ID,Kind:3}
 h.rooms15("two",edit)
 if h.rooms[create.ID].TV!=-1{t.Fatal("non-host changed TV")}
 for i,want:=range []int{0,60,120,180,240,300,300,360,420,480,540,600,-1}{
  room:=h.rooms15("one",edit).(room15)
  if room.TV!=want||room.Cup!=(i>=6&&i<12){t.Fatal(i,room.TV,room.Cup)}
 }
}
