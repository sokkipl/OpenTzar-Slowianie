package main

import(
 "testing"
 "path/filepath"
 "strings"
 "encoding/json"
 "fmt"
 "time"
 "net"
)
const a42="11111111-1111-4111-8111-111111111111"
const b42="22222222-2222-4222-8222-222222222222"
const c42="33333333-3333-4333-8333-333333333333"
const d42="44444444-4444-4444-8444-444444444444"

func setupPost42(t *testing.T,private bool,steps int,roster []string)*game10{
 t.Helper()
 if initDB(filepath.Join(t.TempDir(),"db"))!=nil{t.Fatal("init")}
 for _,id:=range []string{"ala","bob","cat","stranger"} {
  db.users[id]=account{Score:score{Nick:id,Elo:1000}}
 }
 g:=&game10{match42:"exact-match",attempts42:map[string]string{"ala":a42,"bob":b42,"cat":c42},ids:roster,side:128,steps:steps,private:private,active:[8]bool{true,true,true,true}}
 db.openPost42(g)
 return g
}
func view42(t *testing.T,who,attempt string)postView42{
 t.Helper()
 got:=db.postmatch42(who,login{Attempt:attempt})
 v,ok:=got.(postView42);if !ok{t.Fatalf("expected view: %v",got)}
 return v
}
func player42(t *testing.T,v postView42,nick string)postPlayer42{
 t.Helper()
 for _,p:=range v.Players{if p.Nick==nick{return p}}
 t.Fatalf("missing player %s",nick);return postPlayer42{}
}

func TestPostmatchExactRosterAndApproval42(t *testing.T){
 // Odd total: third seat in team II; first two allied; bot must not be shown.
 g:=setupPost42(t,false,6500,[]string{"ala","bob","cat","$bot1"})
 q:=view42(t,"ala",a42)
 if q.State!="pending"||len(q.Players)!=3||player42(t,q,"bob").Praise==nil||len(player42(t,q,"bob").Praise)>0{t.Fatal(q)}
 for _,req:=range []struct{id,token string}{{"stranger",a42},{"bob",a42},{"ala",d42}}{
  if _,ok:=db.postmatch42(req.id,login{Attempt:req.token}).(postView42);ok{t.Fatal("unauthorized",req)}
 }
 view42(t,"bob",b42)
 if !player42(t,view42(t,"ala",a42),"bob").Present{t.Fatal("presence not shared")}
 if !db.finish(g,1){t.Fatal("save")}
 db.closePost42(g)
 a,b:=view42(t,"ala",a42),view42(t,"bob",b42)
 if a.Match!=g.match42||a.Match!=b.Match||a.State!="recorded"||!a.Won||!b.Won{t.Fatal(a,b)}
 if !player42(t,a,"ala").Self||len(player42(t,a,"ala").Praise)!=0||len(player42(t,a,"ala").Reports)!=0{t.Fatal("self action")}
 ally,enemy:=player42(t,a,"bob"),player42(t,a,"cat")
 if !ally.Ally||enemy.Ally||len(ally.Praise)!=3||len(enemy.Praise)!=2||len(ally.Reports)!=3||len(enemy.Reports)!=1{t.Fatal(ally,enemy)}
 if raw,_:=json.Marshal(a);strings.Contains(string(raw),"$bot")||strings.Contains(string(raw),a42)||strings.Contains(string(raw),"stranger"){t.Fatal(string(raw))}
 resp:=db.social("ala",login{Action:"praise",Match:a.Match,Target:"bob",Kind:0})
 if !strings.Contains(fmt.Sprint(resp),"Przyznano"){t.Fatal(resp)}
 if points,_:=db.users["bob"].glory();points!=8{t.Fatalf("expected base5+3, got %d",points)}
 if len(player42(t,view42(t,"ala",a42),"bob").Praise)!=0{t.Fatal("duplicate praise offered")}
 resp=db.social("ala",login{Action:"report",Match:a.Match,Target:"cat",Kind:3})
 if !strings.Contains(fmt.Sprint(resp),"Zgłoszono"){t.Fatal(resp)}
 r:=find12(db.users["cat"],a.Match);if len(r.Reports)!=1||r.Penalty!=0||r.Status!=""{t.Fatal("report automatically penalized")}
 if len(player42(t,view42(t,"ala",a42),"cat").Reports)!=0{t.Fatal("duplicate report offered")}
 db.postmatch42("bob",login{Attempt:b42,Kind:1})
 if v:=player42(t,view42(t,"ala",a42),"bob");v.Present||!v.Left{t.Fatal(v)}
}
func TestPostmatchPrivateShortAndUnconfirmed42(t *testing.T){
 for _,spec:=range []struct{private bool;steps int}{{true,6500},{false,5999}}{
  g:=setupPost42(t,spec.private,spec.steps,[]string{"ala","bob"})
  if !db.finish(g,1){t.Fatal("save")}
  db.closePost42(g)
  p:=player42(t,view42(t,"ala",a42),"bob")
  if len(p.Praise)!=0||p.WhyPraise==""{t.Fatal(p)}
  if spec.private&&(len(p.Reports)!=0||p.WhyReport==""){t.Fatal("private reports unexpectedly allowed",p)}
  if !spec.private&&len(p.Reports)!=1{t.Fatal("short-game reports policy changed",p)}
 }
 g:=setupPost42(t,false,6500,[]string{"ala","bob"})
 db.closePost42(g)
 v:=view42(t,"ala",a42)
 if v.State!="unrecorded"||len(player42(t,v,"bob").Praise)!=0||len(player42(t,v,"bob").Reports)!=0{t.Fatal(v)}
 // Expired room can neither reveal roster nor authorize any new evaluation.
 db.postRooms42[g.match42].Ended=time.Now().Add(-31*time.Minute)
 if _,ok:=db.postmatch42("ala",login{Attempt:a42}).(postView42);ok{t.Fatal("expired")}
}
func TestPostmatchReconnectAndOddTeams42(t *testing.T){
 g:=setupPost42(t,false,6500,[]string{"ala","bob","cat"})
 db.Lock();db.backPost42("ala",d42);db.Unlock()
 if view42(t,"ala",d42).Match!=g.match42{t.Fatal("resume correlation")}
 if !db.finish(g,1){t.Fatal("save")}
 db.closePost42(g)
 v:=view42(t,"ala",d42)
 if !player42(t,v,"bob").Ally||player42(t,v,"cat").Ally{t.Fatal("odd team incorrect",v)}
}


