from pathlib import Path
import sys,shutil
root=Path(sys.argv[1])/'src'
def edit(path,a,b):
 p=root/path
 s=p.read_text(encoding="utf8")
 assert s.count(a)==1,(a,s.count(a))
 p.write_text(s.replace(a,b),encoding="utf8")
shutil.copyfile("Online12/panel.rs",root/"panel11.rs")
edit("menu.rs","            Screen::Single => {\n                for (key, y, to) in [",'''            Screen::Single => {
                c.add(r(299,473,235,25),"Single Player - wyniki".into(),Action::RandomSize(90),Style::Button("S_SINGLEPLAYER/BTN"));
                for (key, y, to) in [''')
edit("menu.rs","            Action::RandomSize(n) if self.screen==Screen::Multiplayer => {",'''            Action::RandomSize(90) if self.screen==Screen::Single => {
                panel11::solo(&self.root,None);self.open(Screen::Multiplayer);Effect::None
            }
            Action::RandomSize(n) if self.screen==Screen::Multiplayer => {''')
edit("menu.rs","                if self.screen==Screen::Multiplayer && panel11::back(){self.dirty=true;return Ok(Effect::None);}",'''                if self.screen==Screen::Multiplayer{
                    let from=panel11::origin();
                    if !panel11::back(){
                        panel11::clear();
                        self.open(match from{1=>Screen::Single,2=>Screen::End,_=>Screen::Main});
                    }
                    self.dirty=true;return Ok(Effect::None)
                }''')
edit("gameplay.rs","pub struct Runtime {","pub struct Runtime {\n    pub solo_cheat:bool,\n    pub solo_load:bool,")
edit("gameplay.rs","        return cheats::apply(sim, m, g, lib, c, req);",'''        let result=cheats::apply(sim,m,g,lib,c,req);
        if result.is_ok(){sim.gameplay.solo_cheat=true;}
        return result;''')
edit('frontend/menu_ui.rs','    let mut scene = scene::install(world, prepared);','''    let mut scene = scene::install(world, prepared);
    if is_snapshot && let Some(s)=scene.mission.simulation.as_mut(){s.gameplay.solo_load=true;}''')
edit("frontend/gameplay.rs","        menu.open(retzar::menu::Screen::End);",'''        menu.open(retzar::menu::Screen::End);
        if retzar::online::slot()!=0{
            retzar::menu::panel11::after_match();
            menu.open(retzar::menu::Screen::Multiplayer);
        }else if won && let retzar::menu::Selection::Scenario{campaign,..}=&scene.selection
            && let Some(id)=scene.scenario_id.as_deref(){
            let mut h=blake3::Hasher::new();
            for (k,v) in &scene.source_entries{
                h.update(&(k.len() as u64).to_le_bytes());h.update(k.as_bytes());
                h.update(&(v.len() as u64).to_le_bytes());h.update(v.as_slice());
            }
            let score=sim.gameplay.score.get(&scene.mission.player()).copied().unwrap_or(0);
            let run=serde_json::json!({"Map":blake3::hash(id.as_bytes()).to_hex().to_string(),
                "Digest":h.finalize().to_hex().to_string(),"Title":scene.title.chars().filter(|c|!c.is_control()&&*c!='|').take(50).collect::<String>(),
                "Kind":if campaign.is_some(){0}else{1},"Difficulty":scene.mission.game_rules.difficulty,
                "Loaded":sim.gameplay.solo_load,"Cheats":sim.gameplay.solo_cheat,
                "Ticks":(at/retzar::gameplay::TICK_MS).max(1),"Score":score.saturating_add(50)/100,"Version":12});
            retzar::menu::panel11::solo(&menu.root,Some(run));
            menu.open(retzar::menu::Screen::Multiplayer);
        }''')
