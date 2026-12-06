"""Editor RC1 corrections after public WMP-1.5, no gameplay ID changes."""
from pathlib import Path
import sys
root=Path(sys.argv[1])/"src"
p=root/"frontend/editor.rs"
def once(s,old,new):
    assert s.count(old)==1, f"Unexpected anchor {old[:120]!r}: {s.count(old)}"
    return s.replace(old,new,1)
s=p.read_text(encoding="utf-8")
# Catalogs are presentation groups; the class and civilization stay native.
a=s.index("const SHARED_UNIT_KEYS:")
b=s.index("fn tree_rows(",a)
s=s[:a]+'''const SHARED_UNIT_KEYS:&[&str]=&["catapult","hcatapult","ballista","galleon","hulk",
    "xebec","bear","messiah","cow","fishing_boat","bird","eagle","boar","wolf","raven","hen"];
// The original civilization must be used even when a foreign INI contains
// fallback artwork. Mod replacements retain their own registered IDs.
const MAGIC_UNIT_KEYS:&[(&str,u8)]=&[("bat",1),("troll",1),("carpet",2),("jinn",2),
    ("dragon",3),("leszy",4),("dwarf",0),("ork",0),("ghost",0),("skeleton",0)];
const SHARED_BUILDING_KEYS:&[&str]=&["field","wall_wood","wall_stone","gate_wood",
    "gate_stone","bridge","tower_wood","tower_wood2","tower_stone","tower_stone2",
    "tower_rocket","dummy","magicgateway","evilcastle"];
fn shared_unit(id:usize)->bool{
    world::CLASSES.get(id).is_some_and(|key|SHARED_UNIT_KEYS.contains(key))
}
fn magic_unit(id:usize)->bool{
    world::CLASSES.get(id).is_some_and(|key|MAGIC_UNIT_KEYS.iter().any(|(k,_)|k==key))
}
fn shared_building(id:usize)->bool{
    world::CLASSES.get(id).is_some_and(|key|SHARED_BUILDING_KEYS.contains(key))
}
fn shared_candidate(palette:&[(u8,usize,String)],owner_nation:u8,id:usize)->Option<&(u8,usize,String)>{
    palette.iter().find(|(n,c,_)|*c==id&&*n==owner_nation)
        .or_else(||palette.iter().find(|(_,c,_)|*c==id))
}
fn magic_candidate(palette:&[(u8,usize,String)],owner_nation:u8,id:usize,nation:u8)->Option<&(u8,usize,String)>{
    if nation==0{shared_candidate(palette,owner_nation,id)}
    else{palette.iter().find(|(n,c,_)|*c==id&&*n==nation)}
}
'''+s[b:]
s=once(s,'if matches!(id,world::class::BIRD|world::class::EAGLE){continue;}','if shared_unit(id){continue;}')
s=once(s,'(e.category==1&&shared_unit(*id))','(e.category==1&&(shared_unit(*id)||magic_unit(*id))) || (e.category==2&&shared_building(*id))')
a=s.index('        if e.category==1{\n            let open=e.expanded[0];')
b=s.index('\nconst COLORS',a)
s=s[:a]+'''        if e.category==1||e.category==2{
            let open=e.expanded[0];
            rows.push(TreeRow{label:"Wspólne".into(),level:0,group:Some(open),action:Action::Group(0),active:false});
            let owner_nation=e.edit.state.mission.kingdoms.get(e.owner.saturating_sub(1) as usize).map_or(1,|k|k.civilization);
            if open{
                let keys=if e.category==1{SHARED_UNIT_KEYS}else{SHARED_BUILDING_KEYS};
                for key in keys{
                    let Some(id)=world::CLASSES.iter().position(|k|k==key)else{continue;};
                    if matches!(id,world::class::BIRD|world::class::EAGLE|world::class::COW|26){
                        let label=match id{world::class::BIRD=>"Ptak",world::class::EAGLE=>"Orzeł",world::class::COW=>"Krowa",_=>"Niedźwiedź"};
                        let brush=Brush::Neutral(id);
                        rows.push(TreeRow{label:label.into(),level:1,group:None,action:Action::Brush(brush),active:e.brush==brush});
                    }else if let Some((n,_,label))=shared_candidate(&e.palette,owner_nation,id){
                        let brush=Brush::Place(*n,id);
                        rows.push(TreeRow{label:label.clone(),level:1,group:None,action:Action::Brush(brush),active:e.brush==brush});
                    }
                }
            }
            if e.category==1{
                // 255 is the native reserved sentinel, not a playable nation.
                let open=e.expanded[255];
                rows.push(TreeRow{label:"Magiczne".into(),level:0,group:Some(open),action:Action::Group(255),active:false});
                if open{
                    for &(key,nation) in MAGIC_UNIT_KEYS{
                        let Some(id)=world::CLASSES.iter().position(|k|*k==key)else{continue;};
                        if let Some((n,_,label))=magic_candidate(&e.palette,owner_nation,id,nation){
                            let brush=Brush::Place(*n,id);
                            rows.push(TreeRow{label:label.clone(),level:1,group:None,action:Action::Brush(brush),active:e.brush==brush});
                        }
                    }
                }
            }
        }
    }
    rows
}
#[cfg(test)]
#[test]
fn editor_shared_catalog_preserves_ids(){
    let ids:Vec<_>=SHARED_UNIT_KEYS.iter().map(|k|world::CLASSES.iter().position(|n|n==k).unwrap()).collect();
    assert_eq!(ids.len(),16);
    assert_eq!(ids.iter().copied().collect::<std::collections::BTreeSet<_>>().len(),16);
    assert!(ids.iter().all(|&id|world::class::is_unit(id)&&shared_unit(id)&&!magic_unit(id)));
    assert!(shared_unit(world::class::BIRD)&&shared_unit(world::class::EAGLE));
    assert!(shared_unit(world::class::RAVEN)&&shared_unit(world::class::HEN)&&shared_unit(world::class::BOAR)&&shared_unit(world::class::WOLF));
    assert!(!shared_unit(world::class::PEON));
    assert_eq!(SHARED_BUILDING_KEYS.len(),14);
    for key in SHARED_BUILDING_KEYS{let id=world::CLASSES.iter().position(|k|k==key).unwrap();assert!(shared_building(id)&&!shared_unit(id));}
    let p=vec![(1,19,"Euro".into()),(4,19,"Slavs".into()),(1,32,"Wrong".into()),(3,32,"Dragon".into())];
    assert_eq!(shared_candidate(&p,4,19).unwrap().0,4);
    assert_eq!(magic_candidate(&p,1,32,3).unwrap().0,3);
    assert!(magic_candidate(&p,3,32,2).is_none());
    assert!(shared_candidate(&p,3,20).is_none());
}
'''+s[b:]
# Cancel before any map coordinate, painting, drag release or movement.
a=s.index('    let point=',s.index('fn click_map('))
s=s[:a]+'''    if right{
        cancel_map_selection(w,e);
        return;
    }
'''+s[a:]
s=once(s,'    if right&&e.brush!=Brush::Select{e.brush=Brush::Select;hide_paste_preview(w,e);e.ui_dirty=true;return;}\n','')
a=s.index('    if right&&e.group.len()>1{',s.index('fn click_map('))
b=s.index('        else if left{match e.brush{',a)
s=s[:a]+'    let op=if left{match e.brush{'+s[b+len('        else if left{match e.brush{'):]
s=once(s,'fn click_map(w:&mut World','''fn cancel_map_selection(w:&mut World,e:&mut Editor){
    e.brush=Brush::Select;e.selected=None;e.group.clear();e.selected_trees.clear();
    e.drag=None;e.marquee=None;e.last_paint=None;e.pan_mode=false;e.pan_drag=None;
    hide_paste_preview(w,e);e.status="Anulowano zaznaczenie".into();e.ui_dirty=true;
}
fn click_map(w:&mut World''')
# Right-button cancellation gets priority over simultaneous left press and
# held terrain tools; do not allow the same event into edit/history.
s=once(s,'            if let Some((start,_))=e.marquee{','''            if right&&!modal{
                if e.popup.is_some(){e.popup=None;e.ui_dirty=true;}
                else{cancel_map_selection(w,e);}
                refresh_ui(w,e,size,pixels);return;
            }
            if let Some((start,_))=e.marquee{''')
