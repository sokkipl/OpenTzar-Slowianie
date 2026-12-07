"""Follow-up to WMP-1.8: map selection gesture and PNG hero portraits."""
from pathlib import Path
import sys

root=Path(sys.argv[1])/"src"
def once(s,a,b):
    if s.count(a)!=1:
        raise ValueError(f"WMP-1.8 TEST02 anchor {a[:100]!r}: {s.count(a)}")
    return s.replace(a,b,1)

p=root/"frontend/editor.rs"
s=p.read_text(encoding="utf-8")
s=once(s,"fn finish_marquee(e:&mut Editor",'''// Single clicks retain the active placement tool. A deliberate drag from
// the map, including with a unit stamp selected, is a selection instead.
// Continuous terrain brushes and explicitly started operations own their drag.
fn can_begin_marquee(brush:Brush,modifier:bool,operation_active:bool)->bool{
    !operation_active&&match brush{
        Brush::Select=>!modifier,
        Brush::Place(..)|Brush::Scenery(_)|Brush::Neutral(_)=>!modifier,
        _=>false,
    }
}
fn marquee_is_drag(start:Vec2,end:Vec2)->bool{(end-start).length_squared()>=25.}
#[cfg(test)]
#[test]
fn editor_group_plain_drag_does_not_consume_active_tools(){
    assert!(can_begin_marquee(Brush::Select,false,false));
    assert!(can_begin_marquee(Brush::Place(0,world::class::PEON),false,false));
    assert!(can_begin_marquee(Brush::Neutral(world::class::RES_GOLD),false,false));
    assert!(!can_begin_marquee(Brush::Select,true,false));
    assert!(!can_begin_marquee(Brush::Place(0,world::class::WALL_WOOD),false,true));
    for brush in [Brush::Paste,Brush::Tree,Brush::Cliff,Brush::Surface(0),Brush::Start]{
        assert!(!can_begin_marquee(brush,false,false));
    }
    assert!(marquee_is_drag(Vec2::ZERO,Vec2::new(0.,-5.)));
    assert!(!marquee_is_drag(Vec2::ZERO,Vec2::new(2.,2.)));
}
fn finish_marquee(e:&mut Editor''')
s=once(s,'''                    if e.group_move{click_map(w,e,p,size,true,false);}
                    else if e.brush==Brush::Select&&(alt||ctrl){
                        click_map(w,e,p,size,true,false);
                        e.drag=e.selected.map(|id|(id,ctrl));
                    }else if e.brush==Brush::Select{
                        e.marquee=Some((p,p));e.ui_dirty=true;''','''                    if e.group_move{click_map(w,e,p,size,true,false);}
                    else if e.brush==Brush::Select&&(alt||ctrl){
                        click_map(w,e,p,size,true,false);
                        e.drag=e.selected.map(|id|(id,ctrl));
                    }else if cell.is_some()&&can_begin_marquee(e.brush,alt||ctrl,!e.wall_points.is_empty()){
                        e.marquee=Some((p,p));e.ui_dirty=true;''')
s=once(s,'''                    if in_map&&!mini_chrome{
                        if (p-start).length_squared()>=25.{finish_marquee(e,start,p,size);}
                        else{click_map(w,e,p,size,true,false);}
                    }''','''                    let end=p.clamp(Vec2::new(layout.map_left()as f32,layout.top as f32),Vec2::new(layout.map_right(size.x as i32)as f32-1.,size.y-layout.bottom as f32-1.));
                    if marquee_is_drag(start,end){
                        e.brush=Brush::Select;
                        finish_marquee(e,start,end,size);
                    }else if in_map&&!mini_chrome{
                        click_map(w,e,start,size,true,false);
                    }''')
s=once(s,'''if !path.extension().is_some_and(|ext|ext.eq_ignore_ascii_case("bmp"))||fs::metadata(&path)?.len()>1024*1024{return Err("Wymagany plik BMP do 1 MB".into());}
                    e.edit.propose_import_portrait(id,size,fs::read(path)?)?''','''if !path.extension().is_some_and(|ext|ext.eq_ignore_ascii_case("bmp")||ext.eq_ignore_ascii_case("png")){return Err("Wymagany plik BMP lub PNG".into());}
                    let mut bytes=Vec::new();
                    use std::io::Read;
                    fs::File::open(path)?.take(1024*1024+1).read_to_end(&mut bytes)?;
                    e.edit.propose_import_portrait(id,size,bytes)?''')
p.write_text(s,encoding="utf-8")

