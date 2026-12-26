package main
import("time";"encoding/json";"strings";"testing";"path/filepath")
func TestAuto13(t *testing.T){
 path:=filepath.Join(t.TempDir(),"state")
 if initDB(path)!=nil{t.Fatal()}
 db.users["test"]=account{Score:score{Nick:"Test",Elo:1000}}
 var q login
 json.Unmarshal([]byte(`{"verified":true,"Verified":true}`),&q)
 if q.verified{t.Fatal("untrusted flag")}
 q.Action="submit"
 q.Run=Run12{Version:13,Kind:1,Ticks:100,Title:"TEST",Status:"Uznano",Map:strings.Repeat("a",64),Digest:strings.Repeat("b",64)}
 db.social("test",q)
 if db.users["test"].points()!=0{t.Fatal()}
 q.verified=true
 db.social("test",q);db.social("test",q)
 if len(db.users["test"].Solo)!=1||db.users["test"].points()!=100{t.Fatal()}
 q.Run.Ticks=80;db.social("test",q)
 q.Run.Ticks=90;db.social("test",q)
 if initDB(path)!=nil||len(db.users["test"].Solo)!=1||db.users["test"].Solo[0].Ticks!=80{t.Fatal()}
}

func TestReplayQueue13(t *testing.T){
 if !reserve13(time.Second)||!reserve13(time.Second){t.Fatal()}
 if reserve13(20*time.Millisecond){t.Fatal("third worker")}
 received:=make(chan bool,1)
 go func(){received<-reserve13(time.Second)}()
 select{case <-received:t.Fatal("skipped queue");case <-time.After(30*time.Millisecond):}
 <-replaySlots
 if !<-received{t.Fatal("lost waiting job")}
 <-replaySlots
 <-replaySlots
}
