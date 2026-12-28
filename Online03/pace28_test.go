package main

import (
    "testing"
    "time"
)

func TestOneSlowSeat28(t *testing.T) {
    now := time.Now()
    for _, n := range []int{2,4,6,8} {
        seats := make([]seat09,n)
        for i := range seats {
            seats[i] = seat09{p:&player{}, last:99, progress:now}
        }
        var p pace28
        seats[0].last = 55
        if p.pause(seats,100,now) || p.affected!=1 || p.peakGap!=45 { t.Fatal(n,p) }
        for i:=1; i<n; i++ { seats[i].p=nil }
        if p.pause(seats,100,now) { t.Fatal("absent seats",n) }
    }
}

func TestMajorityBudget28(t *testing.T) {
    now := time.Now()
    seats := make([]seat09,4)
    for i := range seats { seats[i]=seat09{p:&player{},last:80,progress:now} }
    var p pace28
    if p.pause(seats,100,now) { t.Fatal("threshold") }
    seats[2].ai=true
    seats[3].progress=now.Add(-2*time.Second)
    if p.pause(seats,101,now) { t.Fatal("AI or stale") }
    seats[2].ai=false
    for i:=0; i<40; i++ {
        if p.pause(seats,101,now.Add(time.Duration(i)*50*time.Millisecond)) != (i%20==0) { t.Fatal("budget",i) }
    }
    if p.skipped!=2 || p.pause(seats,101,now.Add(2*time.Second)) { t.Fatal("timeout",p) }
}
