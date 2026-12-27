package main
import("crypto/rand";"encoding/json";"fmt";"os";"regexp";"sort";"strings";"time";"slices";"unicode")
type Chronicle struct{Prints []string;History []Battle; Solo []Run12}
type Vote12 struct{From string;Kind int;At int64}
type Battle struct{
 Public21,Cup21 bool
 Views21 int
 Won,Ranked bool
 Civ,Steps,Side int
 Match,Group string
 Players []string
 At,Decided int64
 Active,Left bool
 Base,Penalty int
 Votes,Reports []Vote12
 Filed []string
 Status,Reason,Detail string
}
type Run12 struct{
 ID,Map,Digest,Title,Status string
 Version,Difficulty,Kind,Ticks int
 Score uint64
 Loaded,Cheats bool
}
type Row12 struct{Nick,Title string;Points int;Counts [4]int}
var titles12=[]string{"Wieśniak","Piechur","Łucznik","Włócznik","Tarczownik","Zbrojny","Jeździec","Giermek","Rycerz","Chorąży","Dziesiętnik","Setnik","Rotmistrz","Dowódca straży","Dowódca chorągwi","Dowódca grodu","Kasztelan","Wojewoda","Marszałek","Hetman","Wielki Hetman","Baron","Hrabia","Książę","Wielki Książę","Regent","Król","Wielki Król","Władca Królestw","Tzar"}
var reasons=[]string{"Porzucenie bitwy","Nadużycie zasobów","Sabotaż sojuszu","Oszustwo"}
var costs=[]int{5,10,25,50}
const day=86400
func title12(p int)string{
 i:=p/50
 if p>=500{i=10+(p-500)/100}
 if p>=1500{i=20+(p-1500)/200}
 return titles12[min(29,i)]
}
func record12(u account,match string,g *game10,i int,win bool)account{
 ids:=slices.Clone(g.ids);sort.Strings(ids)
 b:=Battle{Won:win,Ranked:g.ranked,Steps:g.steps,Side:g.side,Match:match,Group:strings.Join(ids,"/"),Players:g.ids,At:time.Now().Unix(),Active:g.active[i],Left:g.leavers[i]}
 if g.feed!=nil&&!g.feed.Private{
  b.Public21=true;b.Cup21=g.cup21
  tv21.Lock();b.Views21=len(tv21.seen[match]);tv21.Unlock()
 }
 if i<len(g.roster){b.Civ,_=g.roster[i][1].(int)}
 repeats,leaves:=0,0
 for _,v:=range u.History{
  if b.At-v.At<day&&v.Group==b.Group&&v.Base>0{repeats++}
  if b.At-v.At<7*day&&v.Left&&v.Status!="Uchylono"{leaves++}
 }
 if b.Left{
  b.Reason=reasons[0];b.Status="Ostrzeżenie";b.Decided=b.At;b.Detail="Brak powrotu przez 60 s"
  if leaves>0{b.Penalty=5;b.Status="Potwierdzono"}
 }else if !g.private&&g.steps>=6000&&b.Active&&repeats<2{
  b.Base=2;if win{b.Base+=3}
 }
 if g.private{b.Active=false}
 u.History=append(slices.Clone(u.History),b)
 return u
}
func (u account)glory()(int,[4]int){
 p:=0;var counts [4]int
 for _,b:=range u.History{
  if b.Penalty>0{p=max(0,p-b.Penalty);continue}
  bonus:=0
  for _,v:=range b.Votes{counts[v.Kind]++;bonus+=[]int{3,2,3,3}[v.Kind]}
  p+=b.Base+min(3,bonus)
 }
 return p,counts
}
func (u account)points()int{
 best:=map[string]int{}
 for _,v:=range u.Solo{if v.Status=="Uznano"{best[v.Map]=max(best[v.Map],100+50*v.Difficulty)}}
 sum:=0;for _,p:=range best{sum+=p};return sum
}
func key12(v Run12)string{return fmt.Sprint(v.Map,"/",v.Digest,"/",v.Version,v.Difficulty,v.Kind,v.Loaded)}
func faster(a,b Run12)bool{return a.Ticks<b.Ticks||a.Ticks==b.Ticks&&a.Score>b.Score}
var hash12=regexp.MustCompile("^[0-9a-f]{64}$")
func valid12(v Run12)bool{
 return (v.Version==12||v.Version==13)&&v.Kind>=0&&v.Kind<2&&v.Difficulty>=0&&v.Difficulty<=2&&v.Ticks>0&&v.Ticks<=17280000&&v.Score<=1e12&&!v.Cheats&&hash12.MatchString(v.Map)&&hash12.MatchString(v.Digest)&&len([]rune(v.Title))<=50&&strings.TrimSpace(v.Title)!=""&&!strings.Contains(v.Title,"|")&&strings.IndexFunc(v.Title,unicode.IsControl)<0
}
func find12(u account,match string)*Battle{
 for i:=range u.History{if u.History[i].Match==match{return &u.History[i]}}
 return nil
}
func ally(b *Battle,x,y string)bool{
 n:=len(b.Players)/2;return slices.Index(b.Players,x)/n==slices.Index(b.Players,y)/n
}
func msg(s string)map[string]string{return map[string]string{"Message":s}}
func(h *hub)social(id string,a login)any{
 h.Lock();defer h.Unlock()
 now:=time.Now().Unix();u:=h.users[id]
 out:=[]any{}
 switch a.Action{
 case "glory","overall":
  rows:=[]Row12{}
  for _,v:=range h.users{
   p,counts:=v.glory();title:=title12(p)
   if a.Action=="overall"{p=v.points();title="";counts=[4]int{}}
   if p>=50{rows=append(rows,Row12{v.Score.Nick,title,p,counts})}
  }
  sort.Slice(rows,func(i,j int)bool{x,y:=rows[i],rows[j];return x.Points>y.Points||x.Points==y.Points&&x.Nick<y.Nick})
  return rows[:min(100,len(rows))]
 case "catalog","records":
  type item struct{Run12;Nick string}
  rows:=[]item{}
  for _,v:=range h.users{
   var best Run12
   for _,r:=range v.Solo{
    if r.Status!="Uznano"{continue}
    r.ID=""
    if a.Action=="catalog"&&r.Kind==a.Kind{rows=append(rows,item{r,""})}
    if a.Action=="records"&&key12(r)==key12(a.Run)&&(best.Ticks==0||faster(r,best)){best=r}
   }
   if best.Ticks>0{rows=append(rows,item{best,v.Score.Nick})}
  }
  sort.Slice(rows,func(i,j int)bool{x,y:=rows[i],rows[j];if a.Action=="catalog"{return key12(x.Run12)<key12(y.Run12)};return faster(x.Run12,y.Run12)||x.Ticks==y.Ticks&&x.Score==y.Score&&x.Nick<y.Nick})
  if a.Action=="catalog"{rows=slices.CompactFunc(rows,func(x,y item)bool{return key12(x.Run12)==key12(y.Run12)})}
  return rows[:min(100,len(rows))]
 case "profile":
  p,c:=u.glory()
  return []any{map[string]any{"Points":p,"Title":title12(p),"Counts":c,"Elo":u.Score.Elo,"W":u.Score.W,"L":u.Score.L,"Solo":u.points()}}
 case "recent","cases":
  for i:=len(u.History)-1;i>=0;i--{
   b:=&u.History[i]
   if a.Action=="recent"{
    if now-b.At>=day||!b.Active||b.Left{continue}
    for _,x:=range b.Players{if x!=id{out=append(out,map[string]any{"Match":b.Match,"Nick":h.users[x].Score.Nick,"Ally":ally(b,id,x),"Minutes":(now-b.At)/60})}}
   }else if b.Status!=""{out=append(out,map[string]any{"Match":b.Match,"Reason":b.Reason,"Detail":b.Detail,"Status":b.Status,"Penalty":-b.Penalty})}
  }
  return out
 case "mine":for i:=len(u.Solo)-1;i>=0;i--{out=append(out,u.Solo[i])};return out
 }
 target:=id
 if a.Action=="praise"||a.Action=="report"{target=strings.ToLower(a.Target)}
 old,ok:=h.users[target];if !ok{return msg("Brak konta")}
 v:=old;v.History=slices.Clone(old.History);v.Solo=slices.Clone(old.Solo)
 b:=find12(v,a.Match)
 note:=""
 switch a.Action{
 case "submit":
  r:=a.Run
  if !valid12(r){return msg("Nieprawidłowy wynik lub użyto kodów")}
  pending:=0
  if a.verified&&a.fingerprint!=""{
   for other,user:=range h.users{
    if other!=id&&slices.Contains(user.Prints,a.fingerprint){return msg("Identyczna powtórka na innym koncie. Brak wpisu")}
   }
   if !slices.Contains(v.Prints,a.fingerprint){v.Prints=append(slices.Clone(v.Prints),a.fingerprint)}
  }
  if a.verified{
   v.Solo=slices.DeleteFunc(v.Solo,func(x Run12)bool{
    return key12(x)==key12(r)&&!faster(x,r)&&(x.Status=="Oczekuje"||x.Status=="Uznano"&&faster(r,x))
   })
  }
  for _,x:=range v.Solo{
   if x.Status=="Oczekuje"{pending++}
   if key12(x)==key12(r)&&!faster(r,x)&&x.Status!="Odrzucono"&&(!a.verified||x.Status!="Oczekuje"){return msg("Ten sam lub lepszy wynik już istnieje")}
  }
  if !a.verified&&pending>=20{return msg("Limit 20 oczekujących wyników")}
  r.ID=rand.Text();r.Status="Oczekuje";note="Wynik czeka na weryfikację"
  if a.verified{r.Status="Uznano";note="Potwierdzono! Wynik jest w rankingu"}
  v.Solo=append(v.Solo,r)
 case "appeal":
  if b==nil||now-b.Decided>=7*day||b.Status!="Potwierdzono"&&b.Status!="Ostrzeżenie"{return msg("Brak możliwości odwołania")}
  b.Status="Odwołanie";note="Przyjęto odwołanie"
 case "praise","report":
  own:=find12(u,a.Match);k:=a.Kind
  if target==id||b==nil||own==nil||!own.Active||own.Left||now-b.At>=day||k<0||k>3{return msg("Ocena niedostępna")}
  same:=ally(b,id,target);vote:=Vote12{id,k,now}
  if a.Action=="report"{
   if k==0{return msg("Porzucenie sprawdza serwer po 60 s")}
   if !same&&k!=3{return msg("Tylko członek sojuszu")}
   if slices.Contains(b.Filed,id){return msg("Już zgłoszono")}
   b.Filed=append(slices.Clone(b.Filed),id)
   b.Reports=append(slices.Clone(b.Reports),vote);note="Zgłoszono do sprawdzenia"
  }else{
   if b.Base==0||own.Base==0||b.Penalty>0||own.Penalty>0{return msg("Mecz bez prawa do pochwał")}
   if k!=1&&(k==2)==same{return msg("Niewłaściwa strona bitwy")}
   for _,x:=range v.History{for _,r:=range x.Votes{if r.From==id&&now-r.At<day{return msg("Limit jednej pochwały na dobę dla tej osoby")}}}
   for _,x:=range b.Players{
    if ally(b,id,x)!=same{continue}
    if m:=find12(h.users[x],a.Match);m!=nil{for _,r:=range m.Votes{if r.From==id{return msg("Wykorzystano pochwałę dla tej strony")}}}
   }
   b.Votes=append(slices.Clone(b.Votes),vote);note="Przyznano pochwałę"
  }
 default:return msg("Brak działania")
 }
 h.users[target]=v
 if !h.save(){h.users[target]=old;return msg("Błąd zapisu")}
 return msg(note)
}
// Offline console only. Stop the listener before opening the database.
func review12()error{
 if err:=initDB("accounts11.json");err!=nil{return err}
 var a struct{Action,Nick,ID,Digest,Detail string;Kind int}
 if err:=json.NewDecoder(os.Stdin).Decode(&a);err!=nil{return err}
 if a.Action=="list"{
  enc:=json.NewEncoder(os.Stdout)
  for id,u:=range db.users{
   for _,r:=range u.Solo{if r.Status=="Oczekuje"{enc.Encode([]any{id,r})}}
   for _,b:=range u.History{if len(b.Reports)>0||b.Status=="Odwołanie"{enc.Encode([]any{id,b})}}
  }
  return nil
 }
 id:=strings.ToLower(a.Nick);u:=db.users[id];changed:=false
 for i,r:=range u.Solo{
  if r.ID!=a.ID||r.Status!="Oczekuje"{continue}
  if a.Action=="approve"&&r.Digest==a.Digest&&valid12(r){u.Solo[i].Status="Uznano";changed=true}
  if a.Action=="reject"{u.Solo[i].Status="Odrzucono";changed=true}
 }
 if b:=find12(u,a.ID);b!=nil&&strings.TrimSpace(a.Detail)!=""&&len([]rune(a.Detail))<=80{
  switch a.Action{
  case "confirm":
   for _,r:=range b.Reports{if a.Kind==r.Kind&&costs[r.Kind]>b.Penalty{
    b.Penalty=costs[r.Kind];b.Reason=reasons[r.Kind];b.Status="Potwierdzono";b.Decided=time.Now().Unix();changed=true
   }}
  case "dismiss":if len(b.Reports)>0{changed=true}
  case "restore","uphold":
   if b.Status=="Odwołanie"{changed=true;b.Status="Utrzymano";if a.Action=="restore"{b.Status="Uchylono";b.Penalty=0}}
  }
  if changed{b.Reports=nil;if a.Action!="dismiss"{b.Detail=a.Detail}}
 }
 if !changed{return fmt.Errorf("invalid decision")}
 db.users[id]=u;if !db.save(){return fmt.Errorf("save failed")};return nil
}

func(h *hub)repeat14(g *game10)bool{
 if len(g.ids)==0{return true}
 ids:=slices.Clone(g.ids);sort.Strings(ids)
 group:=strings.Join(ids,"/")
 n:=0
 for _,b:=range h.users[ids[0]].History{
  if b.Ranked&&time.Now().Unix()-b.At<day&&b.Group==group{n++}
 }
 return n>=3
}

