package nativewmp

import (
 "bytes"
 "testing"
)

func TestDraftTransaction(t *testing.T){
 defs:=Registry{{1,3}:{3,3,1},{4,149}:{149,149,4}}
 mk:=func(n byte,c uint16,code uint32,id uint16)Record{p:=make([]byte,56);le.PutUint16(p,56);le.PutUint16(p[2:],c);p[12]=1;p[13]=n;le.PutUint16(p[14:],id);return Record{1,code,p}}
 old:=mk(1,3,3<<16,1);tpl:=mk(4,149,6<<16|75,0)
 o,h,e:=Encode([]Record{old},make([]byte,24),defs);if e!=nil{t.Fatal(e)}
 k:=make([]byte,8*152);k[88]=1
 raw:=fixture(t,map[string][]byte{"map.objects":o,"map.header":h,"map.kingdominfo":k,"map.terrain":{3},"map.triggers":{4}})
 saved:=append([]byte(nil),raw...);supported:=map[byte]bool{1:true,4:true}
 p:=Placement{tpl,1,7,9,2};draft:=Draft{64,64,map[int]byte{1:4},[]Placement{p}}
 out,e:=ApplyDraft(raw,defs,supported,draft);if e!=nil{t.Fatal(e)}
 a,e:=readHPFS(out);if e!=nil{t.Fatal(e)}
 rec,e:=Decode(a.files["map.objects"].data,a.files["map.header"].data,defs);if e!=nil{t.Fatal(e)}
 if len(rec)!=2||rec[1].ID()!=2||rec[1].Payload[13]!=4||!bytes.Equal(rec[0].Payload,old.Payload)||a.files["map.kingdominfo"].data[88]!=4||!bytes.Equal(raw,saved)||tpl.ID()!=0{t.Fatal("wrong output")}
 cases:=[]Draft{
  {64,64,nil,[]Placement{p}},
  {64,64,map[int]byte{1:4},[]Placement{{tpl,1,64,9,2}}},
  {64,64,map[int]byte{1:4},[]Placement{{tpl,1,7,9,1}}},
  {64,64,map[int]byte{1:5},nil},
  {64,64,map[int]byte{1:4},[]Placement{{tpl,0,7,9,2}}},
  {64,64,map[int]byte{1:4},[]Placement{p,p}},
 }
 for i,d:=range cases{if _,e=ApplyDraft(raw,defs,supported,d);e==nil{t.Fatalf("accepted invalid case %d",i)};if !bytes.Equal(raw,saved){t.Fatal("mutated input on failure")}}
 unchanged,e:=ApplyDraft(raw,defs,supported,Draft{Width:64,Height:64});if e!=nil||!bytes.Equal(unchanged,raw){t.Fatal("no-op modified file",e)}
}
