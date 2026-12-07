"""F5 playtest: exact unsaved snapshot and normal game setup in a separate process."""
from pathlib import Path
import sys
root=Path(sys.argv[1])/"src"
def once(s,a,b):
    assert s.count(a)==1,f"Playtest anchor {a[:110]!r}: {s.count(a)}"
    return s.replace(a,b,1)
p=root/"scenario.rs"
s=p.read_text(encoding="utf-8")
s+='''
// Only the editor child process receives this path. Never add temporary
// playtests to the normal list of custom maps.
impl ScenarioCatalog {
    pub fn append_editor_playtest(&mut self,root:&Path,path:&Path)->Result<usize>{
        let dir=std::fs::canonicalize(root.join("editor-playtest"))?;
        let path=std::fs::canonicalize(path)?;
        if path.parent()!=Some(dir.as_path())||
            !path.file_name().and_then(|n|n.to_str()).is_some_and(|s|s.starts_with("ot-playtest-")&&s.ends_with(".wmp")){
            return Err("Nieprawidłowa ścieżka kopii testowej".into());
        }
        let container=Container::open(&path)?;
        let mut item=scenario(&container,&path,None,true)?;
        item.id=format!("editor-playtest::{}",path.file_name().unwrap_or_default().to_string_lossy());
        item.title="TEST MAPY – kopia robocza".into();
        let index=self.missions.len();
        self.missions.push(item);
        Ok(index)
    }
}
'''
p.write_text(s,encoding="utf-8")
p=root/"menu.rs"
s=p.read_text(encoding="utf-8")
s=once(s,"        menu.heroes_taken = 0;\n        Ok(menu)",'''        menu.heroes_taken = 0;
        if let Some(path)=std::env::var_os("OT_EDITOR_PLAYTEST_MAP"){
            menu.custom=menu.catalog.append_editor_playtest(root,Path::new(&path))?;
            menu.open(Screen::Missions);
            menu.activate(Action::Setup)?;
            menu.notice="Test mapy z edytora. Zmiany w grze nie zmieniają mapy roboczej.".into();
        }
        Ok(menu)''')
p.write_text(s,encoding="utf-8")
p=root/"frontend/editor.rs"
s=p.read_text(encoding="utf-8")
s=once(s,"    SaveTemplate,LoadTemplate,WallMode,","    Playtest,SaveTemplate,LoadTemplate,WallMode,")
s=once(s,"    wall_mode:u8,wall_points:Vec<[u16;2]>,","    playtest:Option<PlaytestRun>,\n    wall_mode:u8,wall_points:Vec<[u16;2]>,")
s=once(s,"        wall_mode:0,wall_points:vec![],","        playtest:None,\n        wall_mode:0,wall_points:vec![],")
s=once(s,'("Zapisz jako...",Action::SaveAs),','("Zapisz jako...",Action::SaveAs),("Testuj mapę\\tF5",Action::Playtest),')
s=once(s,"        Action::SaveTemplate=>","        Action::Playtest=>start_playtest(w,e),\n        Action::SaveTemplate=>")
s=once(s,"        if keys.just_pressed(KeyCode::Delete)","        if keys.just_pressed(KeyCode::F5){a.push(Action::Playtest);}\n        if keys.just_pressed(KeyCode::Delete)")
s=once(s,"        let e=&mut *e;\n        // Consume keyboard","""        let e=&mut *e;
        poll_playtest(e);
        // Consume keyboard""")
