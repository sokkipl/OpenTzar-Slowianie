package main

import (
 "crypto/rand"
 "encoding/hex"
 "encoding/json"
 "log"
 "sync"
 "time"
)

const historySize=1500
type packet09 struct { Pending25 bool; Tick int; Winner int; Replaying bool; Hash string; Orders []json.RawMessage }
type event09 struct { i int; p *player; input *packet09; resume bool; from int }
type match09 struct { events chan event09; done chan struct{} }
type ticket09 struct { m *match09; i int }
var tickets sync.Map

func resume09(p *player,h []json.RawMessage){
 var key string
 var t int
 if len(h)!=3||json.Unmarshal(h[1],&key)!=nil||json.Unmarshal(h[2],&t)!=nil||t< -1{p.close();return}
 entry,ok:=tickets.Load(key)
 if !ok{p.send([]any{-2});p.close();return}
 v:=entry.(ticket09)
 p.SetReadDeadline(time.Time{})
 select{
 case v.m.events<-event09{i:v.i,p:p,resume:true,from:t}:
  select{case <-p.stop:case <-v.m.done:p.Conn.Close()}
 case <-v.m.done:p.close()
 }
}

type seat09 struct {
 p *player
 out chan []byte
 key string
 last,lead,rtt int
 until,heard,progress time.Time
 ai bool
}
func (s *seat09) disconnect(){
 if s.p==nil{return}
 s.p.close()
 s.p=nil
 s.until=time.Now().Add(time.Minute)
}
func (m *match09) attach(s *seat09,p *player,i int){
 s.p=p
 s.heard=time.Now()
 out:=make(chan []byte,historySize+64)
 s.out=out
 go func(){
  for{select{
  case <-p.stop:return
  case line:=<-out:
   p.SetWriteDeadline(time.Now().Add(4*time.Second))
   if _,err:=p.Write(line);err!=nil{p.Conn.Close();return}
  }}
 }()
 go func(){
  emit:=func(in *packet09)bool{
   select{case m.events<-event09{i:i,p:p,input:in}:return true
   case <-p.stop:return false
   case <-m.done:return false}
  }
  defer emit(nil)
  for{select{
  case <-p.stop:return
  case <-p.done:return
  case line:=<-p.lines:
   var in packet09
   if json.Unmarshal(line,&in)!=nil||in.Tick<0||len(in.Orders)>64||len(in.Hash)>64||!emit(&in){return}
  }}
 }()
}
func (s *seat09) push(line []byte){
 if s.p==nil{return}
 select{case s.out<-line: default:s.disconnect()}
}
func play09(q []*player){run09(q,nil)}
func run09(q []*player,g *game10){run25(q,g,nil)}
func run25(q []*player,g *game10,release func()){
 pendingOK:=true
 if g!=nil{defer g.spool.close()}
 votes:=make(map[int]int)
 winner,end:=0,-1
 m:=match09{make(chan event09,256),make(chan struct{})}
 seats:=make([]seat09,len(q))
 defer func(){close(m.done); for i:=range seats{tickets.Delete(seats[i].key);seats[i].disconnect()}}()
 var raw [24]byte
 if _,e:=rand.Read(raw[:]);e!=nil{return}
 seed:=1+int(raw[0])<<16+int(raw[1])<<8+int(raw[2])
 for i,p:=range q{
  if _,e:=rand.Read(raw[:]);e!=nil{return}
  key:=hex.EncodeToString(raw[:])
  seats[i]=seat09{last:-1,lead:2,key:key}
  tickets.Store(key,ticket09{&m,i})
  m.attach(&seats[i],p,i)
  start:=[]any{seed,len(q),i+1,key}
  if g!=nil{
   g.seed=seed
   start=append(start,g.roster,0)
   if len(g.colors)>0&&g.colors[0]!=0{start=append(start,g.side,g.colors)}
   g.start=append(g.start,start)
   db.Lock();db.live[g.ids[i]]=key;db.Unlock()
  }
  if p.send(start)!=nil{return}
 }
 if g!=nil{g.open21();defer g.publish21(true)}
 review22:=start22(g)
 defer review22.stop()
 tick:=0
 future:=map[int][]any{}
 hashes:=map[int]string{}
 var history [historySize][]byte
 var sent [historySize]time.Time
 clock:=time.NewTicker(50*time.Millisecond)
 defer clock.Stop()
 started:=time.Now()
 for{select{
 case ev:=<-m.events:
  s:=&seats[ev.i]
  if ev.resume{
   if ev.from<0&&(g==nil||g.expired){reject(ev.p);continue}
   if s.ai||ev.from>tick||ev.from>=0&&tick-ev.from>historySize||s.p==nil&&!time.Now().Before(s.until){
    ev.p.send([]any{-2});ev.p.close();continue
   }
   restart:=ev.from<0
   s.disconnect()
   if restart{
    start:=g.start[ev.i];start[5]=tick
    ev.p.SetWriteDeadline(time.Now().Add(20*time.Second))
    if ev.p.send(start)!=nil{ev.p.close();continue}
    ev.from=tick
   }
   go ev.p.read()
   m.attach(s,ev.p,ev.i)
   if restart&&tick>0{
    replay,e:=g.spool.snapshot(tick);if e!=nil{s.disconnect();continue}
    out:=s.out
    s.out=make(chan []byte,historySize+64)
    next:=s.out
    go func(){
     for replay.left>0{
      b,e:=replay.next();if e!=nil{replay.Close();ev.p.Conn.Close();return}
      select{case out<-b:case <-ev.p.stop:replay.Close();return}
     }
     replay.Close()
     for{select{case b:=<-next:select{case out<-b:case <-ev.p.stop:return};case <-ev.p.stop:return}}
    }()
    g.start[ev.i][5]=0
   }
   for j:=ev.from;j<tick;j++{s.push(history[j%historySize])}
   if restart{log.Printf("RESTART slot=%d replay=%d",ev.i+1,tick)}else{log.Printf("RESUME slot=%d replay=%d",ev.i+1,tick-ev.from)}
   continue
  }
  if s.p!=ev.p{continue}
  in:=ev.input
  if in==nil{s.disconnect();continue}
  t:=in.Tick
  if g!=nil&&in.Replaying && t<tick && len(in.Orders)==0{s.heard=time.Now();continue}
  if g!=nil&&in.Winner!=0{
   if s.last<0||t>tick||t<1||in.Winner<1||in.Winner>2||len(in.Hash)!=64{return}
   if end<0{end=t;winner=in.Winner;hashes[-1]=in.Hash}
   if t!=end||winner!=in.Winner||hashes[-1]!=in.Hash{log.Print("CONFLICT")
    for j:=range seats{seats[j].push([]byte("[-1]\n"))}
    time.Sleep(time.Second/4);return}
   pendingOK=pendingOK&&in.Pending25
   votes[ev.i]=winner
   if len(votes)==len(q){
    g.steps=end
    began25:=time.Now()
    ranked25:=g.ranked
    detached:=false
    var detach func()
    if pendingOK && release!=nil {
     detach=func(){
      for i:=range seats{tickets.Delete(seats[i].key)}
      release()
      detached=true
      for i:=range seats{seats[i].push([]byte("[-25]\n"))}
     }
    }
    if g.ranked&&!await25(func()bool{return review22.confirm(g,seed,winner,hashes[-1],&history)},detach,time.Second){
     if detached{log.Print("PENDING25 rejected, no Elo");time.Sleep(time.Second/4);return}
     for i:=range seats{seats[i].push([]byte("[-8]\n"))}
     time.Sleep(time.Second/4)
     return
    }
    saved:=db.finish(g,winner)
    log.Printf("FINAL25 size=%d ranked=%t pending=%t ms=%d",len(q)/2,ranked25,detached,time.Since(began25).Milliseconds())
    log.Print("CONSENSUS ",winner," saved=",saved)
    if detached{time.Sleep(time.Second/4);return}
    for i:=range seats{if saved{seats[i].push([]byte("[-4]\n"))}else{seats[i].push([]byte("[-5]\n"))}}
    time.Sleep(time.Second/4)
    return
   }
   continue
  }
  if t<=s.last{continue}
  if t>tick||tick-t>=historySize||t%20==0&&len(in.Hash)!=64{s.disconnect();continue}
  s.heard=time.Now()
  s.progress=s.heard
  s.last=t
  if t%20==0{
   if h,ok:=hashes[t];ok&&h!=in.Hash{
    log.Print("DESYNC ",t)
    for j:=range seats{seats[j].push([]byte("[-1]\n"))}
    time.Sleep(250*time.Millisecond)
    return
   }
   hashes[t]=in.Hash
  }
  if t>0{
   ms:=int(time.Since(sent[(t-1)%historySize]).Milliseconds())
   if s.rtt==0{s.rtt=ms}else{s.rtt=(7*s.rtt+ms+4)/8}
   want:=min(9,1+(s.rtt+12)/50)
   if want>s.lead||t%20==0{s.lead=want}
  }
  at:=max(t+s.lead,tick)
  if g!=nil&&len(in.Orders)>0{g.active[ev.i]=true}
  for _,o:=range in.Orders{future[at]=append(future[at],[]any{ev.i+1,o})}
 case <-clock.C:
  if tick==0{
   if time.Since(started)>120*time.Second{return}
   ready:=true
   for i:=range seats{if seats[i].last<0{ready=false}}
   if !ready{continue}
  }
  status:=make([][4]int,len(q))
  active:=false
  for i:=range seats{
   s:=&seats[i]
   if s.p!=nil&&time.Since(s.heard)>8*time.Second{s.disconnect()}
   if s.p==nil&&!s.ai&&!time.Now().Before(s.until){s.ai=true;log.Printf("AI slot=%d",i+1)}
   state:=0
   if s.ai{state=2}else{active=true;if s.p==nil{state=1}}
   status[i]=[4]int{s.rtt,s.lead,state,s.last}
  }
  if g!=nil&&g.ranked&&tick>0&&end<0{
   w:=forfeit(g,seats,votes)
   if w<0{log.Print("BOTH LEFT");return}
   if w>0{
    g.steps=tick;ok:=db.finish(g,w);log.Print("FORFEIT winner=",w," saved=",ok)
    notice,_:=json.Marshal([]int{-6,w})
    for i:=range seats{if ok{seats[i].push(append(notice,10))}else{seats[i].push([]byte("[-5]\n"))}}
    time.Sleep(time.Second/4)
    return
   }
  }
  if !active||end>=0&&tick>end+1800{return}
  // Only pace live matches against fresh, advancing acknowledgements.
  // Never wait on absent seats, reconnect heartbeats or a stalled client.
  if g!=nil&&end<0{
   lag:=false
   for i:=range seats{
    s:=&seats[i]
    if s.p!=nil&&!s.ai&&tick-s.last>20&&time.Since(s.progress)<2*time.Second{lag=true;break}
   }
   if lag{continue}
  }
  batch:=future[tick]
  if batch==nil{batch=[]any{}}
  line,err:=json.Marshal([]any{tick,batch,status})
  if err!=nil||len(line)>1100000{return}
  line=append(line,10)
  if g!=nil&&!g.expired{
   g.bytes+=len(line)
   if g.bytes>384<<20||tick>=504000||g.spool.write(line)!=nil{log.Printf("EXPIRY step=%d size=%d",tick,g.bytes);g.spool.close();g.expired=true}
  }
  if g!=nil&&g.feed!=nil{g.publish21(false)}
  history[tick%historySize]=line
  if end<0 && g!=nil && !g.expired{review22.advance(&history,tick)}
  sent[tick%historySize]=time.Now()
  for i:=range seats{seats[i].push(line)}
  delete(future,tick)
  delete(hashes,tick-historySize)
  tick++
 }}
}
