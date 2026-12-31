from pathlib import Path
def edit(path, old, new):
 p=Path(path)
 s=p.read_text(encoding='utf-8')
 assert s.count(old)==1,(path,old[:100],s.count(old))
 p.write_text(s.replace(old,new),encoding='utf-8')
base=Path('Online03')
edit(base/'accounts.go','type login struct {Config *config30;', 'type login struct {Build string; Profile uint16; Config *config30;')
edit(base/'lobby10.go','func secure(addr,cert,key string){','func secure(addr,cert,key string){\n if _,ok:=serverProfile42();!ok{log.Fatal("Nieprawidłowy OT_MULTI_PROFILE")}') 
edit(base/'lobby10.go','if json.Unmarshal(b,&v)==nil&&len(v)==3&&json.Unmarshal(v[0],&op)==nil&&op=="resume09"{resume09(p,v);return}','''if json.Unmarshal(b,&v)==nil&&len(v)>=1&&json.Unmarshal(v[0],&op)==nil&&op=="resume09"{
  if !resumeCompatible42(v){p.send([]int{-42});p.close();return}
  resume09(p,v[:3]);return
 }''')
edit(base/'lobby10.go','if json.Unmarshal(b,&a)!=nil{reject(p);return}','''if json.Unmarshal(b,&a)!=nil{reject(p);return}
 if !compatible42(a){p.send([]int{-42});p.close();return}''')
edit(base/'main.go','if version=="resume09"{resume09(p,hello);return}','''if version=="resume09"{
  if !resumeCompatible42(hello){p.send([]int{-42});p.close();return}
  resume09(p,hello[:3]);return
 }''')
edit(base/'main.go','if len(hello)!=2||(version!="OT176-02"&&version!="OT09")||json.Unmarshal(hello[1],&size)!=nil||size<1||size>4{p.close();return}', '''if len(hello)<2||json.Unmarshal(hello[1],&size)!=nil||size<1||size>4{p.close();return}
 if version=="OT176-02" {if len(hello)!=2{p.close();return}
 }else if version=="OT09-1728RC1" {
  var profile uint16
  wanted,ok:=serverProfile42()
  if !ok||len(hello)!=3||json.Unmarshal(hello[2],&profile)!=nil||profile!=wanted{p.send([]int{-42});p.close();return}
 }else{p.send([]int{-42});p.close();return}''')
# The retained OT176-02 diagnostics queue is isolated from RC gameplay.
p=base/'main.go';s=p.read_text();assert s.count('version=="OT09"')==2;p.write_text(s.replace('version=="OT09"','version=="OT09-1728RC1"'))
(base/'protocol42.go').write_text('''package main
import("encoding/json";"os";"strconv")
const build42="OT-1728-MULTI-RC1"
// PF, formations, gates, modes, artillery, iron, siege, fleet. The server
// has one explicit profile; mixed configurations cannot enter a match.
func profileValid42(v uint16)bool{
 return v<=255&&(v&2==0||v&1!=0)&&(v&192==0||v&32!=0)
}
func serverProfile42()(uint16,bool){
 s:=os.Getenv("OT_MULTI_PROFILE");if s==""{return 0,true}
 i,e:=strconv.ParseUint(s,10,16);return uint16(i),e==nil&&profileValid42(uint16(i))
}
func compatible42(a login)bool{
 switch a.Action{
 case "create","enter","change","ready","join","back","watch","spectate","submit":
  p,ok:=serverProfile42()
  return ok&&a.Build==build42&&a.Profile==p&&((a.Mode!="ranked"&&a.Action!="submit")||p==0)
 }
 return true
}
func resumeCompatible42(v []json.RawMessage)bool{
 var build string;var profile uint16
 p,ok:=serverProfile42()
 return ok&&len(v)==5&&json.Unmarshal(v[3],&build)==nil&&json.Unmarshal(v[4],&profile)==nil&&build==build42&&profile==p
}
''',encoding='utf-8')
(base/'protocol42_test.go').write_text('''package main
import("encoding/json";"testing")
func TestProtocol42(t *testing.T){
 for _,profile:=range []string{"0","255"}{
  t.Setenv("OT_MULTI_PROFILE",profile)
  p,ok:=serverProfile42();if !ok{t.Fatal(profile)}
  for _,kind:=range []string{"create","enter","change","ready","join","back","watch","spectate"}{
   if !compatible42(login{Action:kind,Build:build42,Profile:p}){t.Fatal(kind,profile)}
   if compatible42(login{Action:kind,Build:"old",Profile:p}){t.Fatal("old",kind)}
   if compatible42(login{Action:kind,Build:build42,Profile:p^1}){t.Fatal("different mods",kind)}
  }
  if compatible42(login{Action:"join",Mode:"ranked",Build:build42,Profile:p})!=(p==0){t.Fatal("ranked")}
  if compatible42(login{Action:"submit",Build:build42,Profile:p})!=(p==0){t.Fatal("proof")}
  v,_:=json.Marshal([]any{"resume09","token",10,build42,p});var raw []json.RawMessage;json.Unmarshal(v,&raw)
  if !resumeCompatible42(raw)||resumeCompatible42(raw[:3]){t.Fatal("resume")}
 }
 for _,profile:=range []string{"256","2","64","xyz"}{t.Setenv("OT_MULTI_PROFILE",profile);if _,ok:=serverProfile42();ok{t.Fatal(profile)}}
}
''',encoding='utf-8')
print('RC42 server version/profile barrier and tests')

# Baseline ranked verification is independent from inherited mod switches.
for filename in ("referee14.go","verify13.go"):
 p=base/filename
 edit(p,'cmd.Env=[]string{}','cmd.Env=[]string{"OT_PF_MOD=0","OT_FORMATIONS=0","OT_IRON_TEST=0","OT_SIEGE=0","OT_FLEET=0","OT_ARTILLERY=0","OT_NEW_MODES=0","OT_MAGIC_GATEWAYS=0"}')
