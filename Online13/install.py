from pathlib import Path
import shutil,sys
root=Path(sys.argv[1])/'src'
def edit(path,a,b):
 p=root/path
 s=p.read_text(encoding="utf8")
 assert s.count(a)==1,(a,s.count(a))
 p.write_text(s.replace(a,b),encoding="utf8")
shutil.copyfile("Online13/record.rs",root/"record13.rs")
with (root/'lib.rs').open('a') as f:f.write('\npub mod record13;\n')
edit('gameplay.rs','    pub solo_load:bool,','''    pub solo_load:bool,
    pub previous14:Vec<serde_json::Value>,
    pub recording13:bool,
    pub bytes13:usize,
    pub events13:Vec<(u64,String)>,
    pub end13:Option<(String,u64)>,''')
edit('gameplay.rs','        step(sim, m, g, lib, c, diplomacy);','''        step(sim, m, g, lib, c, diplomacy);
        crate::record13::seal(sim,m);''')
edit('frontend/scene.rs','    let mut objects = library.build(assets, &mission, grid.side)?;','''    if scenario_id.is_some() && let Some(s)=mission.simulation.as_mut(){
        s.gameplay.recording13=true;
    }
    let mut objects = library.build(assets, &mission, grid.side)?;''')
p='frontend/gameplay.rs'
edit(p,'            scene.mission.diplomacy.clone_from(relations);','''            if &scene.mission.diplomacy!=relations{
                retzar::record13::record(&mut sim,format!("dip:{}",serde_json::json!(relations)));
            }
            scene.mission.diplomacy.clone_from(relations);''')
edit(p,'            retzar::gameplay::ai::chat(&mut sim, &scene.mission, line);','''            if retzar::gameplay::ai::chat_command(line){
                if retzar::record13::allowed_ai(line,&scene.mission){retzar::record13::record(&mut sim,format!("ai:{line}"));}
                else{sim.gameplay.recording13=false;}
            }
            retzar::gameplay::ai::chat(&mut sim, &scene.mission, line);''')
edit(p,'                // The cheat panel\'s commands have no marker and no voice.','''                if result.is_ok() && sim.gameplay.recording13 && request.order!="cheat"{
                    if let Ok(data)=serde_json::to_string(&request){retzar::record13::record(&mut sim,data);}
                    else{sim.gameplay.recording13=false;}
                }
                // The cheat panel's commands have no marker and no voice.''')
edit(p,'        retzar::gameplay::answer(','''        retzar::record13::record(sim,format!("answer:{}",answer.unwrap_or(0)));
        retzar::gameplay::answer(''')
edit(p,'        retzar::gameplay::close_window(sim, &mut scene.mission);','''        retzar::record13::record(sim,"close".into());
        retzar::gameplay::close_window(sim, &mut scene.mission);''')
p="panel11.rs"
edit(p,'            let run=serde_json::json!','            let mut run=serde_json::json!')
edit(p,'"Version":12});','''"Version":13});
            if sim.gameplay.recording13 && let Some((hash,points))=&sim.gameplay.end13{
                run["Score"]=json!(points);
                run["Proof"]=json!({"State":hash,"Events":sim.gameplay.events13,"Previous":sim.gameplay.previous14});
            }''')
edit(p,'  send(u,"submit",json!({"Run":v}));','''  let mut run=v;
  let proof=run.as_object_mut().and_then(|o|o.remove("Proof")).unwrap_or(Value::Null);
  send(u,"submit",json!({"Run":run,"Proof":proof}));''')
edit(p,'if let Some(run)=u.local.get(u.record).cloned(){send(u,"records"', 'if let Some(mut run)=u.local.get(u.record).cloned(){if let Some(o)=run.as_object_mut(){o.remove("Proof");}send(u,"records"')
edit(p,'    c.set_read_timeout(Some(std::time::Duration::from_secs(30)))?;\n    writeln!(c,"{req}")?;', '''    c.set_read_timeout(Some(std::time::Duration::from_secs(155)))?;
    c.set_write_timeout(Some(std::time::Duration::from_secs(15)))?;
    let proof=req.as_object_mut().and_then(|o|o.remove("Proof")).filter(|v|!v.is_null());
    let bytes=if let Some(v)=proof{serde_json::to_vec(&v)?}else{vec![]};
    if bytes.len()>2_000_000{return Ok(json!({"Message":"Powtórka przekracza limit"}))}
    req["Bytes"]=json!(bytes.len());
    writeln!(c,"{req}")?;
    c.write_all(&bytes)?;''')
edit(p,'if u.rx.is_some(){return vec![(125,"Łączenie z serwerem...".into())]}','''if u.rx.is_some(){return vec![(125,if u.page==10{"Sprawdzanie wyniku na serwerze..."}else{"Łączenie z serwerem..."}.into())]}''')
edit(p,'u.local.insert(0,v);u.local.truncate(100);','''u.local.insert(0,v);u.local.truncate(100);''')

p='frontend/menu_ui.rs'
edit(p,'pub struct CarryOver {','pub struct CarryOver {\n    previous14:Option<Vec<serde_json::Value>>,')
edit(p,'    let carry = CarryOver {','''    let previous14=(||{
        let id=scene.scenario_id.as_deref()?;
        let (true,at)=sim.gameplay.script.over? else{return None};
        let mut run=retzar::menu::panel11::result12(sim,&scene.mission,&scene.source_entries,&scene.title,id,true,at);
        let mut proof=run.as_object_mut()?.remove("Proof")?;
        let mut prev=proof.as_object_mut()?.remove("Previous")?.as_array()?.clone();
        if prev.len()>=24||run["Cheats"]==true{return None}
        prev.push(serde_json::json!({"Run":run,"Proof":proof}));
        (serde_json::to_vec(&prev).ok()?.len()<1500000).then_some(prev)
    })();
    let carry = CarryOver {
        previous14,''')
edit(p,'            sim.gameplay.script.variables.kept = carry.kept;','''            sim.gameplay.script.variables.kept = carry.kept;
            if let Some(chain)=carry.previous14{
                sim.gameplay.solo_load|=chain.iter().any(|x|x["Run"]["Loaded"]==true);
                sim.gameplay.previous14=chain;
            }else{sim.gameplay.recording13=false;}''')
edit("menu.rs",'        art.insert("CLEAN".into(), clean);','''        art.insert("CLEAN".into(), clean);
        let faces=Bitmap::decode_png(include_bytes!("portraits174.png"))?;
        for (i,row) in [16u32,12,18,11].into_iter().enumerate(){
            art.insert(format!("PROFILE{i}"),faces.crop(0,48*row,48,48)?);
        }''')
edit("menu.rs",'            // 0x44a1e6:', '''            if menu.screen==Screen::Multiplayer&&let Some(i)=panel11::avatar16(){
                let face=&self.art[&format!("PROFILE{i}")];
                blit(&mut out,face,whole(face),r(x+78,y+123,48,48));
            }
            // 0x44a1e6:''')
