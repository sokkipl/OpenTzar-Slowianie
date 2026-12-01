package nativewmp

import (
 "os"
 "path/filepath"
 "testing"
)

// Optional export of generated test maps for the independent Python auditor.
// This does not read or distribute any original Tzar assets.
func TestCrossAuditFixture(t *testing.T) {
 dir:=os.Getenv("OT_WMP_AUDIT_DIR"); if dir=="" {t.Skip("no audit output directory")}
 defs:=Registry{{1,3}:{3,3,1},{4,149}:{149,149,4},{4,148}:{148,148,4}}
 mk:=func(n byte,c uint16,code uint32,id uint16)Record{p:=make([]byte,56);le.PutUint16(p,56);le.PutUint16(p[2:],c);p[12]=1;p[13]=n;le.PutUint16(p[14:],id);return Record{1,code,p}}
 o,h,e:=Encode([]Record{mk(1,3,3<<16,1)},make([]byte,24),defs);if e!=nil{t.Fatal(e)}
 k:=make([]byte,8*152);k[88]=1
 raw:=fixture(t,map[string][]byte{"map.objects":o,"map.header":h,"map.kingdominfo":k,"map.terrain":{3},"map.triggers":{4}})
 draft:=Draft{Width:64,Height:64,Nations:map[int]byte{1:4}}
 for i:=2;i<=20;i++{tpl:=mk(4,149,6<<16|75,0);if i==20{tpl=mk(4,148,6<<16|74,0)};draft.Add=append(draft.Add,Placement{tpl,1,uint16(i),42,uint16(i)})}
 out,e:=ApplyDraft(raw,defs,map[byte]bool{1:true,4:true},draft);if e!=nil{t.Fatal(e)}
 if e=os.MkdirAll(dir,0700);e!=nil{t.Fatal(e)}
 if e=os.WriteFile(filepath.Join(dir,"original.wmp"),raw,0600);e!=nil{t.Fatal(e)}
 if e=os.WriteFile(filepath.Join(dir,"edited.wmp"),out,0600);e!=nil{t.Fatal(e)}
}