s=once(s,'''            }else if right{
                if e.popup.is_some(){e.popup=None;e.ui_dirty=true;}
                else if !modal&&!mini_chrome&&in_map{if e.pan_mode{act(w,e,Action::Select,size);}else{click_map(w,e,p,size,false,true);}}
            }
''','''            }
''')
# Selected and placement outlines use a single screen-space path, no
# translucent green sprite. Separate terrain/invalid indication remains.
a=s.index('    if let Some((o,s))=selected{',s.index('fn refresh_ui('))
b=s.index('    let [width,height]=dims;',a)
s=s[:a]+'''    if let Some((o,s))=selected{
        info=format!("{} #{} | G{} | {} | HP {}/{} | {},{}",s.library.class_label(o),o.id,o.owner,race(o.civilization),o.health,o.max_health,o.x,o.y);
    }
    if let Some(mut v)=w.get_mut::<Visibility>(mark){*v=Visibility::Hidden;}
    let preview=if !e.pan_mode&&e.popup.is_none(){
        if let (Some(cell),Some(s))=(e.hover_cell,e.opened.as_ref()){
            match e.brush{
                Brush::Place(nation,class_id)=>{
                    let (sz,valid)=e.edit.placement_preview(Edit::Place{owner:e.owner,nation,class_id,cell,orientation:e.orientation},&s.library);
                    Some((cell,sz,valid))
                }
                Brush::Scenery(index)=>{
                    let (sz,valid)=e.edit.placement_preview(Edit::Scenery{index,cell},&s.library);
                    Some((cell,sz,valid))
                }
                Brush::Neutral(class_id)=>{
                    let (sz,valid)=e.edit.placement_preview(Edit::Neutral{class_id,cell,amount:e.amount},&s.library);
                    Some((cell,sz,valid))
                }
                Brush::Surface(_)|Brush::Tree=>Some(([cell[0].saturating_sub(e.radius as u16),cell[1].saturating_sub(e.radius as u16)],[(e.radius as usize)*2+1;2],true)),
                Brush::Cliff|Brush::EraseCliff|Brush::Start=>Some((cell,[1,1],true)),
                _=>None,
            }
        }else{None}
    }else{None};

'''+s[b:]
a=s.index('    // Selected group footprints')
b=s.index('        let live_area=',a)
s=s[:a]+'''    // White one-pixel corners around actual sprite bounds (not grid cells).
    let clip=|a:Vec2,b:Vec2|->Option<Rect>{
        let lo=a.min(b).max(Vec2::new(left as f32,top as f32));
        let hi=a.max(b).min(Vec2::new(right as f32-1.,(height-bottom)as f32-1.));
        (hi.x>=lo.x&&hi.y>=lo.y).then_some(Rect{x:lo.x as i32,y:lo.y as i32,w:(hi.x-lo.x).ceil()as i32+1,h:(hi.y-lo.y).ceil()as i32+1})
    };
    let screen=|x:f32,y:f32|Vec2::new(size.x/2.+(x-e.center.x)/e.scale,size.y/2.-(y-e.center.y)/e.scale);
    if e.brush==Brush::Select{
        if let Some(scene)=&e.opened{
            let mut bounds=std::collections::BTreeMap::<usize,[f32;4]>::new();
            for v in &scene.visuals{
                if v.tree||matches!(v.layer,world::Layer::Shadow){continue;}
                let Some(o)=scene.mission.objects.get(v.object)else{continue;};
                if Some(o.id)!=e.selected&&!e.group.contains(&o.id){continue;}
                let [x,y,w,h]=v.bounds;
                if w<=0.||h<=0.{continue;}
                bounds.entry(v.object).and_modify(|b|{b[0]=b[0].min(x);b[1]=b[1].min(y);b[2]=b[2].max(x+w);b[3]=b[3].max(y+h);}).or_insert([x,y,x+w,y+h]);
            }
            for [x,y,x2,y2] in bounds.into_values(){
                let a=screen(x,y2)-Vec2::splat(1.);
                let b=screen(x2,y)+Vec2::splat(1.);
                if let Some(r)=clip(a,b){draw_selection_corners(&mut c,r,[245,245,245,255]);}
            }
        }
        for &[x,y] in &e.selected_trees{
            let a=screen(x as f32*32.,-(y as f32)*32.);
            if let Some(r)=clip(a,a+Vec2::splat(32.)/e.scale){draw_selection_corners(&mut c,r,[245,245,245,255]);}
        }
        let mut outline=|r:Rect,col:[u8;4]|{for edge in [Rect{x:r.x,y:r.y,w:r.w,h:1},Rect{x:r.x,y:r.y+r.h-1,w:r.w,h:1},Rect{x:r.x,y:r.y,w:1,h:r.h},Rect{x:r.x+r.w-1,y:r.y,w:1,h:r.h}]{c.fill(edge,col);}};
'''+s[b:]
s=once(s,'    c.fill(Rect{x:0,y:0,w:width,h:top},GREY);','''    if let Some((cell,[fw,fh],valid))=preview{
        let a=screen(cell[0]as f32*32.,-(cell[1]as f32)*32.);
        if let Some(r)=clip(a,a+Vec2::new(fw as f32*32.,fh as f32*32.)/e.scale){
            draw_selection_corners(&mut c,r,if valid{[245,245,245,255]}else{[215,85,85,255]});
        }
    }
    c.fill(Rect{x:0,y:0,w:width,h:top},GREY);''')
