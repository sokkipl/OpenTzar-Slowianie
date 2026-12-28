from pathlib import Path
import sys,shutil
root=Path(sys.argv[1])/'src'
here=Path(__file__).parent
def edit(path,a,b):
 p=root/path
 s=p.read_text(encoding='utf8')
 assert s.count(a)==1,(p,a,s.count(a))
 p.write_text(s.replace(a,b),encoding='utf8')
shutil.copyfile(here/'online.rs',root/'online.rs')
shutil.copyfile(here/'probe.rs',root/'bin/ot-probe.rs')
with (root/'lib.rs').open('a') as f:f.write('\npub mod online;\n')
edit('gameplay.rs','#[derive(Clone, Debug, Default)]\npub struct Request {','#[derive(Clone, Debug, Default, Serialize, Deserialize)]\npub struct Request {')
edit('gameplay.rs','    pub cheat: Option<cheats::Cheat>,','    #[serde(skip)]\n    pub cheat: Option<cheats::Cheat>,')
edit('gameplay/formations.rs','#[derive(Clone, Copy, Debug, Eq, PartialEq)]\npub enum Formation','#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]\npub enum Formation')
edit('menu.rs','w.enabled = to != Screen::Multiplayer;', 'w.enabled = true;')
edit('menu.rs','            Screen::Help | Screen::Multiplayer => {','''            Screen::Multiplayer => {
                let (x,y)=self.dialog_at();
                panel11::controls(&mut c,x,y);
            }
            Screen::Help => {''')
edit('menu.rs','"La modalità multigiocatore non è disponibile in questa versione.".into(),','String::new(),')
edit('menu.rs','            Action::Open(s) => {\n                self.open(s);','''            Action::RandomSize(n) if self.screen==Screen::Multiplayer => {
                panel11::action(n);self.dirty=true;
                Effect::None
            }
            Action::Open(s) => {
                if s==Screen::Main {crate::online::cancel();panel11::clear();}
                self.open(s);''')
edit('menu.rs','            Action::Back => {\n                if self.screen == Screen::Random','''            Action::Back => {
                if self.screen==Screen::Multiplayer && panel11::back(){self.dirty=true;return Ok(Effect::None);}
                if self.screen == Screen::Random''')
shutil.copyfile(Path("Online11/panel.rs"),root/"panel11.rs")
with (root/"menu.rs").open("a") as f:f.write('\n#[path="panel11.rs"] pub mod panel11;\n')
edit("menu.rs",'                let (title, body) = match self.screen {',"""                if self.screen==Screen::Multiplayer{
                    for (dy,text) in panel11::labels(){
                        if text.contains('|'){
                            for (v,(dx,w)) in text.split('|').zip([(53,38),(91,154),(245,54),(299,75),(374,70)]){
                                out.push(Text{rect:r(x+dx,y+dy,w,16),text:v.into(),face:Face::Small,color:if dy==75{color::GOLD}else{color::CREAM},centered:true});
                            }
                        }else{
                            out.push(Text{rect:r(x+44,y+dy,406,16),text,face:Face::Small,color:color::GOLD,centered:true});
                        }
                    }
                }
                let (title, body) = match self.screen {""")
p='frontend/menu_ui.rs'
edit(p,"        // The save page's name field takes every typed character.",r"""        if menu.screen==retzar::menu::Screen::Multiplayer {
            match &e.logical_key{
                Key::Backspace=>retzar::menu::panel11::key("\u{8}"),
                Key::Tab=>retzar::menu::panel11::key("\t"),
                Key::Enter|Key::Escape=>{},
                _=>if let Some(t)=&e.text{retzar::menu::panel11::key(t)}
            }
            menu.dirty=true;
            continue;
        }
        // The save page's name field takes every typed character.""")
edit(p,'    if !editing && keys.just_pressed(KeyCode::Escape) {',"""    if menu.screen==retzar::menu::Screen::Multiplayer {
        if keys.just_pressed(KeyCode::Escape){action=Some(Action::Back);}
        if action.is_some(){pending.0=action;}
        return;
    }
    if !editing && keys.just_pressed(KeyCode::Escape) {""")
edit(p,'pub fn apply_pending(world: &mut World) {','''pub fn apply_pending(world: &mut World) {
    static START30:std::sync::Once=std::sync::Once::new();
    if std::env::var_os("OT_LAUNCH30").is_some(){
        START30.call_once(||{
            let mut line=String::new();
            if std::io::stdin().read_line(&mut line).is_err(){std::process::exit(30);}
            let Ok(req)=serde_json::from_str::<serde_json::Value>(&line) else{std::process::exit(30)};
            let size=req["Size"].as_u64().unwrap_or(1) as usize;
            retzar::online::enter(size,req);
            world.resource_mut::<MenuState>().open(retzar::menu::Screen::Multiplayer);
        });
    }
    if retzar::menu::panel11::refresh(){world.resource_mut::<MenuState>().dirty=true;}
    if world.resource::<MenuState>().screen==retzar::menu::Screen::Multiplayer && !world.contains_resource::<LoadJob>() && retzar::online::busy() {
        let start=(|| -> Result<()> {
            let old_pos=(retzar::online::position20(),retzar::online::wait21());
            if let Some((seed,count,_))=retzar::online::poll()? {
                let selection=Selection::Random{side:retzar::online::side(),seed};
                let mut setup=retzar::online::setup(count);
                let menu=world.resource::<MenuState>();
                retzar::online::apply30(&mut setup,seed as u64,&menu.random_terrains,&menu.ai_scripts);
                world.resource_mut::<MenuState>().setup=Some(setup);
                start_load(world,selection,None)?;
            }else if (retzar::online::position20(),retzar::online::wait21())!=old_pos{world.resource_mut::<MenuState>().dirty=true;}
            Ok(())
        })();
        if let Err(e)=start {
            if std::env::var_os("OT_LAUNCH30").is_some(){std::process::exit(31);}
            retzar::online::cancel();
            let mut menu=world.resource_mut::<MenuState>();
            menu.notice=e.to_string();menu.dirty=true;
        }
    }''')
