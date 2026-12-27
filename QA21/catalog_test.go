package main

import (
	"crypto/sha256"
	"fmt"
	"net"
	"os"
	"path/filepath"
	"slices"
	"strings"
	"testing"
	"time"
)

// Join after two segments were recorded, but only one has cleared the delay.
// Exercise the same socket, gzip boundaries and finish signal used by TV.
func TestTVLateJoin21(t *testing.T) {
	old := db.path
	db.path = filepath.Join(t.TempDir(), "accounts")
	defer func() { db.path = old }()
	h := hub{busy: map[string]bool{}}
	g := game10{side: 128, ranked: true, ids: []string{"red", "blue"}}
	g.open21()
	defer g.spool.close()
	defer func() {
		g.publish21(true)
		tv21.Lock()
		delete(tv21.seen, g.feed.Match)
		tv21.Unlock()
	}()
	for i := 0; i < 40; i++ {
		if err := g.spool.write([]byte(fmt.Sprintf("[%d,[],[]]\n", i))); err != nil {
			t.Fatal(err)
		}
		g.publish21(false)
	}
	if len(g.feed.cuts) != 2 || time.Until(g.feed.cuts[1].ready) < 299*time.Second {
		t.Fatal("expected two delayed segments")
	}
	g.feed.cuts[0].ready = time.Now().Add(-time.Second)
	v := probeTV21(&h, g.feed, "guest")
	defer v.stop()
	if !strings.Contains(v.read(t), "watch") {
		t.Fatal("missing viewer header")
	}
	readRange := func(from, to int) {
		t.Helper()
		for i := from; i < to; i++ {
			if got := v.read(t); got != fmt.Sprintf("[%d,[],[]]", i) {
				t.Fatalf("frame %d: %s", i, got)
			}
		}
	}
	readRange(0, 20)
	v.SetReadDeadline(time.Now().Add(300 * time.Millisecond))
	if _, err := v.r.Peek(1); err == nil {
		t.Fatal("future frame sent to late viewer")
	} else if e, ok := err.(net.Error); !ok || !e.Timeout() {
		t.Fatal(err)
	}
	v.SetReadDeadline(time.Now().Add(3 * time.Second))
	g.settled = true
	g.publish21(true)
	readRange(20, 40)
	if got := v.read(t); got != "[-9]" {
		t.Fatalf("missing replay end: %s", got)
	}
}

func TestTVCatalog21(t *testing.T) {
	h := hub{path: filepath.Join(t.TempDir(), "accounts"), users: map[string]account{
		"viewer": {Friends: []string{"blue"}},
		"red": {Score: score{Nick: "Red", W: 1}},
	}}
	games := []game10{
		{side: 128, ranked: true, ids: []string{"red", "gold"}},
		{side: 128, cup21: true, delay21: 60, ids: []string{"green", "blue"}},
		{side: 128, pin21: sha256.Sum256([]byte("private-tv-code")), ids: []string{"private", "orange"}},
		{side: 128, tvOff: true, ids: []string{"hidden", "white"}},
	}
	for i := range games {
		games[i].open21()
		defer games[i].publish21(true)
	}
	if games[3].feed != nil || games[1].feed.Delay != 300 {
		t.Fatal("disabled broadcast or tournament minimum")
	}
	a, b, private := games[0].feed.Match, games[1].feed.Match, games[2].feed.Match
	now := time.Now().Unix()
	battles := []Battle{
		{Match: "expired", Public21: true, At: now-8*day, Views21: 99},
		{Match: "secret", At: now, Views21: 98},
		{Match: "missing", Public21: true, At: now, Views21: 97},
		{Match: "popular", Public21: true, At: now-60, Views21: 20},
		{Match: "recent", Public21: true, At: now, Views21: 2},
	}
	if err := os.MkdirAll(filepath.Dir(h.file16("recent")), 0700); err != nil {
		t.Fatal(err)
	}
	for _, v := range battles {
		if v.Match != "missing" {
			if err := os.WriteFile(h.file16(v.Match), nil, 0600); err != nil {
				t.Fatal(err)
			}
		}
	}
	// The same battle appears in both players' histories.
	for _, id := range []string{"p1", "p2"} {
		h.users[id] = account{Chronicle: Chronicle{History: battles}}
	}
	check := func(req login, want ...string) {
		t.Helper()
		rows := h.list21("viewer", req).([]show21)
		var got []string
		for _, row := range rows {
			got = append(got, row.Match)
		}
		if !slices.Equal(got, want) {
			t.Fatalf("kind %d: got %v, want %v", req.Kind, got, want)
		}
	}
	check(login{Target: "ReD"}, a)
	check(login{Target: "private"})
	check(login{Target: "private", Room: "private-tv-code"}, private)
	check(login{Target: "hidden"})
	check(login{Kind: 1}, a)
	check(login{Kind: 2}, "popular", "recent")
	check(login{Kind: 3}, b)
	check(login{Kind: 4}, b)
	check(login{Kind: 5}, "popular")
}
