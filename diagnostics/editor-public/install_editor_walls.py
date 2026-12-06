"""Wall line / rectangle / polygon tools using the existing native paste transaction."""
from pathlib import Path
import sys
root=Path(sys.argv[1])/"src"
def once(s,a,b):
    assert s.count(a)==1,f"Wall anchor {a[:90]!r}: {s.count(a)}"
    return s.replace(a,b,1)
p=root/"world/editor_catalog/workspace.rs"
s=p.read_text(encoding="utf-8")
s=once(s,"pub const MAX_CLIPBOARD_ITEMS:usize=4096;",'''pub const MAX_CLIPBOARD_ITEMS:usize=4096;
pub const MAX_WALL_SEGMENTS:usize=512;
/// Produce a continuous 4-connected wall chain. Every coordinate is a
/// native grid cell; never change the class IDs or geometry format.
pub fn wall_cells(vertices:&[[u16;2]],mode:u8)->EditResult<Vec<[u16;2]>>{
    if vertices.len()<2||vertices.len()>64{return Err("Wskaż od 2 do 64 punktów");}
    let mut points=vertices.to_vec();
    match mode{
        1=>{if points.len()!=2{return Err("Linia wymaga dwóch punktów");}}
        2=>{
            if points.len()!=2{return Err("Prostokąt wymaga dwóch punktów");}
            let [a,b]=[points[0],points[1]];
            points=vec![a,[b[0],a[1]],b,[a[0],b[1]],a];
        }
        3=>{
            if points.len()<3{return Err("Wielokąt wymaga co najmniej trzech punktów");}
            points.push(points[0]);
        }
        _=>return Err("Nieznany tryb murów"),
    }
    let mut seen=std::collections::BTreeSet::new();
    let mut cells=Vec::new();
    for pair in points.windows(2){
        let [mut x,mut y]=pair[0].map(i32::from);
        let [tx,ty]=pair[1].map(i32::from);
        let dx=(tx-x).abs();let dy=(ty-y).abs();
        let sx=(tx-x).signum();let sy=(ty-y).signum();
        let (mut ix,mut iy)=(0,0);
        loop{
            let cell=[x as u16,y as u16];
            if seen.insert(cell){
                if cells.len()>=MAX_WALL_SEGMENTS{return Err("Odcinek przekracza 512 segmentów");}
                cells.push(cell);
            }
            if x==tx&&y==ty{break;}
            if ix<dx&&(iy>=dy||(2*ix+1)*i64::from(dy)<= (2*iy+1)*i64::from(dx)){
                x+=sx;ix+=1;
            }else{y+=sy;iy+=1;}
        }
    }
    Ok(cells)
}
#[cfg(test)]
#[test]
fn editor_wall_path_connected_and_unique(){
    let line=wall_cells(&[[2,2],[9,5]],1).unwrap();
    assert_eq!(line.first(),Some(&[2,2]));assert_eq!(line.last(),Some(&[9,5]));
    assert_eq!(line.len(),11);
    for p in line.windows(2){assert_eq!(p[0][0].abs_diff(p[1][0])+p[0][1].abs_diff(p[1][1]),1);}
    let rect=wall_cells(&[[2,2],[5,4]],2).unwrap();
    assert_eq!(rect.len(),10);assert!(!rect.contains(&[3,3]));
    let polygon=wall_cells(&[[1,1],[5,1],[3,4]],3).unwrap();
    assert_eq!(polygon.iter().collect::<std::collections::BTreeSet<_>>().len(),polygon.len());
    assert!(wall_cells(&[[0,0],[600,0]],1).is_err());
}'''.replace('(2*ix+1)*i64::from(dy)<= (2*iy+1)*i64::from(dx)','i64::from(2*ix+1)*i64::from(dy)<= i64::from(2*iy+1)*i64::from(dx)'))
s=once(s,"    pub fn propose_paste(&self,clip:&Clipboard,to:[u16;2],lib:&ObjectLibrary)->crate::Result<(State,Vec<u16>)>{",'''    pub fn propose_wall_batch(&self,owner:u8,nation:u8,class_id:usize,cells:&[[u16;2]],lib:&ObjectLibrary)->crate::Result<(State,Vec<u16>)>{
        if !matches!(class_id,class::WALL_WOOD|class::WALL_STONE)||cells.is_empty()||cells.len()>MAX_WALL_SEGMENTS{
            return Err("Nieprawidłowy odcinek muru".into());
        }
        let mut mission=self.state.mission.clone();
        let mut clip=Clipboard{anchor:cells[0],objects:vec![],records:vec![],trees:vec![],inventory:vec![]};
        let mut seen=std::collections::BTreeSet::new();
        for &cell in cells{
            if !seen.insert(cell)||cell.iter().any(|&v|v as usize>=self.state.grid.side){return Err("Nieprawidłowe pole muru".into());}
            let (o,r)=templates::create_oriented_for_nation(lib,&mission,owner,nation,class_id,cell,0,templates::nation_class_allowed)?;
            mission.objects.push(o.clone());clip.objects.push(o);clip.records.push(r);
        }
        // Reuse the exact final-layout collision check, wall adjacency,
        // new IDs, WMP re-read, and all-or-nothing transaction of Ctrl+V.
        self.propose_paste(&clip,clip.anchor,lib)
    }
    pub fn propose_paste(&self,clip:&Clipboard,to:[u16;2],lib:&ObjectLibrary)->crate::Result<(State,Vec<u16>)>{''')
