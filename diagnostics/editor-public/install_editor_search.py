"""Live catalogue search on the WMP-1.6 editor overlay."""
from pathlib import Path
import sys
p=Path(sys.argv[1])/"src/frontend/editor.rs"
s=p.read_text(encoding="utf-8")
def once(old,new):
    global s
    assert s.count(old)==1, f"Search anchor {old[:100]!r}: {s.count(old)}"
    s=s.replace(old,new,1)
once("    Open,New,Save,SaveAs,CampaignEditor,","    FocusSearch,ClearSearch,SearchPick(Brush,u8),Open,New,Save,SaveAs,CampaignEditor,")
once("    workspace_width:i32,workspace_right:bool,resize_workspace:bool,locator_offset:usize,","""    workspace_width:i32,workspace_right:bool,resize_workspace:bool,locator_offset:usize,
    search_query:String,search_focus:bool,
    search_keys:bevy::ecs::message::MessageCursor<bevy::input::keyboard::KeyboardInput>,""")
once("        workspace_width:PANEL,workspace_right:false,resize_workspace:false,locator_offset:0,","""        workspace_width:PANEL,workspace_right:false,resize_workspace:false,locator_offset:0,
        search_query:String::new(),search_focus:false,search_keys:Default::default(),""")
once('2=>vec![("Pasek narzędzi",Action::ToggleToolbar),','2=>vec![("Szukaj w katalogu\\tCtrl+F",Action::FocusSearch),("Pasek narzędzi",Action::ToggleToolbar),')
once("    match a{\n        Action::Pan=>{","""    match a{
        Action::FocusSearch=>{e.show_workspace=true;e.search_focus=true;e.scroll=0;e.status="Wpisz nazwę obiektu. Enter kończy wpisywanie, Esc czyści.".into();}
        Action::ClearSearch=>{e.search_query.clear();e.search_focus=false;e.scroll=0;}
        Action::SearchPick(b,category)=>{e.search_focus=false;act(w,e,Action::Tab(category),size);act(w,e,Action::Brush(b),size);}
        Action::Pan=>{""")
once("        if ctrl&&keys.just_pressed(KeyCode::KeyS)","        if ctrl&&keys.just_pressed(KeyCode::KeyF){a.push(Action::FocusSearch);}\n        if ctrl&&keys.just_pressed(KeyCode::KeyS)")
once("    let (left,right,held,released,middle_pressed,middle_held,alt,ctrl,actions,pan)={","    let (left,right,held,released,middle_pressed,middle_held,alt,ctrl,mut actions,mut pan)={")
once("        let e=&mut *e;\n        if let Some(job)=&e.opening{","""        let e=&mut *e;
        // Consume keyboard messages even outside search; stale keystrokes must
        // never be replayed when Ctrl+F is pressed. Bevy supplies Unicode text.
        let typing=e.search_focus;
        let mut changed=false;
        if let Some(events)=w.get_resource::<bevy::ecs::message::Messages<bevy::input::keyboard::KeyboardInput>>(){
            for event in e.search_keys.read(events){
                if !typing||event.state!=bevy::input::ButtonState::Pressed{continue;}
                match event.key_code{
                    KeyCode::Escape=>{e.search_query.clear();e.search_focus=false;changed=true;break;}
                    KeyCode::Enter|KeyCode::NumpadEnter=>{e.search_focus=false;changed=true;break;}
                    KeyCode::Backspace=>{e.search_query.pop();changed=true;}
                    KeyCode::KeyA if ctrl&&!alt=>{e.search_query.clear();changed=true;}
                    _ if !ctrl||alt=>if let Some(value)=&event.text{
                        for ch in value.chars().filter(|c|!c.is_control()){
                            if e.search_query.chars().count()<100{e.search_query.push(ch);changed=true;}
                        }
                    },
                    _=>{}
                }
            }
        }
        if typing{actions.clear();pan=Vec2::ZERO;}
        if right&&e.search_focus{e.search_focus=false;e.ui_dirty=true;}
        if changed{e.scroll=0;e.ui_dirty=true;}
        if left&&e.search_focus{
            let l=e.layout();
            if !cursor.is_some_and(|p|l.panel_contains(p,size)&&p.y<(l.top+30)as f32){
                e.search_focus=false;e.ui_dirty=true;
            }
        }
        if let Some(job)=&e.opening{""")
