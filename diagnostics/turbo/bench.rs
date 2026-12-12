// Diagnostic-only harness. Empty AI scripts exercise scheduling but do not
// reproduce a full skirmish with a retail installation and real economy.
#[test]
fn six_realms_benchmark() {
    let (mut c,lib)=bare();
    c.ai=ai::script::Library::new([("data\\ai\\random.ais".into(), Vec::new())],vec![]);
    let side=512;
    let mut m=turbo_world(side,300);
    for k in m.kingdoms.iter_mut().skip(1) { k.ai_mode=3; }
    for (i,o) in m.objects.iter_mut().enumerate() {
        o.x=20+(i%6) as u16*77+((i/6)%8) as u16*7;
        o.y=22+(i/48) as u16*30;
    }
    let g=MapGrid{name:"512".into(),side,cells:vec![0x90;side*side]};
    for (explored,no_fog) in [(true,true),(false,true),(true,false),(false,false)] {
        m.game_rules.explored=explored;
        m.game_rules.no_fog=no_fog;
        let mut sim=Simulation::new(&m,&lib,side,"grass");
        for o in &mut sim.objects {o.sight=8;}
        sync(&mut sim,&mut m,&lib);
        let mut g0=g.clone();
        for row in 0..side {
            if !(245..267).contains(&row) {g0.cells[row*side+256]=0x90 | (2<<11);}
        }
        let mut m0=m.clone();
        advance(&mut sim,&mut m0,&mut g0,&lib,&c,Duration::from_millis(50),10,false);
        assert_eq!(sim.gameplay.ai.players.len(),5);
        for speed in [10,100] {
            let mut timings=[Vec::new(),Vec::new()];
            for trial in 0..5 {
                let mut same=None;
                for mode in [trial%2,1-trial%2] {
                    let mut a=sim.clone();
                    let mut map=m0.clone();
                    let mut grid=g0.clone();
                    crate::simulation::BASELINE.store(mode==0,std::sync::atomic::Ordering::Relaxed);
                    let t=std::time::Instant::now();
                    for _ in 0..20 {
                        for unit in map.objects.iter_mut().filter(|o|o.class==class::PEON).take(100) {
                            unit.x+=1;
                        }
                        advance(&mut a,&mut map,&mut grid,&lib,&c,Duration::from_millis(50),speed,false);
                    }
                    timings[mode].push(t.elapsed().as_micros());
                    assert_eq!(a.ticks,sim.ticks+speed as u64*2);
                    let state=(a.ticks,a.elapsed,a.gameplay.game_rng.0,serde_json::to_vec(&a.fog).unwrap(),a.footprints.clone(),a.gameplay.pathing.cells.word.clone());
                    if let Some(prev)=same {assert!(state==prev,"State mismatch");}
                    same=Some(state);
                }
            }
            for xs in &mut timings {xs.sort_unstable();}
            println!("SIM side=512 speed={speed} explored={explored} no_fog={no_fog} baseline_us={} candidate_us={} ticks={}",timings[0][2],timings[1][2],speed as u64*2);
        }
    }
}
