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
            if std::env::var_os("OT_LAUNCH30").is_some(){std::process::exit(0);}
            retzar::menu::panel11::after_match(&menu.root);
            menu.open(retzar::menu::Screen::Multiplayer);
        }else if won && let retzar::menu::Selection::Scenario{campaign,..}=&scene.selection
            && let Some(id)=scene.scenario_id.as_deref(){
            let run=retzar::menu::panel11::result12(sim,&scene.mission,&scene.source_entries,&scene.title,id,campaign.is_some(),at);
            retzar::menu::panel11::solo(&menu.root,Some(run));
            menu.open(retzar::menu::Screen::Multiplayer);
        }''')

