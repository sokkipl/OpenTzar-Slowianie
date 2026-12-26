package main
import("time";"crypto/sha256";"testing";"path/filepath";"os";"sync";"sync/atomic";"fmt")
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
 db.codes["verify/kruk/test@example.test"]=challenge{sha256.Sum256([]byte("00234567")),time.Now().Add(time.Minute),5}
 var wg sync.WaitGroup
 var ok atomic.Int32
 for i:=0;i<4;i++{
 wg.Add(1)
 go func(){defer wg.Done()
 if db.auth(login{Action:"register",Email:"test@example.test",Code:"00234567",Nick:[]string{"Kruk","KRUK","kRuk","kruk"}[i],Password:"test-only-credential"},"local"){ok.Add(1)}
 }()
 }
 wg.Wait()
 if ok.Load()!=1||len(db.users)!=1{t.Fatal()}
 if _,e:=os.Stat(path);e!=nil{t.Fatal(e)}
}
func TestGroups(t *testing.T){
 if initDB(filepath.Join(t.TempDir(),"accounts.json"))!=nil{t.Fatal()}
 var q []*entry
 for i,v:=range []int{800,1200,1100,1000,1300,1150}{
  id:=fmt.Sprint(i)
  db.users[id]=account{Score:score{Elo:v}}
  q=append(q,&entry{id:id})
 }
 selected,rest:=db.rank(q,2)
 if len(selected)!=4||len(rest)!=2{t.Fatal()}
 sum:=[3]int{}
 for _,x:=range selected{sum[x.team]+=db.users[x.id].Score.Elo}
 if sum[1]!=2200||sum[2]!=2250{t.Fatal(sum)}
 if s,_:=db.rank(rest,1);s!=nil{t.Fatal()}
}
func TestExpiry(t *testing.T){
 if initDB(filepath.Join(t.TempDir(),"accounts.json"))!=nil{t.Fatal()}
 a:=login{Action:"reset",Email:"abc@example.test",Code:"12345678"}
 k:="forgot/abc/"+a.Email
 db.codes[k]=challenge{sha256.Sum256([]byte(a.Code)),time.Now().Add(-time.Minute),5}
 if db.consume(a,"abc"){t.Fatal()}
 db.codes[k]=challenge{sha256.Sum256([]byte(a.Code)),time.Now().Add(time.Minute),5}
 wrong:=a;wrong.Code="99998888"
 for i:=0;i<5;i++{if db.consume(wrong,"abc"){t.Fatal()}}
 if db.consume(a,"abc"){t.Fatal()}
}
func TestTeamLeave(t *testing.T){
 seats:=make([]seat09,8)
 for i:=range seats{seats[i].p=&player{};seats[i].heard=time.Now()}
 seats[3].p=nil
 g:=&game10{}
 if forfeit(g,seats,nil)!=0{t.Fatal()}
 seats[3].ai=true
 if forfeit(g,seats,nil)!=2||!g.leavers[3]||len(g.leavers)!=1{t.Fatal()}
 seats[7].p=nil;seats[7].ai=true
 if forfeit(g,seats,nil)!=-1{t.Fatal()}
}
