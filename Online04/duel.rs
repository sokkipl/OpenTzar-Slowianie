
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
    for (owner,cls,cell) in [(1,class::CASTLE,[7,7]),(1,class::PEON,[16,10]),(1,class::LESZY,[36,36]),(2,class::PEON,[40,36]),(2,class::PEON,[56,54]),(1,class::FOOTMAN,[46,50])] {
        let civ=if cls==class::LESZY{4}else{1};
        let o=world::starting::new_object(&mut ids,1,cls,owner,civ,cell,&lib).unwrap();
        assert!(o.health>0,"zero health {cls}");
        m.objects.push(o);
    }
    let mut g=MapGrid{name:"duel".into(),side:64,cells:vec![0x90;4096]};
    let mut sim=Simulation::new(&m,&lib,64,"grass");
    sim.fog.explore_all();
    sync(&mut sim,&mut m,&lib);
    sim.objects[2].mana=100;
    online::viewpoint(&mut m,slot);
    let mut trace=std::io::BufWriter::new(std::fs::File::create(format!("trace{slot}-{}.txt",std::env::var_os("OT04_CONTROL").is_some())).unwrap());
    let control=std::env::var_os("OT04_CONTROL").is_some();
    let mut ok=[false;8];
    let mut step=0;
    let mut sent=false;
    let mut research=false;
    let mut attack=false;
    let mut second=false;
    let base=m.objects[4].health;
    while step<2400 {
        let mut batch=vec![];
        if !sent {
            if slot==1 {
                if step==0 {
                    batch.push(super::tests::request("e_house",vec![1],[20,10],None));
                    batch.push(Request::command("e_peon",vec![0]));
                    batch.push(super::tests::request("sl_roots",vec![2],[40,36],Some(3)));
                }
                if !research && (ok[2]||step>=450) {
                    batch.push(Request::command("te_learning",vec![0]));research=true;
                }
                if step==80 && alive(&m.objects[3]) {
                    batch.push(super::tests::request("attack",vec![5],[40,36],Some(3)));
                }
                if !attack && ((ok[1]&&ok[2]&&ok[3]&&step>260)||step>=1350) {
                    let o=&m.objects[4];
                    batch.push(super::tests::request("attack",vec![5],[o.x,o.y],Some(4)));
                    attack=true;
                }
                if attack && !second && !alive(&m.objects[4]) && alive(&m.objects[3]) {
                    let o=&m.objects[3];
                    batch.push(super::tests::request("attack",vec![5],[o.x,o.y],Some(3)));
                    second=true;
                }
            } else if step==0 {
                batch.push(super::tests::request("move",vec![4],[55,52],None));
            }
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
        let house=m.objects.iter().find(|o|o.owner==1&&o.class==class::HOUSE);
        let events=[
            house.is_some_and(|o|o.flags&FLAG_CONSTRUCTION!=0),
            house.is_some_and(|o|alive(o)&&o.flags&FLAG_CONSTRUCTION==0),
            m.objects.iter().filter(|o|o.owner==1&&o.class==class::PEON&&alive(o)).count()>1,
            researches(&m,1).iter().any(|r|r=="te_learning"),
            sim.gameplay.actors[3].rooted_until>sim.ticks && sim.objects[2].mana<100,
            m.objects[4].health<base,
            sim.gameplay.script.kingdoms[2].defeated,
            (m.objects[4].x,m.objects[4].y)!=(56,54)
        ];
        for i in 0..8 {if events[i]&&!ok[i]{println!("EVENT {} tick={step}",["foundation","house","recruit","research","roots","damage","defeat","p2move"][i]);ok[i]=true;}}
        let resources:Vec<_>=m.kingdoms.iter().map(|k|k.resources).collect();
        let data=serde_json::to_vec(&(&m.objects,&m.rules,resources,&sim.objects,&sim.gameplay.actors,&sim.gameplay.script.kingdoms,&g.cells,sim.ticks)).unwrap();
        writeln!(trace,"{step} {}",blake3::hash(&data)).unwrap();
        if ok[6] {break;}
    }
    trace.flush().unwrap();
    println!("RESULT seed={seed} slot={slot} steps={step} events={ok:?} gold={:?}",m.kingdoms[0].resources);
    println!("OUTCOME slot={slot} shared_over={:?} local_defeated={}",sim.gameplay.script.over,sim.gameplay.script.kingdoms[slot as usize].defeated);
    assert_eq!(sim.gameplay.script.kingdoms[slot as usize].defeated,slot==2);
    assert!(ok.iter().all(|v|*v));
}
