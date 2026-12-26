package main
import("sort";"math/bits";"time")
func(h *hub)rank(q []*entry,n int)([]*entry,[]*entry){
 elo:=func(i int)int{return h.users[q[i].id].Score.Elo}
 sort.SliceStable(q,func(i,j int)bool{return elo(i)<elo(j)})
 start,best:=-1,201
 for i:=0;i+2*n<=len(q);i++{
  spread:=elo(i+2*n-1)-elo(i)
  if spread<best{start=i;best=spread}
 }
 if start<0{return nil,q}
 mask,delta:=0,int(^uint(0)>>1)
 for m:=1;m<1<<(2*n);m+=2{
  if bits.OnesCount(uint(m))!=n{continue}
  d:=0
  for i:=0;i<2*n;i++{if m&(1<<i)!=0{d+=elo(start+i)}else{d-=elo(start+i)}}
  if d<0{d=-d}
  if d<delta{mask=m;delta=d}
 }
 chosen:=append([]*entry{},q[start:start+2*n]...)
 for i,x:=range chosen{x.team=1;if mask&(1<<i)==0{x.team=2}}
 return chosen,append(q[:start],q[start+2*n:]...)
}
func forfeit(g *game10,seats []seat09,votes map[int]int)int{
 n:=len(seats)/2
 left:=[2]bool{}
 online:=[2]bool{}
 g.leavers=map[int]bool{}
 for i,s:=range seats{
  if votes[i]!=0||s.p!=nil&&time.Since(s.heard)<8*time.Second{online[i/n]=true;continue}
  if s.ai{left[i/n]=true;g.leavers[i]=true}
 }
 if left[0]&&left[1]{return -1}
 if left[0]&&online[1]{return 2}
 if left[1]&&online[0]{return 1}
 return 0
}
