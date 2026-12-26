from pathlib import Path
import subprocess,json,shutil,os,sys
cmd=['cargo','+1.99.0','test','--lib','--no-default-features','--features','arena','--no-run','--message-format=json']
p=subprocess.Popen(cmd,cwd='build-editor/src',stdout=subprocess.PIPE,text=True,encoding='utf8')
out=None
for line in p.stdout:
 x=json.loads(line)
 if x['reason']=='compiler-message' and x['message']['level']=='error':print(x['message']['rendered'],flush=True)
 if x.get('executable') and 'lib' in x['target']['kind']:out=x['executable']
if p.wait() or not out:sys.exit(1)
shutil.copy2(out,'duel.exe' if os.name=='nt' else 'duel')
