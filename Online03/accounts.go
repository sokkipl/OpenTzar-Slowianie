package main

import (
 "crypto/pbkdf2"
 "crypto/rand"
 "crypto/sha256"
 "crypto/subtle"
 "encoding/json"
 "math"
 "os"
 "path/filepath"
 "regexp"
 "sort"
 "strings"
 "sync"
 "time"
 "unicode/utf8"
)

type login struct {Config *config30;Side,Ping int;Bytes int; verified bool; fingerprint string; Match,Target string; Kind int; Run Run12; Email,Code,Session,Action, Nick, Password, Mode, Room string; Size,Team,Civ int}
type score struct {Nick string; Elo,W,L int; Title string; Points int;Counts [4]int}
type account struct {Friends,Blocked []string;Avatar int;Chronicle;  Email string; BanUntil int64; Leaves int; Salt,Key []byte; Score score }
type entry struct {color int;p *player; id string; civ,team int; paired chan struct{}}
type hub struct {
 hall []string
 rooms map[string]*room15
 sync.Mutex
 codes map[string]challenge
 sessions map[string]session11
 path string
 users map[string]account
 queues map[string][]*entry
 busy map[string]bool
 live map[string]string
 attempts map[string]int
 reset time.Time
}
var db hub
var nickRE=regexp.MustCompile("^[A-Za-z][A-Za-z0-9_]{2,15}$")
var roomRE=regexp.MustCompile("^[A-Za-z0-9_-]{12,48}$")
var queue12=make(chan struct{},192)
var capacity=make(chan struct{},2)
func initDB(path string)error{
 db=hub{codes:map[string]challenge{},sessions:map[string]session11{},path:path,users:map[string]account{},queues:map[string][]*entry{},busy:map[string]bool{},live:map[string]string{}}
 b,e:=os.ReadFile(path)
 if os.IsNotExist(e){return nil}
 if e!=nil{return e}
 return json.Unmarshal(b,&db.users)
}
func(h *hub)save()bool{
 b,e:=json.Marshal(h.users)
 if e!=nil{return false}
 f,e:=os.CreateTemp(filepath.Dir(h.path),"ot10-*")
 if e!=nil{return false}
 defer os.Remove(f.Name())
 _,e=f.Write(b)
 if e==nil{e=f.Sync()}
 if f.Close()!=nil||e!=nil{return false}
 return os.Rename(f.Name(),h.path)==nil
}
func(h *hub)auth(a login,ip string)bool{
 if !nickRE.MatchString(a.Nick){return false}
 id:=strings.ToLower(a.Nick)
 h.Lock()
 u,ok:=h.users[id]
 if a.Session!=""&&a.Action!="login"&&a.Action!="reset"&&a.Action!="register"{
  v:=h.sessions[a.Session];h.Unlock()
  return ok&&v.id==id&&time.Now().Before(v.expires)
 }
 allowed:=h.allow(ip,120)&&h.allow("#"+id,15)
 h.Unlock()
 if !allowed||utf8.RuneCountInString(a.Password)<15||len(a.Password)>512{return false}
 select{case queue12<-struct{}{}:defer func(){<-queue12}();default:return false}
 select{case capacity<-struct{}{}:defer func(){<-capacity}();case <-time.After(75*time.Second):return false}
 salt:=u.Salt
 if !ok||a.Action=="reset"{salt=make([]byte,16);rand.Read(salt)}
 k,e:=pbkdf2.Key(sha256.New,a.Password,salt,600000,32)
 if e!=nil{return false}
 h.Lock();defer h.Unlock()
 u,ok=h.users[id]
 switch a.Action{
 case "register":
  if ok||!address(a.Email)||!h.consume(a,id){return false}
  for _,v:=range h.users{if v.Email==a.Email{return false}}
  h.users[id]=account{Salt:salt,Key:k,Email:a.Email,Score:score{Nick:a.Nick,Elo:1000}}
  if !h.save(){delete(h.users,id);return false}
 case "reset":
  if !ok||u.Email!=a.Email||!h.consume(a,id){return false}
  old:=u;u.Salt=salt;u.Key=k;h.users[id]=u
  if !h.save(){h.users[id]=old;return false}
  for key,v:=range h.sessions{if v.id==id{delete(h.sessions,key)}}
 default:return ok&&subtle.ConstantTimeCompare(u.Key,k)==1
 }
 return true
}
func(h *hub)board()[]score{
 h.Lock();defer h.Unlock()
 rows:=[]score{}
 for _,u:=range h.users{if u.Score.W+u.Score.L>0{v:=u.Score;v.Points,v.Counts=u.glory();v.Title=title12(v.Points);rows=append(rows,v)}}
 sort.Slice(rows,func(i,j int)bool{
 a,b:=rows[i],rows[j];if a.Elo==b.Elo{return a.Nick<b.Nick};return a.Elo>b.Elo})
 if len(rows)>100{return rows[:100]}
 return rows
}
type game10 struct{ config *config30; feed *feed21; tvOff,cup21 bool; delay21 int; pin21 [32]byte; invite21 map[string]bool; colors []int; seed int;  side int;  private,settled bool;steps int;active [8]bool; leavers map[int]bool; ids []string; roster [][2]any; ranked bool; start [][]any; spool spool20; replay [][]byte; bytes int; expired bool }
func(h *hub)finish(g *game10,w int)bool{
 h.Lock();defer h.Unlock()
 if g.private&&g.side==0||g.settled&&!g.ranked{return true}
 if g.ranked&&h.repeat14(g){
  // No rating or reputation from further matches with the same group.
  g.settled=true;g.ranked=false;return false
 }
 match:=rand.Text()
 if g.feed!=nil{match=g.feed.Match}
 n:=(len(g.ids)+1)/2
 old:=map[string]account{}
 diff:=0
 for i,id:=range g.ids{if strings.HasPrefix(id,"$"){continue};old[id]=h.users[id];if i/n+1==w{diff+=old[id].Score.Elo}else{diff-=old[id].Score.Elo}}
 delta:=max(1,int(math.Round(32/(1+math.Pow(10,float64(diff)/float64(400*n))))))
 for i,id:=range g.ids{if strings.HasPrefix(id,"$"){continue};
 u:=record12(old[id],match,g,i,i/n+1==w)
 if g.ranked{
 if i/n+1==w{u.Score.Elo+=delta;u.Score.W++}else{u.Score.Elo-=delta;u.Score.L++}
 if g.leavers[i]{u.Leaves++;u.BanUntil=time.Now().Add(5*time.Minute).Unix()}
 }
 h.users[id]=u
 }
 if !h.save(){for id,u:=range old{h.users[id]=u};return false}
 h.archive16(match,g)
 g.settled=true;g.ranked=false
 return true
}

