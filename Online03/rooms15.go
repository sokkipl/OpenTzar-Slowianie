package main

import(
 "crypto/rand"
 "crypto/sha256"
 "strings"
 "slices"
 "sort"
 "time"
 "unicode"
)

type guest15 struct{ Nick string; Civ,Team,Color,Ping int; Ready bool; seen time.Time }
type room15 struct{
 Config *config30
 Invited bool
 TV int
 Cup bool
 ID,Host string
 Size,Side int
 Private,Start bool
 Players []guest15
 Chat []string
 pin [32]byte
 invite map[string]bool
 until time.Time
}
func (r *room15)seat(id string)int{
 return slices.IndexFunc(r.Players,func(p guest15)bool{return strings.ToLower(p.Nick)==id})
}
func (h *hub)clean15(){
 now:=time.Now()
 for k,r:=range h.rooms{
  if r.Start{if now.After(r.until){delete(h.rooms,k)};continue}
  n:=len(r.Players)
  r.Players=slices.DeleteFunc(r.Players,func(g guest15)bool{return now.Sub(g.seen)>45*time.Second})
  if len(r.Players)==0{delete(h.rooms,k)}else if n!=len(r.Players){r.reset()}
 }
}
func(r *room15)reset(){
 if r.Config!=nil&&len(r.Players)<2{c:=*r.Config;c.Bots=nil;r.Config=&c}
 if len(r.Players)>0{r.Host=r.Players[0].Nick}
 for i:=range r.Players{r.Players[i].Ready=false}
}
func (h *hub)rooms15(id string,a login)any{
 h.Lock();defer h.Unlock()
 if h.rooms==nil{h.rooms=map[string]*room15{}}
 h.clean15()
 if a.Action=="hall"{return h.hall30(id,a)}
 if !h.allow("lobby:"+id,120){return msg("Poczekaj chwilę")}
 if a.Action=="rooms"{
  list:=[]room15{}
  for _,r:=range h.rooms{
   if r.Start{continue}
   v:=*r;v.Invited=r.invite[id];v.Chat=nil;v.Players=slices.Clone(r.Players)
   list=append(list,v)
  }
  sort.Slice(list,func(i,j int)bool{return list[i].Host<list[j].Host})
  return list
 }
 if h.busy[id]{return msg("Trwa gra lub wyszukiwanie")}
 now:=time.Now()
 r:=h.rooms[a.Match]
 if a.Action=="create"||a.Action=="enter"{
  for _,v:=range h.rooms{if !v.Start&&v.seat(id)>=0{return msg("Najpierw opuść poprzedni pokój")}}
  if a.Action=="create"{
   if a.Config!=nil{if !a.Config.valid(a.Side,nil){return msg("Nieprawidłowa mapa")};a.Size=(a.Config.Players+1)/2}
   if len(h.rooms)>=128||a.Size<1||a.Size>4||a.Config==nil&&a.Side!=128&&a.Side!=192&&a.Side!=256||a.Room!=""&&!roomRE.MatchString(a.Room){return msg("Sprawdź rozmiar i hasło (12–48 znaków)")}
   r=&room15{Config:a.Config,ID:rand.Text(),Size:a.Size,Side:a.Side,Private:a.Room!="",pin:sha256.Sum256([]byte(a.Room)),invite:map[string]bool{}}
   if a.Match!=""{b:=find12(h.users[id],a.Match);if b==nil{return msg("Brak meczu")};r.Private=true;r.pin=sha256.Sum256([]byte(rand.Text()));for _,x:=range b.Players{if !strings.HasPrefix(x,"$")&& !slices.Contains(h.users[x].Blocked,id){r.invite[x]=true}}}
   if r.Private{r.TV=-1}
   h.rooms[r.ID]=r
  }else if r==nil||r.Start||len(r.Players)>=r.humans()||r.Private&&!r.invite[id]&&r.pin!=sha256.Sum256([]byte(a.Room)){return msg("Pokój niedostępny")}
  var used [9]bool
  for _,p:=range r.Players{used[p.Color]=true}
  color:=1
  for used[color]{color++}
  r.Players=append(r.Players,guest15{Nick:h.users[id].Score.Nick,Color:color,Civ:max(0,min(4,a.Civ)),seen:now})
  r.reset()
 }
 if r==nil||r.seat(id)<0{return msg("Pokój wygasł")}
 i:=r.seat(id);p:=&r.Players[i]
 p.seen=now;p.Ping=max(0,min(a.Ping,9999))
 if !r.Start{
 switch a.Action{
 case "leave":
  r.Players=slices.Delete(r.Players,i,i+1);r.reset()
  if len(r.Players)==0{delete(h.rooms,r.ID)}
  return msg("Opuszczono pokój")
 case "ready":
  p.Ready=!p.Ready
  r.Start=len(r.Players)==r.humans()
  for _,v:=range r.Players{r.Start=r.Start&&v.Ready}
  if r.Start{r.until=now.Add(90*time.Second)}
 case "change":
  switch a.Kind{
  case 4:
   if i!=0||!a.Config.valid(a.Side,r.Players){return msg("Sprawdź ustawienia mapy, drużyny i liczbę graczy")}
   r.Side=a.Side;r.Config=a.Config;r.Size=(a.Config.Players+1)/2
  case 3:
   if i!=0{return msg("Tylko gospodarz zmienia TV")}
   switch{
   case r.TV<0:r.TV=0
   case r.TV<300:r.TV+=60
   case !r.Cup:r.Cup=true
   case r.TV<600:r.TV+=60
   default:r.TV=-1;r.Cup=false
   }
  case 0:p.Civ=(p.Civ+1)%5
  case 1:
   for j:=0;j<3;j++{p.Team=(p.Team+1)%3;n:=0;for _,x:=range r.Players{if x.Team==p.Team{n++}};if p.Team==0||n<=r.Size&&(r.Config==nil||r.Config.valid(r.Side,r.Players)){break}}
  case 2:
   for j:=0;j<8;j++{p.Color=p.Color%8+1;dup:=false;for k,x:=range r.Players{if i!=k&&x.Color==p.Color{dup=true}};if !dup{break}}
  default:return msg("Błędny wybór")
  }
  r.reset()
 case "invite":
  target:=strings.ToLower(a.Target)
  u,ok:=h.users[target]
  if !ok||slices.Contains(u.Blocked,id)||len(r.invite)>=32{return msg("Nie można zaprosić")}
  r.invite[target]=true
  return msg("Zaproszenie dostępne na liście pokoi")
 case "chat":
  line:=strings.TrimSpace(a.Target)
  if line==""||strings.Contains(line,"|")||strings.IndexFunc(line,unicode.IsControl)>=0||len([]rune(line))>48||!h.allow("chat:"+id,20){return msg("Sprawdź wiadomość lub limit")}
  r.Chat=append(r.Chat,id+" • "+line)
  if len(r.Chat)>10{r.Chat=r.Chat[1:]}
 }
 }
 out:=*r;out.Players=slices.Clone(r.Players);out.Chat=[]string{}
 for _,line:=range r.Chat{if !slices.Contains(h.users[id].Blocked,strings.SplitN(line," ",2)[0]){out.Chat=append(out.Chat,line)}}
 return out
}


