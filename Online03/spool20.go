package main

import (
 "bufio"
 "compress/gzip"
 "errors"
 "io"
 "os"
 "path/filepath"
 "sort"
 "strings"
 "sync"
 "time"
)

// Independent gzip members let a returning player read a stable prefix.
type spool20 struct {
 file *os.File
 z *gzip.Writer
 frames int
}
func (s *spool20) close(){
 if s.file!=nil{
  name:=s.file.Name()
  if s.z!=nil{s.z.Close()}
  s.file.Close()
  os.Remove(name)
  s.file=nil;s.z=nil
 }
}
func(s *spool20) write(line []byte)error{
 if s.file==nil{
  f,e:=os.CreateTemp(filepath.Dir(db.path),".match20-*")
  if e!=nil{return e}
  s.file=f
 }
 if s.z==nil{s.z,_=gzip.NewWriterLevel(s.file,gzip.BestSpeed)}
 if _,e:=s.z.Write(line);e!=nil{return e}
 s.frames++
 if s.frames%1200==0{return s.seal()}
 return nil
}
func(s *spool20) seal()error{
 if s.z!=nil{
  if e:=s.z.Close();e!=nil{return e}
  s.z=nil
 }
 return nil
}
type snapshot20 struct{
 *bufio.Reader
 f *os.File
 z *gzip.Reader
 left int
}
func(s *spool20) snapshot(count int)(*snapshot20,error){
 if count<1||count>s.frames||s.file==nil{return nil,errors.New("invalid replay size")}
 if e:=s.seal();e!=nil{return nil,e}
 st,e:=s.file.Stat();if e!=nil{return nil,e}
 f,e:=os.Open(s.file.Name());if e!=nil{return nil,e}
 z,e:=gzip.NewReader(io.NewSectionReader(f,0,st.Size()))
 if e!=nil{f.Close();return nil,e}
 return &snapshot20{bufio.NewReaderSize(z,65536),f,z,count},nil
}
func(r *snapshot20)Close(){r.z.Close();r.f.Close()}
func(r *snapshot20)next()([]byte,error){
 if r.left==0{return nil,io.EOF}
 r.left--
 return r.ReadBytes(10)
}
func(r *snapshot20)copyFrames(w io.Writer)error{
 for r.left>0{
  b,e:=r.next();if e!=nil{return e}
  if _,e=w.Write(b);e!=nil{return e}
 }
 return nil
}
var archiveLock20 sync.Mutex
func prune20(dir string,budget int64){
 archiveLock20.Lock();defer archiveLock20.Unlock()
 files,_:=os.ReadDir(dir)
 var rows []os.FileInfo
 var total int64
 for _,f:=range files{
  if !strings.HasSuffix(f.Name(),".gz"){continue}
  info,e:=f.Info();if e!=nil||!info.Mode().IsRegular(){continue}
  rows=append(rows,info);total+=info.Size()
 }
 sort.Slice(rows,func(i,j int)bool{return rows[i].ModTime().Before(rows[j].ModTime())})
 for _,v:=range rows{
  if total<=budget&&time.Since(v.ModTime())<=7*24*time.Hour{break}
  if os.Remove(filepath.Join(dir,v.Name()))==nil{total-=v.Size()}
 }
}
