#[cfg(test)]
mod tests{
 use super::*;
 fn wait(){
  for _ in 0..500{
   if refresh(){return}
   std::thread::sleep(std::time::Duration::from_millis(50));
  }
  panic!("timeout")
 }
 #[test]
 fn panel11_flow(){
  clear();
  action(21);key("Test0");key("\t");key("test0@example.test");key("\t");key("123456789012345");
  let mut c=Controls::default();controls(&mut c,0,0);
  assert!(c.0.iter().any(|w|w.label.contains("***************")));
  assert!(!c.0.iter().any(|w|w.label.contains("123456789012345")));
  assert!(back());action(22);assert_eq!(UI.lock().unwrap().page,2);assert!(back());
  key("Test0");key("\t");key(&std::env::var("OT11_CI_PW").unwrap());
  action(20);wait();
  assert_eq!(UI.lock().unwrap().page,3);
  assert!(UI.lock().unwrap().values[1].is_empty());
  action(36);wait();assert_eq!(UI.lock().unwrap().page,4);
  assert!(labels().iter().any(|(_,v)|v.contains("Brak")));
  back();action(30);action(32);action(33);action(31);
  assert_eq!(UI.lock().unwrap().team,0);
  assert!(UI.lock().unwrap().ranked);
  action(37);assert!(UI.lock().unwrap().session.is_empty());
 }
}
#[cfg(test)]
mod menu11_extra{
 use super::*;
 fn wait(){
  for _ in 0..500{
   if refresh(){return}
   std::thread::sleep(std::time::Duration::from_millis(40));
  }
  panic!("timeout")
 }
 #[test]
 fn pair11(){
  let Ok(nick)=std::env::var("OT11_PLAYER")else{return};
  clear();key(&nick);key("\t");key(&std::env::var("OT11_CI_PW").unwrap());
  action(20);wait();assert_eq!(UI.lock().unwrap().page,3);
  action(36);wait();
  assert_eq!(UI.lock().unwrap().rows.len(),8);
  assert_eq!(UI.lock().unwrap().page,4);
  action(86);assert_eq!(UI.lock().unwrap().page,19);
  assert!(labels().iter().any(|(_,v)|v.contains("Wieśniak")));assert!(back());
  action(39);assert_eq!(UI.lock().unwrap().offset,6);
  assert!(labels().iter().any(|(_,v)|v.starts_with("8.")));
  action(38);back();action(32);action(34);
  let mut start=None;
  for _ in 0..500{
   if let Some(result)=crate::online::poll().unwrap(){start=Some(result);break}
   std::thread::sleep(std::time::Duration::from_millis(20));
  }
  let (seed,count,slot)=start.unwrap();
  assert_eq!(count,2);
  let setup=crate::online::setup(2);
  assert_eq!(setup.kingdoms[slot as usize-1].name.as_deref(),Some(nick.as_str()));
  assert!(setup.kingdoms.iter().all(|k|k.civilization==Some(1)));
  println!("PAIR11 {seed} {slot}");
  crate::online::cancel();
 }
 #[test]
 fn render11(){
  let Some(path)=std::env::var_os("OT_WDT")else{return};
  use crate::menu::{Menu,MenuSkin,Screen};
  let source=std::path::Path::new(&path);
  let mut m=Menu::new(source,std::path::Path::new(".")).unwrap();
  crate::lang::set(crate::lang::Language::Polish);
  let assets=crate::assets::GameAssets::open(source).unwrap();
  let skin=MenuSkin::load(&assets).unwrap();
  clear();
  m.open(Screen::Main);
  m.activate(Action::Open(Screen::Multiplayer)).unwrap();
  let draw=|name:&str,m:&Menu|{
    let b=skin.render(m);
    println!("DRAW {name} {} {}",b.width,b.height);
    std::fs::write(format!("{name}.rgba"),b.rgba).unwrap();
  };
  draw("login",&m);
  m.activate(Action::RandomSize(21)).unwrap();
  key("Kruk");key("\t");key("kruk@example.test");key("\t");key("111111111111111");key("\t");key("12345678");
  draw("register",&m);
  m.activate(Action::Back).unwrap();m.activate(Action::RandomSize(22)).unwrap();
  draw("reset",&m);
  {
   let mut u=UI.lock().unwrap();u.page=3;u.nick="Kruk".into();u.field=4;
   u.rows=(1..=8).map(|i|json!({"Nick":format!("Gracz{i}"),"Elo":1210-i*10,"W":20-i,"L":i})).collect();
  }
  draw("lobby",&m);
  UI.lock().unwrap().page=4;
  draw("board",&m);
  for (page,name) in [(6,"glory"),(15,"titles"),(11,"solo"),(7,"vote")]{UI.lock().unwrap().page=page;draw(name,&m);}
  m.open(Screen::Single);draw("single",&m);
  m.activate(Action::RandomSize(90)).unwrap();
  assert_eq!(UI.lock().unwrap().page,11);
  m.activate(Action::Back).unwrap();assert_eq!(m.screen,Screen::Single);
  let root=std::env::temp_dir().join(format!("test-offline-{}",std::process::id()));
  solo(&root,Some(json!({"Title":"Kasztel","Difficulty":2,"Score":232,"Ticks":6250})));
  m.open(Screen::Multiplayer);draw("skip",&m);
  m.activate(Action::Back).unwrap();assert_eq!(m.screen,Screen::End);
  std::fs::remove_dir_all(root).unwrap();
 }
}
