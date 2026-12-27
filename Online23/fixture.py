"""Extend the existing native duel only in the CI workspace."""
from pathlib import Path
import runpy
runpy.run_path("Online22/fixture.py")
src=Path("build-editor/src/src")
def replace(p,old,new):
 s=p.read_text()
 assert s.count(old)==1,old
 p.write_text(s.replace(old,new))
for path,extra in [('random_map.rs','terrain'),('gameplay.rs','battle')]:
 with (src/path).open('a') as f:f.write(Path(f'Online23/{extra}.rs').read_text())
replace(src/'online.rs','    if tick==0 {let _=gameplay::ai::command', '''    #[cfg(test)]
    if g.side==256 {gameplay::battle23(sim,m,lib,tick,status);}
    if tick==0 {let _=gameplay::ai::command''')
p=Path("Online04/duel.rs")
s=p.read_text()
def span(a,b,new):
 global s
 i=s.index(a);j=s.index(b,i)
 s=s[:i]+new+s[j:]
s=s.replace('(1,n*2,1)','(h["Seed"].as_u64().unwrap(),n*2,1)')
span('    fn pos(', '    fn civ(','''    fn pos(i:usize,n:usize,x:u16,y:u16)->[u16;2]{
        [if i<n{x}else{255-x}, ((2*(i%n)+1)*128/n) as u16-10+y]
    }
''')
span('        let mut units=','        for (cls,x,y)', '''        let mut units=vec![(class::CASTLE,30,10)];
        for j in 0..8 {for r in 0..8 {
            units.push((roster(civ(i))[j%4],127-2*j as u16,3+2*r));
        }}
''')
span('    let mut g=MapGrid','    if review{', '''    let mut g=crate::random_map::field23(seed,n);
    let water=g.cells.iter().filter(|&&c|c&0x3f0==0).count();
    let trees=g.cells.iter().filter(|&&c|c>>11!=0).count();
    assert_eq!(g.cells.len(),65536);
    assert!(water>0);
    println!("FIELD23 {} {} {} {} {}",g.side,water,trees,count*64,seed);
    let mut sim=Simulation::new(&m,&lib,256,"grass");
    sync(&mut sim,&mut m,&lib);
    online::viewpoint(&mut m,slot);
    online::first_view(&mut sim,&mut m,256,slot);
''')
span('            let step=t as usize;', '            online::advance14', '''            assert_eq!(status[0][1]==23,limit!=0 && tick+1==limit);
            if status[0][1]==23 {
                let mut scores=[0u64;2];
                for i in 0..count{scores[i/n]+=sim.gameplay.score.get(&(i as u8+1)).copied().unwrap_or(0);}
                assert_eq!(h["Winner"],if scores[0]<scores[1]{2}else{1});
            }
''')
span('            if false && step==120', '            assert!(batch.len()', '''            if !spectator && step%100==0 {
                let army:Vec<_>=m.objects.iter().enumerate().filter(|(_,o)|o.owner==slot && alive(o) && world::class::is_unit(o.class)).map(|(i,_)|i).collect();
                for &i in army.iter().cycle().skip((step/100*8)%army.len().max(1)).take(army.len().min(8)){
                    let u=&m.objects[i];
                    let target=m.objects.iter().enumerate().filter(|(_,o)|o.class!=class::CASTLE&&alive(o)&&o.owner>0&&enemy(&m,slot,o.owner))
                        .min_by_key(|(_,o)|o.x.abs_diff(u.x)+o.y.abs_diff(u.y));
                    if let Some((j,t))=target {
                        batch.push(super::tests::request("attack",vec![i],[t.x,t.y],Some(j)));
                    } else {batch.push(super::tests::request("move",vec![i],pos(me,n,125,10),None));}
                }
            }
''')
span('        for obj in &mut m.objects','        let begin22','')
span('        for i in 0..count {\n            let j=(i+n)%count;', '        if step%20==0 {', '''        if step%200==0 || sim.gameplay.script.over.is_some(){
            let soldiers=m.objects.iter().filter(|o|alive(o)&&world::class::is_unit(o.class)).count();
            let hurt=m.objects.iter().filter(|o|o.health<o.max_health && world::class::is_unit(o.class)).count();
            let blows:usize=OT_BLOWS.iter().map(|x|x.load(std::sync::atomic::Ordering::Relaxed) as usize).sum();
            println!("ARMY23 {} {} {} {}",step,soldiers,hurt,blows);
        }
''')
s=s.replace('if step%1200==0 || step==limit','if step%1200==0 || sim.gameplay.script.over.is_some()')
s=s.replace('if step==limit {','if sim.gameplay.script.over.is_some() {')
span('        if step%1200==0 || step==12001','// TEST22 ranked transcript reader','''    }
    panic!("missing timed verdict")
}

''')
# Remove obsolete counters without inferred types from the old script.
span('    let mut loss=','    let short=','')
p.write_text(s)
# Use the largest online map. The final marker is sent once through the
# recorded status field, after the controller observes 610 s of overlap.
replace(Path('Online03/lobby10.go'),'color:=0;side:=128','color:=0;side:=256')
replace(Path('Online03/referee14.go'),'"Side":128','"Side":g.side')
p=Path('Online03/session09.go')
replace(p,' "log"',' "log"\n "os"')
replace(p,' started:=time.Now()',' var stop23 time.Time\n started:=time.Now()')
replace(p,' case <-clock.C:', ''' case <-clock.C:
  if !stop23.IsZero(){if time.Since(stop23)>90*time.Second{return};continue}''')
replace(p,'  batch:=future[tick]', '''  if tick%20==19 {
   if _,err:=os.Stat("finish23");err==nil{status[0][1]=23;stop23=time.Now();log.Printf("END23 steps=%d",tick+1)}
  }
  batch:=future[tick]''')
