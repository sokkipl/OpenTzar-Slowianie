package nativewmp

// Experimental HPFS member growth. The format is derived from the existing
// TEST20.4 reader; compatibility with real maps is not yet established.
import (
    "bytes"
    "fmt"
    "sort"
    "strings"
)

const pageSize = 512
const maxArchive = 512 * 1024 * 1024
type hpMember struct { inode int; data []byte }
type hpReader struct { raw []byte; used map[int]bool; files map[string]hpMember; names map[string]bool }

func readHPFS(raw []byte) (*hpReader,error) {
    if len(raw)<2*pageSize || len(raw)>maxArchive || string(raw[:4])!="HPFS" || le.Uint32(raw[4:8])!=pageSize || int(le.Uint32(raw[8:12]))!=(len(raw)+511)/512 {
        return nil,fmt.Errorf("invalid HPFS header")
    }
    a:=&hpReader{raw:raw,used:map[int]bool{},files:map[string]hpMember{},names:map[string]bool{}}
    if err:=a.dir(1,"",0);err!=nil{return nil,err}
    return a,nil
}
func (a *hpReader) block(i uint32)([]byte,error) {
    if i==0 || uint64(i)*pageSize>=uint64(len(a.raw)) || a.used[int(i)] {return nil,fmt.Errorf("invalid/shared page %d",i)}
    a.used[int(i)]=true
    at:=int(i)*pageSize; end:=at+pageSize;if end>len(a.raw){end=len(a.raw)}
    return a.raw[at:end],nil
}
func (a *hpReader) member(i uint32)([]byte,error) {
    p,e:=a.block(i);if e!=nil{return nil,e}
    if len(p)<8{return nil,fmt.Errorf("short inode")}
    size,depth:=int(le.Uint32(p)),int(le.Uint32(p[4:]))
    if size<0||size>len(a.raw)||depth<0||depth>3{return nil,fmt.Errorf("invalid inode size/depth")}
    out:=make([]byte,0,size)
    var walk func([]byte,int)error
    walk=func(ptr []byte,d int)error{
        for len(out)<size && len(ptr)>=4{
            b,e:=a.block(le.Uint32(ptr));if e!=nil{return e};ptr=ptr[4:]
            if d==0{
                n:=size-len(out);if n>pageSize{n=pageSize};if len(b)<n{return fmt.Errorf("short data page")}
                out=append(out,b[:n]...)
            }else if e=walk(b,d-1);e!=nil{return e}
        }
        return nil
    }
    if e=walk(p[8:],depth);e!=nil{return nil,e}
    if len(out)!=size{return nil,fmt.Errorf("incomplete member")}
    return out,nil
}
func (a *hpReader) dir(i uint32,prefix string,depth int)error{
    if depth>32{return fmt.Errorf("directory depth")}
    p,e:=a.member(i);if e!=nil{return e}
    for len(p)>0{
        if len(p)<8{return fmt.Errorf("truncated directory entry")}
        ino,t,n:=le.Uint32(p),le.Uint16(p[4:]),int(le.Uint16(p[6:]))
        if n==0||n>len(p)-8{return fmt.Errorf("invalid directory name length")}
        part:=strings.ToLower(string(p[8:8+n]));p=p[8+n:]
        if part=="."||part==".."||strings.ContainsAny(part,"/\\\x00"){return fmt.Errorf("invalid directory name")}
        name:=prefix+part
        if a.names[name]{return fmt.Errorf("duplicate member %s",name)};a.names[name]=true
        switch t{
        case 0:
            b,e:=a.member(ino);if e!=nil{return e};a.files[name]=hpMember{int(ino),b}
        case 1:
            if e:=a.dir(ino,name+"/",depth+1);e!=nil{return e}
        default:return fmt.Errorf("invalid directory type")
        }
    }
    return nil
}
func appendHPPage(raw *[]byte,data []byte)(uint32,error){
    if len(data)>pageSize||len(*raw)%pageSize!=0||len(*raw)>maxArchive-pageSize{return 0,fmt.Errorf("HPFS capacity")}
    i:=uint32(len(*raw)/pageSize);at:=len(*raw)
    *raw=append(*raw,make([]byte,pageSize)...);copy((*raw)[at:],data);return i,nil
}
func buildHPInode(raw *[]byte,data []byte)([]byte,error){
    ids:=[]uint32{}
    for at:=0;at<len(data);at+=pageSize{
        end:=at+pageSize;if end>len(data){end=len(data)}
        i,e:=appendHPPage(raw,data[at:end]);if e!=nil{return nil,e};ids=append(ids,i)
    }
    depth:=0
    for len(ids)>126{
        if depth==3{return nil,fmt.Errorf("pointer depth exceeded")}
        next:=[]uint32{}
        for at:=0;at<len(ids);at+=128{
            end:=at+128;if end>len(ids){end=len(ids)}
            b:=make([]byte,pageSize);for j,id:=range ids[at:end]{le.PutUint32(b[j*4:],id)}
            i,e:=appendHPPage(raw,b);if e!=nil{return nil,e};next=append(next,i)
        }
        ids=next;depth++
    }
    p:=make([]byte,pageSize);le.PutUint32(p,uint32(len(data)));le.PutUint32(p[4:],uint32(depth))
    for j,id:=range ids{le.PutUint32(p[8+j*4:],id)}
    return p,nil
}
// RewriteMembers returns a new archive, preserving the original member names
// and contents except the explicitly replaced members. Old data pages are left
// unreferenced; no free-space metadata is inferred or reused. It never writes
// to disk or modifies the input. This is intentionally development-only.
func RewriteMembers(raw []byte,replacements map[string][]byte)([]byte,error){
    old,e:=readHPFS(raw);if e!=nil{return nil,e}
    keys:=make([]string,0,len(replacements))
    for k:=range replacements{if _,ok:=old.files[k];!ok{return nil,fmt.Errorf("unknown member %s",k)};keys=append(keys,k)}
    sort.Strings(keys)
    out:=append([]byte(nil),raw...)
    if len(keys)==0{return out,nil}
    grew:=false
    for _,k:=range keys{
        m:=old.files[k]
        data:=replacements[k]
        if bytes.Equal(m.data,data){continue}
        if len(data)==len(m.data){
            // Preserve all inode pointers, unused bytes and allocator metadata.
            // readHPFS has already verified the full page tree.
            at:=m.inode*pageSize
            pos:=0
            var walk func([]byte,int)
            walk=func(ptr []byte,d int){
                for len(ptr)>=4 && pos<len(data){
                    start:=int(le.Uint32(ptr))*pageSize
                    end:=min(start+pageSize,len(out))
                    if d==0{pos+=copy(out[start:end],data[pos:])}else{walk(out[start:end],d-1)}
                    ptr=ptr[4:]
                }
            }
            walk(out[at+8:min(at+pageSize,len(out))],int(le.Uint32(out[at+4:])))
            if pos!=len(data){return nil,fmt.Errorf("incomplete in-place write")}
            continue
        }
        if rem:=len(out)%pageSize;rem!=0{out=append(out,make([]byte,pageSize-rem)...)}
        p,e:=buildHPInode(&out,data);if e!=nil{return nil,e}
        at:=m.inode*pageSize
        copy(out[at:at+pageSize],p)
        grew=true
    }
    if grew{le.PutUint32(out[8:],uint32(len(out)/pageSize))}
    verified,e:=readHPFS(out);if e!=nil{return nil,fmt.Errorf("rewritten archive: %w",e)}
    if len(verified.files)!=len(old.files)||len(verified.names)!=len(old.names){return nil,fmt.Errorf("member count changed")}
    for k,m:=range old.files{
        want:=m.data;if d,ok:=replacements[k];ok{want=d}
        got,ok:=verified.files[k];if !ok||!bytes.Equal(got.data,want){return nil,fmt.Errorf("member verification failed: %s",k)}
    }
    return out,nil
}
