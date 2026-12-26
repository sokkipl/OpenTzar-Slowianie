#[cfg(test)]
mod tests12{
 use super::*;
 fn wait(){
  for _ in 0..800{
   if refresh()&&UI.lock().unwrap().rx.is_none(){return}
   std::thread::sleep(std::time::Duration::from_millis(40));
  }
  panic!("timeout")
 }
 #[test]
 fn guest12(){
  let root=std::env::temp_dir().join(format!("solo12-{}",std::process::id()));
  let run=json!({"Title":"Kasztel","Version":12,"Difficulty":2,"Map":"a".repeat(64),"Digest":"b".repeat(64),"Ticks":2000,"Kind":0,"Score":123});
  solo(&root,Some(run.clone()));
  assert!(!back());
  solo(&root,None);action(72);assert_eq!(UI.lock().unwrap().local[0],run);
  action(70);assert_eq!(UI.lock().unwrap().page,0);action(21);assert!(back());assert!(back());
  assert_eq!(UI.lock().unwrap().page,10);assert!(UI.lock().unwrap().rx.is_none());
  action(74);wait();assert_eq!(UI.lock().unwrap().page,14);
  back();action(72);action(70);
  key("Test8");key("\t");key(&std::env::var("OT11_CI_PW").unwrap());
  action(20);wait();
  assert!(UI.lock().unwrap().note.contains("weryfikację"));
  action(55);action(81);wait();assert_eq!(UI.lock().unwrap().rows[0]["Status"],"Oczekuje");
  action(52);wait();assert_eq!(UI.lock().unwrap().rows[0]["Solo"],0);
  clear();let _=std::fs::remove_dir_all(root);
 }
}
