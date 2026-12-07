"""TEST03: selection geometry and editor-only interaction corrections."""
from pathlib import Path
import sys
root=Path(sys.argv[1])/"src"
def once(s,a,b):
    if s.count(a)!=1: raise ValueError(f"TEST03 anchor {a[:110]!r}: {s.count(a)}")
    return s.replace(a,b,1)
p=root/"frontend/editor.rs"
s=p.read_text(encoding="utf-8")
s=once(s,"    selected:Option<u16>,group:Vec<u16>,marquee:Option<(Vec2,Vec2)>,","    selected:Option<u16>,group:Vec<u16>,marquee:Option<(Vec2,Vec2)>,\n    selection_bounds:std::collections::BTreeMap<u16,[f32;4]>,")
s=once(s,"selected:None,group:vec![],marquee:None,selected_trees:","selected:None,group:vec![],marquee:None,selection_bounds:Default::default(),selected_trees:")
s=once(s,"if let Some(p)=e.pending.take(){e.opened=Some(scene::install(w,p));}","if let Some(p)=e.pending.take(){swap_scene(w,e,p);}")
s=once(s,"fn swap_scene(w:&mut World,e:&mut Editor,p:scene::PreparedScene){",'''// The original picture's selection rectangle is already decoded from
// IMAGES.INI into ObjectVisual.bounds. Flags, shadows and effects are not
// selection geometry. For replacement Slavic units, use the actual opaque
// pixels at the renderer's world-space top-left instead of an old INI box.
fn opaque_bounds(image:&Bitmap,top_left:[f32;2])->Option<[f32;4]>{
    if image.width==0||image.height==0||image.rgba.len()!=image.width as usize*image.height as usize*4{return None;}
    let mut b=[image.width,image.height,0,0];
    for (i,p) in image.rgba.chunks_exact(4).enumerate(){
        if p[3]<32{continue;}
        let (x,y)=(i as u32%image.width,i as u32/image.width);
        b=[b[0].min(x),b[1].min(y),b[2].max(x+1),b[3].max(y+1)];
    }
    if b[2]<=b[0]||b[3]<=b[1]{return None;}
    Some([top_left[0]+b[0]as f32,top_left[1]-b[3]as f32,(b[2]-b[0])as f32,(b[3]-b[1])as f32])
}
fn selection_rects(p:&scene::PreparedScene)->std::collections::BTreeMap<u16,[f32;4]>{
    let mut result=std::collections::BTreeMap::new();
    for v in &p.objects.visuals{
        if v.tree||!matches!(v.layer,world::Layer::Body|world::Layer::Air){continue;}
        let Some(o)=p.mission.objects.get(v.object)else{continue;};
        if !copy_selectable(o)||result.contains_key(&o.id){continue;}
        let rect=if o.civilization==world::SLAVS&&world::class::is_unit(o.class){
            p.objects.images.get(v.image).and_then(|b|opaque_bounds(b,v.top_left)).unwrap_or(v.bounds)
        }else{v.bounds};
        if rect.iter().all(|v|v.is_finite())&&rect[2]>0.&&rect[3]>0.{result.insert(o.id,rect);}
    }
    result
}
fn swap_scene(w:&mut World,e:&mut Editor,p:scene::PreparedScene){
    e.selection_bounds=selection_rects(&p);''')
s=once(s,"    if e.selected.is_some_and(|id|!e.edit.state.mission.objects.iter().any(|o|o.id==id)){e.selected=None;}","""    let live=e.edit.state.mission.objects.iter().map(|o|o.id).collect::<std::collections::BTreeSet<_>>();
    e.group.retain(|id|live.contains(id));
    if e.selected.is_some_and(|id|!live.contains(&id)){e.selected=e.group.first().copied();}
    let grid=&e.edit.state.grid;
    e.selected_trees.retain(|&[x,y]|(x as usize)<grid.side&&(y as usize)<grid.side&&grid.cells[y as usize*grid.side+x as usize]>>11!=0);""")