p.write_text(s,encoding="utf-8")
p=root/"frontend/editor.rs"
s=p.read_text(encoding="utf-8")
s=once(s,"    MoveGroup,FocusSearch,","    WallMode,WallFinish,MoveGroup,FocusSearch,")
s=once(s,"    group_move:bool,","    wall_mode:u8,wall_points:Vec<[u16;2]>,\n    group_move:bool,")
s=once(s,"        group_move:false,","        wall_mode:0,wall_points:vec![],\n        group_move:false,")
s=once(s,"    let before=e.layout();","""    let before=e.layout();
    if matches!(a,Action::New|Action::Open|Action::Select|Action::Tab(_)|Action::Brush(_)|Action::OwnerPick(_)|Action::Owner(_)|Action::Category|Action::Pan|Action::Undo|Action::Redo|Action::WallMode|Action::Paste|Action::DuplicateSelection){e.wall_points.clear();}""")
s=once(s,"        Action::MoveGroup=>{","""        Action::WallMode=>{
            e.wall_mode=(e.wall_mode+1)%4;
            e.status=format!("Mur: {}. LPM wybiera punkty, Enter kończy wielokąt, PPM anuluje.",wall_mode_label(e.wall_mode));
        }
        Action::WallFinish=>{
            if e.wall_mode==3&&e.wall_points.len()>=3{
                let points=e.wall_points.clone();commit_wall(w,e,&points);
            }
        }
        Action::MoveGroup=>{""")
