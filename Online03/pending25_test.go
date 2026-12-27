package main

import (
    "testing"
    "time"
)

func TestPending25(t *testing.T) {
    for _,ok:=range []bool{false,true} {
        ready:=make(chan struct{})
        count:=0
        result:=await25(func()bool{
            select{case <-ready:return ok;case <-time.After(time.Second):t.Error("seats held");return !ok}
        },func(){count++; close(ready)},time.Millisecond)
        if result!=ok || count!=1 { t.Fatal("pending changed the decision") }
    }
    if await25(func()bool{return false},func(){t.Fatal("fast verification detached")},time.Minute){t.Fatal("unverified")}
}

func TestOldMatchCannotReleaseNext25(t *testing.T) {
    h:=hub{busy:map[string]bool{"a":true},live:map[string]string{"a":"old"}}
    release:=h.admission25(&game10{ids:[]string{"a"}},false)
    release()
    if h.busy["a"] || h.live["a"]!="" {t.Fatal("still in game")}
    h.busy["a"]=true
    h.live["a"]="new"
    release()
    if !h.busy["a"] || h.live["a"]!="new" {t.Fatal("lost new game")}
}
