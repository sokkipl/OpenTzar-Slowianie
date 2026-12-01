// Package nativewmp edits native WMP member records without placeholder objects.
// The engine supplies the supported class, stored parent and complete payload.
package nativewmp

import (
 "encoding/binary"
 "fmt"
)

var le = binary.LittleEndian
var groupBase = [...]int{0,0,1,3,39,44,74}

type Definition struct { Class, StoredBase uint16; Nation byte }
type Registry map[[2]uint16]Definition

type Record struct { Marker byte; Code uint32; Payload []byte }
func (r Record) Class() (uint16,error) {
 g:=int(r.Code>>16); if g>=len(groupBase) {return 0,fmt.Errorf("invalid group %d",g)}
 c:=groupBase[g]+int(r.Code&65535); if c>65535 {return 0,fmt.Errorf("class overflow")}; return uint16(c),nil
}
func (r Record) ID() uint16 {return le.Uint16(r.Payload[14:])}
func check(r Record, defs Registry) error {
 p:=r.Payload; if len(p)<56 || len(p)>65536 {return fmt.Errorf("invalid payload length")}
 c,e:=r.Class();if e!=nil{return e}; d,ok:=defs[[2]uint16{uint16(p[13]),c}]
 if !ok||d.Class!=c||d.Nation!=p[13]||le.Uint16(p[2:])!=d.StoredBase||int(le.Uint16(p))>len(p){return fmt.Errorf("unsupported class/nation or invalid record: %d/%d",c,p[13])}; return nil
}
// Decode checks records against the active engine catalog, including original classes.
func Decode(objects, header []byte, defs Registry) ([]Record,error) {
 if len(header)<12{return nil,fmt.Errorf("short header")}; out:=[]Record{}
 for len(objects)>0 {
  if len(objects)<9{return nil,fmt.Errorf("short record")}; n:=int(le.Uint32(objects[5:9]));if n<56||n>65536||n>len(objects)-9{return nil,fmt.Errorf("invalid record length")}
  r:=Record{objects[0],le.Uint32(objects[1:5]),append([]byte(nil),objects[9:9+n]...)};if e:=check(r,defs);e!=nil{return nil,e};out=append(out,r);objects=objects[9+n:]
 }
 if uint64(len(out))!=uint64(le.Uint32(header[8:12])){return nil,fmt.Errorf("object count mismatch")};return out,nil
}
// Place adds a real object from an engine-generated, same-class WMP record.
// It does not derive a template from an unrelated legacy unit or invent health/flags.
func Place(records []Record, template Record, defs Registry, owner byte, x,y,id uint16) ([]Record,error) {
 if e:=check(template,defs);e!=nil{return nil,e}; if owner>8&&owner!=10{return nil,fmt.Errorf("invalid owner")};if id==0{return nil,fmt.Errorf("zero object ID")}
 for _,r:=range records{if e:=check(r,defs);e!=nil{return nil,e};if r.ID()==id{return nil,fmt.Errorf("duplicate object ID")}}
 p:=append([]byte(nil),template.Payload...);le.PutUint16(p[8:],x);le.PutUint16(p[10:],y);p[12]=owner;le.PutUint16(p[14:],id)
 out:=append([]Record(nil),records...);return append(out,Record{template.Marker,template.Code,p}),nil
}
// Encode returns new objects and header members; caller must write WMP container
// atomically, preserving all other members and references. No input is mutated.
func Encode(records []Record, header []byte, defs Registry) ([]byte,[]byte,error) {
 if len(header)<12||uint64(len(records))>uint64(^uint32(0)){return nil,nil,fmt.Errorf("invalid header/count")};var objects []byte
 for _,r:=range records{if e:=check(r,defs);e!=nil{return nil,nil,e};h:=make([]byte,9);h[0]=r.Marker;le.PutUint32(h[1:],r.Code);le.PutUint32(h[5:],uint32(len(r.Payload)));objects=append(objects,h...);objects=append(objects,r.Payload...)}
 h:=append([]byte(nil),header...);le.PutUint32(h[8:],uint32(len(records)));return objects,h,nil
}
// SetNation edits the native player record, not an external sidecar.
func SetNation(kingdoms []byte, player int, nation byte, supported map[byte]bool) ([]byte,error) {
 if len(kingdoms)!=8*152||player<1||player>8||nation==0||nation==255||!supported[nation]{return nil,fmt.Errorf("invalid player or unsupported nation")};out:=append([]byte(nil),kingdoms...);out[(player-1)*152+88]=nation;return out,nil
}
