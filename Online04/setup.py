from pathlib import Path
src=Path('build-editor/src/src')
with (src/'simulation.rs').open('a',encoding='utf8') as f:
 f.write('''
#[cfg(test)]
impl AttributeCatalog {
 pub(crate) fn duel_data(&mut self){
  for (name,health,attack) in [("castle",8000,0),("house",400,0),("peon",50,2),("footman",120,15),("leszy",250,15)] {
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
with (src/'gameplay.rs').open('a',encoding='utf8') as f:
 f.write('\n#[cfg(test)] pub(crate) use scripting::merge_relation as test_merge;\n')
p.write_text(s.replace(orig,'''if r.order=="test_relation" {
    let j=(owner as usize-1)*8+r.option as usize-1;
    let old=m.diplomacy[j]&0x70;
    gameplay::test_merge(m,owner,r.option,r.amount|old);
    println!("PACT tick={} {}->{} before={} after={}",s.tick,owner,r.option,old,m.diplomacy[j]&0x70);
    if s.tick==3600 && owner==1 && r.option==3 {assert_eq!(m.diplomacy[j]&0x70,0x10);}
    continue;
}
println!("ORDER {} {} {} {:?}",s.tick,owner,r.order,gameplay::issue(sim,m,g,lib,c,&r));'''),encoding='utf8')
