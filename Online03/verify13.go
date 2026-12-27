package main

import (
 "bytes"
 "crypto/sha256"
 "encoding/hex"
 "context"
 "encoding/json"
 "io"
 "os"
 "os/exec"
 "path/filepath"
 "runtime"
 "strings"
 "time"
)

// A client can request a replay but cannot select the verifier, maps or assets.
var replayQueue=make(chan struct{},10)
const fallbackReviews23=2
var replaySlots=make(chan struct{},fallbackReviews23)
func reserve13(timeout time.Duration)bool{
 timer:=time.NewTimer(timeout)
 defer timer.Stop()
 select{case replaySlots<-struct{}{}:return true;case <-timer.C:return false}
}
func trusted13()string{
 root:=os.Getenv("OT13_SOURCE")
 if root==""&&localMail{
  b,_:=os.ReadFile("source13.txt")
  root=strings.TrimSpace(strings.TrimPrefix(string(b),"\ufeff"))
 }
 if root==""||!filepath.IsAbs(root){return ""}
 info,e:=os.Stat(filepath.Join(root,"Maps"))
 if e!=nil||!info.IsDir(){return ""}
 return root
}
func(h *hub)submit13(p *player,id string,a login)any{
 if a.Bytes==0{return h.social(id,a)}
 if a.Session==""||a.Bytes<2||a.Bytes>2000000||a.Run.Version!=13||!valid12(a.Run)||a.Run.Ticks>432000{return msg("Nieprawidłowa próba lub limit 6 godzin")}
 h.Lock()
 ok:=h.allow("proof:"+id,8)
 h.Unlock()
 if !ok{return msg("Limit prób. Spróbuj za minutę")}
 select{case replayQueue<-struct{}{}:defer func(){<-replayQueue}();default:return msg("Weryfikator zajęty. Spróbuj ponownie")}
 p.SetReadDeadline(time.Now().Add(15*time.Second))
 b:=make([]byte,a.Bytes)
 if _,e:=io.ReadFull(p.r,b);e!=nil||!json.Valid(b){return msg("Niepełna powtórka")}
 root:=trusted13()
 exe,err:=os.Executable()
 if err!=nil||root==""{return h.social(id,a)}
 tool:=filepath.Join(filepath.Dir(exe),"verify13")
 if runtime.GOOS=="windows"{tool+=".exe"}
 if _,err=os.Stat(tool);err!=nil{return h.social(id,a)}
 data,err:=json.Marshal(struct{Run Run12;Proof json.RawMessage}{a.Run,b})
 if err!=nil{return msg("Błąd powtórki")}
 if !reserve13(12*time.Second){return msg("Weryfikator zajęty. Spróbuj ponownie")}
 defer func(){<-replaySlots}()
 ctx,cancel:=context.WithTimeout(context.Background(),120*time.Second)
 defer cancel()
 cmd:=exec.CommandContext(ctx,tool,root)
 // Do not pass SMTP settings or credentials to a game process.
 cmd.Env=[]string{}
 for _,k:=range []string{"SystemRoot","WINDIR","TEMP","TMP","LANG"}{if v:=os.Getenv(k);v!=""{cmd.Env=append(cmd.Env,k+"="+v)}}
 cmd.Stdin=bytes.NewReader(data)
 out,err:=cmd.Output()
 if ctx.Err()!=nil{return msg("Limit czasu. Wyślij wynik ponownie")}
 var result struct{Verified bool;Title string}
 if err!=nil||json.Unmarshal(out,&result)!=nil||!result.Verified{return msg("Nie potwierdzono przebiegu misji")}
 a.Run.Title=result.Title
 a.fingerprint=fingerprint14(a.Run,b)
 a.verified=true
 return h.social(id,a)
}

// Very short scripted missions can have identical solutions by chance.
func fingerprint14(r Run12,b []byte)string{
 var p struct{Events [][]any}
 if json.Unmarshal(b,&p)!=nil||len(p.Events)<8{return ""}
 data,e:=json.Marshal([]any{r.Map,r.Digest,p.Events})
 if e!=nil{return ""}
 hash:=sha256.Sum256(data)
 return hex.EncodeToString(hash[:])
}
