package main

import (
    "log"
    "time"
)

// A fresh high ACK age is not proof of a stalled simulation. In particular,
// one slow path must never set the clock for every other player.
type pace28 struct {
    peakGap, peakQueue, affected, skipped int
    nextPause time.Time
}

func (p *pace28) pause(seats []seat09, tick int, now time.Time) bool {
    slow := 0
    for i := range seats {
        s := &seats[i]
        if s.p == nil || s.ai || s.last < 0 || now.Sub(s.progress) >= 2*time.Second {
            continue
        }
        p.peakQueue = max(p.peakQueue, len(s.out))
        gap := tick - s.last
        p.peakGap = max(p.peakGap, gap)
        if gap > 20 {
            slow++
        }
    }
    if slow == 0 {
        return false
    }
    p.affected++
    // Count against the original roster. A disconnect cannot give a lone
    // lagging seat a majority. Allow at most one 50 ms pause per second.
    if slow*2 <= len(seats) || now.Before(p.nextPause) {
        return false
    }
    p.nextPause = now.Add(time.Second)
    p.skipped++
    return true
}

func (p *pace28) report(size int, ranked bool) {
    log.Printf("PACE28 size=%d ranked=%t gap=%d queue=%d affected=%d skipped=%d",
        size, ranked, p.peakGap, p.peakQueue, p.affected, p.skipped)
}
