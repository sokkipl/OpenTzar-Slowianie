
// Deterministic reinforcements and a timed decision for the load test only.
#[cfg(test)]
pub(crate) fn battle23(sim:&mut Simulation,m:&mut MissionWorld,lib:&ObjectLibrary,t:u64,status:&[[i64;4]]){
    let n=status.len()/2;
    for o in &mut m.objects { if o.class==class::CASTLE{o.health=8000;} }
    if status[0][1]==23 {
        let mut scores=[0u64;2];
        for i in 0..2*n {scores[i/n]+=sim.gameplay.score.get(&(i as u8+1)).copied().unwrap_or(0);}
        let lost=if scores[0]<scores[1]{0}else{1};
        for k in 1..=2*n {if (k-1)/n==lost{sim.gameplay.script.kingdoms[k].resigned=true;}}
        sim.gameplay.script.end_due=true;
    } else if t>0 && t%200==0 {
        for i in 0..2*n {
            let k=i as u8+1;
            let soldiers=m.objects.iter().filter(|o|o.owner==k && alive(o) && world::class::is_unit(o.class)).count();
            let mut add=64usize.saturating_sub(soldiers).min(16);
            let civ=m.kingdoms[i].civilization;
            for r in 0..88 {
                if add==0{break}
                let x=127-r/8*2;
                let p=[if i<n{x}else{255-x}, ((2*(i%n)+1)*128/n) as u16-7+r%8*2];
                if m.objects.iter().any(|o|alive(o)&&[o.x,o.y]==p){continue}
                let cls=match civ {4=>149,3=>5,_=>3};
                new_unit(sim,m,lib,cls,k,civ,p).unwrap();
                add-=1;
            }
        }
    }
}
