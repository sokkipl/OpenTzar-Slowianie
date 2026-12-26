#[cfg(test)]
#[test]
fn test13_panel_upload(){
 let Some(input)=std::env::var_os("OT13_MENU")else{return};
 let data:Value=serde_json::from_slice(&std::fs::read(input).unwrap()).unwrap();
 let mut run=data["Run"].clone();run["Proof"]=data["Proof"].clone();
 let root=std::env::temp_dir().join(format!("upload13-{}",std::process::id()));
 solo(&root,Some(run));
 assert_eq!(UI.lock().unwrap().page,10);assert!(UI.lock().unwrap().session.is_empty());
 action(70);assert_eq!(UI.lock().unwrap().page,0);
 key("Test3");key("\t");key(&std::env::var("OT11_CI_PW").unwrap());
 action(20);
 for _ in 0..1000{
  if refresh()&&UI.lock().unwrap().rx.is_none(){break}
  std::thread::sleep(std::time::Duration::from_millis(40));
 }
 let note=UI.lock().unwrap().note.clone();assert!(note.contains("Potwierdzono!"),"{note}");
 assert_eq!(UI.lock().unwrap().page,10);
 clear();std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn test15_room_menu(){
 if std::env::var_os("OT15_PANEL").is_none(){return}
 let wait=||{
  for _ in 0..800{
   refresh();
   if UI.lock().unwrap().rx.is_none(){return}
   std::thread::sleep(std::time::Duration::from_millis(25));
  }
  panic!("timeout")
 };
 clear();key("Test7");key("\t");key(&std::env::var("OT11_CI_PW").unwrap());
 action(20);wait();action(91);wait();
 assert_eq!(UI.lock().unwrap().page,20);
 action(97);action(95);wait();
 assert_eq!(UI.lock().unwrap().page,21);
 action(100);wait();action(99);key("hello");action(102);wait();
 assert!(labels().iter().any(|(_,v)|v.contains("hello")));
 assert!(back());assert!(back());wait();
 action(50);action(52);wait();action(93);wait();
 assert_eq!(UI.lock().unwrap().page,24);
 action(108);wait();assert_eq!(avatar16(),Some(1));
 action(94);wait();key("Test8");action(109);wait();
 assert!(labels().iter().any(|(_,v)|v.contains("Test8")));
 println!("TEST15 TEST16 room, chat, portrait, friends through menu OK");
}
