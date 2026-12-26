
#[test]
fn ot04_duel() {
    use crate::online;
    use std::{io::Write,time::Duration};
    let review=std::env::var_os("OT14_REVIEW").is_some();

    let h:serde_json::Value=if review{serde_json::from_str(&std::io::BufRead::lines(std::io::stdin().lock()).next().unwrap().unwrap()).unwrap()}else{serde_json::Value::Null};
    let n:usize=if review{h["Roster"].as_array().unwrap().len()/2}else{std::env::var("SIZE").unwrap().parse().unwrap()};
    if !review{online::join(n);}

    let (seed,count,slot)=if review{(1,n*2,1)}else{loop {
        if let Some(start)=online::poll().unwrap(){break start}
        std::thread::sleep(Duration::from_millis(2));
    }};
    assert_eq!(count,n*2);
    if std::env::var_os("OT10_PORT").is_some(){
        let setup=online::setup(count);
        for k in &setup.kingdoms{assert!(k.civilization.is_some());}
        println!("TEAM {slot} {:?}",setup.kingdoms.iter().map(|k|(&k.name,k.team,k.civilization)).collect::<Vec<_>>());
    }
    let (c,lib)=if let Some(root)=std::env::var_os("OT_WDT") {
        let a=GameAssets::open(std::path::Path::new(&root)).unwrap();
        (Catalog::load(&a).unwrap(),ObjectLibrary::load(&a,"grass").unwrap())
    } else {
        let (mut c,mut lib)=bare();
        lib.attributes.duel_data();
        c.orders=Ini::parse(&[include_bytes!("../chram/orders.ini").as_slice(),
          b"\n[e_house]\nACTION=build house\nCLASSNAME=house\n[e_peon]\nACTION=create peon\nCLASSNAME=peon\n[te_learning]\nACTION=technology\nCLASSNAME=te_learning\n"].concat());
        lib.images=Ini::parse(include_bytes!("../chram/motion.ini"));
        for (key,cost) in [("house",[0,0,0,100]),("peon",[0,0,50,0]),("te_learning",[400,0,0,0])] {
            c.stats.insert(("comm".into(),key.into()),Stats{cost,time_ms:3000,..Default::default()});
        }
        c.menus=Ini::parse(&[include_bytes!("../chram/menu.ini").as_slice(),
          b"\n[ci_castle]\ne_peon=P\nte_learning=L\n[ci_peon]\ne_house=H\nmove=M\nattack=A\nstop=S\n[ci_footman]\nattack=A\nmove=M\nstop=S\n"].concat());
        for (object,menu) in [("castle","ci_castle"),("peon","ci_peon"),("footman","ci_footman"),("leszy","sl_leszy_menu")] {
            let attack=if object=="footman" {"image_attack=sl_anim_leszy_attack"}else{""};
            lib.objects.insert(object.into(),Ini::parse(format!("[comm]\nmenu={menu}\n{attack}\n[general]\nteren=1\n").as_bytes()));
        }
        for key in ["maceman","heavy_cavalry","archer","horse_archer","knight","catapult","tribal","watcher","rider"] {
            lib.objects.insert(key.into(),lib.objects["footman"].clone());
            let range=match key {"catapult"=>14,"archer"|"watcher"|"horse_archer"=>9,_=>0};
            c.stats.insert(("comm".into(),key.into()),Stats{range,..Default::default()});
        }
        (c,lib)
    };
    let mut m=MissionWorld::default();
    fn pos(i:usize,n:usize,x:u16,y:u16)->[u16;2]{
        [if i<n{x}else{79-x},(i%n) as u16*20+y]
    }
    fn civ(i:usize)->u8{(i%4+1) as u8}
    fn roster(k:u8)->[usize;4]{
        match k {4=>[149,157,152,19],2=>[3,4,35,19],3=>[5,4,10,19],_=>[3,4,8,19]}
    }
    let mut ids=BTreeSet::new();
    m.diplomacy=vec![0x10;64];
    m.game_rules.explored=true;m.game_rules.no_fog=true;
    for i in 0..count {
        let k=i as u8+1;
        for j in 0..count {m.diplomacy[i*8+j]=if i==j{0x48}else if i/n==j/n{0x40000041}else{0x10000010};}
        m.kingdoms.push(world::Kingdom{active:true,computer:k!=1,color:k,team:1+(i/n) as u8,civilization:civ(i),resources:[10000;4],..Default::default()});
        m.population_limit.insert(k,100);
        m.rules[i].initial_researches.push("te_feudalism".into());
        let mut units=vec![(class::CASTLE,6,6),(class::LESZY,37,10)];
        for j in 0..4 {for r in 0..4 {units.push((roster(civ(i))[j],28-2*j as u16,6+2*r));}}
        for (cls,x,y) in units {
            let civilization=if cls==class::LESZY{4}else{civ(i)};
            let o=world::starting::new_object(&mut ids,1,cls,k,civilization,pos(i,n,x,y),&lib).unwrap();
            assert!(o.health>0,"class={cls} civ={civilization}");
            m.objects.push(o);
        }
    }
    let mut g=MapGrid{name:"teams".into(),side:80,cells:vec![0x90;6400]};
    let mut sim=Simulation::new(&m,&lib,80,"grass");
    sim.fog.explore_all();
    sync(&mut sim,&mut m,&lib);
    for i in 0..count {sim.objects[i*18+1].mana=100;}
    online::viewpoint(&mut m,slot);
    online::first_view(&mut sim,&mut m,80,slot);
    assert!(sim.fog.at(if slot as usize<=n{6}else{73},6+20*((slot as usize-1)%n)).1);
    assert!(!sim.fog.at(if slot as usize<=n{73}else{6},6+20*((slot as usize-1)%n)).0);
    if review{
        let mut views=online::Views::default();
        let limit=h["Ticks"].as_u64().unwrap();
        assert!(matches!((count,limit),(2,200)|(8,1800)|(8,6000)));
        for (t,line) in std::io::BufRead::lines(std::io::stdin().lock()).enumerate(){
            let (tick,batch,status):online::Frame14=serde_json::from_str(&line.unwrap()).unwrap();
            assert_eq!(t as u64,tick);
            if tick==limit-1{
                let mut scores=[0u64;2];
                for i in 0..count{scores[i/n]+=sim.gameplay.score.get(&(i as u8+1)).copied().unwrap_or(0);}
                let lost=if scores[0]<scores[1]{0}else{1};
                assert_eq!(h["Winner"],2-lost);
                for k in 1..=count{if (k-1)/n==lost{sim.gameplay.script.kingdoms[k].resigned=true;}}
                sim.gameplay.script.end_due=true;
            }
            online::advance14(&mut views,&mut sim,&mut m,&mut g,&lib,&c,tick,1,batch,&status);
        }
        assert!(sim.gameplay.script.over.is_some());
        assert_eq!(h["Hash"],blake3::hash(&online::final14(&sim,&m).unwrap()).to_hex().as_str());
        println!("REFEREE_MATCH_OK");
        return
    }
    let control=std::env::var_os("OT04_CONTROL").is_some();
    let mut trace=std::io::BufWriter::new(std::fs::File::create(format!("trace{slot}-{control}.txt")).unwrap());
    let me=slot as usize-1;
    let mut step=0usize;
    let mut sent=false;
    let mut orders=0;
    let mut loss=vec![0u64;count];
    let mut hp:Vec<_>=m.objects.iter().map(|o|o.health).collect();
    let mut loser=0;
    let mut roots=vec![false;count];
    let mut reinforcements=vec![0;count];
    let short=std::env::var_os("OT_NET_TEST").is_some();
    let limit=std::env::var("OT_LIMIT").ok().and_then(|v|v.parse::<usize>().ok()).unwrap_or(200);
    let start=std::time::Instant::now();
    while step<12001 {
        let mut batch=vec![];
        if !sent {
            if step==120 && n==3 && std::env::var_os("OT10_END").is_some(){
                sim.gameplay.script.kingdoms[1].resigned=true;
                sim.gameplay.script.end_due=true;
            }
            if step==12000 || (step==limit-1 && std::env::var_os("OT10_END").is_some()) {
                let mut scores=[0u64;2];
                for i in 0..count {scores[i/n]+=sim.gameplay.score.get(&(i as u8+1)).copied().unwrap_or(0);}
                println!("TIMER teams={scores:?} raw={:?}",sim.gameplay.score);
                loser=if scores[0]<scores[1]{0}else{1};
                for k in 1..=count{if (k-1)/n==loser{sim.gameplay.script.kingdoms[k].resigned=true;}}
                sim.gameplay.script.end_due=true;
            }else{
                if step==0 {
                    let t=((me+n)%count)*18+1;
                    let o=&m.objects[t];
                    batch.push(super::tests::request("sl_roots",vec![me*18+1],[o.x,o.y],Some(t)));
                }
                if matches!(step,4000|8000) {
                    for k in 0..count {for j in 0..4 {for r in 0..3 {
                        let p=pos(k,n,26-2*j as u16,8+2*r);
                        if !m.objects.iter().any(|o|alive(o)&&[o.x,o.y]==p){
                            new_unit(&mut sim,&mut m,&lib,roster(civ(k))[j],k as u8+1,civ(k),p).unwrap();
                            reinforcements[k]+=1;
                        }
                    }}}
                }
                if step%200==40 {
                    for (i,u) in m.objects.iter().enumerate(){
                        if !alive(u)||u.owner!=slot||matches!(u.class,class::CASTLE|class::LESZY){continue}
                        let target=m.objects.iter().enumerate().filter(|(_,o)|o.class!=class::CASTLE&&alive(o)&&o.owner>0&&enemy(&m,slot,o.owner))
                            .min_by_key(|(_,o)|o.x.abs_diff(u.x)+o.y.abs_diff(u.y));
                        if let Some((j,t))=target {
                            batch.push(super::tests::request("attack",vec![i],[t.x,t.y],Some(j)));
                        } else {batch.push(super::tests::request("move",vec![i],pos(me,n,28+(i%6) as u16,6+(step/200%7) as u16),None));}
                    }
                }
            }
            assert!(batch.len()<=64);
            orders+=batch.len();sent=true;
        }
        let result=online::frame(&mut sim,&mut m,&mut g,&lib,&c,batch);
        if control && step>=20 && result.is_err() {
            if let Err(e)=result {
                assert_eq!(e.to_string(),"Utrata synchronizacji");
                println!("CONTROL mismatch rejected slot={slot} step={step}");
                return;
            }

        }
        if control {assert!(step<50);}
        if !result.unwrap(){
            std::thread::sleep(Duration::from_millis(2));continue
        }
        step+=1;sent=false;
        if control && step==1 && slot==2 {m.kingdoms[0].resources[0]+=1;}
        for i in 0..count {
            let j=(i+n)%count;
            roots[i]|=sim.objects[i*18+1].mana<100&&sim.gameplay.actors[j*18+1].rooted_until>sim.ticks;
            for k in 0..count {assert_eq!(enemy(&m,i as u8+1,k as u8+1),i/n!=k/n);}
        }
        for (i,o) in m.objects.iter().enumerate(){
            if i>=hp.len(){hp.push(o.health);continue}
            if hp[i]>o.health && o.owner>0 && o.owner as usize<=count{loss[o.owner as usize-1]+=u64::from(hp[i]-o.health);}
            hp[i]=o.health;
        }
        let resources:Vec<_>=m.kingdoms.iter().map(|k|k.resources).collect();
        let data=serde_json::to_vec(&(&m.objects,&m.rules,&resources,&sim.objects,&sim.gameplay.actors,&sim.gameplay.script.kingdoms,&g.cells,sim.ticks,&sim.gameplay.score,&m.diplomacy)).unwrap();
        writeln!(trace,"{step} {}",blake3::hash(&data)).unwrap();
        if short {
            println!("CLOCK {} {}",step,start.elapsed().as_micros());
            if step==60 && let Ok(v)=std::env::var("OT_OFFLINE") {
                online::interrupt_test();
                println!("CUT {slot}");
                std::thread::sleep(Duration::from_millis(v.parse().unwrap()));
            }
            if step==limit {
                trace.flush().unwrap();
                if std::env::var_os("OT10_END").is_some(){
                    assert!(sim.gameplay.script.over.is_some());
                    let deadline=std::time::Instant::now()+Duration::from_secs(20);
                    while !online::ended(){
                        assert!(std::time::Instant::now()<deadline,"no confirmation");
                        online::frame(&mut sim,&mut m,&mut g,&lib,&c,vec![]).unwrap();
                        std::thread::sleep(Duration::from_millis(5));
                    }
                    println!("SERVER CONFIRMED {slot}");
                }
                return;
            }
        }
        if step%1200==0 || step==12001 {
            let army:Vec<_>=(1..=count).map(|k|m.objects.iter().filter(|o|o.owner as usize==k&&alive(o)&&roster(civ(k-1)).contains(&o.class)).count()).collect();
            println!("STATS step={step} slot={slot} orders={orders} army={army:?} loss={loss:?} roots={roots:?} added={reinforcements:?}");
        }
        if sim.gameplay.script.over.is_some(){break}
    }
    trace.flush().unwrap();
    let (won,at)=sim.gameplay.script.over.unwrap();
    let blows:Vec<_>=OT_BLOWS.iter().map(|x|x.load(std::sync::atomic::Ordering::Relaxed)).collect();
    println!("RESULT seed={seed} slot={slot} steps={step} at={at} loser_index={loser} won={won} blows={blows:?}");
    assert_eq!(step,12001);
    assert_eq!(won,me/n!=loser);
    assert!(blows.iter().all(|&x|x>0)&&roots.iter().any(|&v|v));
}
