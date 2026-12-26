
#[test]
fn test13_native_wmp(){
 use crate::world::editor_catalog::{workspace::{Workspace,Edit},newmap,triggers::{Trigger,TriggerWhen,TriggerAction}};
 use crate::{replay13::{Run,Proof,replay},game,menu::Selection,scenario::ScenarioCatalog};
 use std::{time::Duration,path::Path,sync::Arc};
 let mut w=Workspace::open(newmap::create(64,"grass").unwrap()).unwrap();
 let root=std::env::var_os("OT13_TEST_SOURCE");
 let campaign=std::env::var_os("OT13_TEST_CAMPAIGN").is_some();
 let seconds=if campaign{60}else{5};
 let assets=root.as_ref().map(|path|GameAssets::open(Path::new(path)).unwrap());
 let (c,lib)=if let Some(a)=&assets{(Catalog::load(a).unwrap(),ObjectLibrary::load(a,"grass").unwrap())}else{bare()};
 if assets.is_some(){
  for (owner,cell) in [(1,[10,10]),(2,[50,50])]{
   let change=w.propose(Edit::Place{owner,nation:1,class_id:class::PEON,cell,orientation:0},&lib).unwrap();
   w.commit(change.state);
  }
 }
 let state=w.propose_trigger(&Trigger{when:TriggerWhen::After(seconds),action:TriggerAction::Win(1)}).unwrap();
 w.commit(state);
 let mut m=w.mission();let mut g=w.state.grid.clone();
 let mut entries=BTreeMap::new();let mut id="test13".to_owned();let mut title="WMP".to_owned();
 let mut sim=if let (Some(a),Some(dir))=(&assets,&root){
  let dir=Path::new(dir);let path=dir.join("Maps/TEST13.wmp");assert!(!path.exists());
  w.save_as(&path).unwrap();
  if campaign{
   let files=BTreeMap::from([("test13.wmp".to_owned(),std::fs::read(&path).unwrap()),("maps.ini".to_owned(),b"[MAPS]\r\ntest13=yes\r\n".to_vec())]);
   let bytes=world::editor_catalog::hpfs::create_maps(&files).unwrap();
   std::fs::create_dir_all(dir.join("Campaign")).unwrap();
   std::fs::write(dir.join("Campaign/TEST13.wcm"),bytes).unwrap();
  }
  let maps=ScenarioCatalog::load(dir).unwrap();
  let sc=if campaign{maps.campaigns.into_iter().flat_map(|x|x.missions).find(|s|s.file.ends_with("TEST13.wcm")).unwrap()}
         else{maps.missions.into_iter().find(|x|x.file==path).unwrap()};
  id=sc.id.clone();title=sc.title.clone();
  let sel=Selection::Scenario{campaign:campaign.then_some(0),mission:0};
  let setup=world::GameSetup{human:(!campaign).then_some(0),options:Some(world::GameRules::from_header(&sc.container().unwrap().get(&sc.header).unwrap())),..Default::default()};
  let opened=game::open(a,&sel,Some(sc),Some(&setup)).unwrap();
  let container=opened.container.unwrap();
  for e in &container.entries{entries.insert(e.name.clone(),Arc::new(container.read(e.inode).unwrap()));}
  m=opened.mission;g=opened.grid;
  game::start_with_assets(a,&mut m,&g,&lib,"grass",&sel,Some(&setup),crate::terrain::Climate::load(a,"grass").unwrap()).unwrap();
  m.simulation.take().unwrap()
 }else{
  m.apply_local_ai_rule();
  Simulation::new(&m,&lib,64,"grass")
 };
 let base=(sim.clone(),m.clone(),g.clone());
 sim.gameplay.recording13=true;
 for tick in 0..1500{
  if campaign&&tick==100{
   let data=serde_json::to_vec(&sim.gameplay).unwrap();
   sim.gameplay=serde_json::from_slice(&data).unwrap();
   sim.gameplay.solo_load=true;
  }
  if tick==5{
   let q=if assets.is_some(){Request{order:"move".into(),selected:vec![0],cell:Some([14,14]),..Default::default()}}
   else{Request{order:"tribute".into(),amount:25,resource:1,target:Some(2),..Default::default()}};
   issue(&mut sim,&mut m,&g,&lib,&c,&q).unwrap();
   crate::record13::record(&mut sim,serde_json::to_string(&q).unwrap());
  }
  advance(&mut sim,&mut m,&mut g,&lib,&c,Duration::from_millis(50),10,true);
  if sim.gameplay.script.over.is_some(){break}
 }
 let (won,at)=sim.gameplay.script.over.unwrap();assert!(won);
 let mut run=crate::menu::panel11::result12(&sim,&m,&entries,&title,&id,campaign,at);
 let proof=run.as_object_mut().unwrap().remove("Proof").unwrap();
 let r:Run=serde_json::from_value(run.clone()).unwrap();
 let p:Proof=serde_json::from_value(proof.clone()).unwrap();
 assert_eq!(p.events.len(),1);
 let check=|r:&Run,p:&Proof|{
  let (mut sim,mut m,mut g)=base.clone();
  replay(&mut sim,&mut m,&mut g,&lib,&c,r,p)
 };
 check(&r,&p).unwrap();
 let mut bad=r.clone();bad.ticks+=1;assert!(check(&bad,&p).is_err());
 bad=r.clone();bad.ticks-=1;assert!(check(&bad,&p).is_err());
 bad=r.clone();bad.score+=1;assert!(check(&bad,&p).is_err());
 bad=r.clone();bad.difficulty=(bad.difficulty+1)%3;assert!(check(&bad,&p).is_err());
 bad=r.clone();bad.cheats=true;assert!(check(&bad,&p).is_err());
 let mut q=p.clone();q.events.clear();assert!(check(&r,&q).is_err());
 q=p.clone();q.events[0].0=r.ticks+1;assert!(check(&r,&q).is_err());
 q=p.clone();q.events[0].1="close".into();assert!(check(&r,&q).is_err());
 q=p.clone();q.state="0".repeat(64);assert!(check(&r,&q).is_err());
 if let Some(dir)=root{
  std::fs::write(Path::new(&dir).join("test13.json"),serde_json::to_vec(&serde_json::json!({"Run":run,"Proof":proof})).unwrap()).unwrap();
 }
 println!("TEST13 WMP campaign={campaign} simulated victory at {} ticks, valid replay and nine negative cases OK",r.ticks);
}

#[test]
fn test14_solo_policy(){
 let mut m=MissionWorld::default();
 m.kingdoms=vec![world::Kingdom{active:true,computer:false,..Default::default()},world::Kingdom{active:true,computer:true,..Default::default()}];
 m.diplomacy=vec![0x10;64];
 let (_,lib)=bare();
 let sim=Simulation::new(&m,&lib,64,"grass");
 assert!(!crate::record13::allowed_ai("AI 2 off",&m));
 assert!(!crate::record13::allowed_ai("AI 2 eco",&m));
 m.diplomacy[8]=0x40;
 assert!(crate::record13::allowed_ai("AI 2 eco",&m));
 let mut d=m.diplomacy.clone();d[1]=0x41;
 assert!(crate::record13::allowed_dip(&d,&m,&sim));
 d[8]=0x10;
 assert!(!crate::record13::allowed_dip(&d,&m,&sim));
 println!("TEST14 AI and diplomacy permissions OK");
}
