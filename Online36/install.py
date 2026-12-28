from pathlib import Path
src=Path('build-editor/src/src')
def edit(name,old,new):
 p=src/name
 s=p.read_text()
 assert s.count(old)==1,(name,old[:80],s.count(old))
 p.write_text(s.replace(old,new))
def add(name,s):
 p=src/name
 p.write_text(p.read_text()+'\n'+s)
add('online.rs',"\n// The frontend queues only viewer actions. Frame sources are unchanged.\n#[derive(Clone,Copy,Debug,PartialEq,Eq)]\npub enum TvAction36 { Player(u8), Prev, Next, Fog, Stats, Back, Fast, Edge, Ahead }\n#[derive(Default,PartialEq,Eq)]\npub struct TvReadout36 {\n pub players:Vec<String>,pub details:Vec<[String;3]>,pub slot:u8,pub reveal:bool,\n pub live:bool,pub fast:bool,pub edge:bool,pub time:u64,\n}\npub fn readout36(sim:&Simulation,m:&MissionWorld,lib:&ObjectLibrary,stats:bool)->TvReadout36 {\n let guard=NET.lock().unwrap();\n let Some(s)=guard.as_ref().filter(|s|s.token==\"watch\") else{return Default::default()};\n let mut out=TvReadout36{slot:s.slot,reveal:s.tv.reveal,live:s.tv.live,fast:s.tv.fast,edge:s.tv.edge36,time:s.tick/20,..Default::default()};\n for (i,(name,_)) in s.roster.iter().enumerate().take(s.count) {\n    out.players.push(name.clone());\n    if stats {\n        let k=i as u8+1;\n        let (pop,cap)=gameplay::population(m,lib,k);\n        let army=m.objects.iter().filter(|o|o.owner==k&&o.health>0&&crate::world::class::is_unit(o.class)&&o.class!=crate::world::class::PEON).count();\n        let res=m.kingdoms[i].resources.iter().map(|r|r.to_string()).collect::<Vec<_>>().join(\" / \");\n        out.details.push([format!(\"{pop}/{cap}\"),army.to_string(),res]);\n    }\n }\n out\n}\npub fn command36(sim:&mut Simulation,m:&mut MissionWorld,g:&mut MapGrid,lib:&ObjectLibrary,a:TvAction36)->Option<String>{\n use TvAction36::*;\n let mut keys=[false;5];\n {\n  let mut guard=NET.lock().unwrap();\n  let s=guard.as_mut().filter(|s|s.token==\"watch\")?;\n  match a{\n   Player(k) if k>0&&k as usize<=s.count=>{s.slot=k;s.tv.info.clear();},\n   Player(_)=>return None,\n   Prev=>{s.slot=if s.slot<=1{s.count as u8}else{s.slot-1};s.tv.info.clear();},\n   Next=>keys[0]=true,Fog=>keys[1]=true,Stats=>return None,\n   Back=>{s.tv.edge36=false;keys[3]=true;},\n   Fast=>{s.tv.edge36=false;keys[4]=true;},\n   Edge if s.tv.live=>{\n     s.tv.edge36=true;s.tv.fast=true;s.tv.due=None;\n     return Some(\"TV • Powrót do transmisji\".into())\n   },\n   Ahead if !s.tv.live=>{\n     s.tv.seek=s.tick.saturating_add(600);s.tv.fast=false;s.tv.due=None;\n     return Some(\"TV • Przewijanie o 30 s\".into())\n   },\n   _=>return None,\n  }\n }\n controls21(sim,m,g,lib,keys,&[])\n}\n")
add('hud.rs',"\npub mod tv36 {\n use super::{Bitmap,Rect,fill,frame,text};\n use crate::online::{TvAction36 as A,TvReadout36};\n const W:i32=304;\n const GOLD:[u8;3]=[247,202,117];\n const PALE:[u8;3]=[241,227,196];\n #[derive(Default)]\n pub struct Bar{\n   pub open:bool,peek_until:f32,hover:Option<A>,pub stats:bool,pub action:Option<A>,\n   pub read:TvReadout36,pub next_refresh:f32,\n }\n fn r(x:i32,y:i32,w:i32,h:i32)->Rect{Rect{x,y,w,h}}\n fn inside(rect:Rect,p:(i32,i32))->bool{\n  p.0>=rect.x&&p.0<rect.x+rect.w&&p.1>=rect.y&&p.1<rect.y+rect.h\n }\n fn eye(b:&mut Bitmap,x:i32,y:i32,on:bool){\n   let c=if on{[255,209,111,255]}else{[192,168,123,255]};\n   for dx in -9i32..=9{\n     let h=(81-dx*dx) as f32;\n     let dy=(h.sqrt()*0.55).round() as i32;\n     for j in [-dy,dy]{fill(b,r(x+dx,y+j,1,1),c);}\n   }\n   fill(b,r(x-2,y-2,5,5),c);\n }\n impl Bar{\n  fn width(&self)->i32{if self.stats{514}else{W}}\n  fn bottom(&self)->i32{86+self.read.players.len() as i32*26}\n  fn buttons(&self,w:i32)->Vec<(Rect,A,String)>{\n   let x=w-self.width()+9;\n   let half=(self.width()-22)/2;\n   let mut a=vec![(r(x,34,half,25),A::Prev,\"< Poprzedni\".into()),(r(x+half+4,34,half,25),A::Next,\"Następny >  F6\".into())];\n   for (i,n) in self.read.players.iter().enumerate(){\n    a.push((r(x,82+i as i32*26,self.width()-18,25),A::Player(i as u8+1),n.clone()));\n   }\n   let y=self.bottom();\n   for (j,(id,t)) in [\n    (A::Fog,if self.read.reveal{\"Pokaż mgłę  F7\"}else{\"Ukryj mgłę  F7\"}),\n    (A::Stats,if self.stats{\"Ukryj statystyki  F8\"}else{\"Statystyki  F8\"}),\n    (A::Back,\"Cofnij 30 s  F9\"),(A::Fast,if self.read.fast{\"Tempo x1  F10\"}else{\"Przyspiesz  F10\"})].into_iter().enumerate(){\n      a.push((r(x+(j as i32%2)*(half+4),y+(j as i32/2)*29,half,26),id,t.into()));\n   }\n   a.push((r(x,y+58,self.width()-18,26),if self.read.live{A::Edge}else{A::Ahead},\n     if self.read.live{\"Wróć na żywo\"}else{\"Przewiń 30 s\"}.into()));\n   a\n  }\n  pub fn input(&mut self,w:i32,pos:Option<(i32,i32)>,now:f32,click:bool,key:Option<A>)->(bool,bool){\n    let before=(self.open,self.hover,self.stats);\n    let zone=if self.open{r(w-self.width(),0,self.width(),self.bottom()+112)}else{r(w-105,0,105,34)};\n    let over=pos.is_some_and(|p|inside(zone,p));\n    if over{self.peek_until=0.;}\n    self.open=over||now<self.peek_until;\n    self.hover=if over{self.buttons(w).into_iter().find(|(q,_,_)|inside(*q,pos.unwrap())).map(|(_,a,_)|a)}else{None};\n    let cmd=key.or(if click{self.hover}else{None});\n    if cmd==Some(A::Stats){self.stats=!self.stats;\n      if !over {self.peek_until=if self.stats{now+6.}else{0.};self.open=self.stats;}}\n    else if cmd.is_some(){self.action=cmd;}\n    if !self.open{self.stats=false;}\n    if cmd.is_some(){self.next_refresh=0.;}\n    (over||key.is_some(),before!=(self.open,self.hover,self.stats)||cmd.is_some())\n  }\n\n  pub fn paint(&self,b:&mut Bitmap,classic:&super::HudSkin){\n   let font=&classic.font;\n   let w=b.width as i32;\n   let area=if self.open{r(w-self.width(),0,self.width(),self.bottom()+112)}else{r(w-105,0,105,30)};\n   fill(b,area,[25,21,16,255]);frame(b,area,[183,141,72,255]);\n   frame(b,r(area.x+3,3,area.w-6,area.h-6),[86,63,38,255]);\n   eye(b,area.x+20,15,true);\n   if !self.open{text(font,b,\"TV Tzar\",r(area.x+33,4,66,22),GOLD,true);return;}\n   let x=area.x+9;let y=self.bottom();\n   let mode=if self.read.edge{\"Nadrabianie\"}else if self.read.live{\"Transmisja\"}else{\"Powtórka\"};\n   text(font,b,&format!(\"TV Tzar   {}   {}:{:02}\",mode,self.read.time/60,self.read.time%60),r(x+24,4,area.w-54,24),GOLD,true);\n   text(font,b,\"Wybierz gracza\",r(x+7,60,130,21),GOLD,false);\n   if self.stats{for (px,size,t) in [(156,73,\"Ludność\"),(229,68,\"Wojsko\"),(297,196,\"Surowce\")]{text(font,b,t,r(x+px,60,size,21),GOLD,true);}}\n   for (q,a,title) in self.buttons(w){\n     let active=a==A::Player(self.read.slot);\n     let hover=self.hover==Some(a);\n     fill(b,q,if hover{[105,72,34,255]}else if active{[76,58,27,255]}else{[47,38,27,255]});\n     frame(b,q,if hover||active{[225,175,87,255]}else{[118,91,53,255]});\n     if let A::Player(k)=a{\n       eye(b,x+16,q.y+12,active);\n       text(font,b,&title,r(x+34,q.y,if self.stats{119}else{240},25),if active{GOLD}else{PALE},false);\n       if self.stats && let Some(data)=self.read.details.get(k as usize-1){\n         for (j,(px,size)) in [(156,73),(229,68),(297,196)].into_iter().enumerate(){text(font,b,&data[j],r(x+px,q.y,size,25),PALE,true);}\n       }\n     }else{text(font,b,&title,q,if hover{GOLD}else{PALE},true);}\n   }\n   text(font,b,\"Oko wybiera gracza  •  F6–F10\",r(x,y+85,area.w-18,22),GOLD,true);\n  }\n }\n}\n")
add('simulation.rs',"""
impl Fog {
    pub fn all_visible36(&mut self){
        self.explore_all();
        self.visible.fill(true);
        self.visible_vertices.fill(true);
        self.revision=self.revision.wrapping_add(1);
    }
}
#[cfg(test)]
#[test]
fn test36_all_corners_and_restore(){
    for size in [64,96,128,192,256,384,512] {
        let mut f=Fog::new(size);
        f.reveal(2,2,2); f.remember();
        let old=f.clone(); f.all_visible36();
        for x in 0..size {for y in 0..size{assert_eq!(f.at(x,y),(true,true));}}
        assert_eq!(f.vertex(size,size),(true,true));
        assert_eq!(old.at(size-1,size-1),(false,false));
    }
}
""")
edit('online.rs','struct Tv21{','struct Tv21{\n edge36:bool,')
edit('online.rs','Ok(None) if watching=>return Ok(false),','''Ok(None) if watching=>{
            if s.tv.edge36 {
                s.tv.edge36=false;s.tv.fast=false;s.tv.due=None;s.tv.info.clear();
            }
            return Ok(false)
        },''')
