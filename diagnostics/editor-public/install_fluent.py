"""Apply the approved editor-only polish to the pinned RC1 assembly.
Fails closed if a source anchor changed. No game class IDs or WMP records edited.
"""
from pathlib import Path
import sys
root=Path(sys.argv[1])
editor=root/"src/frontend/editor.rs"
font=root/"src/frontend/editor/ui_font.rs"
def once(s,old,new):
    assert s.count(old)==1, f"Unexpected source anchor: {old[:100]!r} ({s.count(old)})"
    return s.replace(old,new,1)
s=editor.read_text(encoding="utf-8")
s=once(s,"const TOP:i32=52;", "const TOP:i32=52;\nconst TREE_ROW:i32=22;")
s=once(s,"fn tree_rows(e:&Editor)->Vec<TreeRow>{",'''// Presentation only. Class IDs, WMP payloads and nation-specific runtime
// construction are unchanged. The owner nation wins when it has the class.
const SHARED_UNIT_KEYS:&[&str]=&["catapult","hcatapult","ballista","galleon","hulk",
    "xebec","bear","dwarf","ork","ghost","skeleton","messiah","cow","fishing_boat",
    "bird","eagle"];
fn shared_unit(id:usize)->bool{
    world::CLASSES.get(id).is_some_and(|key|SHARED_UNIT_KEYS.contains(key))
}
fn shared_candidate(palette:&[(u8,usize,String)],owner_nation:u8,id:usize)->Option<&(u8,usize,String)>{
    palette.iter().find(|(n,c,_)|*c==id&&*n==owner_nation)
        .or_else(||palette.iter().find(|(_,c,_)|*c==id))
}
fn tree_rows(e:&Editor)->Vec<TreeRow>{''')
s=once(s,'_=>for &(id,label) in templates::NEUTRAL_CLASSES{\n                    add(label.into(),Action::Brush(Brush::Neutral(id)),e.brush==Brush::Neutral(id));','_=>for &(id,label) in templates::NEUTRAL_CLASSES{\n                    if matches!(id,world::class::BIRD|world::class::EAGLE){continue;}\n                    add(label.into(),Action::Brush(Brush::Neutral(id)),e.brush==Brush::Neutral(id));')
s=once(s,'if *n!=nation || world::class::is_unit(*id)!=(e.category==1){continue;}','if *n!=nation || world::class::is_unit(*id)!=(e.category==1) || (e.category==1&&shared_unit(*id)){continue;}')
s=once(s,'''    }
    rows
}
const COLORS''','''        if e.category==1{
            let open=e.expanded[0];
            rows.push(TreeRow{label:"Wspólne".into(),level:0,group:Some(open),action:Action::Group(0),active:false});
            if open{
                let owner_nation=e.edit.state.mission.kingdoms.get(e.owner.saturating_sub(1) as usize).map_or(1,|k|k.civilization);
                for key in SHARED_UNIT_KEYS{
                    let Some(id)=world::CLASSES.iter().position(|k|k==key)else{continue;};
                    // Birds use their existing neutral constructor (owner and flight
                    // behaviour are not changed). No invented hawk class or ID.
                    if matches!(id,world::class::BIRD|world::class::EAGLE){
                        let label=if id==world::class::BIRD{"Ptak"}else{"Orzeł"};
                        let brush=Brush::Neutral(id);
                        rows.push(TreeRow{label:label.into(),level:1,group:None,action:Action::Brush(brush),active:e.brush==brush});
                    }else if let Some((n,_,label))=shared_candidate(&e.palette,owner_nation,id){
                        let brush=Brush::Place(*n,id);
                        rows.push(TreeRow{label:label.clone(),level:1,group:None,action:Action::Brush(brush),active:e.brush==brush});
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
    assert!(ids.iter().all(|&id|world::class::is_unit(id)&&shared_unit(id)));
    assert!(shared_unit(world::class::BIRD)&&shared_unit(world::class::EAGLE));
    assert!(!shared_unit(world::class::RAVEN)&&!shared_unit(world::class::HEN)&&!shared_unit(world::class::PEON));
    let p=vec![(1,19,"Euro".into()),(4,19,"Slavs".into())];
    assert_eq!(shared_candidate(&p,4,19).unwrap().0,4);
    assert_eq!(shared_candidate(&p,3,19).unwrap().0,1);
    assert!(shared_candidate(&p,3,20).is_none());
}
const COLORS''')
s=once(s,'const GREY:[u8;4]=[192,192,192,255];','const GREY:[u8;4]=[239,242,246,255];')
s=once(s,'const BLACK:[u8;3]=[0,0,0];','const BLACK:[u8;3]=[31,43,57];')
a=s.index("    fn bevel(&mut self,r:Rect,down:bool){")
b=s.index("    fn hit(",a)
s=s[:a]+'''    fn round_fill(&mut self,r:Rect,col:[u8;4]){
        if r.w<=0||r.h<=0{return;}
        if r.w<6||r.h<6{self.fill(r,col);return;}
        self.fill(Rect{x:r.x,y:r.y+2,w:r.w,h:r.h-4},col);
        self.fill(Rect{x:r.x+1,y:r.y+1,w:r.w-2,h:1},col);
        self.fill(Rect{x:r.x+1,y:r.y+r.h-2,w:r.w-2,h:1},col);
        self.fill(Rect{x:r.x+2,y:r.y,w:r.w-4,h:1},col);
        self.fill(Rect{x:r.x+2,y:r.y+r.h-1,w:r.w-4,h:1},col);
    }
    fn bevel(&mut self,r:Rect,down:bool){
        let border=if down{[155,197,245,255]}else{[223,227,233,255]};
        let bg=if down{[220,236,255,255]}else{[247,248,250,255]};
        self.round_fill(r,border);
        self.round_fill(Rect{x:r.x+1,y:r.y+1,w:r.w-2,h:r.h-2},bg);
    }
    // Generated from the approved vector artwork at 4x resolution.
    // Box sampling retains smooth edges at ordinary Windows DPI.
    fn fluent_icon(&mut self,r:Rect,id:u8,active:bool){
        let bytes=include_bytes!("editor/fluent-icons.rgba");
        let tile=72usize;
        let base=(id as usize*2+active as usize)*tile*tile*4;
        if base+tile*tile*4>bytes.len(){return;}
        let dst=self.pixel_rect(Rect{x:r.x+(r.w-18)/2,y:r.y+(r.h-18)/2,w:18,h:18});
        let (w,h)=(self.image.width as i32,self.image.height as i32);
        if dst.w<=0||dst.h<=0{return;}
        for y in dst.y.max(0)..(dst.y+dst.h).min(h){
            for x in dst.x.max(0)..(dst.x+dst.w).min(w){
                let x0=((x-dst.x) as usize*tile/dst.w as usize).min(tile-1);
                let x1=(((x-dst.x+1) as usize*tile/dst.w as usize).max(x0+1)).min(tile);
                let y0=((y-dst.y) as usize*tile/dst.h as usize).min(tile-1);
                let y1=(((y-dst.y+1) as usize*tile/dst.h as usize).max(y0+1)).min(tile);
                let mut sum=[0u32;3];
                for sy in y0..y1{for sx in x0..x1{
                    let j=base+(sy*tile+sx)*4;
                    for k in 0..3{sum[k]+=bytes[j+k]as u32;}
                }}
                let n=((x1-x0)*(y1-y0))as u32;
                let i=(y*w+x)as usize*4;
                for k in 0..3{self.image.rgba[i+k]=(sum[k]/n)as u8;}
                self.image.rgba[i+3]=255;
            }
        }
    }
'''+s[b:]
a=s.index("fn toolbar_icon(")
b=s.index("fn refresh_ui(",a)
s=s[:a]+'''fn toolbar_icon(c:&mut Canvas,r:Rect,id:u8,a:Action,active:bool,_art:&original_art::OriginalArt){
    c.bevel(r,active);c.hit(r,a);
    c.fluent_icon(r,id,active);
}
'''+s[b:]
s=once(s,'c.fill(Rect{x:tx+4,y:28,w:15,h:15},COLORS[ix]);','c.round_fill(Rect{x:tx+4,y:28,w:15,h:15},COLORS[ix]);')
a=s.index('            if let Some(icon)=if i<5{e.original_art.icon(30+i as u8)}')
b=s.index('\n',a)
s=s[:a]+'''            let sz=3+i as i32*2;
            c.round_fill(Rect{x:tx+(19-sz)/2,y:24+(24-sz)/2,w:sz,h:sz},[64,84,105,255]);tx+=20;'''+s[b:]
