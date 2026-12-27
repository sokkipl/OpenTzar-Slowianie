use retzar::{assets::GameAssets,gameplay::Catalog,menu::Selection,world::{GameRules,GameSetup,ObjectLibrary},scenario::ScenarioCatalog,replay13::{Run,Proof},game,Result};
use std::{io::Read,path::Path,sync::Arc,collections::BTreeMap};
#[derive(serde::Deserialize)]
#[serde(rename_all="PascalCase")]
struct Input {run:Run,proof:Proof}
fn verify(root:&Path)->Result<String>{
 let mut data=Vec::new();
 std::io::stdin().take(2_010_000).read_to_end(&mut data)?;
 let mut input:Input=serde_json::from_slice(&data)?;
 let chain=std::mem::take(&mut input.proof.previous);
 if chain.len()>24{return Err("chain".into())}
 let mut carry=None;
 for v in chain{
    let prev:Input=serde_json::from_value(v)?;
    if prev.run.kind!=0||!prev.proof.previous.is_empty(){return Err("chain".into())}
    let (_,next)=stage(root,prev,carry)?;
    carry=Some(next.ok_or("next mission")?);
 }
 Ok(stage(root,input,carry)?.0)
}
type Carry14=(usize,usize,Vec<retzar::gameplay::Hero>,BTreeMap<String,i32>);
fn stage(root:&Path,Input{run:r,proof:p}:Input,carry:Option<Carry14>)->Result<(String,Option<Carry14>)>{
 if r.kind>1||r.version!=13||r.difficulty>2||r.cheats{return Err("header".into())}
 let maps=ScenarioCatalog::load(root)?;
 let matching=|id:&str|blake3::hash(id.as_bytes()).to_hex().as_str()==r.map;
 let (campaign,index,sc)=if r.kind==0{
  maps.campaigns.iter().enumerate().find_map(|(i,c)|c.missions.iter().enumerate()
   .find(|(_,s)|matching(&s.id)).map(|(j,s)|(Some(i),j,s))).ok_or("campaign")?
 }else{maps.missions.iter().enumerate().find(|(_,s)|matching(&s.id)).map(|(j,s)|(None,j,s)).ok_or("map")?};
 let selection=Selection::Scenario{campaign,mission:index};
 let assets=GameAssets::open(root)?;
 let mut rules=GameRules::from_header(&sc.container()?.get(&sc.header)?);
 rules.difficulty=r.difficulty;
 let mut setup=GameSetup{options:Some(rules),..Default::default()};
 if campaign.is_none(){
  let original=game::open(&assets,&selection,Some(sc.clone()),None)?;
  setup.human=Some(original.mission.player() as usize-1);
 }
 let game::Opened{mut grid,mut mission,biome,container,title,..}=game::open(&assets,&selection,Some(sc.clone()),Some(&setup))?;
 let src=container.ok_or("source")?;
 let mut entries=BTreeMap::new();
 for e in &src.entries{entries.insert(e.name.clone(),Arc::new(src.read(e.inode)?));}
 let lib=ObjectLibrary::load(&assets,&biome)?;
 let climate=retzar::terrain::Climate::load(&assets,&biome)?;
 game::start_with_assets(&assets,&mut mission,&grid,&lib,&biome,&selection,Some(&setup),climate)?;
 let mut sim=mission.simulation.take().ok_or("simulation")?;
 if let Some((cid,mid,heroes,kept))=carry{
    if campaign!=Some(cid)||index!=mid{return Err("unrelated campaign mission".into())}
    retzar::gameplay::restore_heroes(&mut sim,&mut mission,&lib,&heroes);
    sim.gameplay.script.variables.kept=kept;
 }
 let canonical=retzar::menu::panel11::result12(&sim,&mission,&entries,&title,&sc.id,campaign.is_some(),0);
 if canonical["Digest"].as_str()!=Some(r.digest.as_str()){return Err("digest".into())}
 let c=Catalog::load(&assets)?;
 retzar::replay13::replay(&mut sim,&mut mission,&mut grid,&lib,&c,&r,&p)?;
 let next=campaign.and_then(|cid|{
    let path=sim.gameplay.script.next_map.as_ref()?;
    let mid=retzar::scenario::find_mission(&maps.campaigns[cid].missions,path)?;
    Some((cid,mid,retzar::gameplay::heroes(&sim,&mission),sim.gameplay.script.variables.kept.clone()))
 });
 Ok((canonical["Title"].as_str().ok_or("title")?.to_owned(),next))
}
fn main(){
 let Some(root)=std::env::args_os().nth(1)else{std::process::exit(2)};
 let test=if std::env::args_os().nth(2).is_some(){referee}else{verify};
 match test(Path::new(&root)){
  Ok(title)=>println!("{}",serde_json::json!({"Verified":true,"Title":title})),
  Err(e)=>{eprintln!("Unverified: {e}");std::process::exit(1)}
 }
}