p=root/"frontend/editor/file_dialog.rs"
s=p.read_text(encoding="utf-8").replace(r'Portret BMP (*.bmp)\0*.bmp\0\0',r'Portret (*.bmp;*.png)\0*.bmp;*.png\0\0')
s=once(s,r'Importuj portret BMP\0',r'Importuj portret BMP lub PNG\0')
s=once(s,"Portret BMP | *.bmp","Portret BMP lub PNG | *.bmp *.png")
p.write_text(s,encoding="utf-8")

p=root/"world/editor_catalog/workspace.rs"
s=p.read_text(encoding="utf-8")
s=once(s,'''        if !matches!(size,48|96)||bytes.len()>1024*1024{return Err("Wymagany BMP 48×48 lub 96×96".into());}
        let bitmap=crate::bitmap::Bitmap::decode(&bytes,false)?;
        if bitmap.width as usize!=size||bitmap.height as usize!=size{return Err("Niewłaściwy rozmiar portretu".into());}''','''        if !matches!(size,48|96)||bytes.len()>1024*1024{return Err("Wymagany BMP lub PNG 48×48 albo 96×96, do 1 MB".into());}
        let bytes=if bytes.starts_with(b"\\x89PNG\\r\\n\\x1a\\n"){
            // Check the IHDR dimensions before allocating the decoded pixels.
            let expected=(size as u32).to_be_bytes();
            if bytes.get(12..16)!=Some(b"IHDR")||bytes.get(16..20)!=Some(&expected[..])||bytes.get(20..24)!=Some(&expected[..]){
                return Err("Niewłaściwy rozmiar portretu PNG".into());
            }
            let bitmap=crate::bitmap::Bitmap::decode_png(&bytes)?;
            if bitmap.width as usize!=size||bitmap.height as usize!=size{return Err("Niewłaściwy rozmiar portretu".into());}
            // Keep the native BMP extension and format understood by the game.
            bitmap.to_bmp([0,0,0])
        }else{bytes};
        let bitmap=crate::bitmap::Bitmap::decode(&bytes,false)?;
        if bitmap.width as usize!=size||bitmap.height as usize!=size{return Err("Niewłaściwy rozmiar portretu".into());}''')
s=once(s,"    fn editor_hero_import_and_copy(){",'''    fn editor_hero_png_roundtrip(){
        let mut doc=fixture();
        let original=doc.state.bytes.clone();
        let image=crate::bitmap::Bitmap{width:48,height:48,rgba:[30,100,170,255].repeat(48*48)};
        let png=image.to_png().unwrap();
        assert!(doc.propose_import_portrait(1,96,png.clone()).is_err());
        let next=doc.propose_import_portrait(1,48,png).unwrap();
        doc.commit(next);
        let reopened=Workspace::open(doc.state.bytes.clone()).unwrap();
        let id=reopened.object_identity(1).unwrap();
        assert!(id.portrait.ends_with(".bmp"));
        let archive=hpfs::read(&reopened.state.bytes).unwrap();
        let decoded=crate::bitmap::Bitmap::decode(data(&archive,id.portrait.as_bytes()).unwrap(),false).unwrap();
        assert_eq!(decoded.rgba,image.rgba);
        let undo=doc.undo_preview().unwrap().unwrap();doc.commit_undo(undo);
        assert_eq!(doc.state.bytes,original);
    }
    #[test]
    fn editor_hero_import_and_copy(){''')
p.write_text(s,encoding="utf-8")

p=root/"frontend/editor.rs"
s=p.read_text(encoding="utf-8")
s=once(s,'OpenTzar - Edytor map i kampanii (DEV)','OpenTzar - Edytor map i kampanii (WMP-1.8 TEST02)')
s=once(s,'status:"Wybierz narzędzie. Esc: zaznaczanie. R: obrót."','status:"LPM i przeciągnij: zaznacz obszar. R: obrót."')
s=once(s,'''        if let Some((a,b))=e.marquee{if let Some(r)=clip(a,b){outline(r,[255,255,255,255]);}}
    }
    let wall_preview=''', '''    }
    if let Some((a,b))=e.marquee.filter(|(a,b)|marquee_is_drag(*a,*b)){
        if let Some(r)=clip(a,b){
            for edge in [Rect{x:r.x,y:r.y,w:r.w,h:1},Rect{x:r.x,y:r.y+r.h-1,w:r.w,h:1},Rect{x:r.x,y:r.y,w:1,h:r.h},Rect{x:r.x+r.w-1,y:r.y,w:1,h:r.h}]{c.fill(edge,[255,255,255,255]);}
        }
    }
    let wall_preview=''')
s=once(s,'let preview=if !e.pan_mode&&e.popup.is_none(){','let preview=if !e.pan_mode&&e.popup.is_none()&&!e.marquee.is_some_and(|(a,b)|marquee_is_drag(a,b)){')
p.write_text(s,encoding="utf-8")