s=once(s,"        for a in actions{act(w,e,a,size);if e.opening.is_some(){return;}}","        actions.retain(|a|!matches!(a,Action::WallFinish)||(e.wall_mode==3&&e.wall_points.len()>=3&&wall_brush(e.brush).is_some()));\n        for a in actions{act(w,e,a,size);if e.opening.is_some(){return;}}")
s=once(s,"        if keys.just_pressed(KeyCode::Delete)","        if keys.just_pressed(KeyCode::Enter){a.push(Action::WallFinish);}\n        if keys.just_pressed(KeyCode::Delete)")
s=once(s,"fn cancel_map_selection(w:&mut World,e:&mut Editor){","fn cancel_map_selection(w:&mut World,e:&mut Editor){\n    e.wall_points.clear();")
s=once(s,"fn click_map(w:&mut World,e:&mut Editor","""fn wall_mode_label(mode:u8)->&'static str{
    match mode{1=>"Linia",2=>"Prostokąt",3=>"Wielokąt",_=>"Pojedynczy"}
}
fn wall_brush(b:Brush)->Option<(u8,usize)>{
    match b{Brush::Place(n,c) if matches!(c,world::class::WALL_WOOD|world::class::WALL_STONE)=>Some((n,c)),_=>None}
}
fn commit_wall(w:&mut World,e:&mut Editor,points:&[[u16;2]]){
    let result=(||->Result<_>{
        let (nation,class_id)=wall_brush(e.brush).ok_or("Wybierz mur z katalogu")?;
        let cells=world::editor_catalog::workspace::wall_cells(points,e.wall_mode)?;
        let s=e.opened.as_ref().ok_or("Brak sceny")?;
        let (next,ids)=e.edit.propose_wall_batch(e.owner,nation,class_id,&cells,&s.library)?;
        let rendered=prepare(&e.assets,&next,&e.stem)?;
        Ok((next,ids,rendered))
    })();
    match result{
        Ok((next,ids,rendered))=>{
            e.edit.commit(next);swap_scene(w,e,rendered);
            e.wall_points.clear();e.dirty=true;e.selected=None;e.group.clear();
            e.status=format!("Zbudowano {} segmentów muru. Ctrl+Z cofa całość.",ids.len());
        }
        Err(err)=>e.status=format!("Odrzucono cały mur: {err}"),
    }
    e.ui_dirty=true;
}
fn click_map(w:&mut World,e:&mut Editor""")
s=once(s,"    let cell=[x as u16,y as u16];\n    if left&&e.group_move{","""    let cell=[x as u16,y as u16];
    if left&&e.wall_mode!=0&&wall_brush(e.brush).is_some(){
        if e.wall_points.is_empty(){
            e.wall_points.push(cell);e.status="Początek muru. Wskaż kolejny punkt.".into();
        }else if e.wall_mode==3{
            if e.wall_points.len()<64&&e.wall_points.last()!=Some(&cell){e.wall_points.push(cell);}
            e.status=format!("Wielokąt: {} punktów. Enter zamyka, PPM anuluje.",e.wall_points.len());
        }else{
            let points=[e.wall_points[0],cell];commit_wall(w,e,&points);
        }
        e.ui_dirty=true;return;
    }
    if left&&e.group_move{""")
# Draw a lightweight candidate preview. Final collision validation is
# performed against the whole arrangement, never only individual cells.
s=once(s,"    if let Some((cell,[fw,fh],valid))=preview{","""    let wall_preview=if e.wall_mode!=0&&wall_brush(e.brush).is_some()&&!e.wall_points.is_empty()&&!e.pan_mode{
        let mut points=e.wall_points.clone();
        if let Some(cell)=e.hover_cell{if points.last()!=Some(&cell)&&points.len()<64{points.push(cell);}}
        if points.len()>=2{
            world::editor_catalog::workspace::wall_cells(&points,if e.wall_mode==3&&points.len()==2{1}else{e.wall_mode}).ok()
        }else{Some(points)}
    }else{None};
    if let Some(ref cells)=wall_preview{
        for &[x,y] in cells{
            let a=screen(x as f32*32.,-(y as f32)*32.);
            if let Some(r)=clip(a,a+Vec2::splat(32.)/e.scale){draw_selection_corners(&mut c,r,[245,245,245,255]);}
        }
    }else if let Some((cell,[fw,fh],valid))=preview{""")
s=once(s,"    }else{\n        c.text(8,opt+3,panel-16,&format!(\"{} | R:{}\",label_brush(e),e.orientation),BLACK);","""    }else if wall_brush(e.brush).is_some(){
        c.button(Rect{x:5,y:opt,w:panel-10,h:22},&format!("Mur: {} (zmień tryb)",wall_mode_label(e.wall_mode)),Action::WallMode,false);
    }else{
        c.text(8,opt+3,panel-16,&format!("{} | R:{}",label_brush(e),e.orientation),BLACK);""")
# Also clear stale wall points when a document is replaced.
s=once(s,"    e.edit=doc;e.stem=stem;e.dirty=dirty;","    e.wall_points.clear();e.edit=doc;e.stem=stem;e.dirty=dirty;")
p.write_text(s,encoding="utf-8")
print("Wall construction overlay applied")
