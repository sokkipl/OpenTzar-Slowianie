// Diagnostic capture only: real WMP state, simulation and native sprite sheets.
// No changes to rules, assets, public executables or release branches.
#[cfg(test)]
mod trailer_capture {
use super::*;
use crate::{bitmap::Bitmap, terrain::Terrain, world::{VisualScene, Layer, SceneSheets}};
use std::{path::{Path,PathBuf}, fs, io::{BufWriter,Write}};
const W: usize=1024;
const H: usize=768;
const FPS:usize=20;

fn img(w:usize,h:usize)->Bitmap {Bitmap{width:w as u32,height:h as u32,rgba:vec![0;w*h*4]}}
fn paste(dst:&mut Bitmap,src:&Bitmap,x:i32,y:i32) {
    let (dw,dh)=(dst.width as i32,dst.height as i32);
    let (sw,sh)=(src.width as i32,src.height as i32);
    let x0=0.max(-x); let x1=sw.min(dw-x);
    let y0=0.max(-y); let y1=sh.min(dh-y);
    if x0>=x1 || y0>=y1 {return;}
    for sy in y0..y1 { for sx in x0..x1 {
        let a=((sy*sw+sx)*4) as usize;
        let b=(((sy+y)*dw+sx+x)*4) as usize;
        let aa=src.rgba[a+3] as u32;
        if aa==0 {continue}
        for c in 0..3 {
            dst.rgba[b+c]=((src.rgba[a+c] as u32*aa+dst.rgba[b+c] as u32*(255-aa)+127)/255) as u8;
        }
        dst.rgba[b+3]=255;
    }}
}
fn scene_empty()->VisualScene {VisualScene{images:vec![],hd:Default::default(),visuals:vec![],missing:vec![],animations:vec![],flights:vec![]}}
fn whereis(m:&MissionWorld,i:usize)->[i32;2] {let o=&m.objects[i];[o.x as i32*32+16,o.y as i32*32+16]}
fn visual_z(v:&world::ObjectVisual,z:f32)->f32 {match v.layer {
    Layer::Air=>world::AIR_DEPTH,
    Layer::Body if v.ground=>if v.object==usize::MAX {2.} else {1.+(z-10.)/380.*0.9},
    _=>z
}}
struct Film<'a> {
    a:&'a GameAssets, l:&'a ObjectLibrary, terrain:Terrain, static_art:VisualScene,
    cache:SceneSheets, out:BufWriter<fs::File>, count:usize, camera:Option<[f32;2]>,
}
impl<'a> Film<'a> {
    fn new(a:&'a GameAssets,l:&'a ObjectLibrary,g:&MapGrid,biome:&str,target:&Path)->Self {
        let mut terrain=Terrain::load(a,biome).unwrap(); terrain.prepare(g).unwrap();
        let mut static_art=scene_empty();
        world::add_cliffs(a,g,biome,&mut static_art).unwrap();
        world::add_trees(a,g,biome,&mut static_art).unwrap();
        Self{a,l,terrain,static_art,cache:Default::default(),out:BufWriter::new(fs::File::create(target).unwrap()),count:0,camera:None}
    }
    fn cut(&mut self){self.camera=None;}
    fn frame(&mut self,s:&Simulation,m:&mut MissionWorld,g:&MapGrid,center:[i32;2]) {self.frame_zoom(s,m,g,center,1);}
    fn frame_zoom(&mut self,s:&Simulation,m:&mut MissionWorld,g:&MapGrid,center:[i32;2],zoom:usize) {
        let w=W*zoom;let h=H*zoom;
        // A damped film camera follows continuous world motion rather than
        // jumping to each discrete grid cell. Intentional time jumps become
        // separate shots, joined in the edit by short dissolves.
        let goal=[center[0] as f32,center[1] as f32];
        let pos=self.camera.get_or_insert(goal);
        for k in 0..2 {pos[k]+=(goal[k]-pos[k])*0.14;}
        let center=[pos[0].round() as i32,pos[1].round() as i32];
        let x=(center[0]-w as i32/2).clamp(0,(g.side as i32*32-w as i32).max(0));
        let y=(center[1]-h as i32/2).clamp(0,(g.side as i32*32-h as i32).max(0));
        let mut pic=img(w,h);
        for v in y/32..=(y+h as i32-1)/32 {for u in x/32..=(x+w as i32-1)/32 {
            if v<0||u<0||v>=g.side as i32||u>=g.side as i32 {continue}
            let (u0,v0)=(u as usize,v as usize);let cell=g.cells[v0*g.side+u0];
            let t=self.terrain.tile(cell,u0,v0).unwrap();
            let sheet=&self.terrain.sheets[t.sheet];
            let src=&sheet.image; let dx=u*32-x;let dy=v*32-y;
            for sy in 0..32i32 {let yy=dy+sy;if yy<0||yy>=h as i32 {continue;}
                for sx in 0..32i32 {let xx=dx+sx;if xx<0||xx>=w as i32 {continue;}
                    let src_at=(((t.y+sy as u32)*src.width+t.x+sx as u32)*4) as usize;
                    let dest_at=((yy as usize*w+xx as usize)*4) as usize;
                    pic.rgba[dest_at..dest_at+4].copy_from_slice(&src.rgba[src_at..src_at+4]);
                }
            }
        }}
        let ids=m.objects.iter().enumerate().filter(|(_,o)|{
            let px=o.x as i32*32;let py=o.y as i32*32;
            px>=x-300 && px<=x+w as i32+300 && py>=y-300 && py<=y+h as i32+300
        }).map(|(i,_)|i).collect::<BTreeSet<_>>();
        m.simulation=Some(s.clone());
        let dynamic=self.l.build_indices_cached(self.a,m,g.side,Some(&ids),&mut self.cache).unwrap();
        m.simulation=None;
        let mut all:Vec<(bool,usize,world::ObjectVisual)>=vec![];
        for (i,v) in self.static_art.visuals.iter().enumerate() {
            if v.top_left[0]>=x as f32-260. && v.top_left[0]<=(x+w as i32) as f32 && -v.top_left[1]>=y as f32-260. && -v.top_left[1]<=(y+h as i32) as f32 {
               all.push((true,i,v.clone()));
            }
        }
        for (i,v) in dynamic.visuals.iter().enumerate(){all.push((false,i,v.clone()));}
        let mut vs=all.iter().map(|(_,_,v)|v.clone()).collect::<Vec<_>>();
        for v in &mut vs {
            let p=motion_offset(s,m,v.object);
            v.top_left[0]+=p[0];v.top_left[1]+=p[1];v.footprint[0]+=p[0];v.footprint[1]+=p[1];
        }
        let zz=world::painter_depths(&vs,m,g.side);
        let mut order=(0..all.len()).collect::<Vec<_>>();
        order.sort_by(|&a,&b|visual_z(&vs[a],zz[a]).total_cmp(&visual_z(&vs[b],zz[b])));
        for i in order {
            let v=&vs[i]; let art=if all[i].0 {&self.static_art}else{&dynamic};
            let image=v.animation.and_then(|k|art.animations.get(k)).map(|k|{
                let mut elapsed=s.ticks*50;
                if let Some(actor)=s.gameplay.actors.get(v.object) {
                    if matches!(s.objects[v.object].order,OrderState::Attacking|OrderState::Dying|OrderState::Casting|OrderState::Working|OrderState::Building) {
                        elapsed=actor.action_elapsed_ms as u64;
                    }
                }
                k.frames[k.timeline.frame(elapsed,v.phase_ms).min(k.frames.len()-1)]
            }).unwrap_or(v.image);
            paste(&mut pic,&art.images[image],v.top_left[0].round() as i32-x,-v.top_left[1].round() as i32-y);
        }
        // Real projectiles from the simulation, with the original projectile assets.
        // The game clock and trajectory, never independently animated.
        for p in &s.gameplay.projectiles {
            if p.launched>s.ticks || p.lands<s.ticks || p.lands==u64::MAX {continue}
            let f=(s.ticks-p.launched) as f32/(p.lands-p.launched).max(1) as f32;
            let xyz=[p.start[0] as f32+(p.end[0]-p.start[0]) as f32*f,p.start[1] as f32+(p.end[1]-p.start[1]) as f32*f];
            let name=if p.kind==missile::ARROW {"arrow"} else {"cb_stone"};
            if let Ok(e)=self.l.effect_picture(self.a,name) {if !e.frames.is_empty(){
                let ix=if e.columns>=8 {let d=(p.end[1]-p.start[1]) as f32;let dx=(p.end[0]-p.start[0]) as f32;((dx.atan2(d)*4./std::f32::consts::PI).round() as i32).rem_euclid(8) as usize}else{0};
                let im=&e.frames[ix.min(e.frames.len()-1)];
                paste(&mut pic,im,xyz[0] as i32-e.anchor[0] as i32-x,xyz[1] as i32-e.anchor[1] as i32-y);
            }}
        }
        // If a flag is carried, the diagnostic camera marks the real holder
        // using the original flag sprite. No invented flag state.
        if s.gameplay.trial.mode==1 {
            for (i,o) in m.objects.iter().enumerate() {if o.class==class::ITEM_FLAG {
                if let Some(h)=s.objects.get(i).and_then(|v|v.holder) {
                    let [hx,hy]=whereis(m,h);let off=motion_offset(s,m,h);
                    if let Ok(e)=self.l.effect_picture(self.a,"flag_capture") {
                        if let Some(im)=e.frames.first() {paste(&mut pic,im,hx+off[0] as i32-x-10,hy-off[1] as i32-y-45);}
                    }
                }
            }}
        }
        if zoom>1 {pic=pic.resample(W as u32,H as u32);} self.out.write_all(&pic.rgba).unwrap();self.count+=1;
        if self.count%20==0 {eprintln!("capture frames={} ticks={} points={:?}",self.count,s.ticks,s.gameplay.trial.points);}
    }
}
fn run(s:&mut Simulation,m:&mut MissionWorld,g:&mut MapGrid,l:&ObjectLibrary,c:&Catalog,n:u64) {
    advance(s,m,g,l,c,Duration::from_millis(n*50),10,false);
    m.refresh_walls(l,g.side);
}
fn spot(s:&Simulation,m:&MissionWorld,g:&MapGrid,l:&ObjectLibrary,p:[i32;2],class:usize)->Option<[u16;2]>{
    let cells=movement::cells_now(s,m,g,l);
    let [w,h]=world::unit_cells(class);
    for r in 0i32..=12 {
        for y in p[1]-r..=p[1]+r { for x in p[0]-r..=p[0]+r {
            if x.abs_diff(p[0]).max(y.abs_diff(p[1]))!=r as u32||x<1||y<1||x+w as i32>=g.side as i32||y+h as i32>=g.side as i32{continue}
            if (0..w).all(|dx|(0..h).all(|dy|cells.free(1,[x+dx as i32,y+dy as i32]))) {return Some([x as u16,y as u16])}
        }}
    } None
}
fn add_near(s:&mut Simulation,m:&mut MissionWorld,g:&MapGrid,l:&ObjectLibrary,p:[i32;2],k:usize,owner:u8)->Option<usize>{
    let x=spot(s,m,g,l,p,k)?; new_unit(s,m,l,k,owner,1,x).ok()
}
fn cam(m:&MissionWorld,i:usize)->[i32;2]{let [x,y]=whereis(m,i);[x+95,y+75]}
fn frame_run(f:&mut Film,s:&mut Simulation,m:&mut MissionWorld,g:&mut MapGrid,l:&ObjectLibrary,c:&Catalog,n:usize,center:[i32;2]) {
    for _ in 0..n {run(s,m,g,l,c,1); f.frame(s,m,g,center);}
}
#[test]
#[ignore]
fn capture_mode() {
    let mode:u8=std::env::var("OT_CAPTURE_MODE").unwrap().parse().unwrap();
    let src=PathBuf::from(std::env::var("OT_CAPTURE_ASSETS").unwrap());
    let dir=PathBuf::from(std::env::var("OT_CAPTURE_OUT").unwrap());fs::create_dir_all(&dir).unwrap();
    crate::lang::set(crate::lang::Language::Polish);
    let a=GameAssets::open_in(&src,crate::lang::Language::Polish).unwrap();
    let l=&ObjectLibrary::load(&a,"grass").unwrap();let c=&Catalog::load(&a).unwrap();
    let setup=world::GameSetup{
        trial:Some((mode,if mode==5 {1000}else{5})), trial_gates:1,
        options:Some(world::GameRules{difficulty:2,..Default::default()}),
        human:Some(0),players:Some(2),..Default::default()
    };
    let sel=crate::menu::Selection::Random{side:128,seed:314159};
    let mut op=crate::game::open(&a,&sel,None,Some(&setup)).unwrap();
    let m=&mut op.mission;let g=&mut op.grid;
    if matches!(mode,1|5) {
        // For this private recorded scenario only, restore the original
        // walkable ground at the neutral objective. The mode generator
        // replaces it with a rectangular dirt clearing even on open grass.
        // Recreate the same pre-mode random map, preserve its real terrain
        // transitions, and retain the mode's object-clearance and collision.
        let mut vanilla=setup.clone();
        vanilla.trial=None;
        let opts=vanilla.random_generation.get_or_insert_with(Default::default);
        opts.guarded=false; opts.gateways=false;
        let rules=vanilla.options.get_or_insert_with(Default::default);
        rules.game_type=0; rules.victory=0;
        let original=crate::game::open(&a,&sel,None,Some(&vanilla)).unwrap().grid;
        let goal=m.objects.iter().find(|o|if mode==1{o.class==class::ITEM_FLAG}else{o.class==class::MAGIC_GATEWAY}).unwrap();
        let [gx,gy]=[goal.x as usize,goal.y as usize];
        let span=if mode==1 {1}else{*l.cell_footprint(goal).iter().max().unwrap()};
        let mut restored=0;
        for yy in gy-1..=(gy+span).min(g.side-1) {for xx in gx-1..=(gx+span).min(g.side-1) {
            let at=yy*g.side+xx;
            let source=original.cells[at];
            if (source>>7)&7!=0 && (source>>4)&7!=0 && source&0x400==0 {
                let v=source&0x3ff;
                if g.cells[at]!=v {g.cells[at]=v;restored+=1;}
            }
        }}
        eprintln!("NATURAL_GROUND mode={mode} restored={restored} objective={gx},{gy} span={span}");
        assert!(restored>0,"natural ground restoration was not applied");
    }
    crate::game::start(m,g,l,"grass",&sel,Some(&setup),Default::default()).unwrap();
    let s=&mut m.simulation.take().unwrap();
    run(s,m,g,l,c,2);assert_eq!(s.gameplay.trial.mode,mode);
    let base=m.objects.iter().position(|o|o.owner==1&&o.class==44).unwrap();
    let [bx,by]=[m.objects[base].x as i32,m.objects[base].y as i32];
    let mut film=Film::new(&a,l,g,"grass",&dir.join(format!("mode{mode}.rgba")));
    match mode {
        1=>{
            let flag=m.objects.iter().position(|o|o.owner==0&&o.class==class::ITEM_FLAG).unwrap();
            let [fx,fy]=[m.objects[flag].x as i32,m.objects[flag].y as i32];
            let h=add_near(s,m,g,l,[fx-3,fy],1,1).unwrap();
            for j in 0..5 {let _=add_near(s,m,g,l,[fx-5+j,fy+4],3,1);}
            set_order(s,h,Intent::Pick(flag),false).unwrap();
            for j in 0..100 {
                run(s,m,g,l,c,1);
                if s.objects[flag].holder==Some(h) && j%8==0 {let _=set_order(s,h,Intent::Move([m.objects[base].x+3,m.objects[base].y+7]),false);}
                film.frame(s,m,g,[fx*32-25+j as i32/2,fy*32+15]);
            }
            // Advance the actual movement to the castle, then capture delivery.
            set_order(s,h,Intent::Move([m.objects[base].x+3,m.objects[base].y+7]),false).unwrap();
            for _ in 0..3000 {if distance(l,&m.objects[h],&m.objects[base])<=6 || s.gameplay.trial.points[1]>0 {break}run(s,m,g,l,c,2);}
            let center=cam(m,base);
            film.cut();
            frame_run(&mut film,s,m,g,l,c,100,center);
            eprintln!("FLAG holders={:?} bank={:?}",s.objects[flag].holder,s.gameplay.trial.bank);
            assert!(s.gameplay.trial.points[1]>0 || s.gameplay.trial.bank.contains_key(&flag),"flag was not delivered");
        }
        2|3=>{
            for j in 0..18 {let _=add_near(s,m,g,l,[bx-5+(j%6)*3,by+9+j/6*2],if j%3==0{4}else{3},1);}
            // Skip waiting before the chosen wave, not any battle or outcome.
            let interval=s.gameplay.trial.limit*1200;
            let level=if mode==2 {1}else{7};
            s.ticks=interval*level-1;s.elapsed=Duration::from_millis(s.ticks*50);
            run(s,m,g,l,c,1);
            let wave=s.gameplay.trial.wave.keys().copied().collect::<Vec<_>>();
            assert!(wave.len()>0);
            let w=wave[0];eprintln!("WAVE level={level} count={}",wave.len());
            // Record the marching wave, then cut to the real battle at the castle.
            run(s,m,g,l,c,101);
            for _ in 0..80 {
                run(s,m,g,l,c,1);
                let mut center=cam(m,w);
                let off=motion_offset(s,m,w);
                center[0]+=off[0].round() as i32; center[1]-=off[1].round() as i32;
                film.frame(s,m,g,center);
            }
            for _ in 0..2500 {
                if wave.iter().any(|&i|standing(m,i)&&distance(l,&m.objects[i],&m.objects[base])<=13) {break;}
                run(s,m,g,l,c,2);
            }
            film.cut();
            for _ in 0..120 {
                run(s,m,g,l,c,1);
                let close=wave.iter().copied().filter(|&i|standing(m,i)).min_by_key(|&i|distance(l,&m.objects[i],&m.objects[base])).unwrap_or(w);
                let a=cam(m,base); let b=whereis(m,close);
                film.frame(s,m,g,[(a[0]+b[0])/2,(a[1]+b[1])/2]);
            }
            eprintln!("DEFENSE projectiles={} castle_health={} ticks={}",s.gameplay.projectiles.len(),m.objects[base].health,s.ticks);
        }
        4=>{
            let [left,top,right,bottom]=s.gameplay.trial.bounds;
            let mid=(left+right)/2;let side_y=if by < top as i32 {top as i32} else {bottom as i32};
            let sign=if side_y==top as i32 {-1}else{1};
            let walls=m.objects.iter().enumerate().filter(|(_,o)|o.owner==2&&o.class==61&&o.y as i32==side_y&&o.x.abs_diff(mid)<7).map(|(i,_)|i).collect::<Vec<_>>();
            assert!(!walls.is_empty());
            let target=walls[walls.len()/2];
            let mut troops=vec![];
            for j in 0..30 {
                let k=if j<12 {19}else if j%3==0 {4}else{3};
                if let Some(i)=add_near(s,m,g,l,[mid as i32-13+(j%10)*3,side_y+sign*(4+(j/10)*3)],k,1){
                    troops.push(i);let _=set_order(s,i,Intent::Attack(target),false);
                }
            }
            let castle=m.objects.iter().position(|o|o.owner==2&&o.class==44).unwrap();
            let overview=[(left as i32+right as i32)*16,(top as i32+bottom as i32)*16];
            for _ in 0..60 {run(s,m,g,l,c,1);film.frame_zoom(s,m,g,overview,2);}
            let center=[mid as i32*32,side_y*32+sign*65];
            for _ in 0..1500 {
                if m.objects[target].health<=1100||!standing(m,target) {break;}
                run(s,m,g,l,c,2);
            }
            eprintln!("FORT pre-breach health={}",m.objects[target].health);
            film.cut();
            let mut breach_ordered=false;
            for _ in 0..80 {
                run(s,m,g,l,c,2);
                if !standing(m,target) && !breach_ordered {
                    breach_ordered=true;
                    for &i in &troops { if standing(m,i) {
                        let _=set_order(s,i,Intent::Attack(castle),false);
                    }}
                }
                film.frame(s,m,g,center);
            }
            for _ in 0..1200 {
                if !standing(m,target){break;}
                run(s,m,g,l,c,2);
            }
            assert!(!standing(m,target),"actual wall did not fall");
            eprintln!("FORT breached target={target} health={} castle_health={}",m.objects[target].health,m.objects[castle].health);
            for &i in &troops {if standing(m,i) {let _=set_order(s,i,Intent::Attack(castle),false);}}
            for _ in 0..60 {run(s,m,g,l,c,2);film.frame(s,m,g,center);}
            eprintln!("FORT surviving troops={}",troops.iter().filter(|&&i|standing(m,i)).count());

        }
        5=>{
            let gate=m.objects.iter().position(|o|o.class==class::MAGIC_GATEWAY).unwrap();
            let [gx,gy]=[m.objects[gate].x as i32,m.objects[gate].y as i32];
            let mut units=vec![];
            for j in 0..14 {
                if let Some(i)=add_near(s,m,g,l,[gx-6+j%4,gy-4+j/4],if j%3==0{4}else{3},1){units.push(i);}
            }
            for (j,&i) in units.iter().enumerate(){let _=set_order(s,i,Intent::Move([(gx-1-j as i32%3).max(1) as u16,(gy+j as i32%4).max(1) as u16]),false);}
            let center=[gx*32+60,gy*32+60];
            for j in 0..100 {run(s,m,g,l,c,1);film.frame(s,m,g,[center[0]-25+j/4,center[1]]);}
            // Opposing army approaches and fights for the same objective.
            for j in 0..12 {
                if let Some(i)=add_near(s,m,g,l,[gx+7+j%4,gy+4+j/4],if j%3==0{4}else{3},2){
                    if let Some(&enemy)=units.get(j as usize%units.len()){let _=set_order(s,i,Intent::Attack(enemy),false);}
                }
            }
            for j in 0..100 {run(s,m,g,l,c,1);film.frame(s,m,g,[center[0]+j/4,center[1]]);}
            eprintln!("GATE owner={} points={:?}",m.objects[gate].owner,s.gameplay.trial.points);
            assert!(s.gameplay.trial.points[1]>0,"gate points never increased");
        }
        _=>panic!()
    }
    film.out.flush().unwrap();assert_eq!(film.count,10*FPS);
    eprintln!("CAPTURE_OK mode={mode} frames={} width={W} height={H} fps={FPS}",film.count);
}
#[test] #[ignore]
fn capture_titles(){
    let src=PathBuf::from(std::env::var("OT_CAPTURE_ASSETS").unwrap());
    let dir=PathBuf::from(std::env::var("OT_CAPTURE_OUT").unwrap());
    crate::lang::set(crate::lang::Language::Polish);
    let a=GameAssets::open_in(&src,crate::lang::Language::Polish).unwrap();
    let font=a.font("LOCAL/FONTS/CGB_22B.FNT").unwrap();
    let body=a.font("LOCAL/FONTS/ARIAL14B_AA.FNT").unwrap();
    let list=[
      ("title","Nowe tryby gry",true),
      ("intro1","A co, gdyby Tzar miał",true),
      ("intro2","więcej trybów rozgrywki?",true),
      ("m1","Przejęcie flagi",true),
      ("m1b","Zdobywaj, eskortuj i broń flag.",false),
      ("m2","Oblężenie – obrona",true),
      ("m2b","Utrzymaj zamek przez 60 minut.",false),
      ("m3","Oblężenie – przetrwanie",true),
      ("m3b","Niekończące się fale.",false),
      ("m3c","Jak długo przetrwasz?",false),
      ("m4","Oblężenie – atak na gród",true),
      ("m4b","Zdobądź twierdzę przed upływem czasu.",false),
      ("m5","Przejmij i utrzymaj",true),
      ("m5b","Kontroluj wrota. Zdobywaj punkty.",false),
      ("end1","5 nowych trybów. Nowe wyzwania.",true),
      ("end2","Już do sprawdzenia w grze!",true)
    ];
    for (name,t,big) in list {
        let f=if big{&font}else{&body};
        let w=f.measure(t)+8;let h=f.height+6;let mut image=img(w,h);
        f.draw(&mut image.rgba,w,h,t,4,3,if big{[255,226,164]}else{[245,237,218]});
        fs::write(dir.join(format!("{name}.png")),image.to_png().unwrap()).unwrap();
    }
}
}