# Select every visible object touched by the drag, rather than only the
# center of its ground cell (which can be far from tall sprites).
s=once(s,'''        e.selected=e.opened.as_ref().and_then(|s|retzar::selection::pointed(&s.mission,&s.library,&s.visuals,
            [point.x,point.y],|_,o|copy_selectable(o)).and_then(|i|s.mission.objects.get(i).map(|o|o.id)));''','''        // The native gameplay picker ignores Layer::Air. In the editor,
        // birds must be selectable and removable just like other objects.
        // Replacement units use their actual sprite rect before the old hit box.
        e.selected=e.opened.as_ref().and_then(|s|{
            s.mission.objects.iter().rev().filter(|o|copy_selectable(o)&&
                (matches!(o.class,world::class::BIRD|world::class::EAGLE)||
                o.civilization==world::SLAVS&&world::class::is_unit(o.class)))
                .find(|o|e.selection_bounds.get(&o.id).is_some_and(|&[x,y,w,h]|point.x>=x&&point.x<=x+w&&point.y>=y&&point.y<=y+h))
                .map(|o|o.id)
                .or_else(||retzar::selection::pointed(&s.mission,&s.library,&s.visuals,
                    [point.x,point.y],|_,o|copy_selectable(o)).and_then(|i|s.mission.objects.get(i).map(|o|o.id)))
        });''')
s=once(s,"fn finish_marquee(e:&mut Editor,a:Vec2,b:Vec2,size:Vec2){",'''fn project_selection_bounds([x,y,w,h]:[f32;4],center:Vec2,scale:f32,size:Vec2)->(Vec2,Vec2){
    let a=Vec2::new(size.x/2.+(x-center.x)/scale,size.y/2.-(y+h-center.y)/scale);
    (a,a+Vec2::new(w,h)/scale)
}
fn selection_intersects(a:Vec2,b:Vec2,c:Vec2,d:Vec2)->bool{
    let (a0,a1)=(a.min(b),a.max(b));
    let (b0,b1)=(c.min(d),c.max(d));
    a0.x<=b1.x&&a1.x>=b0.x&&a0.y<=b1.y&&a1.y>=b0.y
}
fn finish_marquee(e:&mut Editor,a:Vec2,b:Vec2,size:Vec2){''')
s=once(s,'''        if e.layout().map_contains(p,size)&&inside_rect(p,a,b){ids.push(o.id);}''','''        let visible=e.selection_bounds.get(&o.id).is_some_and(|&rect|{
            let (lo,hi)=project_selection_bounds(rect,e.center,e.scale,size);
            selection_intersects(a,b,lo,hi)
        });
        if visible||(e.layout().map_contains(p,size)&&inside_rect(p,a,b)){ids.push(o.id);}''')
# The marquee may leave the window; retain the last known clamped position
# until the release. Never place a brush on an outside-window release.
s=once(s,"if e.marquee.take().is_some(){e.ui_dirty=true;}if e.picking_spawn_area","""if let Some((start,end))=e.marquee{
            if right||middle_pressed{e.marquee=None;e.ui_dirty=true;}
            else if released||!held{
                e.marquee=None;
                if marquee_is_drag(start,end){e.brush=Brush::Select;finish_marquee(e,start,end,size);}
                e.ui_dirty=true;
            }
        }if e.picking_spawn_area""")
# Draw the original's unobtrusive white corner frame, not a footprint
# union. Clip individual strokes; never create fake corners at the viewport
# boundary. One physical pixel thick even at 125/150/200% Windows DPI.
a=s.index("            let mut bounds=std::collections::BTreeMap::<usize,[f32;4]>::new();")
b=s.index("\n        for &[x,y] in &e.selected_trees",a)
s=s[:a]+'''            let mut ids=e.group.clone();
            if let Some(id)=e.selected{if !ids.contains(&id){ids.push(id);}}
            for id in ids{
                if let Some(&rect)=e.selection_bounds.get(&id){
                    let (a,b)=project_selection_bounds(rect,e.center,e.scale,size);
                    draw_native_selection(&mut c,a,b,Vec2::new(left as f32,top as f32),Vec2::new(right as f32,(height-bottom)as f32));
                }
            }
        }'''+s[b:]
