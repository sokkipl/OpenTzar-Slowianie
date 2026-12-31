
#[cfg(all(windows,test))]
#[test]
fn editor_test39_live_windows_controls() {
    let players=(1..=8u8).map(|p|(p,format!("Gracz {p}"))).collect::<Vec<_>>();
    let units=vec![(0u8,1u16,"Łucznik".to_string())];
    let art=vec![String::new(),"portret.bmp".into()];
    let hp=NativeObjectStats{values:[77,333,10,5,8,90,100],defaults:0,level:2,resistance:None};
    let names=Identity{name:"Łowca".into(),subtitle:"Strażnik".into(),portrait:art[1].clone(),portrait_large:String::new()};
    let ai=AiSettings{computer:true,mode:2,script:"War.ais".into()};
    let media=[vec![String::new()],vec![String::new()],vec![String::new()]];
    let mut forms=vec![
        new_form(&[64,128], &["grass".into()],1,0),
        resource_form(&[[11,22,33,44];8]),
        stats_form("Woj",1,2,ObjectStats{hp:77,max_hp:150,attack:30,defense:10,sight:255,mana:0,max_mana:0}),
        native_stats_form("Mag",1,1,hp),
        native_stats_form("Wieża",2,1,NativeObjectStats{resistance:Some(3),..hp}),
        equipment_form(1,Equipment{melee:10,ranged:4,defence:5}),
        identity_form(1,&names,&art,&art),
        scenario_form(ScenarioSettings{no_fog:true,explored:false,population:300}),
        trigger_form(Some(123),&players,true,true,3,true,true,true,true),
        spawn_form(&players,&units,64,None,Some([8,8,16,16])),
        move_form(64,Some([30,31,33,34]),3),
        status_form(&players), diplomacy_form(&players),
        initial_diplomacy_form(1,2,0x47,8),
        matrix_form(&players,&[0;64],0),
        ai_form(2,&ai,&[(String::new(),"Domyślny".into()),("War.ais".into(),"Wojna".into())]),
        story_form(&media),
        campaign_form(&Draft::default(),0).0,
    ];
    forms.extend((0..5).map(|i|technology_form(1,"Słowianie",i)));
    assert_eq!(forms.len(),23);
    for f in forms {
        let title=f.title.clone();
        let count=f.controls.iter().filter(|c|!matches!(c.kind,Kind::Label)).count();
        assert!(count>0);
        assert!(matches!(show(-39,f),Dialog::Cancelled),"Win32: {title}");
        println!("QA39 DIALOG {title} ({count})");
    }
}
