from pathlib import Path
import sys,hashlib
base=Path(__file__).parent
def change(a,b):
 global s
 assert s.count(a)==1,(a,s.count(a))
 s=s.replace(a,b)
if sys.argv[1]=='launcher':
 p=Path('wrota/Launcher.cs')
 s=p.read_text(encoding='utf-8-sig').replace('0.23','0.24')
 change('LauncherVersion="0.22"','LauncherVersion="0.23"')
 change(' const string ModesId=', ' const string CannonId="improved-artillery", CannonCapability="opentzar-artillery-v1.txt";\n const string ModesId=')
 change('i walka o wrota.")','i walka o wrota."),\n  new ModEntry(CannonId,"Ulepszona Baszta Artyleryjska","Zasięg 11 pól, strzał co 2,7 s, lepsze celowanie i ogień na 4 s.")')
 change('bool modes=false){','bool modes=false,bool cannon=false){\n  p.EnvironmentVariables["OT_ARTILLERY"]=(cannon&&HasCapability(m,CannonCapability))?"1":"0";')
 s=s.replace('ModOn(GateId),ModOn(ModesId))','ModOn(GateId),ModOn(ModesId),ModOn(CannonId))')
 change('bool supported=mod.Id==ModesId?', 'bool supported=mod.Id==CannonId?HasCapability(local,CannonCapability):mod.Id==ModesId?')
 change('modPage>0&&!HasCapability(local,ModesCapability)','modPage>0&&(!HasCapability(local,ModesCapability)||!HasCapability(local,CannonCapability))')
 change('ModCatalog.Length!=4','ModCatalog.Length!=5||ModCatalog[4].Id!=CannonId')
 change("{ModesCapability,new string('d',64)}","{ModesCapability,new string('d',64)},{CannonCapability,new string('e',64)}")
 change('foreach(bool modes in new[]{false,true}){','''foreach(bool cannon in new[]{false,true}){
   SetGameModEnvironment(p,supported,false,false,false,false,cannon);
   if(p.EnvironmentVariables["OT_ARTILLERY"]!=(cannon?"1":"0"))throw new IOException("Artillery switch");
   SetGameModEnvironment(p,pfOnly,true,false,false,false,cannon);
   if(p.EnvironmentVariables["OT_ARTILLERY"]!="0")throw new IOException("Legacy artillery");
  }
  foreach(bool modes in new[]{false,true}){''')
 change('click("Nowe tryby – włącz");render();','''click("Ulepszona Baszta Artyleryjska – włącz");render();
    if(!ReadModStates(form.modStateWritePath)[CannonId]||form.PfOn())throw new IOException("Artillery ON");
    click("Ulepszona Baszta Artyleryjska – wyłącz");render();
    if(ReadModStates(form.modStateWritePath)[CannonId])throw new IOException("Artillery OFF");
    click("Nowe tryby – włącz");render();''')
 p.write_text(s,encoding='utf8')
 sys.exit()
root=Path(sys.argv[1])/'src'
p=root/'gameplay.rs'
s=p.read_text(encoding='utf8')
assert hashlib.sha256(s.encode()).hexdigest()=='d76033ee22f944f52a830b66a7894e3b5c93713376575a78663ac7fecef87002'
change('mod wrota_ext;', 'mod wrota_ext;\nmod artillery;')
change('pub struct Actor {','pub struct Actor {\n    pub artillery_until: u64,')
change('pub struct Runtime {','pub struct Runtime {\n    pub artillery_fires: Vec<([u16;2],u8,usize,u64)>,')
change('attacker: caster,','attacker: caster, artillery_owner: None,')
change('pub struct Projectile {','pub struct Projectile {\n    #[serde(default)]\n    pub artillery_owner: Option<u8>,')
change('        if o.civilization == world::SLAVS && matches!(name, "tower_stone"','        if name=="tower_stone2" && artillery::active(o) { s.range=11; }\n        if o.civilization == world::SLAVS && matches!(name, "tower_stone"')
change('Some(if class >= 42 && !great_tower','Some(if artillery::active(&m.objects[i]) { 2700 } else if class >= 42 && !great_tower')
change('let (start, end) = shot_points(lib, m, i, j, sim.gameplay.actors[i].direction);','''let (start, end) = shot_points(lib, m, i, j, sim.gameplay.actors[i].direction);
            let improved=artillery::active(&m.objects[i]);
            let speed=if improved {artillery::SPEED} else {speed};
            let delta=if improved {artillery::predict(sim,m,g,j,start,end)} else {[0,0]};
            let cell=[(cell[0] as i32+delta[0]) as u16,(cell[1] as i32+delta[1]) as u16];
            let end=[end[0]+delta[0]*32,end[1]+delta[1]*32];''')
change('splash: amount >> 1,\n                    category,','''splash: (amount >> 1) + if improved {2} else {0},
                    artillery_owner: improved.then_some(m.objects[i].owner),
                    category,''')
change('impact(sim, g, at, p.cell, blast, true);','''impact(sim, g, at, p.cell, blast, true);
                if let Some(owner)=p.artillery_owner && artillery::enabled() && !water_cell(g,p.cell) {
                    sim.gameplay.artillery_fires.push((p.cell,owner,p.attacker,sim.ticks+4000/TICK_MS));
                }''')
change('    land_projectiles(sim, m, g, lib, c);','    land_projectiles(sim, m, g, lib, c);\n    artillery::burn(sim,m,g,lib,c);')
p.write_text(s,encoding='utf8')
(root/'gameplay/artillery.rs').write_bytes((base/'artillery.rs').read_bytes())
p=root/'frontend/effects.rs'
s=p.read_text(encoding='utf8')
change('let fires: Vec<','let mut fires: Vec<')
change('        world.resource_scope(|world, game: Mut<Game>| {\n            world.resource_scope(|world, mut effects: Mut<Effects>| {\n                if effects.generation != generation {','''        for &(cell,_,_,until) in &sim.gameplay.artillery_fires {
            if until>sim.ticks {fires.push(("fire_small",[cell[0] as i32*32+16,cell[1] as i32*32+16]));}
        }
        world.resource_scope(|world, game: Mut<Game>| {
            world.resource_scope(|world, mut effects: Mut<Effects>| {
                if effects.generation != generation {''')
p.write_text(s,encoding='utf8')

p=root/'gameplay/combat_tests.rs'
s=p.read_text(encoding="utf8")
change('assert_eq!((p.amount, p.splash), (base + 10, (base + 10) / 2));','assert_eq!((p.amount, p.splash), (base + 10, (base + 10) / 2 + if artillery::enabled() {2} else {0}));')
p.write_text(s,encoding="utf8")
