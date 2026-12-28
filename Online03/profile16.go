package main

import(
 "os"
 "time"
 "path/filepath"
 "encoding/json"
 "compress/gzip"
 "io"
 "strings"
 "slices"
 "fmt"
)
func(h *hub)profile16(id string,a login)any{
 h.Lock();defer h.Unlock()
 u:=h.users[id]
 out:=[]any{}
 switch a.Action{
 case "stats":
  games,wins,streak:=0,0,0
  var played,won [5]int
  for i:=len(u.History)-1;i>=0;i--{
   b:=u.History[i];if b.Side==0{continue}
   c:=max(0,min(4,b.Civ))
   if b.Won{wins++;won[c]++;if streak==games{streak++}}
   games++;played[c]++
  }
  fav:=0;for i:=1;i<5;i++{if played[i]>played[fav]{fav=i}}
  medal:="Debiutant"
  if wins>=1{medal="Pierwsza krew"}
  if wins>=10{medal="Weteran"}
  if wins>=50{medal="Zdobywca"}
  if streak>=5{medal="Niepokonany"}
  return []any{map[string]any{"Games":games,"Wins":wins,"Rate":100*wins/max(1,games),"Streak":streak,"Played":played,"Won":won,"Favorite":fav,"Medal":medal,"Avatar":u.Avatar}}
 case "history":
  for i:=len(u.History)-1;i>=0&&len(out)<20;i--{
   b:=u.History[i];if b.Side==0{continue}
   _,err:=os.Stat(h.file16(b.Match))
   out=append(out,map[string]any{"Match":b.Match,"Won":b.Won,"Ranked":b.Ranked,"Civ":b.Civ,"Steps":b.Steps,"Side":b.Side,"Size":len(b.Players)/2,"Replay":err==nil,"Players":b.Players,"Seat":slices.Index(b.Players,id)+1})
  }
  return out
 case "contacts":
  for i,list:=range [][]string{u.Friends,u.Blocked}{for _,peer:=range list{out=append(out,map[string]any{"Nick":h.users[peer].Score.Nick,"Blocked":i==1})}}
  return out
 case "portrait":u.Avatar=(u.Avatar+1)%4
 default:
  target:=strings.ToLower(a.Target)
  if _,ok:=h.users[target];!ok||target==id{return msg("Nie znaleziono gracza")}
  toggle:=func(list []string)[]string{
   v:=slices.Clone(list)
   if i:=slices.Index(v,target);i>=0{return slices.Delete(v,i,i+1)}
   if len(v)<100{return append(v,target)}
   return v
  }
  if a.Action=="friend"{
   if slices.Contains(u.Blocked,target){return msg("Najpierw odblokuj")}
   u.Friends=toggle(u.Friends)
  }else{
   u.Blocked=toggle(u.Blocked)
   u.Friends=slices.DeleteFunc(slices.Clone(u.Friends),func(x string)bool{return x==target})
  }
 }
 old:=h.users[id];h.users[id]=u
 if !h.save(){h.users[id]=old;return msg("Błąd zapisu")}
 return msg("Zapisano")
}

func(h *hub)file16(match string)string{return filepath.Join(filepath.Dir(h.path),"replays16",match+".gz")}
// Compressed public battle frames only. Excludes sessions, passwords, chat and resume keys.
func(h *hub)archive16(match string,g *game10){
 if g.expired||g.steps<1||g.steps>g.spool.frames||g.seed==0{return}
 r,err:=g.spool.snapshot(g.steps);if err!=nil{return}
 path:=h.file16(match)
 go func(){
  defer r.Close()
  dir:=filepath.Dir(path)
  if os.MkdirAll(dir,0700)!=nil{return}
  f,e:=os.CreateTemp(dir,"tmp");if e!=nil{return}
  defer os.Remove(f.Name())
  z:=gzip.NewWriter(f)
  colors:=slices.Clone(g.colors)
  for i,c:=range colors{if c==0{colors[i]=i+1}}
  e=json.NewEncoder(z).Encode(g.header30([]any{g.seed,len(g.ids),0,"",g.roster,g.steps,g.side,colors}))
  if e==nil{e=r.copyFrames(z)}
  a,b:=z.Close(),f.Close()
  if e==nil&&a==nil&&b==nil{os.Rename(f.Name(),path)}
  prune20(dir,2<<30)
 }()
}
func(h *hub)watch16(id string,a login,p *player){
 defer p.close()
 h.Lock()
 b:=find12(h.users[id],a.Match)
 if b==nil{
  for _,u:=range h.users{
   if row:=find12(u,a.Match);row!=nil&&row.Public21{b=row;break}
  }
 }
 if b==nil||!h.allow("watch:"+id,6)||time.Now().Unix()-b.At>7*day{h.Unlock();return}
 slot:=slices.Index(b.Players,id)+1
 if slot==0&&b.Public21{slot=1}
 tv21.Lock();seen21(b.Match,id);tv21.Unlock()
 path:=h.file16(b.Match)
 h.Unlock()
 if slot==0{return}
 f,e:=os.Open(path);if e!=nil{return};defer f.Close()
 z,e:=gzip.NewReader(f);if e!=nil{return};defer z.Close()
 var head strings.Builder
 for head.Len()<2048{var b [1]byte;if _,e=io.ReadFull(z,b[:]);e!=nil{return};if b[0]==10{break};head.WriteByte(b[0])}
 var row []any
 if json.Unmarshal([]byte(head.String()),&row)!=nil||(len(row)!=8&&len(row)!=9){return}
 row[2]=slot;row[3]="watch"
 p.SetDeadline(time.Now().Add(3*time.Hour))
 if p.send(row)!=nil{return};p.SetWriteDeadline(time.Now().Add(3*time.Hour))
 if _,e=io.Copy(p.Conn,z);e==nil{fmt.Fprintln(p.Conn,"[-9]")}
}

