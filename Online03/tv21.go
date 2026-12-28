package main

import(
 "compress/gzip"
 "crypto/rand"
 "crypto/sha256"
 "encoding/json"
 "io"
 "os"
 "slices"
 "sort"
 "strings"
 "sync"
 "time"
 "unicode"
)

type show21 struct{
 Match string
 Size,Delay,Steps,Viewers,Views int
 Ranked,Tournament,Private,Live bool
 Players []string
 At int64
}
type cut21 struct{ end int64; ready time.Time; frames int }
type feed21 struct{
 show21
 pin [32]byte
 invite map[string]bool
 header []byte
 path string
 cuts []cut21
 closed,failed bool
 chat []string
}
type viewer21 struct{ id string; f *feed21 }
var tv21=struct{
 sync.Mutex
 live map[string]*feed21
 active map[string]*feed21
 queue []*viewer21
 seen map[string]map[string]bool
}{live:map[string]*feed21{},active:map[string]*feed21{},seen:map[string]map[string]bool{}}

func(g *game10)open21(){
 if g.tvOff||g.side==0{return}
 delay:=g.delay21
 if g.ranked{delay=300}
 if g.cup21{delay=max(300,delay)}
 f:=&feed21{show21:show21{Match:rand.Text(),Live:true,At:time.Now().Unix(),Size:(len(g.ids)+1)/2,Ranked:g.ranked,Tournament:g.cup21,Delay:delay,Private:g.pin21!=[32]byte{},Players:slices.Clone(g.ids)},pin:g.pin21,invite:g.invite21}
 colors:=slices.Clone(g.colors)
 for i,c:=range colors{if c==0{colors[i]=i+1}}
 f.header,_=json.Marshal(g.header30([]any{g.seed,len(g.ids),1,"watch",g.roster,0,g.side,colors}))
 f.header=append(f.header,10)
 tv21.Lock();defer tv21.Unlock()
 tv21.live[f.Match]=f
 g.feed=f
}
func(g *game10)publish21(final bool){
 f:=g.feed;if f==nil{return}
 s:=&g.spool
 if !final&&!g.expired&&s.frames%20!=0{return}
 tv21.Lock();defer tv21.Unlock()
 if f.closed{return}
 if g.expired||s.file==nil||s.seal()!=nil{f.failed=true}else{
  offset,e:=s.file.Seek(0,io.SeekCurrent)
  if e!=nil{f.failed=true}else if s.frames>f.Steps{
   f.path=s.file.Name()
   f.Steps=s.frames
   f.cuts=append(f.cuts,cut21{offset,time.Now().Add(time.Duration(f.Delay)*time.Second),s.frames})
  }
 }
 if final||f.failed{
  f.closed=true;f.failed=f.failed||!g.settled
  delete(tv21.live,f.Match)
  if !g.settled{delete(tv21.seen,f.Match)}
 }
}
func(f *feed21)allowed(id,code string)bool{
 return !f.Private||f.invite[id]||f.pin==sha256.Sum256([]byte(code))
}
func(h *hub)list21(id string,a login)any{
 top:=map[string]bool{}
 if a.Kind==1{for _,v:=range h.board(){top[strings.ToLower(v.Nick)]=true}}
 h.Lock();defer h.Unlock()
 if !h.allow("tvlist:"+id,40){return msg("Poczekaj chwilę")}
 me:=h.users[id]
 out:=[]show21{}
 filter:=func(v show21)bool{
  if a.Target!=""&&!slices.Contains(v.Players,strings.ToLower(a.Target)){return false}
  if a.Kind==4&&!v.Tournament{return false}
  if a.Kind==1||a.Kind==3{
   for _,p:=range v.Players{if a.Kind==1&&top[p]||a.Kind==3&&slices.Contains(me.Friends,p){return true}}
   return false
  }
  return true
 }
 tv21.Lock()
 for _,f:=range tv21.live{
  if a.Kind==2||a.Kind==5||!f.allowed(id,a.Room)||!filter(f.show21){continue}
  v:=f.show21;v.Views=len(tv21.seen[v.Match])
  out=append(out,v)
 }
 tv21.Unlock()
 if a.Kind!=0{
  seen:=map[string]bool{}
  for _,u:=range h.users{
   for i:=len(u.History)-1;i>=0;i--{
    b:=u.History[i]
    if time.Now().Unix()-b.At>7*day{break}
    if !b.Public21||seen[b.Match]{continue}
    seen[b.Match]=true
    v:=show21{Match:b.Match,Players:b.Players,Size:len(b.Players)/2,Ranked:b.Ranked,Tournament:b.Cup21,Steps:b.Steps,At:b.At,Views:b.Views21}
    if !filter(v){continue}
    if _,e:=os.Stat(h.file16(b.Match));e!=nil{continue}
    tv21.Lock();v.Views=max(v.Views,len(tv21.seen[b.Match]));tv21.Unlock()
    out=append(out,v)
   }
  }
 }
 sort.Slice(out,func(i,j int)bool{
  if out[i].Live!=out[j].Live{return out[i].Live}
  if (a.Kind==2||a.Kind==5)&&out[i].Views!=out[j].Views{return out[i].Views>out[j].Views}
  if out[i].At==out[j].At{return out[i].Match<out[j].Match}
  return out[i].At>out[j].At
 })
 if a.Kind==5&&len(out)>1{out=out[:1]}
 return out[:min(100,len(out))]
}
func seen21(match,id string){
 if tv21.seen[match]==nil{tv21.seen[match]=map[string]bool{}}
 tv21.seen[match][id]=true
}
func (f *feed21)eligible(now time.Time,index int)bool{
 return index<len(f.cuts)&&!f.failed&&(f.closed||!now.Before(f.cuts[index].ready))
}
func(h *hub)view21(id string,a login,p *player){
 defer p.close()
 h.Lock()
 if h.busy[id]||!h.allow("spectate:"+id,10){h.Unlock();return}
 tv21.Lock()
 f:=tv21.live[a.Match]
 if f==nil||!f.allowed(id,a.Room)||len(tv21.queue)>=80||tv21.active[id]!=nil{
  tv21.Unlock();h.Unlock();p.send([]int{-3});return
 }
 h.busy[id]=true
 v:=&viewer21{id,f}
 tv21.queue=append(tv21.queue,v)
 tv21.Unlock();h.Unlock()
 defer func(){
  tv21.Lock()
  if tv21.active[id]==f{delete(tv21.active,id);f.Viewers--}
  tv21.queue=slices.DeleteFunc(tv21.queue,func(q *viewer21)bool{return q==v})
  tv21.Unlock()
  h.Lock();delete(h.busy,id);h.Unlock()
 }()
 go p.read()
 last:=-1
 for {
  tv21.Lock()
  if f.closed{tv21.Unlock();return}
  pos:=1
  for _,q:=range tv21.queue{if q==v{break};if q.f.Viewers<15||q.f==f{pos++}}
  if pos==1&&f.Viewers<15&&len(tv21.active)<40{
   tv21.queue=slices.DeleteFunc(tv21.queue,func(q *viewer21)bool{return q==v})
   tv21.active[id]=f;f.Viewers++;tv21.Unlock();break
  }
  tv21.Unlock()
  if pos!=last{if p.send([]int{-20,pos})!=nil{return};last=pos}
  select{case <-p.done:return;case <-time.After(time.Second):}
 }
 var file *os.File
 var offset int64
 index,chats:=0,0
 defer func(){if file!=nil{file.Close()}}()
 for{
  tv21.Lock()
  if f.failed||f.closed&&index==len(f.cuts){
   ok:=!f.failed;tv21.Unlock();if ok{p.send([]int{-9})};return
  }
  if file==nil&&f.path!=""{
   var e error
   file,e=os.Open(f.path)
   if e!=nil{tv21.Unlock();return}
  }
  now:=time.Now()
  end:=offset
  for f.eligible(now,index){end=f.cuts[index].end;index++}
  remaining:=max(0,f.Delay-int(now.Unix()-f.At))
  var chat []string
  if end>0&&len(f.chat)>chats{chat=slices.Clone(f.chat[chats:]);chats=len(f.chat)}
  if offset==0&&end>0{seen21(f.Match,id)}
  tv21.Unlock()
  if end>offset{
   p.SetWriteDeadline(time.Now().Add(30*time.Second))
   if offset==0{if _,e:=p.Write(f.header);e!=nil{return}}
   z,e:=gzip.NewReader(io.NewSectionReader(file,offset,end-offset));if e!=nil{return}
   _,e=io.Copy(p.Conn,z);z.Close();if e!=nil{return}
   offset=end
  }else if end==0&&remaining!=last{
   if p.send([]int{-21,remaining})!=nil{return};last=remaining
  }
  for _,line:=range chat{if p.send([]any{-22,line})!=nil{return}}
  select{
  case <-p.done:return
  case line:=<-p.lines:
   var entry struct{Chat string}
   if len(line)>512||json.Unmarshal(line,&entry)!=nil||!validChat21(entry.Chat){return}
   h.Lock();allowed:=h.allow("tvchat:"+id,12);h.Unlock()
   if allowed{
    tv21.Lock()
    if len(f.chat)<2000{f.chat=append(f.chat,id+" • "+entry.Chat)}
    tv21.Unlock()
   }
  case <-time.After(100*time.Millisecond):
  }
 }
}
func validChat21(line string)bool{return strings.TrimSpace(line)!=""&&len([]rune(line))<=64&&strings.IndexFunc(line,unicode.IsControl)<0&&!strings.Contains(line,"|")}

