package nativewmp

import (
 "bytes"
 "testing"
)

func TestNativeSlavicRecords(t *testing.T){
 defs:=Registry{{4,149}:{149,149,4},{4,148}:{148,148,4},{1,3}:{3,3,1}}
 makeRecord:=func(n byte,c uint16,code uint32)Record{p:=make([]byte,56);le.PutUint16(p,56);le.PutUint16(p[2:],c);p[13]=n;le.PutUint16(p[18:],90);return Record{1,code,p}}
 original:=makeRecord(1,3,3<<16);le.PutUint16(original.Payload[14:],1)
 slavic:=makeRecord(4,149,6<<16|75);leszy:=makeRecord(4,148,6<<16|74)
 records,e:=Place([]Record{original},slavic,defs,2,70,80,2);if e!=nil{t.Fatal(e)}
 records,e=Place(records,leszy,defs,2,72,82,3);if e!=nil{t.Fatal(e)}
 h:=make([]byte,24);b,h2,e:=Encode(records,h,defs);if e!=nil{t.Fatal(e)};decoded,e:=Decode(b,h2,defs);if e!=nil{t.Fatal(e)}
 if len(decoded)!=3||decoded[1].Payload[13]!=4||decoded[1].ID()!=2||le.Uint16(decoded[1].Payload[8:])!=70||!bytes.Equal(decoded[0].Payload,original.Payload)||slavic.ID()!=0||le.Uint32(h[8:])!=0{t.Fatal("wrong direct round trip or input mutated")}
 c,e:=decoded[2].Class();if e!=nil||c!=148{t.Fatal("wrong class")}
 if _,e=Place(records,slavic,defs,2,1,1,2);e==nil{t.Fatal("accepted duplicate ID")}
 if _,e=Decode(b[:len(b)-1],h2,defs);e==nil{t.Fatal("accepted truncated member")}
 if _,e=Decode(b,h2,Registry{});e==nil{t.Fatal("accepted unsupported class")}
 k:=make([]byte,8*152);k[88]=1;out,e:=SetNation(k,1,4,map[byte]bool{4:true});if e!=nil||out[88]!=4||k[88]!=1{t.Fatal("wrong nation")}
 if _,e=SetNation(k,1,5,map[byte]bool{4:true});e==nil{t.Fatal("accepted unsupported nation")}
}