use retzar::online;
#[derive(serde::Deserialize)]
#[serde(rename_all="PascalCase")]
struct Match14{#[serde(default)] stream:bool,seed:u64,roster:Vec<(String,u8)>,ticks:u64,winner:usize,hash:String,side:usize}
fn referee(root:&Path)->Result<String>{
 use std::io::BufRead;
 let mut lines=std::io::stdin().lock().lines();
 let mut h:Match14=serde_json::from_str(&lines.next().ok_or("header")??)?;
 let n=h.roster.len();
 if !matches!(n,2|4|6|8)||!matches!(h.side,128|192|256)||h.stream!=(h.ticks==0)||h.ticks>504000{return Err("limits".into())}
 let selection=Selection::Random{side:h.side,seed:h.seed};
 let setup=online::roster_setup(n,&h.roster);
 let a=GameAssets::open(root)?;
 let game::Opened{mut grid,mut mission,biome,..}=game::open(&a,&selection,None,Some(&setup))?;
 let lib=ObjectLibrary::load(&a,&biome)?;
 let c=Catalog::load(&a)?;
 let climate=retzar::terrain::Climate::load(&a,&biome)?;
 game::start_with_assets(&a,&mut mission,&grid,&lib,&biome,&selection,Some(&setup),climate)?;
 let mut sim=mission.simulation.take().ok_or("simulation")?;
 let mut views=online::Views::default();
 let mut t=0;
 while h.ticks==0||t<h.ticks{
  let line=lines.next().ok_or("truncated")??;
  if let Some((winner,hash))=ranked_line22(&line,t,&mut h.ticks)?{
    h.winner=winner;h.hash=hash;continue
  }
  let (tick,batch,status):online::Frame14=serde_json::from_str(&line)?;
  if t!=tick||status.len()!=n||sim.gameplay.script.over.is_some(){return Err("timeline".into())}
  online::advance14(&mut views,&mut sim,&mut mission,&mut grid,&lib,&c,t,1,batch,&status);
  sim.sounds.clear();sim.flashes.clear();sim.bolts.clear();sim.gameplay.notices.clear();sim.gameplay.script.outbox.0.clear();
  t+=1;
 }
 if lines.next().is_some(){return Err("extra data".into())}
 let lost=|team:usize| (1..=n).filter(|i|(i-1)/(n/2)==team).all(|i|sim.gameplay.script.kingdoms[i].defeated);
 if sim.gameplay.script.over.is_none()||lost(0)==lost(1)||h.winner!=if lost(0){2}else{1}||
 blake3::hash(&online::final14(&sim,&mission)?).to_hex().as_str()!=h.hash{return Err("verdict".into())}
 Ok("ranked".to_owned())
}

// TEST22 ranked transcript reader. A streaming header has no result yet.
// Exactly one final marker must precede the remaining 1..40 frames.
fn ranked_line22(line:&str,t:u64,limit:&mut u64)->std::result::Result<Option<(usize,String)>, &'static str>{
 if t>=504000{return Err("frame limit")}
 if line.starts_with('{'){
    if *limit!=0{return Err("duplicate result")}
    let v:serde_json::Value=serde_json::from_str(line).map_err(|_|"result")?;
    let end=v["Ticks"].as_u64().ok_or("end")?;
    let winner=v["Winner"].as_u64().ok_or("winner")?;
    let hash=v["Hash"].as_str().ok_or("hash")?;
    if end<=t||end>t+40||end>504000||!matches!(winner,1|2)||hash.len()!=64{return Err("result limits")}
    *limit=end;
    return Ok(Some((winner as usize,hash.to_owned())))
 }
 if !line.starts_with('[')||(*limit!=0 && t>=*limit){return Err("unexpected frame")}
 Ok(None)
}
