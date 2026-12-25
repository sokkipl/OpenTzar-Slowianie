"""Inject test data in an ephemeral build only, after building the unmodified adapter."""
from pathlib import Path
import sys
root=Path(sys.argv[1])/'src'
helpers=(root/'gameplay/formation_drill_tests.rs').read_text(encoding="utf-8")
bare=helpers[helpers.index('fn bare()'):helpers.index('#[test]')]
with (root/'gameplay.rs').open('a',encoding='utf-8') as fp:
    fp.write('\nmod online_ci {\nuse super::*;\n'+bare+r'''
pub fn fixture(count: usize) -> (Catalog,ObjectLibrary,MissionWorld,MapGrid,Simulation) {
    let (mut c,mut lib) = bare();
    c.menus=Ini::parse(b"[online]\nattack=A\nmove=M\nstop=S\n");
    lib.objects.insert("footman".into(),Ini::parse(b"[comm]\nmenu=online\n[general]\nteren=0\n"));
    let mut m=MissionWorld::default();
    m.game_rules.explored=true;
    m.game_rules.no_fog=true;
    m.diplomacy=vec![0x10;64];
    for i in 0..count {
        let team=1+(i/(count/2)) as u8;
        m.kingdoms.push(world::Kingdom{active:true,computer:i!=0,team,
            color:i as u8+1,civilization:1,..Default::default()});
        for j in 0..count {
            if i!=j && i/(count/2)==j/(count/2) { m.diplomacy[i*8+j]=0x41; }
        }
        m.objects.push(MapObject{id:(i+1) as u16,owner:(i+1) as u8,civilization:1,
           class:class::FOOTMAN,health:100,max_health:100,data:vec![0;128],
           x:if team==1 {16} else {110}, y:18+24*(i%(count/2)) as u16,
           flags:0,variant:0,mole:0,control:[0;8],sight:[0;8],
           name:String::new(),subtitle:String::new(),portrait:String::new(),
           portrait_large:String::new(),custom_image:String::new()});
    }
    let grid=MapGrid{name:"online_ci".into(),side:128,cells:vec![144;128*128]};
    let mut sim=Simulation::new(&m,&lib,128,"grass");
    sync(&mut sim,&mut m,&lib);
    for o in &mut sim.objects {o.attack=8;}
    (c,lib,m,grid,sim)
}
}
pub use online_ci::fixture as online_ci_fixture;
''')
p=root/'bin/ot-online-test.rs'
s=p.read_text(encoding='utf-8')
a=s.index('    let source = std::env::var_os("OT_ASSETS")')
b=s.index('    let _ = gameplay::ai::command',a)
s=s[:a]+'''    let team = |slot: u8| 1 + u8::from(slot > (count / 2) as u8);
    let (c,lib,mut m,mut grid,mut sim)=gameplay::online_ci_fixture(count);
'''+s[b:]
p.write_text(s,encoding='utf-8')
