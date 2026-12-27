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
 if g.expired||g.steps<1||g.steps>g.spool.frames||len(hash)!=64{return false}
 queued:=time.Now()
 if !reserve13(45*time.Minute){return false}
 log.Printf("REVIEW20 wait_ms=%d",time.Since(queued).Milliseconds())
 defer func(){<-replaySlots}()
 ctx,cancel:=context.WithTimeout(context.Background(),15*time.Minute)
 defer cancel()
 cmd:=command22(ctx)
 if cmd==nil{return false}
 head,_:=json.Marshal(map[string]any{"Seed":seed,"Roster":g.roster,"Ticks":g.steps,"Winner":winner,"Hash":hash,"Side":g.side})
 r,err:=g.spool.snapshot(g.steps);if err!=nil{return false}
 // The writer owns the snapshot.
 in,writer:=io.Pipe()
 defer in.Close()
 go func(){
  defer r.Close()
  e:=r.copyFrames(writer)
  writer.CloseWithError(e)
 }()
 cmd.Stdin=io.MultiReader(bytes.NewReader(append(head,10)),in)
 out,e:=cmd.Output()
 return verdict22(out,e,g.steps)
}

func command22(ctx context.Context)*exec.Cmd{
 root:=trusted13()
 exe,err:=os.Executable()
 if err!=nil||root==""{return nil}
 tool:=filepath.Join(filepath.Dir(exe),"verify13")
 if runtime.GOOS=="windows"{tool+=".exe"}
 cmd:=exec.CommandContext(ctx,tool,root,"ranked")
 cmd.Env=[]string{}
 for _,k:=range []string{"SystemRoot","WINDIR","TEMP","TMP","LANG"}{if v:=os.Getenv(k);v!=""{cmd.Env=append(cmd.Env,k+"="+v)}}
 return cmd
}
func verdict22(out []byte,e error,steps int)bool{
 var verdict struct{Verified bool;Title string}
 ok:=e==nil&&json.Unmarshal(out,&verdict)==nil&&verdict.Verified&&verdict.Title=="ranked"
 log.Printf("TEST14 ranked replay ticks=%d accepted=%v",steps,ok)
 return ok
}
