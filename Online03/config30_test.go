package main
import("testing";"path/filepath")
func Test30Config(t *testing.T){
 if initDB(filepath.Join(t.TempDir(),"db"))!=nil{t.Fatal()}
 for _,id:=range []string{"ala","bob","cat"}{db.users[id]=account{Score:score{Nick:id}}}
 c:=config30{Players:4,Pop:200,Limit:30,Shape:3,Fog:true}
 if !c.valid(64,nil)||c.valid(65,nil){t.Fatal("size")}
 room:=db.rooms15("ala",login{Action:"create",Side:64,Config:&c}).(room15)
 b:=c;b.Bots=[]bot30{{2,1,1},{2,3,4}}
 change:=login{Action:"change",Match:room.ID,Kind:4,Config:&b,Side:64}
 if _,ok:=db.rooms15("ala",change).(room15);ok{t.Fatal("solo bot")}
 db.rooms15("bob",login{Action:"enter",Match:room.ID})
 if _,ok:=db.rooms15("bob",change).(room15);ok{t.Fatal("host only")}
 room=db.rooms15("ala",change).(room15)
 if room.humans()!=2{t.Fatal()}
 if _,ok:=db.rooms15("cat",login{Action:"enter",Match:room.ID}).(room15);ok{t.Fatal("overbook")}
 q,conf:=room.fill30([]*entry{{color:1},{color:2}})
 if len(q)!=4||q[2].p!=nil||q[3].color!=4||conf.Bots[1].AI!=4{t.Fatal()}
 db.rooms15("bob",login{Action:"leave",Match:room.ID})
 if len(db.rooms15("ala",login{Action:"poll",Match:room.ID}).(room15).Config.Bots)!=0{t.Fatal("bots not removed")}
}