s=once(s,'((tree_end-tree_top)/18).max(1)','((tree_end-tree_top)/TREE_ROW).max(1)')
s=once(s,'let y=tree_top+i as i32*18;let x=9+row.level*15;','let y=tree_top+i as i32*TREE_ROW;let x=9+row.level*15;')
s=once(s,'if row.active{c.fill(Rect{x:x+16,y,w:panel-x-39,h:18},[0,0,128,255]);}','if row.active{c.round_fill(Rect{x:x+14,y:y+1,w:panel-x-37,h:TREE_ROW-2},[220,236,255,255]);}')
a=s.index('            c.fill(Rect{x,y:y+4,w:9,h:9},[128,128,128,255]);',s.index('let rows=tree_rows(e);'))
b=s.index('    }\n    if e.category==3',a)
s=s[:a]+'''            let color=[78,104,130,255];
            for i in 0..5{
                if open{c.fill(Rect{x:x+i,y:y+8+i,w:9-2*i,h:1},color);}
                else{c.fill(Rect{x:x+2+i,y:y+6+i,w:1,h:9-2*i},color);}
            }
        }
        c.text_style(x+16,y+1,panel-x-41,&row.label,if row.active{[20,61,104]}else{BLACK},row.group.is_some());
        c.hit(Rect{x:5,y,w:panel-24,h:TREE_ROW},row.action);
'''+s[b:]
# Keep menu hit targets, layout, shortcuts, zoom, gameplay and WMP logic unchanged.
s=once(s,'fn text(&mut self,x:i32,y:i32,max:i32,s:&str,c:[u8;3]){\n        if max<=0{return;}','''fn text(&mut self,x:i32,y:i32,max:i32,s:&str,c:[u8;3]){
        self.text_style(x,y,max,s,c,false);
    }
    fn text_style(&mut self,x:i32,y:i32,max:i32,s:&str,c:[u8;3],heading:bool){
        if max<=0{return;}''')
