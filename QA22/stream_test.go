package main

import (
    "context"
    "encoding/json"
    "errors"
    "fmt"
    "strings"
    "testing"
)

func reviewProbe22(size int) *stream22 {
    _, cancel := context.WithCancel(context.Background())
    return &stream22{cancel:cancel, lines:make(chan []byte,size), done:make(chan bool,1)}
}

func TestReviewQueueFull22(t *testing.T) {
    s:=reviewProbe22(1)
    defer s.stop()
    if !s.offer([]byte("[0]")) || s.offer([]byte("[1]")) || !s.stopped {
        t.Fatal("a slow worker must be retired without stalling the match")
    }
    if s.offer([]byte("[2]")) { t.Fatal("stream restarted after a gap") }
}

func TestReviewLimits22(t *testing.T) {
    for value, expected := range map[string]int{"":12, "0":0, "-1":0, "4":4, "120":12} {
        t.Setenv("OT_LIVE_REVIEWS",value)
        if streamLimit22()!=expected { t.Fatal(value) }
    }
    if start22(nil)!=nil || start22(&game10{})!=nil { t.Fatal("unexpected worker") }
}

func TestReviewTail22(t *testing.T) {
    for _, steps := range []int{1,39,40,41,1501,12800} {
        for _, accepted := range []bool{false,true} {
            var h [historySize][]byte
            s:=reviewProbe22(64)
            g:=game10{steps:steps}
            // Include one extra frame between the match end and the first vote.
            g.spool.frames=steps+1
            next:=0
            check:=func(row []byte) {
                if string(row)!=fmt.Sprintf("[%d]",next) { t.Errorf("step %d got %q",next,row) }
                next++
            }
            for i:=0;i<g.spool.frames;i++ {
                h[i%historySize]=[]byte(fmt.Sprintf("[%d]",i))
                s.advance(&h,i)
                if i>=tail22 { check(<-s.lines) }
            }
            if next!=max(0,g.spool.frames-tail22) { t.Fatal("bad prefix") }
            hash:=strings.Repeat("a",64)
            go func(){ for line:=range s.lines {
                if line[0]=='{' {
                    var v struct{Ticks,Winner int;Hash string}
                    if json.Unmarshal(line,&v)!=nil || v.Ticks!=steps || v.Winner!=2 || v.Hash!=hash {
                        t.Error("bad final marker")
                    }
                } else { check(line) }
            };s.done<-accepted }()
            if s.confirm(&g,1,2,hash,&h)!=accepted || next!=steps { t.Fatal("result or length",steps) }
            s.stop()
        }
    }
}

func TestReviewVerdict22(t *testing.T) {
    yes:=[]byte(`{"Verified":true,"Title":"ranked"}`)
    if !verdict22(yes,nil,42) || verdict22(yes,errors.New("worker failed"),42) {
        t.Fatal("process exit status")
    }
    for _, value:=range []string{"", "{}", `{"Verified":true,"Title":"single"}`, `{"Verified":false,"Title":"ranked"}`, string(yes)+"{}"} {
        if verdict22([]byte(value),nil,42) { t.Fatalf("accepted %q",value) }
    }
    g:=game10{steps:1}
    g.spool.frames=1
    s:=reviewProbe22(2)
    defer s.stop()
    var h [historySize][]byte
    if s.confirm(&g,1,1,"",&h) { t.Fatal("missing hash") }
    g.expired=true
    if s.confirm(&g,1,1,strings.Repeat("a",64),&h) { t.Fatal("expired") }
}

func TestDefaultCapacity23(t *testing.T) {
    if cap(streams22)!=12 || cap(replaySlots)!=2 { t.Fatalf("expected 12+2, got %d+%d",cap(streams22),cap(replaySlots)) }
}
