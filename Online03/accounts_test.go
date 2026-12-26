package main
import("testing";"path/filepath";"os";"sync";"sync/atomic";"fmt")
func TestElo(t *testing.T){
 if initDB(filepath.Join(t.TempDir(),"accounts.json"))!=nil{t.Fatal()}
 for n:=1;n<=4;n++{
  g:=&game10{ranked:true}
  for i:=0;i<2*n;i++{
   id:=fmt.Sprint(i)
   g.ids=append(g.ids,id)
   db.users[id]=account{Score:score{Nick:id,Elo:1000}}
  }
  if !db.finish(g,2)||!db.finish(g,2){t.Fatal()}
  for i,id:=range g.ids{
   x:=db.users[id].Score
   if i<n&&(x.Elo!=984||x.L!=1||x.W!=0)||i>=n&&(x.Elo!=1016||x.L!=0||x.W!=1){t.Fatal(x)}
  }
  g.ranked=true
  old:=db.path;db.path=filepath.Join(old,"invalid")
  if db.finish(g,2)||db.users["0"].Score.L!=1{t.Fatal("rollback")}
  db.path=old
 }
}
func TestReserve(t *testing.T){
 path:=filepath.Join(t.TempDir(),"accounts.json")
 if initDB(path)!=nil{t.Fatal()}
 var wg sync.WaitGroup
 var ok atomic.Int32
 for i:=0;i<4;i++{
 wg.Add(1)
 go func(){defer wg.Done()
 if db.auth(login{Action:"register",Nick:[]string{"Kruk","KRUK","kRuk","kruk"}[i],Password:"test-only-credential"},"local"){ok.Add(1)}
 }()
 }
 wg.Wait()
 if ok.Load()!=1||len(db.users)!=1{t.Fatal()}
 if _,e:=os.Stat(path);e!=nil{t.Fatal(e)}
}
