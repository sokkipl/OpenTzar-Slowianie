
fn magic165_fixture(civ:u8, caster:usize) -> (Catalog,ObjectLibrary,MissionWorld,MapGrid,Simulation) {
    let (mut c,mut lib) = bare();
    c.notmanna="low mana".into();
    c.orders=Ini::parse(&[include_bytes!("../chram/orders.ini").as_slice(),
        b"\n[spell_spawndragon]\nACTION = spell spell_spawndragon\nPLACE = command_spell\nIMG = 154\n"].concat());
    c.menus=Ini::parse(&[include_bytes!("../chram/menu.ini").as_slice(),
        b"\n[a_mage]\nspell_spawndragon = D\n"].concat());
    c.stats.insert(("asia".into(),CLASSES[32].into()),Stats{mana_cost:800,..Default::default()});
    c.trees.insert("asia".into(),Ini::parse(b"[orders]\nspell_spawndragon=te_dragon\n"));
    lib.objects.insert("leszy".into(),Ini::parse(b"[comm]\nmenu=sl_leszy_menu\n"));
    lib.objects.insert("mage".into(),Ini::parse(b"[asia]\nmenu=a_mage\n"));
    lib.objects.insert(CLASSES[32].into(),Ini::parse(b"[general]\nteren=0\n"));
    lib.images=Ini::parse(include_bytes!("../chram/motion.ini"));
    let mut m=turbo_world(32,3);
    m.kingdoms[0].civilization=civ;
    m.rules[0].initial_researches.push("te_dragon".into());
    m.objects[0].civilization=civ;
    m.objects[0].class=caster;
    for (j,o) in m.objects.iter_mut().enumerate(){ o.x=if j==0 {10}else{13};o.y=10; }
    m.objects[2].owner=1;
    let g=MapGrid{name:"test".into(),side:32,cells:vec![144;1024]};
    let mut sim=Simulation::new(&m,&lib,32,"grass");
    sync(&mut sim,&mut m,&lib);
    (c,lib,m,g,sim)
}

#[test]
fn magic165_roots_from_player_order() {
    for civ in [4,1] {
        let (c,lib,mut m,mut g,mut sim)=magic165_fixture(civ,class::LESZY);
        assert!(c.targeted("sl_roots"));
        assert_eq!(object_menu(Some(&sim),&lib,&m.objects[0],0).as_deref(),Some("sl_leszy_menu"));
        assert!(!c.permitted("sl_roots",&m.objects[1],&lib));
        let req=super::tests::request("sl_roots",vec![0],[13,10],Some(1));
        issue(&mut sim,&mut m,&g,&lib,&c,&req).unwrap();
        for _ in 0..60 {
            sim.ticks+=1;
            let order=sim.gameplay.actors[0].intent.clone().unwrap();
            work(&mut sim,&mut m,&mut g,&lib,&c,0,order);
            if sim.gameplay.actors[0].roots_ready>0 {break}
        }
        assert_eq!(sim.gameplay.actors[1].rooted_until,sim.ticks+200);
        assert_eq!(sim.gameplay.actors[2].rooted_until,0);
        assert_eq!(sim.gameplay.actors[0].roots_ready,sim.ticks+900);
        assert!(issue(&mut sim,&mut m,&g,&lib,&c,&req).is_err());
        sim.ticks+=901;
        let miss=super::tests::request("sl_roots",vec![0],[5,10],None);
        assert!(cast(&mut sim,&mut m,&g,&lib,&c,0,"sl_roots",&miss).is_err());
        assert!(sim.gameplay.actors[0].roots_ready<=sim.ticks);
    }
}
#[test]
fn magic165_asia_dragon_waits_and_summons_once() {
    let (c,lib,mut m,mut g,mut sim)=magic165_fixture(3,class::MAGE);
    sim.objects[0].max_mana=100;
    sim.objects[0].mana=25;
    let req=super::tests::request("spell_spawndragon",vec![0],[13,10],Some(1));
    issue(&mut sim,&mut m,&g,&lib,&c,&req).unwrap();
    assert_eq!(sim.objects[0].max_mana,800);
    m.objects[1].health=0;
    for t in 1..=90 {
        sim.ticks=t;
        if t==40 {sim.objects[0].mana=800;}
        if t<40 {assert_eq!(m.objects.len(),3);}
        sim.gameplay.actors[0].cooldown=sim.gameplay.actors[0].cooldown.saturating_sub(1);
        let Some(order)=sim.gameplay.actors[0].intent.clone() else { break };
        work(&mut sim,&mut m,&mut g,&lib,&c,0,order);
    }
    assert_eq!(m.objects.iter().filter(|o|o.class==32).count(),1);
    assert_eq!(sim.objects[0].mana,0);
    assert!(!sim.gameplay.notices.contains(&c.notmanna));
}
