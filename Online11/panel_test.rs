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
