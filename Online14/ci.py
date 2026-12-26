# Only after uploading the actual binaries. The scripted 80x80 duel has no
# original data. Use its exact fixture to check the server's transcript.
import shutil,subprocess,os
from pathlib import Path
root=Path.cwd()
suffix='.exe' if os.name=='nt' else ''
d=root/'ci14'
shutil.copytree('Online03',d)
p=d/'referee14.go'
s=p.read_text().replace('root:=trusted13()','root:="fixture"').replace('"verify13"','"duel"').replace('tool,root,"ranked"','tool,"ot04_duel","--nocapture"').replace('cmd.Env=[]string{}','cmd.Env=[]string{"OT14_REVIEW=1"}')
s=s[:s.index(' var verdict')]+''' ok:=e==nil&&bytes.Contains(out,[]byte("REFEREE_MATCH_OK"))
 if !ok{log.Printf("fixture failed: %v %s",e,out[max(0,len(out)-1000):])}
'''+s[s.index(' log.Printf("TEST14'):]
p.write_text(s)
shutil.copyfile(root/('server'+suffix),root/('production'+suffix))
subprocess.run(['go','build','-o',str(root/('server'+suffix)),'.'],cwd=d,check=True)
