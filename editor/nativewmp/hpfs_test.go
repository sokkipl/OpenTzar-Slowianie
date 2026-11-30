package nativewmp

import (
    "bytes"
    "testing"
)
func fixture(t *testing.T, members map[string][]byte) []byte {
    t.Helper()
    raw:=make([]byte,2*pageSize);copy(raw,[]byte("HPFS"));le.PutUint32(raw[4:],pageSize)
    var dir []byte
    for _,name:=range []string{"map.objects","map.header","map.kingdominfo","map.terrain","map.triggers"} {
        b,ok:=members[name];if !ok{continue}
        ino,e:=appendHPPage(&raw,nil);if e!=nil{t.Fatal(e)}
        p,e:=buildHPInode(&raw,b);if e!=nil{t.Fatal(e)}
        copy(raw[int(ino)*pageSize:],p)
        d:=make([]byte,8);le.PutUint32(d,ino);le.PutUint16(d[6:],uint16(len(name)))
        dir=append(dir,d...);dir=append(dir,[]byte(name)...)
    }
    root,e:=buildHPInode(&raw,dir);if e!=nil{t.Fatal(e)}
    copy(raw[pageSize:],root);le.PutUint32(raw[8:],uint32(len(raw)/pageSize));return raw
}
func TestHPFSGrowth(t *testing.T){
    old:=fixture(t,map[string][]byte{"map.objects":{1,2},"map.header":make([]byte,24),"map.terrain":{7,8,9},"map.triggers":{5,6}})
    pristine:=append([]byte(nil),old...)
    // 126 direct pointers is the inode capacity; cross that boundary.
    big:=bytes.Repeat([]byte{9,8,7,6},pageSize*40)
    next,e:=RewriteMembers(old,map[string][]byte{"map.objects":big});if e!=nil{t.Fatal(e)}
    a,e:=readHPFS(next);if e!=nil{t.Fatal(e)}
    if !bytes.Equal(a.files["map.objects"].data,big)||!bytes.Equal(a.files["map.terrain"].data,[]byte{7,8,9})||!bytes.Equal(a.files["map.triggers"].data,[]byte{5,6})||!bytes.Equal(old,pristine){t.Fatal("corrupt data or mutated input")}
    if len(next)<=len(old){t.Fatal("archive did not grow")}
    if _,e=RewriteMembers(old,map[string][]byte{"missing":{1}});e==nil{t.Fatal("accepted missing member")}
    if _,e=RewriteMembers(old[:len(old)-pageSize],nil);e==nil{t.Fatal("accepted truncated archive")}
    shrunk,e:=RewriteMembers(next,map[string][]byte{"map.objects":{}});if e!=nil{t.Fatal(e)}
    a,e=readHPFS(shrunk);if e!=nil||len(a.files["map.objects"].data)!=0{t.Fatal("empty member",e)}
}
func TestHPFSNativeObjectRoundTrip(t *testing.T){
    defs:=Registry{{1,3}:{3,3,1},{4,149}:{149,149,4},{4,148}:{148,148,4}}
    record:=func(n byte,c uint16,code uint32,id uint16)Record{
        p:=make([]byte,56);le.PutUint16(p,56);le.PutUint16(p[2:],c);p[13]=n;le.PutUint16(p[14:],id);return Record{1,code,p}
    }
    orig:=record(1,3,3<<16,1)
    o,h,e:=Encode([]Record{orig},make([]byte,24),defs);if e!=nil{t.Fatal(e)}
    k:=make([]byte,8*152);k[88]=1
    raw:=fixture(t,map[string][]byte{"map.objects":o,"map.header":h,"map.kingdominfo":k,"map.terrain":{7},"map.triggers":{8}})
    a,e:=readHPFS(raw);if e!=nil{t.Fatal(e)}
    recs,e:=Decode(a.files["map.objects"].data,a.files["map.header"].data,defs);if e!=nil{t.Fatal(e)}
    // Add enough true-class records to force member growth across pages.
    for i:=2;i<=20;i++{
        tpl:=record(4,149,6<<16|75,0);if i==20{tpl=record(4,148,6<<16|74,0)}
        recs,e=Place(recs,tpl,defs,1,uint16(i),42,uint16(i));if e!=nil{t.Fatal(e)}
    }
    o,h,e=Encode(recs,h,defs);if e!=nil{t.Fatal(e)}
    k,e=SetNation(k,1,4,map[byte]bool{4:true});if e!=nil{t.Fatal(e)}
    next,e:=RewriteMembers(raw,map[string][]byte{"map.objects":o,"map.header":h,"map.kingdominfo":k});if e!=nil{t.Fatal(e)}
    a,e=readHPFS(next);if e!=nil{t.Fatal(e)}
    recs,e=Decode(a.files["map.objects"].data,a.files["map.header"].data,defs);if e!=nil{t.Fatal(e)}
    cls,e:=recs[19].Class()
    if e!=nil||cls!=148||len(recs)!=20||a.files["map.kingdominfo"].data[88]!=4||!bytes.Equal(recs[0].Payload,orig.Payload)||!bytes.Equal(a.files["map.triggers"].data,[]byte{8}){t.Fatal("incorrect native round trip",e)}
}

func TestHPFSEqualSizePreservesLayout(t *testing.T) {
    raw:=fixture(t,map[string][]byte{"map.objects":bytes.Repeat([]byte{9},160*pageSize),"map.terrain":{7,8,9}})
    // Unknown header metadata must not change in equal-size edits.
    le.PutUint32(raw[20:],123)
    a,e:=readHPFS(raw);if e!=nil{t.Fatal(e)}
    changed:=append([]byte(nil),a.files["map.objects"].data...)
    changed[0]=4;changed[len(changed)-1]=4
    next,e:=RewriteMembers(raw,map[string][]byte{"map.objects":changed});if e!=nil{t.Fatal(e)}
    if len(next)!=len(raw){t.Fatal("same-size edit grew archive")}
    n:=0;for i,v:=range raw{if next[i]!=v{n++}}
    if n!=2{t.Fatalf("expected exactly 2 changed bytes, got %d",n)}
    same,e:=RewriteMembers(raw,map[string][]byte{"map.objects":a.files["map.objects"].data})
    if e!=nil||!bytes.Equal(same,raw){t.Fatal("no-op changed archive",e)}
}
