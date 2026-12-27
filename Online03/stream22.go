package main

import (
    "bytes"
    "context"
    "encoding/json"
    "log"
    "os"
    "strconv"
    "sync/atomic"
    "time"
)

// Each worker owns a complete authoritative simulation. Bound the number
// separately from the two on-demand replay slots. Zero selects offline review.
var streams22 = make(chan struct{}, streamLimit22())

func streamLimit22() int {
    n, err := strconv.Atoi(os.Getenv("OT_LIVE_REVIEWS"))
    if err != nil { return 12 }
    return max(0, min(n, 12))
}

type stream22 struct {
    cancel context.CancelFunc
    lines chan []byte
    done chan bool
    queuedBytes atomic.Int64
    sent int
    stopped bool
}

func start22(g *game10) *stream22 {
    if g == nil || !g.ranked || overloaded20.Load() { return nil }
    select {
    case streams22 <- struct{}{}:
    default: return nil
    }
    ctx, cancel := context.WithTimeout(context.Background(), 8*time.Hour)
    s := &stream22{cancel:cancel, lines:make(chan []byte, 512), done:make(chan bool,1)}
    header, _ := json.Marshal(map[string]any{
        "Seed":g.seed, "Roster":g.roster, "Side":g.side,
        "Ticks":0, "Hash":"", "Winner":0, "Stream":true,
    })
    go func() {
        defer func(){ <-streams22 }()
        defer cancel()
        defer close(s.done)
        cmd := command22(ctx)
        if cmd == nil { return }
        w, err := cmd.StdinPipe()
        if err != nil { return }
        defer w.Close()
        var out bytes.Buffer
        cmd.Stdout = &out
        if cmd.Start() != nil { return }
        waited := false
        defer func(){ if !waited { cancel(); cmd.Wait() } }()
        if _, err = w.Write(append(header, 10)); err != nil { return }
        frames := 0
        for {
            select {
            case <-ctx.Done(): return
            case line, more := <-s.lines:
                if !more {
                    w.Close()
                    err = cmd.Wait()
                    waited = true
                    s.done <- verdict22(out.Bytes(), err, frames)
                    return
                }
                s.queuedBytes.Add(-int64(len(line)))
                if _, err = w.Write(line); err != nil { return }
                if line[0] == '[' { frames++ }
            }
        }
    }()
    return s
}

func (s *stream22) stop() {
    if s != nil && !s.stopped { s.stopped = true; s.cancel() }
}

// Never delay the match on disk or verifier I/O. The independent gzip
// transcript remains available when a worker falls behind or exits.
func (s *stream22) offer(line []byte) bool {
    if s == nil || s.stopped || len(line)==0 { return false }
    // A short CPU spike should not discard minutes of completed simulation.
    // Cap queue memory independently of the 512 frame burst allowance.
    if s.queuedBytes.Add(int64(len(line)))>8<<20 { s.stop(); return false }
    select {
    case <-s.done: s.stop()
    case s.lines <- line: return true
    default: s.stop()
    }
    return false
}

const tail22 = 40

func (s *stream22) advance(history *[historySize][]byte, tick int) {
    if s != nil && !s.stopped && tick >= tail22 && s.offer(history[s.sent%historySize]) {
        s.sent++
    }
}

func (s *stream22) confirm(g *game10, seed,winner int, hash string, history *[historySize][]byte) bool {
    started := time.Now()
    if g.expired || g.steps < 1 || g.steps > g.spool.frames || len(hash)!=64 { return false }
    if s != nil && !s.stopped && s.sent < g.steps && g.steps-s.sent <= tail22 {
        end, _ := json.Marshal(map[string]any{"Winner":winner,"Hash":hash,"Ticks":g.steps})
        if s.offer(append(end,10)) {
            for i:=s.sent; i<g.steps; i++ {
                if !s.offer(history[i%historySize]) { break }
            }
            if !s.stopped {
                close(s.lines)
                select {
                case ok, returned := <-s.done:
                    if returned {
                        log.Printf("REVIEW22 live=%d tail=%d finish_ms=%d",s.sent,g.steps-s.sent,time.Since(started).Milliseconds())
                        return ok
                    }
                case <-time.After(15*time.Second):
                }
            }
        }
    }
    s.stop()
    log.Print("REVIEW22 offline")
    return verify14(g,seed,winner,hash)
}
