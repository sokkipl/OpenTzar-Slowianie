use retzar::{online,game,gameplay::{Catalog,Request},world::ObjectLibrary,assets::GameAssets,menu::Selection,terrain::Climate};
fn main()->retzar::Result<()>{
 let size=std::env::args().nth(1).unwrap().parse::<usize>()?;
 online::join(size);
 let (seed,count,slot)=loop{if let Some(start)=online::poll()?{break start}std::thread::sleep(std::time::Duration::from_millis(5));};
 let assets=GameAssets::open(std::path::Path::new(&std::env::var("TZAR_DATA_ROOT")?))?;
 let selection=Selection::Random{side:128,seed};
 let setup=online::setup(count);
 let mut map=game::open(&assets,&selection,None,Some(&setup))?;
 let lib=ObjectLibrary::load(&assets,&map.biome)?;
 let c=Catalog::load(&assets)?;
 let m=&mut map.mission;
 game::start_with_assets(&assets,m,&map.grid,&lib,&map.biome,&selection,Some(&setup),Climate::load(&assets,&map.biome)?)?;
 let mut sim=m.simulation.take().unwrap();
 m.game_rules.no_fog=true;sim.fog.explore_all();
 online::viewpoint(m,slot);
 let own:Vec<usize>=m.objects.iter().enumerate().filter(|(_,o)|o.owner==slot&&retzar::selection::unit(o)).map(|(i,_)|i).collect();
 assert!(!own.is_empty());
 let origin=m.objects.clone();
 let mut step=0;
 let mut input=Request::command("move",own);
 input.cell=Some([64,64]);
 let mut pending=vec![input];
 while step<100 {
    if online::frame(&mut sim,m,&mut map.grid,&lib,&c,std::mem::take(&mut pending))? {step+=1;}
    std::thread::sleep(std::time::Duration::from_millis(2));
 }
 let moved=(1..=count as u8).filter(|&p|m.objects.iter().zip(&origin).any(|(a,b)|a.owner==p&&(a.x,a.y)!=(b.x,b.y))).count();
 println!("seed={seed} slot={slot} ticks={} moved={moved}/{count}",sim.ticks);
 assert_eq!(moved,count);
 Ok(())
}
