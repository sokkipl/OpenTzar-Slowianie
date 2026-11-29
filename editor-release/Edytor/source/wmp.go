package main

import (
	"encoding/binary"
	"encoding/json"
	"fmt"
	"os"
	"path/filepath"
	"strconv"
	"strings"
)

var le = binary.LittleEndian

func check(ok bool, msg string) {
	if !ok {
		panic(msg)
	}
}
func must(e error) {
	if e != nil {
		panic(e)
	}
}

type entry struct {
	size  int
	pages []int
}
type archive struct {
	raw   []byte
	used  map[int]bool
	nodes map[string]entry
}

func (a *archive) block(i int) []byte {
	check(i > 0 && i < (len(a.raw)+511)/512 && !a.used[i], "Uszkodzona lub współdzielona strona HPFS")
	a.used[i] = true
	return a.raw[i*512 : min((i+1)*512, len(a.raw))]
}
func (a *archive) inode(i int) entry {
	p := a.block(i)
	size := int(le.Uint32(p))
	depth := int(le.Uint32(p[4:]))
	check(depth <= 3 && size <= len(a.raw), "Błędny węzeł")
	e := entry{size: size}
	var walk func([]byte, int)
	walk = func(ptr []byte, d int) {
		for len(ptr) >= 4 && len(e.pages) < (size+511)/512 {
			idx := int(le.Uint32(ptr))
			b := a.block(idx)
			if d == 0 {
				check(len(b) >= min(512, size-len(e.pages)*512), "Niepełna strona")
				e.pages = append(e.pages, idx)
			} else {
				walk(b, d-1)
			}
			ptr = ptr[4:]
		}
	}
	walk(p[8:], depth)
	check(len(e.pages) == (size+511)/512, "Brak stron")
	return e
}
func (a *archive) read(e entry) []byte {
	out := make([]byte, e.size)
	for j, i := range e.pages {
		copy(out[j*512:], a.raw[i*512:min(i*512+512, len(a.raw))])
	}
	return out
}
func (a *archive) write(e entry, d []byte) {
	check(len(d) == e.size, "Niezgodny rozmiar")
	for j, i := range e.pages {
		copy(a.raw[i*512:], d[j*512:min((j+1)*512, len(d))])
	}
}
func (a *archive) dir(i int, path string, depth int) {
	check(depth < 33, "Zbyt głęboki katalog")
	d := a.read(a.inode(i))
	for len(d) > 0 {
		n := int(le.Uint32(d))
		t := le.Uint16(d[4:])
		l := int(le.Uint16(d[6:]))
		name := path + strings.ToLower(string(d[8:8+l]))
		d = d[8+l:]
		if t == 1 {
			a.dir(n, name+"/", depth+1)
		} else {
			check(t == 0, "Nieznany wpis")
			_, ok := a.nodes[name]
			check(!ok, "Powtórzony wpis")
			a.nodes[name] = a.inode(n)
		}
	}
}

type Mod struct {
	Id    int
	Name  string
	Map   map[string]int
	Extra map[string]int
}
type Object struct {
	Key                         string
	Id, Owner, X, Y, Class, Civ int
}
type Kingdom struct {
	Id, Civ int
	Name    string
}
type State struct {
	Kingdoms map[string]int
	Objects  map[string]int
}
type View struct {
	Kingdoms []Kingdom
	Objects  []Object
	Mods     []Mod
}