s=once(s,"fn template_dialog(w:&mut World,e:&mut Editor,save:bool){",'''struct PlaytestRun{
    child:std::process::Child,
    snapshot:PathBuf,
}
impl Drop for PlaytestRun{
    fn drop(&mut self){
        // Closing the editor must not invalidate a still-running test.
        if self.child.try_wait().is_ok_and(|s|s.is_some()){let _=fs::remove_file(&self.snapshot);}
    }
}
fn playtest_args(args:impl IntoIterator<Item=std::ffi::OsString>)->Vec<std::ffi::OsString>{
    let mut args=args.into_iter().peekable();
    let mut out=Vec::new();
    while let Some(arg)=args.next(){
        if arg=="--editor"{
            if args.peek().is_some_and(|p|!p.to_string_lossy().starts_with("--")){args.next();}
        }else{out.push(arg);}
    }
    out
}
fn poll_playtest(e:&mut Editor){
    let result=e.playtest.as_mut().map(|p|p.child.try_wait());
    match result{
        Some(Ok(Some(status)))=>{
            e.playtest.take();e.status=if status.success(){"Test zakończony. Mapa i historia bez zmian.".into()}else{format!("Gra testowa zakończyła się błędem: {status}")};
            e.ui_dirty=true;
        }
        Some(Err(err))=>{e.status=format!("Nie można sprawdzić procesu testowego: {err}");e.ui_dirty=true;}
        _=>{}
    }
}
fn start_playtest(w:&mut World,e:&mut Editor){
    poll_playtest(e);
    if e.playtest.is_some(){e.status="Test już działa w osobnym oknie.".into();e.ui_dirty=true;return;}
    let result=(||->Result<PlaytestRun>{
        let root=e.output.parent().ok_or("Brak folderu użytkownika")?;
        writable_dir(e,root)?;
        let dir=root.join("editor-playtest");
        fs::create_dir_all(&dir)?;writable_dir(e,&dir)?;
        let stamp=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_nanos();
        let path=dir.join(format!("ot-playtest-{}-{stamp}.wmp",std::process::id()));
        // Does not call the editor Save command, clear dirty, change history,
        // alter the source path, or include temporary preview objects.
        e.edit.save_as(&path)?;
        let path=fs::canonicalize(&path)?;
        let child=std::process::Command::new(std::env::current_exe()?)
            .args(playtest_args(std::env::args_os().skip(1)))
            .env("OT_EDITOR_PLAYTEST_MAP",&path)
            .spawn();
        match child{
            Ok(child)=>Ok(PlaytestRun{child,snapshot:path}),
            Err(err)=>{let _=fs::remove_file(&path);Err(err.into())}
        }
    })();
    match result{
        Ok(run)=>{
            e.playtest=Some(run);e.status="Uruchomiono test: wybierz gracza i rozpocznij w oknie gry.".into();
        }
        Err(err)=>{e.status=format!("Test mapy: {err}");file_dialog::error(file_dialog::owner(w),&e.status);}
    }
    e.ui_dirty=true;
}
#[cfg(test)]
#[test]
fn editor_playtest_preserves_source_arguments(){
    use std::ffi::OsString;
    let input=["--source","D:/Tzar","--editor","C:/maps/mapa.wmp","--windowed"].map(OsString::from);
    assert_eq!(playtest_args(input),["--source","D:/Tzar","--windowed"].map(OsString::from));
    let input=["--editor","--source","D:/Tzar"].map(OsString::from);
    assert_eq!(playtest_args(input),["--source","D:/Tzar"].map(OsString::from));
}
fn template_dialog(w:&mut World,e:&mut Editor,save:bool){''')
p.write_text(s,encoding="utf-8")
# The child owns a cleanup guard even if the original editor is closed.
p=root/"main.rs"
s=p.read_text(encoding="utf-8")
anchor="fn run(locations: &Locations, args: &[String]) -> Result<()> {"
s=once(s,anchor,anchor+'''
    struct EditorTestCleanup(std::path::PathBuf);
    impl Drop for EditorTestCleanup{
        fn drop(&mut self){let _=std::fs::remove_file(&self.0);}
    }
    // Only delete a canonical file in the dedicated test directory; the
    // normal editor document is never accepted as a cleanup target.
    let _editor_test_cleanup=std::env::var_os("OT_EDITOR_PLAYTEST_MAP")
        .and_then(|p|std::fs::canonicalize(p).ok())
        .filter(|p|std::fs::canonicalize(locations.root.join("editor-playtest")).ok().is_some_and(|dir|p.parent()==Some(dir.as_path())))
        .filter(|p|p.file_name().and_then(|s|s.to_str()).is_some_and(|s|s.starts_with("ot-playtest-")&&s.ends_with(".wmp")))
        .map(EditorTestCleanup);
''')
p.write_text(s,encoding="utf-8")
print("Isolated playtest overlay applied")
