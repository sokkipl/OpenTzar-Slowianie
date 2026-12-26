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
