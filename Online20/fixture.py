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
change('if step==120 && n==3','if false && step==120 && n==3')
change('assert!(matches!((count,limit),(2,200)|(8,1800)|(8,6000)));','assert!((1..=504000).contains(&limit));')
block=s[s.index('                if step>0 && step%1600'):s.index('                if step%100==40')]
change('            if tick==limit-1{','''            let step=t as usize;
'''+block.replace('reinforcements[k]+=1;','')+'''
            for obj in &mut m.objects{if obj.class==class::CASTLE{obj.health=8000;}}
            if tick==limit-1{''')
change('Duration::from_secs(20)','Duration::from_secs(3660)')
change('if step==60 && let Ok(v)', 'if step==197000 && let Ok(v)')
p.write_text(s)
p=Path('Online03/session09.go')
s=p.read_text()
change('  tick++','''  if tick%6000==0&&g!=nil{log.Printf("SAMPLE step=%d replay=%d expired=%v status=%v",tick,g.bytes,g.expired,status)}
  tick++''')
if __import__('os').environ.get('CASE')=='long':
 change('NewTicker(50*time.Millisecond)','NewTicker(37*time.Millisecond)')
p.write_text(s)
if __import__('os').environ.get('CASE')=='finish':
 p=Path('Online04/duel.rs')
 s=p.read_text()
 change('            if (step==limit-1', '''            if step==limit-1 {
                std::fs::write("ready20", b"").unwrap();
                while !std::path::Path::new("../go20").exists(){std::thread::sleep(Duration::from_millis(2));}
            }
            if (step==limit-1''')
 p.write_text(s)