func jsonfile(p string, v any) { b, e := os.ReadFile(p); must(e); must(json.Unmarshal(b, v)) }
func run() {
	args := os.Args[1:]
	check(len(args) == 3 || len(args) == 5, "inspect mapa mods / export mapa mods projekt wynik")
	data, e := os.ReadFile(args[1])
	must(e)
	check(string(data[:4]) == "HPFS" && le.Uint32(data[4:]) == 512 && int(le.Uint32(data[8:])) == (len(data)+511)/512, "Błędny WMP")
	a := archive{data, map[int]bool{}, map[string]entry{}}
	a.dir(1, "", 0)
	var prefix string
	count := 0
	for k := range a.nodes {
		if strings.HasSuffix(k, ".kingdominfo") {
			prefix = strings.TrimSuffix(k, ".kingdominfo")
			count++
		}
	}
	check(count == 1, "Wymagana pojedyncza mapa WMP")
	node := func(ext string) entry { v, ok := a.nodes[prefix+ext]; check(ok, "Brak "+ext); return v }
	ke, oe := node(".kingdominfo"), node(".objects")
	k, o := a.read(ke), a.read(oe)
	check(len(k) == 8*152, "Błędna lista królestw")
	view := View{Objects: []Object{}, Mods: []Mod{}}
	mods := map[int]Mod{}
	paths, e := filepath.Glob(filepath.Join(args[2], "*", "mod.json"))
	must(e)
	for _, p := range paths {
		var m Mod
		jsonfile(p, &m)
		_, dup := mods[m.Id]
		check(!dup && m.Id >= 4 && m.Id <= 254 && m.Name != "", "Nieprawidłowa nacja "+p)
		for key, target := range m.Map {
			from, e := strconv.Atoi(key)
			check(e == nil && from > 0 && from < 144 && target >= 144 && target <= 65535, "Błędna klasa moda")
		}
		for _, target := range m.Extra {
			check(target >= 144 && target <= 65535, "Błędna klasa dodatkowa")
		}
		mods[m.Id] = m
		view.Mods = append(view.Mods, m)
	}
	s := State{}
	export := args[0] == "export"
	check((export && len(args) == 5) || (!export && args[0] == "inspect" && len(args) == 3), "Błędne argumenty")
	if export {
		jsonfile(args[3], &s)
	}
	for i := 0; i < 8; i++ {
		p := k[i*152:]
		c := int(p[88])
		name := strings.SplitN(string(p[:32]), "\x00", 2)[0]
		view.Kingdoms = append(view.Kingdoms, Kingdom{i + 1, c, name})
		if id, ok := s.Kingdoms[strconv.Itoa(i+1)]; ok {
			_, valid := mods[id]
			check(valid, "Nieznany mod")
			p[88] = byte(id)
		}
	}
	base := []int{0, 0, 1, 3, 39, 44, 74}
	seen := map[string]int{}
	found := 0
	records := 0
	for at := 0; at < len(o); {
		r := o[at:]
		code := le.Uint32(r[1:])
		length := int(le.Uint32(r[5:]))
		check(length >= 56 && length <= 65536, "Błędna długość obiektu")
		p := r[9 : 9+length]
		group := int(code >> 16)
		check(group < len(base), "Nieznana grupa")
		cls := base[group] + int(code&65535)
		owner := int(p[12])
		id := int(le.Uint16(p[14:]))
		x, y := int(le.Uint16(p[8:])), int(le.Uint16(p[10:]))
		if owner >= 1 && owner <= 8 && (cls >= 1 && cls <= 73 || cls == 110 || cls == 112 || cls == 119 || cls >= 144) {
			stem := fmt.Sprintf("%d/%d/%d/%d/%d/%d", owner, id, x, y, cls, p[13])
			key := fmt.Sprintf("%s/%d", stem, seen[stem])
			seen[stem]++
			view.Objects = append(view.Objects, Object{key, id, owner, x, y, cls, int(p[13])})
			m, active := mods[s.Kingdoms[strconv.Itoa(owner)]]
			target, manual := s.Objects[key]
			if manual {
				found++
				check(active, "Brak nacji dla przypisania")
			}
			if active && (manual || int(p[13]) == view.Kingdoms[owner-1].Civ || p[13] == 0 && cls <= 73) {
				if !manual {
					target = m.Map[strconv.Itoa(cls)]
				} else {
					valid := false
					for _, v := range m.Map {
						valid = valid || v == target
					}
					for _, v := range m.Extra {
						valid = valid || v == target
					}
					check(valid, "Nieznana klasa w przypisaniu")
				}
				p[13] = byte(m.Id)
				if target != 0 {
					le.PutUint32(r[1:], uint32(6<<16|target-74))
					le.PutUint16(p[2:], uint16(target))
				}
			}
		}
		records++
		at += 9 + length
	}
	check(records == int(le.Uint32(a.read(node(".header"))[8:])), "Niezgodna liczba obiektów")
	if !export {
		must(json.NewEncoder(os.Stdout).Encode(view))
		return
	}
	check(found == len(s.Objects), "Przypisany obiekt zmienił pozycję lub został usunięty. Odśwież mapę i sprawdź przypisania.")
	a.write(ke, k)
	a.write(oe, o)
	out := args[4]
	f, e := os.OpenFile(out, os.O_CREATE|os.O_EXCL|os.O_WRONLY, 0644)
	must(e)
	_, e = f.Write(data)
	closeErr := f.Close()
	if e != nil || closeErr != nil {
		os.Remove(out)
		must(e)
		must(closeErr)
	}
}
func main() {
	defer func() {
		if r := recover(); r != nil {
			fmt.Fprintln(os.Stderr, r)
			os.Exit(1)
		}
	}()
	run()
}
