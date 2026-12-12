
// Synthetic workload, independent of proprietary archives. Compare the
// shipping visibility function and the candidate in the same process.
fn turbo_world(side: usize, count: u16) -> MissionWorld {
    let mut m = MissionWorld::default();
    m.kingdoms = (0..6).map(|k| world::Kingdom {
        active: true, computer: k != 0, civilization: 1, ..Default::default()
    }).collect();
    m.diplomacy = vec![0x10;64];
    m.game_rules.explored = true;
    m.game_rules.no_fog = true;
    for id in 1..=count {
        m.objects.push(MapObject {
            id, owner: ((id-1)%6+1) as u8, civilization: 1,
            class: if id%17==0 {class::CASTLE} else {class::PEON},
            health: 100, max_health: 100, data: vec![0;128],
            x: (id as usize * 7 % (side-8)) as u16,
            y: (id as usize * 13 % (side-8)) as u16, ..Default::default()
        });
    }
    m
}

#[test]
fn turbo_visibility_equivalence() {
    let (_,lib) = bare();
    for explored in [false,true] {
        for no_fog in [false,true] {
            let mut m = turbo_world(64,48);
            m.game_rules.explored = explored;
            m.game_rules.no_fog = no_fog;
            let mut a = Simulation::new(&m,&lib,64,"grass");
            for o in &mut a.objects { o.sight = 5; }
            a.gameplay.visions.push(Vision {cell:[37,40], radius:7, until:6, ..Default::default()});
            a.fog.explored_vertices.clear();
            a.fog.visible_vertices.clear();
            let mut b = a.clone();
            for tick in 1..10 {
                a.ticks=tick;
                b.ticks=tick;
                m.objects[0].x += 1;
                if tick==3 {m.diplomacy[8]=0x41;}
                if tick==4 {m.objects[16].flags |= FLAG_INACTIVE;}
                if tick==5 {m.game_rules.no_fog = !no_fog;}
                if tick==7 {a.fog.explore_all(); b.fog.explore_all();}
                if tick==8 {m.game_rules.no_fog=true;}
                a.reference_visibility(&m,None);
                b.refresh_visibility(&m,None);
                assert_eq!(a.footprints,b.footprints);
                assert_eq!(serde_json::to_value(&a.memory).unwrap(),serde_json::to_value(&b.memory).unwrap());
                assert_eq!(serde_json::to_value(&a.fog).unwrap(),serde_json::to_value(&b.fog).unwrap());
                assert_eq!(b.fog.open_cells(),(0..64).all(|y|(0..64).all(|x|a.fog.at(x,y)==(true,true))));
                assert_eq!(b.fog.open_vertices(),(0..=64).all(|y|(0..=64).all(|x|a.fog.vertex(x,y)==(true,true))));
            }
        }
    }
}

#[test]
fn turbo_visibility_measure() {
    let (_,lib)=bare();
    for side in [192,512] {
        let mut m=turbo_world(side,300);
        let mut sim=Simulation::new(&m,&lib,side,"grass");
        for o in &mut sim.objects {o.sight=8;}
        for count in [4,40] {
            let mut us=[Vec::new(),Vec::new()];
            for round in 0..5 {
                for mode in [round%2,1-round%2] {
                    let mut a=sim.clone();
                    let t=std::time::Instant::now();
                    for i in 0..count {
                        m.objects[0].x=10+i;
                        if mode==0 {a.reference_visibility(&m,None);} else {a.refresh_visibility(&m,None);}
                        std::hint::black_box(&a.fog);
                        a.fog.changed.clear();
                    }
                    us[mode].push(t.elapsed().as_micros());
                }
            }
            for times in &mut us {times.sort_unstable();}
            println!("VISIBILITY side={side} kingdoms=6 objects=300 refreshes={count} baseline_us={} candidate_us={}",us[0][2],us[1][2]);
        }
    }
}

#[test]
fn turbo_recycle_grid() {
    let (_,lib)=bare();
    let mut m=turbo_world(64,12);
    let mut sim=Simulation::new(&m,&lib,64,"grass");
    let mut g=MapGrid{name:"test".into(),side:64,cells:vec![0x90;4096]};
    // In test builds refresh compares both cells and regions with a full rebuild.
    movement::refresh(&mut sim,&m,&g,&lib);
    let ptr=sim.gameplay.pathing.cells.word.as_ptr();
    for tick in 1..12 {
        m.objects[0].x+=1;
        g.cells[32+tick]=0x90|(2<<11);
        sim.ticks+=1;
        movement::refresh(&mut sim,&m,&g,&lib);
        assert_eq!(ptr,sim.gameplay.pathing.cells.word.as_ptr());
    }
}

#[test]
fn turbo_worker_priority_and_reassignment() {
    let (_,lib) = bare();
    let mut m = turbo_world(64,12);
    let mut sim = Simulation::new(&m,&lib,64,"grass");
    sync(&mut sim, &mut m, &lib);
    for changed in [2,0,9,5,11,1] {
        sim.gameplay.actors[changed].intent=Some(Intent::Harvest(7));
        sim.gameplay.actors[3].intent=Some(Intent::Trade(8));
        sim.gameplay.actors[6].intent=Some(Intent::Harvest(usize::MAX));
        for w in 0..m.objects.len() {
            let reserved=field_reservations(&sim,m.objects.len(),w);
            for (k,&busy) in reserved.iter().enumerate() {
                let first=sim.gameplay.actors.iter().position(|a| a.intent==Some(Intent::Harvest(k)));
                assert_eq!(field_worker(&sim,k),first);
                assert_eq!(busy,first.is_some_and(|n| n!=w));
            }
        }
        sim.gameplay.actors[0].intent=None;
    }
}