edit('online.rs','''sim.fog.explore_all();
        sim.fog.reveal((g.side/2) as i32,(g.side/2) as i32,g.side as i32);''','sim.fog.all_visible36();')
# Do not leave a full-map copy in the per-seat visibility cache.
edit('online.rs','    advance14(&mut s.views,sim,m,g,lib,c,s.tick,s.slot,batch,&s.status);','''    let rev36=sim.fog.revision;
    advance14(&mut s.views,sim,m,g,lib,c,s.tick,s.slot,batch,&s.status);
    if watching{sim.fog.revision=rev36.wrapping_add(1);}''')
edit('frontend/mission.rs','pub struct MissionUi {','pub struct MissionUi {\n    pub tv36:retzar::hud::tv36::Bar,')
edit('frontend/mission.rs','''    let side = scene.side;
    let now = time.elapsed_secs();
    // The lines of the interface''','''    let side = scene.side;
    let now = time.elapsed_secs();
    if retzar::online::watching21() {
        use retzar::online::TvAction36 as A;
        let pos=window.cursor_position().map(|p|{
            let p=hud.point(surface,p);(p.x.floor() as i32,p.y.floor() as i32)
        });
        let shortcut=if chatting||alt||[KeyCode::ControlLeft,KeyCode::ControlRight,KeyCode::ShiftLeft,KeyCode::ShiftRight].iter().any(|k|keys.pressed(*k)){None}else{
            [(KeyCode::F6,A::Next),(KeyCode::F7,A::Fog),(KeyCode::F8,A::Stats),
             (KeyCode::F9,A::Back),(KeyCode::F10,A::Fast)].into_iter().find(|(k,_)|keys.just_pressed(*k)).map(|(_,a)|a)
        };
        let (consume,dirty)=ui.tv36.input(hud.size.x as i32,pos,now,mouse.just_pressed(MouseButton::Left),shortcut);
        if dirty{menu.dirty=true;}
        if consume && !keys.just_pressed(KeyCode::Escape) {
            ui.select_start=None;ui.drag=None;ui.hud.press=None;
            return;
        }
    }
    // The lines of the interface''')
