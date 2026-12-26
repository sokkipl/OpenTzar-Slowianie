package main
import("testing";"path/filepath";"strings";"fmt")
func TestChronicle(t *testing.T){
 path:=filepath.Join(t.TempDir(),"db")
 if initDB(path)!=nil{t.Fatal()}
 ids:=[]string{"ala","bob","cat","dan"}
 for _,id:=range ids{db.users[id]=account{Score:score{Nick:id,Elo:1000}}}
 play:=func(steps int,private bool){
  g:=&game10{ids:ids,steps:steps,private:private,active:[8]bool{true,true,true,true}}
  if !db.finish(g,1)||!db.finish(g,1){t.Fatal()}
 }
 play(6000,true);if len(db.users["ala"].History)!=0{t.Fatal()}
 play(5999,false);play(6000,false);play(6000,false);play(6000,false)
 x:=db.users["ala"];if len(x.History)!=4||x.History[0].Base!=0||x.History[3].Base!=0{t.Fatal()}
 id:=x.History[1].Match
 vote:=func(who,target,op string,k int,want string){
  res:=db.social(who,login{Action:op,Target:target,Match:id,Kind:k})
  if !strings.Contains(fmt.Sprint(res),want){t.Fatal(res)}
 }
 vote("ala","ala","praise",0,"niedostępna")
 vote("bob","ala","praise",2,"strona")
 vote("bob","ala","praise",0,"Przyznano")
 vote("bob","ala","praise",1,"Limit")
 vote("cat","ala","praise",2,"Przyznano")
 vote("cat","bob","praise",2,"Wykorzystano")
 vote("cat","ala","report",2,"Tylko")
 vote("bob","ala","report",2,"Zgłoszono")
 vote("bob","ala","report",3,"Już")
 if initDB(path)!=nil{t.Fatal()}
 p,c:=db.users["ala"].glory();if p!=13||c!=[4]int{1,0,1,0}{t.Fatal(p,c)}
 if title12(49)!="Wieśniak"||title12(50)!="Piechur"||title12(3299)=="Tzar"||title12(3300)!="Tzar"{t.Fatal()}
 id=x.History[2].Match;vote("bob","ala","praise",0,"Limit")
 b:=find12(db.users["ala"],id);b.Penalty=50
 if p,_:=db.users["ala"].glory();p!=0{t.Fatal()}
}
func TestSolo12(t *testing.T){
 if initDB(filepath.Join(t.TempDir(),"db"))!=nil{t.Fatal()}
 db.users["ala"]=account{}
 v:=Run12{Map:strings.Repeat("a",64),Digest:strings.Repeat("b",64),Version:12,Title:"A",Ticks:200}
 submit:=func(){db.social("ala",login{Action:"submit",Run:v})}
 v.Cheats=true;submit();v.Cheats=false;v.Kind=2;submit();v.Kind=0;submit();submit()
 if len(db.users["ala"].Solo)!=1||db.users["ala"].points()!=0{t.Fatal()}
 v.Difficulty=2;v.Loaded=true;submit()
 for i:=range db.users["ala"].Solo{db.users["ala"].Solo[i].Status="Uznano"}
 if db.users["ala"].points()!=200{t.Fatal()}
}
