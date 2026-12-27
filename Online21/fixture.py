from pathlib import Path
import runpy
runpy.run_path("Online20/fixture.py")
p=Path("Online04/duel.rs")
s=p.read_text()
def change(a,b):
 global s
 assert s.count(a)==1,a
 s=s.replace(a,b)
change('    assert_eq!(count,n*2);','''    let spectator=std::env::var_os("OT21_VIEW").is_some();
    if !review{assert_eq!(online::watching21(),spectator);}
    assert_eq!(count,n*2);''')
change('        let mut batch=vec![];', '''        let mut batch=vec![];
        if spectator && !sent && step==0{
            let _=online::controls21(&mut sim,&mut m,&mut g,&lib,[false,false,false,false,true],&[]);
        }
        if spectator && !sent && step==100{
            let _=online::controls21(&mut sim,&mut m,&mut g,&lib,[false,false,true,false,false],&["TV21".to_owned()]);
        }''')
p.write_text(s)
p=Path("Online03/tv21.go")
s=p.read_text()
change(' "io"',' "io"\n "log"')
change(' index,chats:=0,0',''' index,chats:=0,0
 var minAge time.Duration=24*time.Hour
 var delivered int
 defer func(){log.Printf("TV21 ranked=%t delay=%d min_ms=%d live_frames=%d",f.Ranked,f.Delay,minAge.Milliseconds(),delivered)}()''')
change('for f.eligible(now,index){end=f.cuts[index].end;index++}', '''for f.eligible(now,index){
   if !f.closed{
    age:=now.Sub(f.cuts[index].ready)+time.Duration(f.Delay)*time.Second
    minAge=min(minAge,age)
    delivered=f.cuts[index].frames
   }
   end=f.cuts[index].end;index++
  }''')
p.write_text(s)
