package main

import (
 "bytes"
 "context"
 "encoding/json"
 "io"
 "log"
 "os"
 "os/exec"
 "path/filepath"
 "runtime"
 "time"
)

// Only the server constructs the transcript. No seat keys or account data.
func verify14(g *game10,seed,winner int,hash string)bool{
 if g.expired||g.steps<1||g.steps>len(g.replay)||len(hash)!=64{return false}
 root:=trusted13()
 exe,err:=os.Executable()
 if err!=nil||root==""{return false}
 tool:=filepath.Join(filepath.Dir(exe),"verify13")
 if runtime.GOOS=="windows"{tool+=".exe"}
 if !reserve13(25*time.Second){return false}
 defer func(){<-replaySlots}()
 ctx,cancel:=context.WithTimeout(context.Background(),120*time.Second)
 defer cancel()
 cmd:=exec.CommandContext(ctx,tool,root,"ranked")
 cmd.Env=[]string{}
 for _,k:=range []string{"SystemRoot","WINDIR","TEMP","TMP","LANG"}{if v:=os.Getenv(k);v!=""{cmd.Env=append(cmd.Env,k+"="+v)}}
 head,_:=json.Marshal(map[string]any{"Seed":seed,"Roster":g.roster,"Ticks":g.steps,"Winner":winner,"Hash":hash,"Side":128})
 readers:=[]io.Reader{bytes.NewReader(append(head,10))}
 for _,line:=range g.replay[:g.steps]{readers=append(readers,bytes.NewReader(line))}
 cmd.Stdin=io.MultiReader(readers...)
 out,e:=cmd.Output()
 var verdict struct{Verified bool;Title string}
 ok:=e==nil&&json.Unmarshal(out,&verdict)==nil&&verdict.Verified&&verdict.Title=="ranked"
 log.Printf("TEST14 ranked replay ticks=%d accepted=%v",g.steps,ok)
 return ok
}