# Reuse the real catalogue tree, not a second registry. Expanding only in
# search mode preserves the user's previous open/collapsed groups.
a=s.index("fn tree_rows(e:&Editor)->Vec<TreeRow>{")
b=s.index("\n#[cfg(test)]",a)
tree=s[a:b]
tree=tree.replace("fn tree_rows(e:&Editor)->Vec<TreeRow>{","fn tree_rows_for(e:&Editor,category:u8,searching:bool)->Vec<TreeRow>{",1).replace("e.category","category")
for old in ["let open=e.terrain_groups[i];","let open=e.expanded.get(nation as usize).copied().unwrap_or(false);","let open=e.expanded[0];","let open=e.expanded[255];"]:
    assert tree.count(old)==1, old
    tree=tree.replace(old,old[:-1]+"||searching;")
s=s[:a]+tree+'''
fn search_key(s:&str)->String{
    s.to_lowercase().chars().map(|c|match c{
        'ą'=>'a','ć'=>'c','ę'=>'e','ł'=>'l','ń'=>'n','ó'=>'o','ś'=>'s','ź'|'ż'=>'z',other=>other
    }).collect()
}
fn tree_rows(e:&Editor)->Vec<TreeRow>{
    let query=search_key(e.search_query.trim());
    if query.is_empty(){return tree_rows_for(e,e.category,false);}
    let terms=query.split_whitespace().collect::<Vec<_>>();
    let mut results=Vec::new();
    for (category,section) in [(1,"Jednostki"),(2,"Budynki"),(3,"Przedmioty"),(0,"Teren")]{
        let mut group=String::new();
        for mut row in tree_rows_for(e,category,true){
            if row.group.is_some(){group=row.label;continue;}
            let key=search_key(&format!("{} {} {}",row.label,group,section));
            if terms.iter().all(|term|key.contains(*term)){
                row.label=if group.is_empty(){format!("{} · {}",row.label,section)}else{format!("{} · {}",row.label,group)};
                row.level=0;
                row.action=match row.action{Action::Brush(b)=>Action::SearchPick(b,category),other=>other};
                results.push(row);
            }
        }
    }
    results
}
#[cfg(test)]
#[test]
fn editor_catalog_search_normalizes_polish(){
    assert_eq!(search_key("CIĘŻKA ŁÓDŹ Śląsk Żółć"),"ciezka lodz slask zolc");
    assert_eq!(search_key("Słowianie"),"slowianie");
}
'''+s[b:]
once("    let tree_top=top+5;","""    let search_rect=Rect{x:5,y:top+4,w:panel-32,h:24};
    let label=if e.search_query.is_empty(){"Szukaj obiektów (Ctrl+F)"}else{e.search_query.as_str()};
    c.button(search_rect,label,Action::FocusSearch,e.search_focus);
    c.button(Rect{x:panel-25,y:top+4,w:19,h:24},"×",Action::ClearSearch,false);
    let tree_top=top+33;""")
once('    if e.category==3&&rows.is_empty(){c.text(10,tree_top+4,panel-35,"Brak zarejestrowanych obiektów modów.",BLACK);}','''    if !e.search_query.trim().is_empty()&&rows.is_empty(){c.text(10,tree_top+4,panel-35,"Brak wyników",BLACK);}
    else if e.category==3&&rows.is_empty(){c.text(10,tree_top+4,panel-35,"Brak zarejestrowanych obiektów modów.",BLACK);}''')
# The search field is always on top of the catalogue, never over the map.
# Selecting a result uses exactly the existing Brush action.
once('Action::Brush(b)=>{e.brush=b;','Action::Brush(b)=>{e.search_focus=false;e.brush=b;')
p.write_text(s,encoding="utf-8")
print("Live search overlay applied")
