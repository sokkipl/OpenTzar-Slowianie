"""CI-only changes to TEST24's native workload and forced failure test."""
from pathlib import Path
import os
def change(path,old,new):
 p=Path(path)
 s=p.read_text()
 assert old in s,old
 p.write_text(s.replace(old,new))

# Allow up to 150 s of runner startup skew while targeting a shared 600 s.
p="Online23/load.py"
change(p,">=610:",">=750:")
change(p,"dt<=610","dt<=750")
change(p,"dt<605","dt<745")
change(p,"'REVIEW22','accepted='","'REVIEW22','PENDING25','FINAL25','accepted='")
change(p,'SERVER CONFIRMED','SERVER RETURN')
change("Online04/duel.rs",'println!("SERVER CONFIRMED {slot}");','''if online::pending25(){println!("PENDING25 {slot}");}
                    println!("SERVER RETURN {slot}");''')
if int(os.environ['SHARD'])==0:
 change(p,'    prevsample=now','''    if first_end and now-first_end>=7 and not restarted:
     import runpy
     check=runpy.run_path("Online25/rejoin.py")["check"]
     check(tokens,ctx,addr,tmp,jobs)
     restarted=True
    prevsample=now''')
 change(p,'  print("TV21 overlap"', '''  assert restarted
  print("TV21 overlap"''')
