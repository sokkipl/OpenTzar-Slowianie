// Saved with the simulation so that loading a TEST13 save preserves the prefix.
use crate::{simulation::Simulation,world::MissionWorld};
pub const LIMIT:usize=1_000_000;
pub fn record(sim:&mut Simulation,action:String){
 if !sim.gameplay.recording13||sim.gameplay.script.over.is_some(){return}
 let t=sim.ticks;
 let r=&mut sim.gameplay;
 r.bytes13=r.bytes13.saturating_add(action.len()+24);
 if r.bytes13>LIMIT||r.events13.len()>=16000{
  r.recording13=false;r.events13.clear();
 }else{r.events13.push((t,action));}
}
pub fn state(sim:&Simulation,m:&MissionWorld)->String{
 let mut h=blake3::Hasher::new();
 h.update(&sim.ticks.to_le_bytes());
 for o in &m.objects{
  h.update(&[o.owner]);
  for v in [o.id,o.x,o.y,o.health,o.class as u16]{h.update(&v.to_le_bytes());}
 }
 for k in &m.kingdoms{for r in k.resources{h.update(&r.to_le_bytes());}}
 for d in &m.diplomacy{h.update(&d.to_le_bytes());}
 h.update(&serde_json::to_vec(&sim.gameplay.score).unwrap_or_default());
 h.finalize().to_hex().to_string()
}
pub fn seal(sim:&mut Simulation,m:&MissionWorld){
 if sim.gameplay.recording13&&sim.gameplay.end13.is_none()&&sim.gameplay.script.over.is_some(){
  let score=sim.gameplay.score.get(&m.player()).copied().unwrap_or(0);
  sim.gameplay.end13=Some((state(sim,m),score.saturating_add(50)/100));
 }
}

// Never record free chat or commands disabling computer opponents.
pub fn allowed_ai(line:&str,m:&MissionWorld)->bool{
 if !crate::gameplay::ai::chat_command(line)||line.len()>32{return false}
 let tail=line[3..].trim_start_matches(' ');
 let (k,cmd)=match tail.as_bytes().first(){
  Some(&d @ b'1'..=b'8')=>(d-b'0',tail[1..].trim_start_matches(' ')),
  _=>(m.player(),tail)
 };
 let ally=m.diplomacy.get((k as usize-1)*8+(m.player() as usize-1)).is_some_and(|v|v&0x70==0x40);
 matches!(cmd.to_ascii_lowercase().as_str(),"talk on"|"talk off") ||
 (k!=m.player()&&ally&&matches!(cmd.to_ascii_lowercase().as_str(),"eco"|"war"|"full"))
}
pub fn allowed_dip(d:&[u32],m:&MissionWorld,sim:&Simulation)->bool{
 if sim.gameplay.script.no_diplomacy||d.len()!=64||m.diplomacy.len()!=64{return false}
 let row=m.player() as usize-1;
 d.iter().zip(&m.diplomacy).enumerate().all(|(i,(&a,&b))|{
   a==b || (i/8==row && (a^b)&!0x7f==0 && (a&0x70==b&0x70||matches!(a&0x70,0x10|0x20|0x40)) && (i%8!=row||(a^b)&!8==0))
 })
}
