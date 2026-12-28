package main
import(
 "net"
 "crypto/rand"
 "strings"
 "time"
 "encoding/json"
 "crypto/tls"
 "bufio"
 "strconv"
 "log"
)
func secure(addr,cert,key string){
 pair,e:=tls.LoadX509KeyPair(cert,key);if e!=nil{log.Fatal(e)}
 if e=initDB("accounts11.json");e!=nil{log.Fatal(e)}
 l,e:=tls.Listen("tcp",addr,&tls.Config{Certificates:[]tls.Certificate{pair},MinVersion:tls.VersionTLS13})
 if e!=nil{log.Fatal(e)}
 go monitor20()
 log.Print("TEST13 TLS ",l.Addr())
 for{c,e:=l.Accept();if e!=nil{return};go db.accept(c)}
}
func reject(p *player){p.send([]int{-3});p.close()}
func(h *hub)accept(c net.Conn){
 p:=&player{c,bufio.NewReaderSize(c,131072),make(chan []byte,128),make(chan struct{}),make(chan struct{})}
 c.SetDeadline(time.Now().Add(10*time.Second))
 b,e:=p.r.ReadSlice('\n')
 if e!=nil||len(b)>2048{p.close();return}
 var v []json.RawMessage
 var op string
 if json.Unmarshal(b,&v)==nil&&len(v)==3&&json.Unmarshal(v[0],&op)==nil&&op=="resume09"{resume09(p,v);return}
 var a login
 ip,_,_:=net.SplitHostPort(c.RemoteAddr().String())
 if json.Unmarshal(b,&a)!=nil{reject(p);return}
 a.Email=strings.ToLower(strings.TrimSpace(a.Email))
 if a.Action=="verify"||a.Action=="forgot"{
  if !h.issue(a,ip){reject(p);return}
  p.send([]int{1});p.close();return
 }
 switch a.Action{
 case "catalog","records","overall":
  h.Lock();ok:=h.allow("public:"+ip,180);h.Unlock()
  if !ok{reject(p);return}
  p.send(h.social("",a));p.close();return
 }
 c.SetDeadline(time.Now().Add(85*time.Second))
 if !h.auth(a,ip){reject(p);return}
 id:=strings.ToLower(a.Nick)
 c.SetDeadline(time.Time{})
 switch a.Action{
 case "hall","rooms","create","enter","change","leave","ready","chat","invite","poll":
  c.SetDeadline(time.Now().Add(10*time.Second))
  p.send(h.rooms15(id,a));p.close();return
 case "tv21":p.send(h.list21(id,a));p.close();return
 case "spectate":h.view21(id,a,p);return
 case "watch":h.watch16(id,a,p);return
 case "stats","history","contacts","friend","ignore","portrait":
  p.send(h.profile16(id,a));p.close();return
 case "submit":
  p.send(h.submit13(p,id,a));p.close();return
 case "profile","glory","recent","cases","mine","appeal","report","praise":
  c.SetDeadline(time.Now().Add(10*time.Second))
  p.send(h.social(id,a));p.close();return
 case "logout":
  h.Lock();delete(h.sessions,a.Session);h.Unlock()
  p.send([]int{1});p.close();return
 case "login":
  token:=rand.Text()
  h.Lock()
  for k,v:=range h.sessions{if time.Now().After(v.expires){delete(h.sessions,k)}}
  h.sessions[token]=session11{id,time.Now().Add(8*time.Hour)}
  h.Unlock()
  p.send(map[string]string{"Session":token});p.close();return
 case "register","reset","board":p.send(h.board());p.close();return
 case "back":
 h.Lock();key:=h.live[id];h.Unlock()
 if key==""{reject(p);return}
 raw,_:=json.Marshal(key)
 resume09(p,[]json.RawMessage{nil,raw,[]byte("-1")});return
 case "join":
 default:reject(p);return
 }
 n:=a.Size
 if n<1||n>4||a.Civ<0||a.Civ>4||a.Team<0||a.Team>2||
 (a.Mode!="normal"&&a.Mode!="ranked")||(a.Room!=""&&!roomRE.MatchString(a.Room))||
 (a.Mode=="ranked"&&(a.Team!=0||a.Room!="")){reject(p);return}
 key:=a.Mode+strconv.Itoa(n)+"/"+a.Room
 h.Lock()
 if a.Mode=="ranked"&&h.users[id].BanUntil>time.Now().Unix(){p.send([]int{-7});p.close();h.Unlock();return}
 if len(h.busy)>=max20()+160||h.busy[id]{h.Unlock();reject(p);return}
 need:=2*n;var custom *room15
 color:=0;side:=128
 if a.Match!=""{
  r:=h.rooms[a.Match]
  if r==nil||!r.Start||time.Now().After(r.until)||r.seat(id)<0||r.Size!=n||a.Mode!="normal"{h.Unlock();reject(p);return}
  custom=r;need=r.humans()
  v:=r.Players[r.seat(id)]
  a.Civ,a.Team,color,side=v.Civ,v.Team,v.Color,r.Side
  key="room/"+r.ID
 }
 q:=h.queues[key]
 count:=[3]int{}
 for _,x:=range q{count[x.team]++}
 if a.Team!=0&&count[a.Team]>=n{h.Unlock();reject(p);return}
 x:=&entry{color,p,id,a.Civ,a.Team,make(chan struct{})}
 h.busy[id]=true
 go p.read()
 q=append(q,x)
 var waiting []*entry
 if a.Mode=="ranked"{q,waiting=h.rank(q,n)}else if len(q)<need{waiting=q;q=nil}
 if len(waiting)>0{h.queues[key]=waiting}else{delete(h.queues,key)}
 if len(q)==0{
 h.Unlock()
 select{case <-x.paired:return;case <-p.done:case <-time.After(5*time.Minute):}
 h.Lock();defer h.Unlock()
 for i,y:=range h.queues[key]{if x==y{qq:=h.queues[key];h.queues[key]=append(qq[:i],qq[i+1:]...);if len(qq)==1{delete(h.queues,key)};delete(h.busy,id);p.close();break}}
 return
 }
 q,cfg:=custom.fill30(q)
 var teams [3][]*entry
 for _,y:=range q{if y.p!=nil{close(y.paired)};teams[y.team]=append(teams[y.team],y)}
 for _,y:=range teams[0]{t:=1;if len(teams[1])>len(teams[2]){t=2};teams[t]=append(teams[t],y)}
 g:=&game10{config:cfg,side:side,private:a.Room!=""||a.Match!="",ranked:a.Mode=="ranked"}
 g.tvOff=a.Room!=""
 if a.Match!=""{
  r:=h.rooms[a.Match]
  g.tvOff=r.TV<0;g.delay21=r.TV;g.cup21=r.TV>=300&&r.Cup
  if r.Private{g.pin21=r.pin;g.invite21=r.invite}
  delete(h.rooms,a.Match)
 }
 var ps []*player
 for _,y:=range append(teams[1],teams[2]...){
 if y.p==nil{
  j:=int(y.id[4]-'1')
  cfg.Scripts[len(ps)]=cfg.Bots[j].AI
  g.roster=append(g.roster,[2]any{"Komputer "+y.id[4:],y.civ})
 }else{g.roster=append(g.roster,[2]any{h.users[y.id].Score.Nick,y.civ})}
 g.colors=append(g.colors,y.color);ps=append(ps,y.p);g.ids=append(g.ids,y.id)
 }
 h.Unlock()
 admitted:=wait20(ps,g)
 release:=h.admission25(g,admitted)
 defer release()
 if admitted{run25(ps,g,release)}else{for _,p:=range ps{if p!=nil{p.close()}}}
}