s=once(s,'self.font.measure(&prefix)<=max','self.font.measure_style(&prefix,heading)<=max')
s=once(s,'self.font.measure(ellipsis)>max','self.font.measure_style(ellipsis,heading)>max')
s=once(s,'self.font.measure(&format!("{}{ellipsis}",&prefix[..end]))<=max','self.font.measure_style(&format!("{}{ellipsis}",&prefix[..end]),heading)<=max')
s=once(s,'self.font.draw(&mut self.image.rgba,self.image.width as usize,self.image.height as usize,&t,r.x,r.y,c);','self.font.draw_style(&mut self.image.rgba,self.image.width as usize,self.image.height as usize,&t,r.x,r.y,c,heading);')
editor.write_text(s,encoding="utf-8")
s=font.read_text(encoding="utf-8")
s=once(s,'//! Editor-only text. Rasterize the installed Windows Segoe UI font via GDI','//! Editor-only text. Rasterize the embedded, OFL-licensed Inter font via GDI')
s=once(s,'//! at normal weight; never replace the game\\'s bitmap font or share font files.','//! at normal weight; never replace the game\\'s bitmap font.')
s=once(s,'pixel_height:i32,runs:Mutex<BTreeMap<String,Run>>','pixel_height:i32,heading_height:i32,runs:Mutex<BTreeMap<(i32,String),Run>>')
s=once(s,'pixel_height:14,runs:','pixel_height:15,heading_height:16,runs:')
s=once(s,'let height=(14.*scale).round().clamp(9.,64.) as i32;\n        if height!=self.pixel_height{\n            self.pixel_height=height;','let height=(15.*scale).round().clamp(9.,64.) as i32;\n        let heading=(16.*scale).round().clamp(9.,64.) as i32;\n        if height!=self.pixel_height||heading!=self.heading_height{\n            self.pixel_height=height;\n            self.heading_height=heading;')
s=once(s,'fn cached<T>(&self,s:&str,f:impl FnOnce(&Run)->T)->Option<T>{','fn cached<T>(&self,s:&str,heading:bool,f:impl FnOnce(&Run)->T)->Option<T>{')
s=once(s,'if !runs.contains_key(s){','let height=if heading{self.heading_height}else{self.pixel_height};\n        let key=(height,s.to_owned());\n        if !runs.contains_key(&key){')
s=once(s,'runs.insert(s.to_owned(),rasterize(s,self.pixel_height)?);','runs.insert(key.clone(),rasterize(s,height)?);')
s=once(s,'runs.get(s).map(f)','runs.get(&key).map(f)')
s=once(s,'pub fn measure(&self,s:&str)->usize{\n        if s.is_empty(){return 0;}\n        self.cached(s,|r|r.width)','pub fn measure(&self,s:&str)->usize{self.measure_style(s,false)}\n    pub fn measure_style(&self,s:&str,heading:bool)->usize{\n        if s.is_empty(){return 0;}\n        self.cached(s,heading,|r|r.width)')
s=once(s,'pub fn draw(&self,rgba:&mut [u8],width:usize,height:usize,s:&str,x:i32,y:i32,color:[u8;3]){\n        if s.is_empty(){return;}\n        if self.cached(s,|r|{','pub fn draw_style(&self,rgba:&mut [u8],width:usize,height:usize,s:&str,x:i32,y:i32,color:[u8;3],heading:bool){\n        if s.is_empty(){return;}\n        if self.cached(s,heading,|r|{')
s=once(s,'fn CreateCompatibleDC(dc:Handle)->Handle;','fn AddFontMemResourceEx(data:*const c_void,len:u32,reserved:Handle,count:*mut u32)->Handle;\n        fn GetTextFaceW(dc:Handle,count:i32,face:*mut u16)->i32;\n        fn CreateCompatibleDC(dc:Handle)->Handle;')
s=once(s,'let face="Segoe UI\\0".encode_utf16().collect::<Vec<_>>();','''// Process-private registration; no system installation or registry changes.
    static INTER:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
    let registered=*INTER.get_or_init(||{
        let bytes=include_bytes!("Inter-Regular.ttf");
        let mut count=0u32;
        let handle=unsafe{AddFontMemResourceEx(bytes.as_ptr().cast(),bytes.len() as u32,null_mut(),&mut count)};
        !handle.is_null()&&count>0
    });
    let face=if registered{"Inter\\0"}else{"Segoe UI\\0"}.encode_utf16().collect::<Vec<_>>();''')
s=once(s,'if old_font.is_null()||old_font as isize == -1{return None;}','''if old_font.is_null()||old_font as isize == -1{return None;}
            if registered{
                let mut actual=[0u16;64];
                if GetTextFaceW(dc,actual.len() as i32,actual.as_mut_ptr())<=0{return None;}
                let end=actual.iter().position(|&x|x==0).unwrap_or(actual.len());
                if !String::from_utf16_lossy(&actual[..end]).eq_ignore_ascii_case("Inter"){return None;}
            }''')
s=once(s,'let run=super::rasterize("Słowianie – Łódź, Święty las",14).expect("Windows system font");','let run=super::rasterize("Słowianie – Łódź, Święty las",15).expect("Inter editor font");')
s=once(s,'assert!(run.width>50 && run.height<=20);','assert!(run.width>50 && run.height<=24);')
font.write_text(s,encoding="utf-8")
print("Editor Fluent overlay applied; no gameplay or WMP format changes.")
