// Called in a separate worker. All world data and rules come from the operator.
use crate::{gameplay::{self,Request,Catalog},simulation::Simulation,world::{MissionWorld,ObjectLibrary},map::MapGrid,Result};
use serde::Deserialize;
use std::time::Duration;
#[derive(Deserialize,Clone)]
#[serde(rename_all="PascalCase",deny_unknown_fields)]
pub struct Proof{#[serde(default)]pub previous:Vec<serde_json::Value>,pub state:String,pub events:Vec<(u64,String)>}
#[derive(Deserialize,Clone)]
#[serde(rename_all="PascalCase")]
pub struct Run{pub map:String,pub digest:String,pub version:u32,pub difficulty:usize,pub kind:u8,pub ticks:u64,pub score:u64,pub cheats:bool}
pub fn replay(sim:&mut Simulation,m:&mut MissionWorld,g:&mut MapGrid,lib:&ObjectLibrary,c:&Catalog,r:&Run,p:&Proof)->Result<()>{
 if sim.ticks!=0||r.version!=13||r.ticks==0||r.ticks>432000||r.difficulty>2||r.difficulty!=m.game_rules.difficulty||
  r.cheats||m.cheater||p.state.len()!=64||p.events.len()>16000{return Err("limits".into())}
 let mut next=p.events.iter().peekable();
 while sim.ticks<r.ticks{
  if sim.gameplay.script.over.is_some(){return Err("late".into())}
  while let Some((_,data))=next.next_if(|(at,_)|*at==sim.ticks){
   if let Some(v)=data.strip_prefix("dip:"){
    let d:Vec<u32>=serde_json::from_str(v)?;
    if !crate::record13::allowed_dip(&d,m,sim){return Err("diplomacy".into())}
    m.diplomacy=d;
   }else if let Some(line)=data.strip_prefix("ai:"){
    if !crate::record13::allowed_ai(line,m){return Err("AI".into())}
    gameplay::ai::chat(sim,m,line);
   }else if data=="close"{
    if !sim.gameplay.script.modal||sim.gameplay.script.conversation.is_some(){return Err("dialog".into())}
    gameplay::close_window(sim,m);
   }else if let Some(value)=data.strip_prefix("answer:"){
    if !sim.gameplay.script.modal||sim.gameplay.script.conversation.is_none(){return Err("answer".into())}
    let choice=value.parse::<usize>()?;
    if choice>255{return Err("choice".into())}
    gameplay::answer(sim,m,g,lib,c,choice);
   }else{
    if data.len()>64000||sim.gameplay.script.modal{return Err("command".into())}
    let q:Request=serde_json::from_str(data)?;
    if serde_json::to_string(&q)?!=*data||q.order.is_empty()||q.order.len()>100||
     q.order=="cheat"||q.cheat.is_some()||q.selected.len()>2048||q.targets.len()>2048||q.waypoints.len()>2048||
     q.selected.iter().chain(&q.targets).any(|&i|i>=m.objects.len())||
     q.cell.iter().chain(&q.waypoints).any(|pos|pos.iter().any(|&v|v as usize>=g.side))||
     q.resource>3||q.resource2>3||q.amount>0x1fff_ffff{return Err("illegal".into())}
    gameplay::issue(sim,m,g,lib,c,&q).map_err(|_|"refused")?;
   }
  }
  if sim.gameplay.script.modal{return Err("missing answer".into())}
  let before=sim.ticks;
  gameplay::advance(sim,m,g,lib,c,Duration::from_millis(gameplay::TICK_MS),10,true);
  sim.sounds.clear();
  sim.gameplay.notices.clear();
  sim.gameplay.script.outbox.0.clear();
  if sim.ticks!=before+1||m.cheater{return Err("clock".into())}
 }
 let points=sim.gameplay.score.get(&m.player()).copied().unwrap_or(0).saturating_add(50)/100;
 if next.next().is_some()||sim.gameplay.script.over!=Some((true,r.ticks*gameplay::TICK_MS))||
  points!=r.score||crate::record13::state(sim,m)!=p.state{return Err("result".into())}
 Ok(())
}
