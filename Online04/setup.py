from pathlib import Path
src=Path('build-editor/src/src')
with (src/'simulation.rs').open('a',encoding='utf8') as f:
 f.write('''
#[cfg(test)]
impl AttributeCatalog {
 pub(crate) fn duel_data(&mut self){
  for (name,health,attack) in [("castle",8000,0),("house",400,0),("peon",50,2),("footman",120,15),("leszy",250,15),("maceman",120,15),("heavy_cavalry",100,11),("archer",60,8),("horse_archer",110,9),("knight",140,14),("catapult",120,22),("tribal",120,15),("watcher",60,8),("rider",140,14)] {
    self.0.insert(("comm".into(),name.into()),ClassAttributes{health,attack,sight:9,range:1,..Default::default()});
  }
 }
}
''')
with (src/'gameplay/formation_drill_tests.rs').open('a',encoding='utf8') as f:
 f.write(Path('Online04/duel.rs').read_text(encoding='utf8'))
p=src/'online.rs'
s=p.read_text(encoding='utf8')
orig='let _=gameplay::issue(sim,m,g,lib,c,&r);'
assert s.count(orig)==1
p.write_text(s.replace(orig,'println!("ORDER {} {} {} {:?}",s.tick,owner,r.order,gameplay::issue(sim,m,g,lib,c,&r));'),encoding='utf8')
p=src/'gameplay.rs'
s=p.read_text(encoding="utf8")
start=s.index('fn blow(')
idx=s.index('    let a = &mut sim.gameplay.actors[i];',start)
p.write_text(s[:idx]+'''
    #[cfg(test)]
    if let Some(group)=match m.objects[i].class {
        3|5|149=>Some(0),4|157=>Some(1),8|10|35|152=>Some(2),19=>Some(3),_=>None
    } {
        OT_BLOWS[group].fetch_add(1,std::sync::atomic::Ordering::Relaxed);
    }
'''+s[idx:]+'''
#[cfg(test)]
static OT_BLOWS:[std::sync::atomic::AtomicUsize;4]=[const {std::sync::atomic::AtomicUsize::new(0)};4];
''',encoding='utf8')
with (src/'panel11.rs').open('a',encoding='utf8') as f:
 f.write(Path('Online11/panel_test.rs').read_text(encoding="utf8"))

if Path('Online12/panel_test.rs').exists() and 'fn solo(' in (src/'panel11.rs').read_text(encoding="utf8"):
 with (src/'panel11.rs').open('a',encoding='utf8') as f:
  f.write(Path('Online12/panel_test.rs').read_text(encoding='utf8'))
 p=src/'gameplay/scripting_tests.rs'
 s=p.read_text(encoding='utf8')
 marker='    assert!(st.kingdoms[1].won);\n}'
 assert marker in s
 s=s.replace(marker,'''    assert!(st.kingdoms[1].won);
    let at=st.over.unwrap().1;
    let run=crate::menu::panel11::result12(&sim,&m,&Default::default(),"Test","test",true,at);
    assert_eq!(run["Kind"],0);assert_eq!(run["Cheats"],false);
    assert_eq!(run["Loaded"],false);assert!(run["Ticks"].as_u64().unwrap()>0);
    sim.gameplay.solo_load=true;m.cheater=true;
    let v=crate::menu::panel11::result12(&sim,&m,&Default::default(),"Test","test",false,at);
    assert_eq!(v["Kind"],1);assert_eq!(v["Cheats"],true);assert_eq!(v["Loaded"],true);
}''',1)
 p.write_text(s,encoding='utf8')
