package main
import("testing";"path/filepath";"fmt";"strings")
func Test15Rooms(t *testing.T){
 if initDB(filepath.Join(t.TempDir(),"db"))!=nil{t.Fatal()}
 for _,id:=range []string{"ala","bob","cat"}{db.users[id]=account{Score:score{Nick:id}}}
 room:=db.rooms15("ala",login{Action:"create",Size:1,Side:192,Room:"TestRoom123456"}).(room15)
 call:=func(id,act,target string)any{return db.rooms15(id,login{Action:act,Match:room.ID,Target:target})}
 if !strings.Contains(fmt.Sprint(call("bob","enter","")),"niedostępny"){t.Fatal()}
 call("ala","invite","bob")
 r:=call("bob","enter","").(room15)
 if r.Players[0].Color==r.Players[1].Color{t.Fatal()}
 call("ala","chat","hello")
 db.profile16("bob",login{Action:"ignore",Target:"ala"})
 if len(call("bob","poll","").(room15).Chat)!=0{t.Fatal()}
 if call("bob","ready","").(room15).Start{t.Fatal()}
 call("ala","change","")
 if call("ala","ready","").(room15).Start||!call("bob","ready","").(room15).Start{t.Fatal()}
}