func TestPostmatchAuthenticatedRPC42(t *testing.T){
 g:=setupPost42(t,false,6500,[]string{"ala","bob"})
 if !db.finish(g,1){t.Fatal("save")}
 db.closePost42(g)
 db.sessions["auth-ala"]=session11{"ala",time.Now().Add(time.Hour)}
 db.sessions["auth-stranger"]=session11{"stranger",time.Now().Add(time.Hour)}
 call:=func(a login)json.RawMessage{
  left,right:=net.Pipe()
  defer left.Close()
  left.SetDeadline(time.Now().Add(2*time.Second))
  done:=make(chan struct{})
  go func(){defer close(done);db.accept(right)}()
  if err:=json.NewEncoder(left).Encode(a);err!=nil{t.Fatal(err)}
  var row json.RawMessage
  if err:=json.NewDecoder(left).Decode(&row);err!=nil{t.Fatal(err)}
  <-done
  return row
 }
 for _,a:=range []login{{Action:"postmatch",Nick:"ala",Attempt:a42},{Action:"postmatch",Nick:"bob",Session:"auth-ala",Attempt:b42}} {
  if string(call(a))!="[-3]"{t.Fatal("unauthenticated request accepted")}
 }
 bad:=call(login{Action:"postmatch",Nick:"stranger",Session:"auth-stranger",Attempt:a42})
 if strings.Contains(string(bad),"Players"){t.Fatal("private match leaked",string(bad))}
 good:=call(login{Action:"postmatch",Nick:"ala",Session:"auth-ala",Attempt:a42})
 var v postView42
 if err:=json.Unmarshal(good,&v);err!=nil||v.State!="recorded"||v.Match!=g.match42{t.Fatal(string(good),err)}
 // New postmatch action has no effect on existing strict profile/build gating.
 t.Setenv("OT_MULTI_PROFILE","255")
 if compatible42(login{Action:"ready",Build:"wrong",Profile:255})||compatible42(login{Action:"join",Build:build42,Profile:0})||!compatible42(login{Action:"ready",Build:build42,Profile:255}){t.Fatal("build/profile barrier changed")}
}