s=once(s,'fn refresh_ui(w:&mut World','''fn draw_selection_corners(c:&mut Canvas,r:Rect,color:[u8;4]){
    if r.w<=0||r.h<=0{return;}
    let n=(r.w.min(r.h)/4).clamp(1,8);
    for x in [r.x,r.x+r.w-n]{
        for y in [r.y,r.y+r.h-1]{c.fill(Rect{x,y,w:n,h:1},color);}
    }
    for y in [r.y,r.y+r.h-n]{
        for x in [r.x,r.x+r.w-1]{c.fill(Rect{x,y,w:1,h:n},color);}
    }
}
fn refresh_ui(w:&mut World''')
# White instead of green ghost tint for pasted objects; invalid remains red.
s=s.replace('Color::srgba(0.25,1.,0.35,0.65)','Color::srgba(1.,1.,1.,0.65)')
p.write_text(s,encoding="utf-8")
# Native ambient birds have no conventional HP attributes. Keep original
# constructor values and exact record bytes instead of fabricating stats.
p=root/"world/editor_catalog/templates.rs"
s=p.read_text(encoding="utf-8")
s=once(s,'        "carpet"|"jinn"|"mosque"|"magicworkshop"=>Some(2),','        "bat"|"troll"=>Some(1),\n        "dragon"=>Some(3),\n        "carpet"|"jinn"|"mosque"|"magicworkshop"=>Some(2),')
s=once(s,'}else if o.health==0{return Err("Brak statystyk zwierzecia");}','}else if !neutral_health_allowed(class_id,o.health){return Err("Brak statystyk zwierzecia");}')
s+='''
fn neutral_health_allowed(class_id:usize,health:u16)->bool{
    health!=0||matches!(class_id,class::BIRD|class::EAGLE)
}
#[cfg(test)]
#[test]
fn editor_ambient_birds_native_zero_health_records(){
    for c in [class::BIRD,class::EAGLE]{
        assert!(neutral_health_allowed(c,0));
        let mut p=vec![0u8;56];
        p[..2].copy_from_slice(&56u16.to_le_bytes());
        p[2..4].copy_from_slice(&(class::stored_base(c)as u16).to_le_bytes());
        p[8..10].copy_from_slice(&5u16.to_le_bytes());
        p[10..12].copy_from_slice(&6u16.to_le_bytes());
        p[12]=10;
        p[14..16].copy_from_slice(&1u16.to_le_bytes());
        let r=Record{marker:0,code:code(c).unwrap(),payload:p};
        let (bytes,header)=super::records::encode(&[r.clone()],&[0;24]).unwrap();
        assert_eq!(super::records::decode(&bytes,&header).unwrap(),vec![r]);
    }
    assert!(!neutral_health_allowed(class::COW,0));
    assert!(!neutral_health_allowed(26,0));
}
'''

