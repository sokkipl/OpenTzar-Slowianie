package main

import (
 "regexp"
 "slices"
 "strings"
 "time"
)

// Each launcher invocation supplies a random, non-authorizing correlation ID.
// Membership is checked against the authenticated account AND that exact match
// attempt, so a failed queue, old pending result or spectator cannot reveal a
// different battle. This token is NOT exposed in the response.
var attemptRE42=regexp.MustCompile("^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$")

type postRoom42 struct{
 Match string
 Roster []string // includes bot seats only for correct team boundaries
 Attempts map[string][]string
 Present map[string]time.Time
 Left map[string]bool
 Ended time.Time
}
type postPlayer42 struct{
 Nick string
 Self,Ally,Present,Left bool
 Praise,Reports []int
 WhyPraise,WhyReport string
}
type postView42 struct{
 Match,State,Notice string
 Won bool
 Steps int
 Players []postPlayer42
}

func(h *hub)cleanPost42(now time.Time){
 for match,r:=range h.postRooms42{
  if !r.Ended.IsZero()&&now.Sub(r.Ended)>30*time.Minute{delete(h.postRooms42,match)}
 }
}
func(h *hub)openPost42(g *game10){
 h.Lock();defer h.Unlock()
 now:=time.Now();h.cleanPost42(now)
 if h.postRooms42==nil{h.postRooms42=map[string]*postRoom42{};h.postActive42=map[string]string{}}
 // Bound memory even if there are many short games. Never evict active rooms.
 if len(h.postRooms42)>=512{
  var oldest *postRoom42
  for _,r:=range h.postRooms42{if !r.Ended.IsZero()&&(oldest==nil||r.Ended.Before(oldest.Ended)){oldest=r}}
  if oldest==nil{return}
  delete(h.postRooms42,oldest.Match)
 }
 r:=&postRoom42{Match:g.match42,Roster:slices.Clone(g.ids),Attempts:map[string][]string{},Present:map[string]time.Time{},Left:map[string]bool{}}
 for _,id:=range r.Roster{
  if strings.HasPrefix(id,"$"){continue}
  r.Attempts[id]=nil
  if attemptRE42.MatchString(g.attempts42[id]){r.Attempts[id]=[]string{g.attempts42[id]}}
  h.postActive42[id]=r.Match
 }
 h.postRooms42[r.Match]=r
}
// Called under h.Lock() after authenticated resume lookup.
func(h *hub)backPost42(id,attempt string){
 if !attemptRE42.MatchString(attempt){return}
 r:=h.postRooms42[h.postActive42[id]]
 if r==nil||!r.Ended.IsZero(){return}
 old,ok:=r.Attempts[id]
 if !ok||slices.Contains(old,attempt){return}
 if len(old)>=8{old=old[len(old)-7:]}
 r.Attempts[id]=append(old,attempt)
}
func(h *hub)closePost42(g *game10){
 h.Lock();defer h.Unlock()
 if r:=h.postRooms42[g.match42];r!=nil{
  r.Ended=time.Now()
  for id:=range r.Attempts{if h.postActive42[id]==r.Match{delete(h.postActive42,id)}}
 }
}

func(h *hub)postmatch42(id string,a login)any{
 h.Lock();defer h.Unlock()
 now:=time.Now()
 h.cleanPost42(now)
 if !h.allow("post:"+id,60){return msg("Poczekaj chwilę")}
 if !attemptRE42.MatchString(a.Attempt)||a.Kind<0||a.Kind>1{return msg("Brak lobby zakończonego meczu")}
 var r *postRoom42
 for _,candidate:=range h.postRooms42{
  if slices.Contains(candidate.Attempts[id],a.Attempt){r=candidate;break}
 }
 if r==nil{return msg("Brak lobby zakończonego meczu")}
 if a.Kind==1{delete(r.Present,id);r.Left[id]=true;return msg("Opuszczono podsumowanie")}
 r.Present[id]=now;delete(r.Left,id)
 own:=find12(h.users[id],r.Match)
 out:=postView42{Match:r.Match,State:"pending",Notice:"Oczekujemy na zapis wyniku przez serwer.",Players:[]postPlayer42{}}
 if own!=nil{
  out.State="recorded";out.Notice="Wynik zapisany. Pochwały naliczają punkty według zasad Hali Sław, skargi wymagają weryfikacji."
  out.Won=own.Won;out.Steps=own.Steps
 }else if !r.Ended.IsZero(){out.State="unrecorded";out.Notice="Serwer nie potwierdził wyniku tego meczu. Oceny są niedostępne."}
 for i,peer:=range r.Roster{
  if strings.HasPrefix(peer,"$"){continue}
  v,ok:=h.users[peer];if !ok{continue}
  same:=i/((len(r.Roster)+1)/2)==slices.Index(r.Roster,id)/((len(r.Roster)+1)/2)
  row:=postPlayer42{Nick:v.Score.Nick,Self:peer==id,Ally:same,Present:now.Sub(r.Present[peer])<=10*time.Second,Left:r.Left[peer],Praise:[]int{},Reports:[]int{}}
  if peer!=id{
   for kind:=0;kind<4;kind++{
    if why:=h.ratingRefusal42(id,peer,r.Match,"praise",kind,now.Unix());why==""{
     row.Praise=append(row.Praise,kind)
    }else if kind==1{row.WhyPraise=why}
    if kind>0{
     if why:=h.ratingRefusal42(id,peer,r.Match,"report",kind,now.Unix());why==""{
      row.Reports=append(row.Reports,kind)
     }else if kind==3{row.WhyReport=why}
    }
   }
   if len(row.Praise)>0{row.WhyPraise=""}
   if len(row.Reports)>0{row.WhyReport=""}
  }
  out.Players=append(out.Players,row)
 }
 return out
}
