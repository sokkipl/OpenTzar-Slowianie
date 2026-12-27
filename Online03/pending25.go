package main

import (
    "log"
    "time"
)

// Bound the number of completed games retaining spools and seats in memory.
// If full, fall back to synchronous verification. Only the owning match
// goroutine releases admission and commits Elo, never the verifier.
var pending25 = make(chan struct{}, 16)

func await25(confirm func() bool, detach func(), grace time.Duration) bool {
    if detach == nil { return confirm() }
    select {
    case pending25 <- struct{}{}:
        defer func(){ <-pending25 }()
    default:
        return confirm()
    }
    done := make(chan bool,1)
    go func(){ done <- confirm() }()
    timer := time.NewTimer(grace)
    defer timer.Stop()
    select {
    case ok := <-done: return ok
    case <-timer.C:
        detach()
        log.Print("PENDING25 released seats while replay verification continues")
        return <-done
    }
}

// Release both admission and identity once. The old match can finish after
// the same accounts have rejoined and must not remove their new tickets.
func (h *hub) admission25(g *game10, admitted bool) func() {
    kind := category20(g)
    released := false
    return func(){
        if released { return }
        released = true
        h.Lock()
        for _,id := range g.ids { delete(h.busy,id);delete(h.live,id) }
        h.Unlock()
        if admitted { release20(g,kind) }
    }
}
