package nativewmp

import (
 "bytes"
 "fmt"
 "os"
 "path/filepath"
 "testing"
)

func TestSaveNewNoClobber(t *testing.T) {
 dir:=t.TempDir()
 path:=filepath.Join(dir,"new.wmp")
 data:=[]byte("verified map bytes")
 verify:=func(b []byte)error{if !bytes.Equal(b,data){return fmt.Errorf("invalid data")};return nil}
 if err:=SaveNew(path,data,verify);err!=nil{t.Fatal(err)}
 if err:=SaveNew(path,[]byte("other"),func([]byte)error{return nil});err==nil{t.Fatal("overwrote map")}
 got,err:=os.ReadFile(path);if err!=nil||!bytes.Equal(got,data){t.Fatal("original changed",err)}
 rejected:=filepath.Join(dir,"rejected.wmp")
 if err=SaveNew(rejected,[]byte("bad"),verify);err==nil{t.Fatal("published invalid map")}
 if _,err=os.Stat(rejected);!os.IsNotExist(err){t.Fatal("rejected map exists",err)}
 if err=SaveNew(rejected,data,nil);err==nil{t.Fatal("accepted missing verifier")}
 entries,err:=os.ReadDir(dir);if err!=nil||len(entries)!=1{t.Fatal("temporary files left",err)}
}
