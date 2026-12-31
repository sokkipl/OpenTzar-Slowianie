from pathlib import Path
import hashlib
def change(path, old, new):
 p=Path(path)
 text=p.read_text(encoding="utf-8")
 assert text.count(old)==1,(str(p),old[:100],text.count(old))
 p.write_text(text.replace(old,new),encoding="utf-8")
src=Path('build-editor/src/src')
p=src/'online.rs'
change(p,'type Start=(u64,usize,u8);','''type Start=(u64,usize,u8);
pub const BUILD42:&str="OT-1728-MULTI-RC1";
pub fn profile42()->u16 {
    let on=|name:&str|std::env::var(name).as_deref()==Ok("1");
    let iron=on("OT_IRON_TEST");
    let gates=std::env::var_os("OT_MAGIC_GATEWAYS").is_some_and(|p|!p.is_empty()&&p!="0");
    (on("OT_PF_MOD") as u16)
    | (((on("OT_PF_MOD")&&on("OT_FORMATIONS")) as u16)<<1)
    | ((gates as u16)<<2) | ((on("OT_NEW_MODES") as u16)<<3)
    | ((on("OT_ARTILLERY") as u16)<<4) | ((iron as u16)<<5)
    | (((iron&&on("OT_SIEGE")) as u16)<<6)
    | (((iron&&std::env::var("OT_FLEET").as_deref()!=Ok("0")) as u16)<<7)
}
''')
change(p,'pub fn enter(size:usize,req:serde_json::Value){\n    let secure=!req.is_null();','''pub fn enter(size:usize,mut req:serde_json::Value){
    let secure=!req.is_null();
    if secure {
        if !req.is_object(){return}
        req["Build"]=serde_json::json!(BUILD42);
        req["Profile"]=serde_json::json!(profile42());
    }''')
change(p,'format!("[\\"OT09\\",{}]\\n",size)','format!("[\\"OT09-1728RC1\\",{},{}]\\n",size,profile42())')
change(p,'serde_json::to_vec(&("resume09",&s.token,s.tick))?','serde_json::to_vec(&("resume09",&s.token,s.tick,BUILD42,profile42()))?')
change(p,'if line==b"[-3]"{return Err("Odmowa logowania, kolejki lub powrotu".into())}','''if line==b"[-42]"{return Err("Niezgodna wersja gry lub profil modów. Użyj tego samego klienta RC.".into())}
    if line==b"[-3]"{return Err("Odmowa logowania, kolejki lub powrotu".into())}''')
change(p,'    m.game_rules.no_fog=false;m.game_rules.explored=false;\n    viewpoint(m,k);sim.memory.clear();sim.fog=Fog::new(side);','''    viewpoint(m,k);sim.memory.clear();sim.fog=Fog::new(side);
    if m.game_rules.explored {sim.fog.explore_all();}''')
change(p,'views.stored=(0..count).map(|_|(Fog::new(g.side),Default::default())).collect();','''views.stored=(0..count).map(|_|{
        let mut fog=Fog::new(g.side);
        if m.game_rules.explored {fog.explore_all();}
        (fog,Default::default())
    }).collect();''')
