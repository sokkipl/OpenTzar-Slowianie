package main

import(
 "os"
 "runtime"
 "strconv"
 "strings"
 "sync"
 "sync/atomic"
 "time"
)
func max20()int{
 n,_:=strconv.Atoi(os.Getenv("OT_MAX_PLAYERS"))
 if n>=8&&n<=160{return n}
 return 80
}
var overloaded20 atomic.Bool
func monitor20(){
 // Pause new starts on sustained memory pressure or a starved scheduler.
 var mem runtime.MemStats
 t:=time.NewTicker(time.Second)
 defer t.Stop()
 late:=0
 for at:=range t.C{
  runtime.ReadMemStats(&mem)
  pressure:=mem.Alloc>1100<<20||time.Since(at)>150*time.Millisecond
  if data,e:=os.ReadFile("/proc/meminfo");e==nil{
   for _,line:=range strings.Split(string(data),"\n"){
    if strings.HasPrefix(line,"MemAvailable:"){
     available,_:=strconv.Atoi(strings.Fields(line)[1])
     pressure=pressure||available<300*1024
    }
   }
  }
  if pressure{late=min(4,late+1)}else{late=max(0,late-1)}
  if late>=2{overloaded20.Store(true)}else if late==0{overloaded20.Store(false)}
 }
}
type limits20 struct{
 sync.Mutex
 active int
 used [2][5]int
 waiting []*game10
 next time.Time
}
var gate20 limits20
func category20(g *game10)int{if g.ranked{return 1};return 0}
func(l *limits20)order()[]*game10{
 var reserved,extra []*game10
 claims:=l.used
 for _,g:=range l.waiting{
  k,n:=category20(g),len(g.ids)/2
  if claims[k][n]<1+2*k{
   reserved=append(reserved,g)
   claims[k][n]++
  }else{extra=append(extra,g)}
 }
 return append(reserved,extra...)
}
func wait20(ps []*player,g *game10)bool{
 l:=&gate20
 l.Lock();l.waiting=append(l.waiting,g);l.Unlock()
 defer func(){
  l.Lock();defer l.Unlock()
  for i,v:=range l.waiting{if v==g{l.waiting=append(l.waiting[:i],l.waiting[i+1:]...);return}}
 }()
 last:=-1
 until:=time.Now().Add(30*time.Minute)
 for time.Now().Before(until){
  for _,p:=range ps{if p==nil{continue};select{case <-p.done:return false;default:}}
  l.Lock()
  pos:=1
  for _,v:=range l.order(){if v==g{break};pos++}
  if pos==1&&l.active+len(ps)<=max20()&&!overloaded20.Load()&&time.Now().After(l.next){
   l.active+=len(ps);l.used[category20(g)][len(ps)/2]++
   l.next=time.Now().Add(150*time.Millisecond)
   l.Unlock()
   return true
  }
  l.Unlock()
  if pos!=last{
   for _,p:=range ps{if p!=nil&&p.send([]int{-20,pos})!=nil{return false}}
   last=pos
  }
  time.Sleep(200*time.Millisecond)
 }
 return false
}
func release20(g *game10,kind int){
 l:=&gate20
 l.Lock();defer l.Unlock()
 l.active-=len(g.ids);l.used[kind][len(g.ids)/2]--
}

