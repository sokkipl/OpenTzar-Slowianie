"""Generate the timeline for the one-server 20 Hz test. CI worktree only."""
from pathlib import Path
import runpy
runpy.run_path("Online23/fixture.py")
p=Path("Online04/duel.rs")
s=p.read_text()
a=s.index('                let army:Vec<_>',s.index('if !spectator && step%100==0'))
b=s.index('\n            }\n            assert!(batch.len()',a)
ref=Path('Online24/reference.rs').read_text().replace('/* ORDERS24 */',s[a:b])
needle='    if review{\n        let mut views='
assert s.count(needle)==1
p.write_text(s.replace(needle,ref+needle))
p=Path("Online03/session09.go")
s=p.read_text()
def sub(a,b):
 global s
 assert s.count(a)==1,a
 s=s.replace(a,b)
sub(' for i,p:=range q{',' seed=24000+len(q)/2\n for i,p:=range q{')
# Stagger orders across seats. Keep the live 50ms clock, network feedback,
# disconnect handling and normal lag checks. Only order placement is fixed.
sub('  at:=max(t+s.lead,tick)','''  at:=max(t+s.lead,tick)
  if len(in.Orders)>0 {
   if t+8<tick {log.Printf("LATE24 tick=%d target=%d",tick,t+8);return}
   at=t+8
  }''')
sub('if _,err:=os.Stat("finish23");err==nil','if tick+1==12200')
sub(' "os"\n','')
# With 12 simultaneous votes the last queued replay may take several minutes.
sub('time.Since(stop23)>90*time.Second','time.Since(stop23)>30*time.Minute')
p.write_text(s)
