from pathlib import Path
p=Path('Online04/duel.rs')
s=p.read_text()
def change(a,b):
 global s
 assert s.count(a)==1,a
 s=s.replace(a,b)
change('while step<12001','while step<limit')
change('if step==12000 || (step==limit-1','if (step==limit-1')
# Keep a small number of reinforcements coming throughout the test.
change('if matches!(step,4000|8000)', 'if step>0 && step%1600==0')
change('for j in 0..4 {for r in 0..3 {','for j in (step/1600%4)..(step/1600%4+1) {for r in 0..1 {')
change('if step%200==40 {','''if step%100==40 {
                    let mut sent_units=0usize;''')
change('let target=m.objects.iter()', '''if sent_units>=4{break}
                        sent_units+=1;
                        let target=m.objects.iter()''')
# Keep castles as objectives until the scripted finish.
change('        let result=online::frame', '''        for obj in &mut m.objects{if obj.class==class::CASTLE{obj.health=8000;}}
        let result=online::frame''')
change('        let resources:Vec<_>', '''        if step%20==0 {
        let resources:Vec<_>''')
change('        if short {','''        }
        if short {''')
p.write_text(s)
p=Path('Online03/session09.go')
s=p.read_text()
change('g.replay=nil;g.expired=true','log.Printf("EXPIRY step=%d size=%d",tick,g.bytes);g.replay=nil;g.expired=true')
change('  tick++','''  if tick%6000==0&&g!=nil{log.Printf("SAMPLE step=%d replay=%d expired=%v status=%v",tick,g.bytes,g.expired,status)}
  tick++''')
p.write_text(s)
