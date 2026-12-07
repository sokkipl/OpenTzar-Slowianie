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

p=root/"frontend/editor.rs"
s=p.read_text(encoding="utf-8")
s=once(s,"                clip.rotate_template(turns)?;",'''                let lib=&e.opened.as_ref().ok_or("Brak sceny")?.library;
                clip.rotate_template_oriented(turns,|o|lib.cell_footprint(o))?;''')
p.write_text(s,encoding="utf-8")

p=root/"world/editor_catalog/workspace.rs"
s=p.read_text(encoding="utf-8")
s=once(s,"    pub fn template_preview(&self,to:",'''    /// Rotate a native gate around the center of its actual passage, not the
    /// upper-left cell. Horizontal and vertical sprites differ in length.
    /// For bridges, use the actual native footprint before and after the turn.
    pub fn rotate_template_oriented(&mut self,turns:u8,footprint:impl Fn(&MapObject)->[usize;2])->crate::Result<()>{
        if turns>3{return Err("Nieprawidłowy obrót szablonu".into());}
        if turns==0{return Ok(());}
        let directional=|c|matches!(c,class::GATE_STONE|class::GATE_WOOD|class::BRIDGE);
        if !self.objects.iter().any(|o|directional(o.class)){return self.rotate_template(turns);}
        let mut next=self.clone();
        let rotate=|[mut x,mut y]:[i32;2]|{
            for _ in 0..turns{(x,y)=(-y,x);}
            [x,y]
        };
        let gate_center=|way:u8| if way<2{[6,0]}else{[0,4]};
        let bridge_center=|o:&MapObject|->EditResult<[i32;2]>{
            let [w,h]=footprint(o);
            if !(1..=256).contains(&w)||!(1..=256).contains(&h){return Err("Niewłaściwe wymiary mostu");}
            Ok([w as i32-1,h as i32-1])
        };
        let mut positions=Vec::with_capacity(next.objects.len());
        for (o,r) in next.objects.iter_mut().zip(&mut next.records){
            let gate=matches!(o.class,class::GATE_STONE|class::GATE_WOOD);
            let mut offsets=([0,0],[0,0]);
            if directional(o.class){
                if r.payload.len()!=64||o.data.len()<64||r.payload[56]!=o.data[56]||
                    (gate&&o.data[56]>3)||(!gate&&o.data[56]>1){
                    return Err("Nieznany natywny kierunek bramy lub mostu".into());
                }
                let old=o.data[56];let mut new=old;
                for _ in 0..turns{new=if gate{[2,3,1,0][usize::from(new)]}else{new^1};}
                offsets.0=if gate{gate_center(old)}else{bridge_center(o)?};
                o.data[56]=new;r.payload[56]=new;
                offsets.1=if gate{gate_center(new)}else{bridge_center(o)?};
            }
            let p=rotate([2*i32::from(o.x)+offsets.0[0],2*i32::from(o.y)+offsets.0[1]]);
            positions.push([(p[0]-offsets.1[0]).div_euclid(2),(p[1]-offsets.1[1]).div_euclid(2)]);
            if class::is_unit(o.class)&&o.variant&0x8000!=0{
                o.variant=(o.variant&!7)|((o.variant+u16::from(turns)*2)&7);
                put_word(&mut o.data,16,o.variant);put_word(&mut r.payload,16,o.variant);
            }
        }
        let trees=next.trees.iter().map(|(p,_)|rotate(p.map(i32::from))).collect::<Vec<_>>();
        let origin=positions.iter().chain(&trees).fold([i32::MAX;2],|a,b|[a[0].min(b[0]),a[1].min(b[1])]);
        let relative=|p:[i32;2]|->EditResult<[u16;2]>{
            let p=[p[0]-origin[0],p[1]-origin[1]];
            if p.iter().any(|&v|!(0..=1023).contains(&v)){return Err("Obrócony szablon nie mieści się na siatce");}
            Ok(p.map(|v|v as u16))
        };
        for ((o,r),p) in next.objects.iter_mut().zip(&mut next.records).zip(positions){
            let cell=relative(p)?;
            [o.x,o.y]=cell;put_cell(&mut o.data,cell);put_cell(&mut r.payload,cell);
            if o.class==class::GROUND_OBJECT&&r.payload.len()==116{
                for p in [&mut o.data,&mut r.payload]{put_word(p,102,cell[0]*32);put_word(p,104,cell[1]*32);}
            }
        }
        for ((p,_),pos) in next.trees.iter_mut().zip(trees){*p=relative(pos)?;}
        next.anchor=[0,0];
        *self=next;Ok(())
    }
    pub fn template_preview(&self,to:''')
s=once(s,"    fn editor_template_file_roundtrip(){",'''    fn editor_template_native_gate_bridge_rotate(){
        let doc=fixture();
        let a=hpfs::read(&doc.state.bytes).unwrap();
        let on=key(&doc.state.grid,"objects");let hn=key(&doc.state.grid,"header");
        let mut records=records::decode(data(&a,&on).unwrap(),data(&a,&hn).unwrap()).unwrap();
        for (id,class,cell) in [(4,class::GATE_WOOD,[20,20]),(5,class::BRIDGE,[35,35])]{
            let mut p=records[0].payload.clone();p.resize(64,0);
            put_word(&mut p,2,class::stored_base(class)as u16);put_word(&mut p,14,id);put_cell(&mut p,cell);
            records.push(records::Record{marker:0,code:(5<<16)|(class as u32-44),payload:p});
        }
        let (o,h)=records::encode(&records,data(&a,&hn).unwrap()).unwrap();
        let next=doc.rewrite(&a,BTreeMap::from([(on,o),(hn,h)])).unwrap();
        let source=Workspace::open(next.bytes).unwrap();
        let mut clip=source.copy_selection(&[4,5],&[]).unwrap();
        let dim=|o:&MapObject|if o.byte(56)==0{[11,7]}else{[6,11]};
        clip.rotate_template_oriented(1,dim).unwrap();
        assert_eq!((clip.records[0].payload[56],clip.records[1].payload[56]),(2,1));
        assert_eq!([clip.objects[0].x,clip.objects[0].y],[21,0]);
        assert_eq!([clip.objects[1].x,clip.objects[1].y],[0,14]);
        assert!(clip.objects.iter().zip(&clip.records).all(|(o,r)|copy_record_safe(r,o)));
        let (bytes,head)=records::encode(&clip.records,&[0;12]).unwrap();
        assert_eq!(records::decode(&bytes,&head).unwrap(),clip.records);
        let mut half=source.copy_selection(&[4,5],&[]).unwrap();
        half.rotate_template_oriented(2,dim).unwrap();
        assert_eq!((half.records[0].payload[56],half.records[1].payload[56]),(1,0));
    }
    #[test]
    fn editor_template_file_roundtrip(){''')
p.write_text(s,encoding="utf-8")
