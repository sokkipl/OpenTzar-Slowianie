package main

import (
 "testing"
 "path/filepath"
)

func Test42HostFillBotsAtomic(t *testing.T) {
 if err:=initDB(filepath.Join(t.TempDir(),"db"));err!=nil{t.Fatal(err)}
 for _,id:=range []string{"ala","bob","cat"}{db.users[id]=account{Score:score{Nick:id}}}
 c:=config30{Players:8,Pop:200,Limit:30,Shape:3,Fog:true}
 room:=db.rooms15("ala",login{Action:"create",Side:256,Config:&c}).(room15)
 ready:=login{Action:"ready",Match:room.ID,Kind:42,Target:"7"}
 if _,ok:=db.rooms15("ala",ready).(room15);ok{t.Fatal("solo auto fill accepted")}
 room=db.rooms15("bob",login{Action:"enter",Match:room.ID}).(room15)
 ready.Target="6"
 if _,ok:=db.rooms15("bob",ready).(room15);ok{t.Fatal("nonhost auto fill accepted")}
 if _,ok:=db.rooms15("ala",login{Action:"ready",Match:room.ID,Kind:42,Target:"5"}).(room15);ok{t.Fatal("stale confirmation accepted")}
 // Bob can remain ready while host decides.
 room=db.rooms15("bob",login{Action:"ready",Match:room.ID}).(room15)
 if room.Start||!room.Players[1].Ready||room.Players[0].Ready{t.Fatal("ordinary wait broken")}
 room=db.rooms15("ala",ready).(room15)
 if !room.Start||room.humans()!=2||len(room.Config.Bots)!=6||len(room.Players)!=2||!room.Players[0].Ready||!room.Players[1].Ready{t.Fatalf("bad fill: %+v",room)}
 for _,b:=range room.Config.Bots{if b.Civ<1||b.Civ>4||b.Team!=0||b.AI<0||b.AI>4{t.Fatal("bad random bot")}}
 if !room.Config.valid(room.Side,room.Players){t.Fatal("invalid configuration")}
}

func Test42FillPreservesManualBotAndWaitsForHumans(t *testing.T) {
 if err:=initDB(filepath.Join(t.TempDir(),"db"));err!=nil{t.Fatal(err)}
 for _,id:=range []string{"ala","bob","cat"}{db.users[id]=account{Score:score{Nick:id}}}
 c:=config30{Players:4,Pop:200,Limit:30,Shape:3,Fog:true}
 room:=db.rooms15("ala",login{Action:"create",Side:128,Config:&c}).(room15)
 db.rooms15("bob",login{Action:"enter",Match:room.ID})
 c.Bots=[]bot30{{Team:2,Civ:3,AI:4}}
 room=db.rooms15("ala",login{Action:"change",Match:room.ID,Kind:4,Side:128,Config:&c}).(room15)
 room=db.rooms15("ala",login{Action:"ready",Match:room.ID,Kind:42,Target:"1"}).(room15)
 if room.Start||room.humans()!=2||len(room.Config.Bots)!=2||room.Config.Bots[0]!=c.Bots[0]||!room.Players[0].Ready||room.Players[1].Ready{t.Fatal("manual bot/readiness lost")}
 room=db.rooms15("bob",login{Action:"ready",Match:room.ID}).(room15)
 if !room.Start{t.Fatal("did not start when remaining player ready")}
}