edit(p,'    let effect = world.resource_mut::<MenuState>().activate(a)?;', '''    if retzar::online::slot()!=0 && matches!(a,Action::QuickSave|Action::QuickLoad|Action::SaveSlot|Action::LoadSlot|Action::Restart|Action::NextMap|Action::Open(retzar::menu::Screen::Save|retzar::menu::Screen::Load)){
        return Err("Opcja niedostępna w LAN".into())
    }
    let effect = world.resource_mut::<MenuState>().activate(a)?;''')
edit('frontend/scene.rs','    // The mission panel shows the scenario description, as the original.', '''    let slot=retzar::online::slot();
    if slot!=0 {
        if let Some(mut sim)=mission.simulation.take(){
            retzar::online::first_view(&mut sim,&mut mission,grid.side,slot);
            mission.simulation=Some(sim);
        }
    }
    // The mission panel shows the scenario description, as the original.''')
p='frontend/gameplay.rs'
edit(p,'            let had_orders = !requests.is_empty();\n            for request in requests {','''            let had_orders = !requests.is_empty();
            let online=retzar::online::slot()!=0;
            let mut requests=requests;
            let before_frame=sim.ticks;
            if online {
                if retzar::online::watching21(){
                    requests.clear();
                    let keys=world.resource::<ButtonInput<KeyCode>>();
                    let actions=[KeyCode::F6,KeyCode::F7,KeyCode::F8,KeyCode::F9,KeyCode::F10].map(|key|keys.just_pressed(key));
                    if let Some(line)=retzar::online::controls21(&mut sim,&mut scene.mission,&mut scene.grid,&scene.library,actions,&said){
                        let now=world.resource::<Time>().elapsed_secs();
                        super::mission::post(&mut world.resource_mut::<MissionUi>(),line,now);
                    }
                }
                let catchup_start=std::time::Instant::now();
                for pass in 0..32 {
                if let Err(e)=retzar::online::frame(&mut sim,&mut scene.mission,&mut scene.grid,&scene.library,&game.gameplay,std::mem::take(&mut requests)){
                    let now=world.resource::<Time>().elapsed_secs();
                    super::mission::post(&mut world.resource_mut::<MissionUi>(),format!("Online: {e}. ESC - wyjdź z meczu"),now);
                    break;
                }
                if !retzar::online::replaying() && (pass>=3
                    || catchup_start.elapsed()>=std::time::Duration::from_millis(8)
                    || !retzar::online::buffered_live28()){break;}
                }
            }
            if online && sim.ticks!=before_frame && sim.ticks%100==0 {
                let now=world.resource::<Time>().elapsed_secs();
                super::mission::post(&mut world.resource_mut::<MissionUi>(),retzar::online::latency(),now);
            }
            for request in requests {''')
edit(p,'            script_reply(world, scene, &mut sim, &game);\n            let old = sim.ticks;\n            if !paused {','''            if !online {script_reply(world, scene, &mut sim, &game);}
            let old = if online {before_frame} else {sim.ticks};
            if !paused && !online {''')
edit(p,'if let Some(relations) = diplomacy.as_ref().filter(|relations| relations.len() == 64) {','if retzar::online::slot()==0 && let Some(relations) = diplomacy.as_ref().filter(|relations| relations.len() == 64) {')
edit(p,'        for line in &said {\n            retzar::gameplay::ai::chat','        for line in said.iter().filter(|_|retzar::online::slot()==0) {\n            retzar::gameplay::ai::chat')

edit(p,'        && sim.ticks * retzar::gameplay::TICK_MS >= at + retzar::gameplay::END_DELAY_MS','        && (retzar::online::ended() || sim.ticks * retzar::gameplay::TICK_MS >= at + retzar::gameplay::END_DELAY_MS)')

edit("menu.rs",'                        locale.label("mainscr", "multi"),','                        panel11::title(),')
edit("menu.rs",'''                let b = &self.art["S_SINGLERND/FRAME"];
                blit(out, b, whole(b), rect);''','''                let b = &self.art["S_SINGLERND/FRAME"];
                if rect.w==389 {
                    let bw=b.width as i32;
                    let h=b.height as i32;
                    let mut start=0;
                    while start<rect.w-9{
                        let offset=if start==0{0}else{9};
                        let len=(bw-9-offset).min(rect.w-9-start);
                        blit(out,b,r(offset,0,len,h),r(rect.x+start,rect.y,len,h));
                        start+=len;
                    }
                    blit(out,b,r(bw-9,0,9,h),r(rect.x+rect.w-9,rect.y,9,h));
                }else{blit(out,b,whole(b),rect);}''')

# The base engine is generated from verified archives. Apply the source diff
# outside any parent checkout so Git never ignores paths under a subdirectory.
import subprocess, tempfile
with tempfile.TemporaryDirectory() as work:
 files=['simulation.rs','gameplay/combat.rs','gameplay/movement.rs']
 (Path(work)/'gameplay').mkdir()
 for name in files:shutil.copyfile(root/name,Path(work)/name)
 patch=(here.parent/'Online25/engine.patch').read_bytes().replace(b'\r\n',b'\n')
 subprocess.run(['git','-c','core.autocrlf=false','apply','-'],cwd=work,input=patch,check=True)
 for name in files:shutil.copyfile(Path(work)/name,root/name)

