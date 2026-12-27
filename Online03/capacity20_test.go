package main
import("testing";"path/filepath";"os";"fmt";"time")
func TestResume20(t *testing.T){
 old:=db.path;db.path=filepath.Join(t.TempDir(),"state")
 defer func(){db.path=old}()
 var s spool20
 defer s.close()
 for i:=0;i<432000;i++{
  if e:=s.write([]byte(fmt.Sprintf("[%d,[],[]]\n",i)));e!=nil{t.Fatal(e)}
  if i==145000||i==431999{
   r,e:=s.snapshot(i+1);if e!=nil{t.Fatal(e)}
   for j:=0;j<=i;j++{
    line,e:=r.next();if e!=nil||string(line)!=fmt.Sprintf("[%d,[],[]]\n",j){t.Fatal(j,e)}
   }
   r.Close()
  }
 }
}
func TestBudget20(t *testing.T){
 dir:=t.TempDir()
 for i:=0;i<3;i++{
  f:=filepath.Join(dir,fmt.Sprint(i,".gz"))
  if e:=os.WriteFile(f,[]byte("1234"),0600);e!=nil{t.Fatal(e)}
  old:=time.Now().Add(time.Duration(i-3)*time.Hour);os.Chtimes(f,old,old)
 }
 prune20(dir,8)
 if _,e:=os.Stat(filepath.Join(dir,"0.gz"));!os.IsNotExist(e){t.Fatal("oldest")}
 if files,_:=os.ReadDir(dir);len(files)!=2{t.Fatal(files)}
}
func TestReservations20(t *testing.T){
 a,b:=&game10{ids:make([]string,8)},&game10{ids:make([]string,2),ranked:true}
 l:=limits20{waiting:[]*game10{a,b}}
 l.used[0][4]=1
 if l.order()[0]!=b{t.Fatal("reservation")}
 l.used[1][1]=3
 if l.order()[0]!=a{t.Fatal("borrow")}
}
