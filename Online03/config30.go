package main

import ("slices";"strings";"unicode";"fmt")

type bot30 struct{ Team,Civ,AI int }
type config30 struct{
 Players,Shape,Terrain,Deposits,Game,Win,Limit,Pop,Level,Resources int
 Guarded,Animals,Items,Cliffs,Gateways,Fog,Explored,Resign bool
 Bots []bot30
 Scripts [8]int
}

func (c *config30)valid(side int,players []guest15)bool{
 if c==nil||!slices.Contains([]int{64,96,128,192,256,384,512},side){return false}
 if c.Players<2||c.Players>8||c.Shape<0||c.Shape>5||c.Terrain<0||c.Terrain>4||c.Game<0||c.Game>1||c.Win<0||c.Win>3{return false}
 if side==64&&(c.Players>4||c.Shape==2)||side<=96&&(c.Players>6||c.Shape==4)||side<=128&&c.Shape==1{return false}
 for _,v:=range []int{c.Deposits,c.Resources,c.Level}{if v<0||v>2{return false}}
 if !slices.Contains([]int{50,100,150,200},c.Pop)||c.Limit<=0||c.Limit>2000||c.Win==2&&(c.Limit>180||c.Limit%30!=0)||c.Win==3&&c.Limit%200!=0{return false}
 if len(c.Bots)>0&&len(players)<2||len(players)+len(c.Bots)>c.Players{return false}
 var n [3]int
 for _,p:=range players{n[p.Team]++}
 for _,b:=range c.Bots{
  if b.Team<0||b.Team>2||b.Civ<0||b.Civ>4||b.AI<0||b.AI>4{return false}
  n[b.Team]++
 }
 return n[1]<=(c.Players+1)/2&&n[2]<=c.Players/2
}
func (r *room15)humans()int{
 if r.Config!=nil{return r.Config.Players-len(r.Config.Bots)}
 return 2*r.Size
}
func(r *room15)fill30(q []*entry)([]*entry,*config30){
 if r==nil||r.Config==nil{return q,nil}
 c:=*r.Config;c.Scripts=[8]int{}
 used:=[9]bool{}
 for _,p:=range q{used[p.color]=true}
 for j,b:=range c.Bots{
  color:=1;for used[color]{color++};used[color]=true
  q=append(q,&entry{id:fmt.Sprintf("$bot%d",j+1),color:color,team:b.Team,civ:b.Civ})
 }
 return q,&c
}
func(g *game10)header30(row []any)[]any{if g.config!=nil{return append(row,g.config)};return row}
func(h *hub)hall30(id string,a login)any{
 if !h.allow("hall:"+id,60){return msg("Poczekaj chwilę")}
 if a.Target!=""{
  s:=strings.TrimSpace(a.Target)
  if len([]rune(s))>128||s==""||strings.IndexFunc(s,unicode.IsControl)>=0||!h.allow("send30:"+id,12){return msg("Sprawdź wiadomość lub limit")}
  h.hall=append(h.hall,id+" • "+s)
  if len(h.hall)>40{h.hall=h.hall[1:]}
 }
 out:=[]string{}
 for _,line:=range h.hall{if !slices.Contains(h.users[id].Blocked,strings.SplitN(line," ",2)[0]){out=append(out,line)}}
 return out
}
