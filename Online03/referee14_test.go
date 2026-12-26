package main
import("testing";"path/filepath";"encoding/json";"strings";"fmt")
func Test14(t *testing.T){
 if initDB(filepath.Join(t.TempDir(),"db"))!=nil{t.Fatal()}
 for _,id:=range []string{"aa","bb"}{db.users[id]=account{Score:score{Nick:id,Elo:1000}}}
 g:=&game10{ids:[]string{"aa","bb"},ranked:true}
 if verify14(g,1,1,strings.Repeat("a",64)){t.Fatal("no transcript")}
 for i:=0;i<4;i++{
  match:=&game10{ids:g.ids,ranked:true}
  if db.finish(match,1)!=(i<3){t.Fatal(i)}
 }
 if db.users["aa"].Score.W!=3{t.Fatal()}
 r:=Run12{Title:"map",Map:strings.Repeat("a",64),Digest:strings.Repeat("b",64),Version:13,Ticks:100}
 events:=[][]any{}
 for i:=0;i<8;i++{events=append(events,[]any{i,"order"})}
 b,_:=json.Marshal(map[string]any{"Events":events})
 a:=login{Action:"submit",Run:r,verified:true,fingerprint:fingerprint14(r,b)}
 if a.fingerprint==""||!strings.Contains(fmt.Sprint(db.social("aa",a)),"Potwierdzono"){t.Fatal()}
 if initDB(db.path)!=nil{t.Fatal()}
 a.Run.Loaded=true
 if !strings.Contains(fmt.Sprint(db.social("bb",a)),"Identyczna"){t.Fatal()}
}
