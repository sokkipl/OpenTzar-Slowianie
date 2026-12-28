from pathlib import Path
src=Path('build-editor/src/src')
def edit(name,old,new):
 p=src/name
 s=p.read_text()
 assert s.count(old)==1,(name,old[:60],s.count(old))
 p.write_text(s.replace(old,new))
def add(name,s):
 p=src/name
 p.write_text(p.read_text()+'\n'+s)
edit('online.rs','struct Session {','struct Session {\n    vote37:Option<(std::time::Instant,usize,usize)>,')
edit('online.rs','Some(Session{tv:','Some(Session{vote37:None,tv:')
edit('online.rs','    if line==b"[-6,1]"',r'''    if !watching && line.starts_with(b"[-37,"){
        let (_,yes,need):(i32,usize,usize)=serde_json::from_slice(&line)?;
        s.vote37=Some((std::time::Instant::now(),yes,need));
        return Ok(false)
    }
    if line==b"[-38,1]"||line==b"[-38,2]"{
        let team=1+(s.slot as usize-1)/s.count.div_ceil(2);
        let winner=(line[5]-b'0') as usize;
        let won=!watching&&winner==team;
        sim.gameplay.script.over=Some((won,sim.ticks*gameplay::TICK_MS));
        sim.gameplay.script.end_text=if watching{format!("Koniec meczu. Wygrywa drużyna {winner}")}
          else if won{"Zwycięstwo. Przeciwnik poddał się".into()}
          else{"Porażka przez poddanie".into()};
        s.failed=Some("Mecz zakończony".into());
        return Ok(false)
    }
    if line==b"[-6,1]"''')
add('online.rs',r'''
pub fn resign37(send:bool)->Option<String>{
 let mut guard=NET.lock().unwrap();
 let s=guard.as_mut()?;
 if !s.secure||s.token=="watch"||s.slot==0||s.tick==0||s.tick<s.replay||s.voted||s.failed.is_some()||s.reconnect.is_some(){return None}
 if send {
   let _=writeln!(s.out,"{}",serde_json::json!({"Surrender37":true,"Tick":s.tick}));
 }
 if let Some((at,yes,need))=s.vote37 && at.elapsed().as_secs()<30{
    return Some(format!("Poddaj się {yes}/{need}"))
 }
 Some("Poddaj się".into())
}
''')
add('hud.rs',r'''
#[derive(Default)]
pub struct Resign37{until:f32,label:Option<String>}
impl Resign37{
 pub fn input(&mut self,w:i32,pos:Option<(i32,i32)>,now:f32,click:bool,escape:bool,label:Option<String>)->(bool,bool){
    let before=(self.until,self.label.clone());
    self.label=label;
    let over=self.label.is_some()&&pos.is_some_and(|(x,y)|x>=w-153&&x<w&&y>=0&&y<29);
    if self.label.is_none()||now>=self.until||escape||!over{self.until=0.;}
    if self.label.is_some()&&over&&!escape&&click{
        if self.until>now{self.until=0.;return (true,true)}
        self.until=now+5.;
    }
    (over&&!escape,false)
 }
 pub fn paint(&self,b:&mut Bitmap,skin:&HudSkin){
    if let Some(label)=&self.label{
      let q=Rect{x:b.width as i32-153,y:0,w:153,h:29};
      fill(b,q,[36,27,19,255]);frame(b,q,[136,108,66,255]);
      text(&skin.font,b,if self.until>0.{"Potwierdź poddanie"}else{label},q,[232,200,146],true);
    }
 }
}
#[test]
fn test37_confirm(){
 let mut b=Resign37::default();
 let mut tap=|x,t|b.input(800,Some((x,10)),t,true,false,Some("Poddaj się".into())).1;
 assert!(!tap(720,1.));assert!(!tap(500,2.));assert!(!tap(720,3.));
 assert!(!tap(720,9.));assert!(tap(720,10.));assert!(!tap(720,11.));
}
'''.replace('    let before=(self.until,self.label.clone());',''))
edit('frontend/mission.rs','pub struct MissionUi {','pub struct MissionUi {\n    pub resign37:retzar::hud::Resign37,')
edit('frontend/mission.rs','    if retzar::online::watching21() {\n        use retzar::online::TvAction36 as A;', '''    if retzar::online::busy() && !retzar::online::watching21() {
        let pos=window.cursor_position().map(|p|{let p=hud.point(surface,p);(p.x.floor() as i32,p.y.floor() as i32)});
        let label=retzar::online::resign37(false);
        let (consume,submit)=ui.resign37.input(hud.size.x as i32,pos,now,mouse.just_pressed(MouseButton::Left)&&!chatting,keys.just_pressed(KeyCode::Escape),label);
        if submit{let _=retzar::online::resign37(true);}
        if consume{menu.dirty=true;ui.select_start=None;ui.drag=None;ui.hud.press=None;return;}
    }
    if retzar::online::watching21() {
        use retzar::online::TvAction36 as A;''')
edit('frontend/mod.rs','ui.tv36.paint(&mut out36,&game.classic);}', 'ui.tv36.paint(&mut out36,&game.classic);}else if playing && retzar::online::busy(){ui.resign37.paint(&mut out36,&game.classic);}')
