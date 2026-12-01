package nativewmp

import (
 "fmt"
 "strings"
)

// Draft is an append-only edit request. Width and Height must be obtained from
// the engine's decoded terrain, not inferred from the HPFS container. Templates
// must be complete, reference-free, same-class native records validated by the
// engine; this module does not manufacture them or validate terrain footprints.
type Draft struct {
 Width, Height int
 Nations map[int]byte
 Add []Placement
}
type Placement struct { Template Record; Owner byte; X,Y,ID uint16 }

// ApplyDraft modifies only the native records, object count and explicitly
// selected player nations. It never writes a file or mutates any input. The
// returned bytes still require an independent engine read before production use.
func ApplyDraft(raw []byte, defs Registry, supported map[byte]bool, draft Draft) ([]byte,error) {
 if draft.Width<=0 || draft.Height<=0 || draft.Width>65536 || draft.Height>65536 {return nil,fmt.Errorf("invalid map bounds")}
 a,e:=readHPFS(raw);if e!=nil{return nil,e}
 prefix:="";found:=false
 for name:=range a.files {if strings.HasSuffix(name,".objects") {if found{return nil,fmt.Errorf("multiple missions")};prefix=strings.TrimSuffix(name,".objects");found=true}}
 if !found{return nil,fmt.Errorf("missing mission")}
 o,ok:=a.files[prefix+".objects"];if !ok{return nil,fmt.Errorf("missing objects")}
 h,ok:=a.files[prefix+".header"];if !ok{return nil,fmt.Errorf("missing header")}
 k,ok:=a.files[prefix+".kingdominfo"];if !ok||len(k.data)!=8*152{return nil,fmt.Errorf("invalid kingdoms")}
 records,e:=Decode(o.data,h.data,defs);if e!=nil{return nil,e}
 nations:=append([]byte(nil),k.data...)
 for player,nation:=range draft.Nations {nations,e=SetNation(nations,player,nation,supported);if e!=nil{return nil,e}}
 for _,p:=range draft.Add {
  if p.Owner<1||p.Owner>8{return nil,fmt.Errorf("only player-owned placement supported in this stage")}
  if int(p.X)>=draft.Width||int(p.Y)>=draft.Height{return nil,fmt.Errorf("placement outside map")}
  if e=check(p.Template,defs);e!=nil{return nil,e}
  nation:=nations[(int(p.Owner)-1)*152+88]
  if !supported[nation]||p.Template.Payload[13]!=nation{return nil,fmt.Errorf("template nation does not match owner")}
  records,e=Place(records,p.Template,defs,p.Owner,p.X,p.Y,p.ID);if e!=nil{return nil,e}
 }
 replacements:=map[string][]byte{}
 if len(draft.Add)>0 {objects,header,e:=Encode(records,h.data,defs);if e!=nil{return nil,e};replacements[prefix+".objects"]=objects;replacements[prefix+".header"]=header}
 if len(draft.Nations)>0 {replacements[prefix+".kingdominfo"]=nations}
 return RewriteMembers(raw,replacements)
}
