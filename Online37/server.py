from pathlib import Path
def edit(path,old,new):
 p=Path(path)
 s=p.read_text()
 assert s.count(old)==1,(path,old[:60],s.count(old))
 p.write_text(s.replace(old,new))
p='Online03/session09.go'
edit(p,'type packet09 struct {','type packet09 struct { Surrender37 bool;')
edit(p,' tick:=0',''' var ballots [8]time.Time
 tick:=0''')
edit(p,'  t:=in.Tick',r'''  t:=in.Tick
  if in.Surrender37{
   // Only the attached seat can vote, never accept a team or a winner from a packet.
   if g==nil||tick==0||end>=0||t<1||t>tick||tick-t>100||s.last<0||in.Winner!=0||in.Replaying||len(in.Orders)!=0{continue}
   now:=time.Now()
   if now.Before(ballots[ev.i]){continue}
   ballots[ev.i]=now.Add(30*time.Second)
   half:=(len(q)+1)/2
   side:=ev.i/half
   have,need:=0,0
   for j:=range seats{
    if j/half!=side||q[j]==nil{continue}
    need++
    if seats[j].p!=nil&&now.Before(ballots[j]){have++}
   }
   if have<need{
    note,_:=json.Marshal([]int{-37,have,need})
    for j:=range seats{if j/half==side{seats[j].push(append(note,10))}}
    continue
   }
   w:=2-side
   g.steps=tick
   // Surrender is not abandonment. Never apply the disconnect cooldown.
   g.leavers=nil
   ok:=db.finish(g,w)
   notice,_:=json.Marshal([]int{-38,w})
   if ok&&g.feed!=nil{tv21.Lock();g.feed.winner37=w;tv21.Unlock()}
   for j:=range seats{
    if ok{seats[j].push(append(notice,10))}else{seats[j].push([]byte("[-5]\n"))}
   }
   time.Sleep(time.Second/4)
   return
  }''')
edit(p,'  if in==nil{s.disconnect();continue}','  if in==nil{ballots[ev.i]=time.Time{};s.disconnect();continue}')
edit(p,'   restart:=ev.from<0','   ballots[ev.i]=time.Time{}\n   restart:=ev.from<0')
p='Online03/tv21.go'
edit(p,'type feed21 struct{','type feed21 struct{\n winner37 int')
edit(p,'ok:=!f.failed;tv21.Unlock();if ok{p.send([]int{-9})}', 'ok,w:=!f.failed,f.winner37;tv21.Unlock();if ok{if w>0{p.send([]int{-38,w})}else{p.send([]int{-9})}}')