p.write_text(s,encoding="utf-8")
# Birds fly independently of ground collision and terrain. Keep bounds
# checks and validate serialized records via the ordinary WMP roundtrip.
p=root/"world/editor_catalog/workspace.rs"
s=p.read_text(encoding="utf-8")
s=once(s,'        (size,crate::gameplay::editor_can_move(&s.grid,&mission,lib,i,cell))','''        let ambient=matches!(mission.objects[i].class,class::BIRD|class::EAGLE);
        (size,if ambient{cell.iter().all(|&v|(v as usize)<s.grid.side)}else{crate::gameplay::editor_can_move(&s.grid,&mission,lib,i,cell)})''')
a=s.index('            Edit::Neutral{cell,..}|Edit::Scenery{cell,..}=>{')
b=s.index('            Edit::Delete',a)
section=s[a:b]
section=once(section,'if !crate::gameplay::editor_can_move(&s.grid,&expected,lib,i,cell){return Err("Pole zajete lub zly teren".into());}','''let ambient=matches!(expected.objects[i].class,class::BIRD|class::EAGLE);
                if (ambient&&!cell.iter().all(|&v|(v as usize)<s.grid.side))||(!ambient&&!crate::gameplay::editor_can_move(&s.grid,&expected,lib,i,cell)){return Err("Pole zajete lub zly teren".into());}''')
s=s[:a]+section+s[b:]
p.write_text(s,encoding="utf-8")
print("Editor correction overlay applied")
