
#[test]
fn ot04_duel() {
    use crate::online;
    use std::{io::Write,time::Duration};
    online::join(1);
    let (seed,count,slot)=loop {
        if let Some(start)=online::poll().unwrap(){break start}
        std::thread::sleep(Duration::from_millis(2));
    };
    assert_eq!(count,2);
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
        (c,lib)
    };
    let mut m=MissionWorld::default();
    m.diplomacy=vec![0x10;64];
    m.diplomacy[0]=0x40;m.diplomacy[9]=0x40;
    m.game_rules.explored=true;m.game_rules.no_fog=true;
    for k in 1..=2u8 {
        m.kingdoms.push(world::Kingdom{active:true,computer:k!=1,color:k,team:k,civilization:1,resources:[10000;4],..Default::default()});
        m.population_limit.insert(k,100);
        m.rules[k as usize-1].initial_researches.push("te_feudalism".into());
    }
    let mut ids=BTreeSet::new();
    // Mirrored starting armies. The two casters start within spell range.
    for k in 1..=2u8 {
        let mut units=vec![(class::CASTLE,[4,4]),(class::PEON,[12,6]),(class::LESZY,[21,23])];
        for i in 0..30u16 {units.push((class::FOOTMAN,[5+i%5,16+i/5*3]));}
        for (cls,[x,y]) in units {
            let at=if k==1{[x,y]}else{[47-x,47-y]};
            let civ=if cls==class::LESZY{4}else{1};
            let o=world::starting::new_object(&mut ids,1,cls,k,civ,at,&lib).unwrap();
            assert!(o.health>0);
            m.objects.push(o);
        }
    }
    let mut g=MapGrid{name:"duel".into(),side:48,cells:vec![0x90;2304]};
    let mut sim=Simulation::new(&m,&lib,48,"grass");
    sim.fog.explore_all();
    sync(&mut sim,&mut m,&lib);
    for i in [2,35] {sim.objects[i].mana=100;}
    online::viewpoint(&mut m,slot);
    let control=std::env::var_os("OT04_CONTROL").is_some();
    let mut trace=std::io::BufWriter::new(std::fs::File::create(format!("trace{slot}-{control}.txt")).unwrap());
    let mut step=0usize;
    let mut sent=false;
    let mut orders=0;
    let mut roots=[false;2];
    let mut damage=[0u64;2];
    let mut hits=[0usize;2];
    let mut moves=[0usize;2];
    let mut history:Vec<_>=m.objects.iter().map(|o|(o.health,o.x,o.y)).collect();
    let a=(slot-1) as usize*33;
    let b=33-a;
    let mut loser=0usize;
    let mut worst=0u128;
    let mut last=std::time::Instant::now();
    while step<6001 {
        let mut batch=vec![];
        if !sent {
            if step==6000 {
                let score=|k:u8|sim.gameplay.score.get(&k).copied().unwrap_or(0);
                let team=|k:u8|(score(k),m.objects.iter().filter(|o|o.owner==k&&alive(o)).map(|o|u64::from(o.health)).sum::<u64>());
                println!("TIMER score_hp {:?} {:?}",team(1),team(2));
                loser=if team(1)<team(2){1}else{2};
                sim.gameplay.script.kingdoms[loser].resigned=true;
                sim.gameplay.script.end_due=true;
            } else {
                if step==0 {
                    let t=&m.objects[b+2];
                    batch.push(super::tests::request("sl_roots",vec![a+2],[t.x,t.y],Some(b+2)));
                }
                if step%1200==0 {
                    let x=15+(step/1200) as u16*4;
                    let p=if slot==1{[x,6]}else{[47-x,41]};
                    batch.push(super::tests::request("e_house",vec![a+1],p,None));
                }
                if step==220 {batch.push(Request::command("te_learning",vec![a]));}
                if step==0 || (step>=1000 && step%400==200) {
                    batch.push(Request::command("e_peon",vec![a]));
                }
                if step%200==0 {
                    let n=3*(1+step/600);
                    for i in a+3..a+3+n {
                        let u=&m.objects[i];
                        if !alive(u){continue}
                        let target=(b+3..b+3+n).filter(|&j|alive(&m.objects[j])).min_by_key(|&j|{
                            let t=&m.objects[j];u.x.abs_diff(t.x)+u.y.abs_diff(t.y)
                        });
                        if let Some(j)=target {
                            let t=&m.objects[j];
                            batch.push(super::tests::request("attack",vec![i],[t.x,t.y],Some(j)));
                        } else {
                            batch.push(super::tests::request("move",vec![i],[22+(i%4) as u16,16+(step/200%6) as u16*3],None));
                        }
                    }
                }
            }
            orders+=batch.len();
            sent=true;
        }
        let result=online::frame(&mut sim,&mut m,&mut g,&lib,&c,batch);
        if control && step==20 {
            if let Err(e)=result {
                assert_eq!(e.to_string(),"Utrata synchronizacji");
                println!("CONTROL mismatch rejected slot={slot} step={step}");
                return;
            }
            assert!(!result.unwrap(),"missed injected mismatch");
            std::thread::sleep(Duration::from_millis(2));continue
        }
        if !result.unwrap(){
            std::thread::sleep(Duration::from_millis(2));continue
        }
        step+=1;sent=false;
        if control && step==1 && slot==2 {m.kingdoms[0].resources[0]+=1;}
        worst=worst.max(last.elapsed().as_millis());
        last=std::time::Instant::now();
        for (i,o) in m.objects.iter().enumerate(){
            if i>=history.len(){history.push((o.health,o.x,o.y));continue}
            let (hp,x,y)=history[i];
            if (1..=2).contains(&o.owner) {
                let k=o.owner as usize-1;
                if hp>o.health {damage[k]+=u64::from(hp-o.health);hits[k]+=1;}
                if alive(o)&&(x,y)!=(o.x,o.y){moves[k]+=1;}
            }
            history[i]=(o.health,o.x,o.y);
        }
        for k in 0..2 {
            roots[k]|=sim.gameplay.actors[35-33*k].rooted_until>sim.ticks && sim.objects[2+33*k].mana<100;
        }
        let resources:Vec<_>=m.kingdoms.iter().map(|k|k.resources).collect();
        let data=serde_json::to_vec(&(&m.objects,&m.rules,&resources,&sim.objects,&sim.gameplay.actors,&sim.gameplay.script.kingdoms,&g.cells,sim.ticks,&sim.gameplay.score)).unwrap();
        writeln!(trace,"{step} {}",blake3::hash(&data)).unwrap();
        if step%1200==0 || step==6001 {
            let counts=|k:u8|{
                let count=|cls:usize|m.objects.iter().filter(|o|o.owner==k&&o.class==cls&&alive(o)&&o.flags&FLAG_CONSTRUCTION==0).count();
                [count(class::HOUSE),count(class::PEON),count(class::FOOTMAN),researches(&m,k).iter().filter(|r|r.as_str()=="te_learning").count()]
            };
            println!("STATS {step} slot={slot} orders={orders} homes_peons_infantry_learning={:?}/{:?} hp_loss={damage:?} hits={hits:?} moves={moves:?} roots={roots:?} resources={resources:?} max_ms={worst}",counts(1),counts(2));
            if step==6001 {for k in [1,2]{let v=counts(k);assert!(v[0]>0&&v[1]>1&&v[3]==1);}}
        }
        if sim.gameplay.script.over.is_some(){break}
    }
    trace.flush().unwrap();
    let (won,at)=sim.gameplay.script.over.unwrap();
    println!("RESULT seed={seed} slot={slot} steps={step} at={at} loser={loser} won={won}");
    assert_eq!(step,6001);
    assert_eq!(won,slot as usize!=loser);
    assert!(sim.gameplay.script.kingdoms[loser].defeated);
    assert!(damage.iter().all(|&d|d>0)&&roots==[true,true]);
}
