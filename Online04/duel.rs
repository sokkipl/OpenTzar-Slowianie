
#[test]
fn ot04_duel() {
    use crate::online;
    use std::{io::Write,time::Duration};
    online::join(2);
    let (seed,count,slot)=loop {
        if let Some(start)=online::poll().unwrap(){break start}
        std::thread::sleep(Duration::from_millis(2));
    };
    assert_eq!(count,4);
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
    fn relation_at(i:usize,j:usize,phase:usize)->u32 {
        if i==j {return 0x40}
        if phase%2==1 {return 0x20}
        if i^j==1+phase/2 {0x40}else{0x10}
    }
    fn pos(k:usize,x:u16,y:u16)->[u16;2]{
        [if k%2==0{x}else{63-x},if k<2{y}else{63-y}]
    }
    let mut ids=BTreeSet::new();
    m.diplomacy=vec![0x10;64];
    m.game_rules.explored=true;m.game_rules.no_fog=true;
    for i in 0..4 {
        let k=i as u8+1;
        for j in 0..4 {m.diplomacy[i*8+j]=if i==j{0x48}else if i/2==j/2{0x40000041}else{0x10000010};}
        m.kingdoms.push(world::Kingdom{active:true,computer:k!=1,color:k,team:1+i as u8/2,civilization:1,resources:[10000;4],..Default::default()});
        m.population_limit.insert(k,100);
        m.rules[i].initial_researches.push("te_feudalism".into());
        let mut units=vec![(class::CASTLE,6,6),(class::PEON,13,7),(class::LESZY,29,29)];
        for j in 0..30 {units.push((class::FOOTMAN,10+j%6,16+j/6*2));}
        for (cls,x,y) in units {
            let civ=if cls==class::LESZY{4}else{1};
            m.objects.push(world::starting::new_object(&mut ids,1,cls,k,civ,pos(i,x,y),&lib).unwrap());
        }
    }
    let mut g=MapGrid{name:"teams".into(),side:64,cells:vec![0x90;4096]};
    let mut sim=Simulation::new(&m,&lib,64,"grass");
    sim.fog.explore_all();
    sync(&mut sim,&mut m,&lib);
    for i in 0..4 {sim.objects[i*33+2].mana=100;}
    online::viewpoint(&mut m,slot);
    let control=std::env::var_os("OT04_CONTROL").is_some();
    let mut trace=std::io::BufWriter::new(std::fs::File::create(format!("trace{slot}-{control}.txt")).unwrap());
    let me=slot as usize-1;
    let a=me*33;
    let mut step=0usize;
    let mut sent=false;
    let mut orders=0;
    let mut loss=[[0u64;4];5];
    let mut hp:Vec<_>=m.objects.iter().map(|o|o.health).collect();
    let mut loser=0;
    let mut checks=0;
    while step<12001 {
        let phase=match step {0..=3599=>0,3600..=4199=>1,4200..=7799=>2,7800..=8399=>3,_=>4};
        let mut batch=vec![];
        if !sent {
            if step==12000 {
                let score=|k:u8|sim.gameplay.score.get(&k).copied().unwrap_or(0);
                let scores=[score(1)+score(4),score(2)+score(3)];
                println!("TIMER team14_team23={scores:?} raw={:?}",sim.gameplay.score);
                loser=if scores[0]<scores[1]{0}else{1};
                for k in [1+loser,4-loser]{sim.gameplay.script.kingdoms[k].resigned=true;}
                sim.gameplay.script.end_due=true;
            }else{
                if step==0 {
                    let t=(me^2)*33+2;
                    let o=&m.objects[t];
                    batch.push(super::tests::request("sl_roots",vec![a+2],[o.x,o.y],Some(t)));
                }
                if matches!(step,3600|4200|7800|8400) {
                    for j in 0..4 {
                        if j==me {continue}
                        let mut r=Request::command("test_relation",vec![a]);
                        r.option=j as u8+1;
                        r.amount=relation_at(me,j,phase)<<24;
                        batch.push(r);
                    }
                    if phase%2==1 {
                        for (i,o) in m.objects.iter().enumerate(){
                            if o.owner==slot&&alive(o)&&matches!(o.class,class::FOOTMAN|class::LESZY){batch.push(Request::command("stop",vec![i]));}
                        }
                    }
                }
                if matches!(step,4180|8380) {
                    for k in 0..4 {for n in 0..12 {
                        let p=pos(k,18+n%6,18+n/6*3);
                        if !m.objects.iter().any(|o|alive(o)&&[o.x,o.y]==p){
                            new_unit(&mut sim,&mut m,&lib,class::FOOTMAN,k as u8+1,1,p).unwrap();
                        }
                    }}
                }
                if step%2400==0 {
                    batch.push(super::tests::request("e_house",vec![a+1],pos(me,15+3*(step/2400) as u16,7),None));
                }
                if step==220 {batch.push(Request::command("te_learning",vec![a]));}
                if step==0 || (step>=1000&&step%600==400){batch.push(Request::command("e_peon",vec![a]));}
                if phase%2==0 && step%200==40 {
                    let max=3+3*((step%4200)/360);
                    for (i,u) in m.objects.iter().enumerate(){
                        if !alive(u)||u.owner!=slot||u.class!=class::FOOTMAN{continue}
                        if step<3600 && i>=a+3+max{continue}
                        let target=m.objects.iter().enumerate().filter(|(_,o)|o.class==class::FOOTMAN&&alive(o)&&enemy(&m,slot,o.owner))
                            .min_by_key(|(_,o)|o.x.abs_diff(u.x)+o.y.abs_diff(u.y));
                        if let Some((j,t))=target {
                            batch.push(super::tests::request("attack",vec![i],[t.x,t.y],Some(j)));
                        } else {batch.push(super::tests::request("move",vec![i],pos(me,26+(i%5) as u16,24+(step/200%7) as u16),None));}
                    }
                }
            }
            assert!(batch.len()<=64);
            orders+=batch.len();sent=true;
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
        for i in 0..4 {for j in 0..4 {
            if i==j{continue}
            assert_eq!(m.diplomacy[i*8+j]&0x70,relation_at(i,j,phase),"step={step} i={i} j={j}");
            checks+=1;
        }}
        for (i,o) in m.objects.iter().enumerate(){
            if i>=hp.len(){hp.push(o.health);continue}
            if hp[i]>o.health && (1..=4).contains(&o.owner){loss[phase][o.owner as usize-1]+=u64::from(hp[i]-o.health);}
            hp[i]=o.health;
        }
        let resources:Vec<_>=m.kingdoms.iter().map(|k|k.resources).collect();
        let data=serde_json::to_vec(&(&m.objects,&m.rules,&resources,&sim.objects,&sim.gameplay.actors,&sim.gameplay.script.kingdoms,&g.cells,sim.ticks,&sim.gameplay.score,&m.diplomacy)).unwrap();
        writeln!(trace,"{step} {}",blake3::hash(&data)).unwrap();
        if step%1200==0 || matches!(step,3601|4200|4201|7800|7801|8401|12001) {
            let counts:Vec<_>=(1..=4).map(|k|{
                let count=|cls:usize|m.objects.iter().filter(|o|o.owner==k&&o.class==cls&&alive(o)&&o.flags&FLAG_CONSTRUCTION==0).count();
                [count(class::FOOTMAN),count(class::HOUSE),count(class::PEON),researches(&m,k).iter().filter(|r|r.as_str()=="te_learning").count()]
            }).collect();
            println!("STATS step={step} phase={phase} slot={slot} orders={orders} army_house_peon_learning={counts:?} hp_loss={:?}",loss[phase]);
        }
        if sim.gameplay.script.over.is_some(){break}
    }
    trace.flush().unwrap();
    let (won,at)=sim.gameplay.script.over.unwrap();
    println!("RESULT seed={seed} slot={slot} steps={step} at={at} loser_index={loser} won={won} checks={checks} loss={loss:?}");
    assert_eq!(step,12001);
    assert_eq!(won,me!=loser&&me!=3-loser);
    for p in [0,2,4] {assert!(loss[p].iter().sum::<u64>()>0);}
}
