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