p='frontend/gameplay.rs'
edit(p,'''                    let keys=world.resource::<ButtonInput<KeyCode>>();
                    let actions=[KeyCode::F6,KeyCode::F7,KeyCode::F8,KeyCode::F9,KeyCode::F10].map(|key|keys.just_pressed(key));''','''                    let actions=[false;5];
                    let command=world.resource_mut::<MissionUi>().tv36.action.take();
                    if let Some(a)=command{
                        if let Some(line)=retzar::online::command36(&mut sim,&mut scene.mission,&mut scene.grid,&scene.library,a){
                            let now=world.resource::<Time>().elapsed_secs();
                            super::mission::post(&mut world.resource_mut::<MissionUi>(),line,now);
                        }
                        world.resource_mut::<MenuState>().dirty=true;
                    }
                    let now=world.resource::<Time>().elapsed_secs();
                    let mut ui=world.resource_mut::<MissionUi>();
                    if ui.tv36.open && now>=ui.tv36.next_refresh {
                        let next=retzar::online::readout36(&sim,&scene.mission,&scene.library,ui.tv36.stats);
                        let changed=ui.tv36.read!=next;
                        ui.tv36.read=next;ui.tv36.next_refresh=now+0.25;
                        if changed{world.resource_mut::<MenuState>().dirty=true;}
                    }''')
edit('frontend/mod.rs','''                hud::render(
                    &game.skin,''','''                let mut out36=hud::render(
                    &game.skin,''')
edit('frontend/mod.rs','''                        map_text: shown.map_text,
                    },
                )
            };''','''                        map_text: shown.map_text,
                    },
                );
                if playing && retzar::online::watching21(){ui.tv36.paint(&mut out36,&game.classic);}
                out36
            };''')
