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
p.write_text(s.replace(orig,'println!("ORDER {} {} {} {:?}",s.tick,owner,r.order,gameplay::issue(sim,m,g,lib,c,&r));'),encoding='utf8')