s=once(s,"        if let Some(scene)=&e.opened{\n            let mut ids=e.group.clone();","        if e.opened.is_some(){\n            let mut ids=e.group.clone();")
s=once(s,"fn draw_selection_corners(c:&mut Canvas,r:Rect,color:[u8;4]){",'''fn draw_native_selection(c:&mut Canvas,a:Vec2,b:Vec2,clip_a:Vec2,clip_b:Vec2){
    let [x0,y0,x1,y1]=[(a.x*c.scale.x).floor()as i32-1,(a.y*c.scale.y).floor()as i32-1,
        (b.x*c.scale.x).ceil()as i32,(b.y*c.scale.y).ceil()as i32];
    let lx=(clip_a.x*c.scale.x).ceil()as i32;
    let ly=(clip_a.y*c.scale.y).ceil()as i32;
    let hx=(clip_b.x*c.scale.x).floor()as i32;
    let hy=(clip_b.y*c.scale.y).floor()as i32;
    let w=c.image.width as i32;let h=c.image.height as i32;
    let n=((x1-x0+1).min(y1-y0+1)/4).clamp(1,5);
    let mut dot=|x:i32,y:i32|{
        if x>=lx.max(0)&&x<hx.min(w)&&y>=ly.max(0)&&y<hy.min(h){
            let i=(y*w+x)as usize*4;
            c.image.rgba[i..i+4].copy_from_slice(&[255,255,255,255]);
        }
    };
    for i in 0..n{
        for y in [y0,y1]{dot(x0+i,y);dot(x1-i,y);}
        for x in [x0,x1]{dot(x,y0+i);dot(x,y1-i);}
    }
}
#[cfg(test)]
#[test]
fn editor_selection_native_geometry(){
    let mut image=Bitmap{width:40,height:30,rgba:vec![0;40*30*4]};
    for y in 8..24{for x in 13..21{image.rgba[(y*40+x)*4+3]=255;}}
    assert_eq!(opaque_bounds(&image,[100.,200.]),Some([113.,176.,8.,16.]));
    let (a,b)=project_selection_bounds([113.,176.,8.,16.],Vec2::new(100.,180.),1.,Vec2::new(200.,100.));
    assert_eq!(a,Vec2::new(113.,38.));assert_eq!(b,Vec2::new(121.,54.));
    assert!(selection_intersects(a,b,Vec2::new(110.,40.),Vec2::new(114.,45.)));
    assert!(selection_intersects(b,a,Vec2::new(114.,45.),Vec2::new(110.,40.)));
    assert!(!selection_intersects(a,b,Vec2::ZERO,Vec2::ONE));
}
fn draw_selection_corners(c:&mut Canvas,r:Rect,color:[u8;4]){''')
# Retain a green translucent paste preview (not a green selection).
s=s.replace("Color::srgba(1.,1.,1.,0.65)","Color::srgba(0.25,1.,0.35,0.65)")
s=once(s,"OpenTzar - Edytor map i kampanii (WMP-1.8 TEST02)","OpenTzar - Edytor map i kampanii (WMP-1.8 TEST03)")
p.write_text(s,encoding="utf-8")
print("TEST03 selection and interaction overlay applied")

p=root/"world/editor_catalog/workspace.rs"
s=p.read_text(encoding="utf-8")
# Preserve owner sentinel exactly, as read by the native WMP reader. Changing
# only the record and not the object's raw data made valid neutral copies fail.
s=once(s,'''            let o=&s.mission.objects[i];let mut r=recs.get(i).ok_or("Brak rekordu WMP")?.clone();
            // The native reader normalizes owner 255 to owner 0.
            if r.payload[12]==255&&o.owner==0{r.payload[12]=0;}''','''            let o=&s.mission.objects[i];let r=recs.get(i).ok_or("Brak rekordu WMP")?.clone();
            // Retain original 255 (neutral) in the payload. MapObject.owner
            // already contains the normalized runtime value; do not rewrite it.''')
s=once(s,'''        for i in start..mission.objects.len(){let o=&mission.objects[i];if !can_move(&grid,&mission,i,[o.x,o.y]){return Err("Grupa koliduje z obiektami lub nie mieści się na terenie".into());}}''','''        for i in start..mission.objects.len(){
            let o=&mission.objects[i];
            // Same exception as single ambient bird placement. Coordinates
            // have already passed shifted_cell's exact map bounds check.
            if !matches!(o.class,class::BIRD|class::EAGLE)&&!can_move(&grid,&mission,i,[o.x,o.y]){
                return Err("Grupa koliduje z obiektami lub nie mieści się na terenie".into());
            }
        }''')
p.write_text(s,encoding="utf-8")