# Avoid rewriting the deliberately private methods; add a targeted test using a
# minimal mission and object library in existing fixture module.
p=src/'gameplay/formation_drill_tests.rs'
with p.open('a',encoding='utf-8') as f:f.write('''
#[test]
fn online42_preserves_lobby_fog_rules() {
    let (_,lib)=bare();
    let mut m=MissionWorld::default();
    m.kingdoms=vec![
        world::Kingdom{active:true,computer:false,color:1,team:1,civilization:1,..Default::default()},
        world::Kingdom{active:true,computer:true,color:2,team:2,civilization:2,..Default::default()},
    ];
    for (explored,no_fog) in [(false,false),(true,false),(false,true),(true,true)] {
        m.game_rules.explored=explored;m.game_rules.no_fog=no_fog;
        let mut sim=Simulation::new(&m,&lib,32,"grass");
        for seat in 1..=2{
            crate::online::first_view(&mut sim,&mut m,32,seat);
            assert_eq!(m.game_rules.explored,explored);
            assert_eq!(m.game_rules.no_fog,no_fog);
            assert_eq!(sim.fog.explored.iter().all(|v|*v),explored);
            assert_eq!(sim.fog.visible.iter().all(|v|*v),explored&&no_fog);
        }
    }
}
''')
print('Applied RC42 compatible protocol and lobby fog fix')
# In-game UI shares the version/profile barrier with the external launcher.
p=src/'panel11.rs'
change(p,'u.started=Some(std::time::Instant::now());req["Action"]=json!(op);req["Nick"]=json!(u.nick);req["Session"]=json!(u.session);','u.started=Some(std::time::Instant::now());req["Action"]=json!(op);req["Nick"]=json!(u.nick);req["Session"]=json!(u.session);req["Build"]=json!(crate::online::BUILD42);req["Profile"]=json!(crate::online::profile42());')
change(p,' else if data[0]==-3{',' else if data[0]==-42{u.note="Niezgodna wersja gry lub profil modów".into();}\n else if data[0]==-3{')
# Wait for secure server verdict (or accepted pending verification).
p=src/'online.rs'
change(p,'pub fn ended()->bool{','pub fn needs_server_result42()->bool{NET.lock().unwrap().as_ref().is_some_and(|s|s.secure && (!s.roster.is_empty() || s.token=="watch"))}\npub fn ended()->bool{')
change(p,'s.failed=Some("Wynik w trakcie weryfikacji".into());\n        return Ok(false)','s.failed=Some("Wynik w trakcie weryfikacji".into());\n        sim.gameplay.script.end_text="Wynik w trakcie weryfikacji serwera.".into();\n        return Ok(false)')
p=src/'frontend/gameplay.rs'
change(p,'    if world.resource::<MissionUi>().ended\n        || (!retzar::online::ended()', '    if world.resource::<MissionUi>().ended\n        || (retzar::online::needs_server_result42() && !retzar::online::ended())\n        || (!retzar::online::ended()')
change(p,'''        if retzar::online::slot()!=0{
            if std::env::var_os("OT_LAUNCH30").is_some(){std::process::exit(0);}
            retzar::menu::panel11::after_match(&menu.root);
            menu.open(retzar::menu::Screen::Multiplayer);
        }else if won''','''        if retzar::online::slot()!=0{
            // Players browse battle stats before returning; spectators do
            // not receive a defeat screen.
            if retzar::online::watching21(){
                if std::env::var_os("OT_LAUNCH30").is_some(){std::process::exit(0);}
                retzar::menu::panel11::after_match(&menu.root);
                menu.open(retzar::menu::Screen::Multiplayer);
            }
        }else if won''')
p=src/'menu.rs'
change(p, 'c.add(r(self.dialog_at().0+233,self.dialog_at().1+266,210,27),"Statystyki".into(),Action::BattleReport(1),Style::Button("D_ENDGAME/BTN"));', '''c.add(r(self.dialog_at().0+233,self.dialog_at().1+266,210,27),"Statystyki".into(),Action::BattleReport(1),Style::Button("D_ENDGAME/BTN"));
                if crate::online::slot()!=0 {
                    c.add(r(self.dialog_at().0+233,self.dialog_at().1+149,210,27),
                        "Powrót do lobby".into(),Action::Open(Screen::Multiplayer),Style::Button("D_ENDGAME/BTN"));
                    return c.0;
                }''')
p=src/'frontend/menu_ui.rs'
change(p,'    let effect = world.resource_mut::<MenuState>().activate(a)?;', '''    if retzar::online::slot()!=0 && world.resource::<MenuState>().screen==retzar::menu::Screen::End
        && (matches!(a,Action::Open(retzar::menu::Screen::Multiplayer))
            || matches!(a,Action::Back) && world.resource::<MenuState>().report_page==0) {
        if std::env::var_os("OT_LAUNCH30").is_some(){std::process::exit(0);}
        let mut menu=world.resource_mut::<MenuState>();
        retzar::menu::panel11::after_match(&menu.root);
        menu.open(retzar::menu::Screen::Multiplayer);
        return Ok(());
    }
    let effect = world.resource_mut::<MenuState>().activate(a)?;''')
