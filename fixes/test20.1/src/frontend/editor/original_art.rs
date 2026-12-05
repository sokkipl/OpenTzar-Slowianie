//! Read original MFC toolbar resources from the user's Tzar.dll as data.
//! Never launch or link its code. Never distribute extracted art.
use retzar::bitmap::Bitmap;
use std::{collections::{BTreeMap,BTreeSet},path::Path};

#[derive(Default)]
pub struct OriginalArt{icons:BTreeMap<u8,Bitmap>,pub report:String}
impl OriginalArt{pub fn icon(&self,id:u8)->Option<&Bitmap>{self.icons.get(&id)}}
fn u16_at(b:&[u8],i:usize)->Option<u16>{Some(u16::from_le_bytes(b.get(i..i+2)?.try_into().ok()?))}
fn u32_at(b:&[u8],i:usize)->Option<u32>{Some(u32::from_le_bytes(b.get(i..i+4)?.try_into().ok()?))}
fn toolbar(b:&[u8])->Option<(usize,usize,Vec<u16>)>{
    if u16_at(b,0)?!=1{return None;}
    let (w,h,n)=(u16_at(b,2)? as usize,u16_at(b,4)? as usize,u16_at(b,6)? as usize);
    if !(1..=64).contains(&w)||!(1..=64).contains(&h)||n==0||n>512||b.len()!=8+n*2{return None;}
    Some((w,h,(0..n).map(|i|u16_at(b,8+2*i)).collect::<Option<Vec<_>>>()?))
}
// BI_RGB packed DIB resource (no BMP file header). Indexed pixels use the
// original palette, without filtering or color changes.
fn dib(b:&[u8])->Option<Bitmap>{
    let head=u32_at(b,0)? as usize;
    if head!=40{return None;}
    let width=u32_at(b,4)? as i32;
    let height=u32_at(b,8)? as i32;
    if !(1..=8192).contains(&width)||height==0||height==i32::MIN||height.abs()>128||u16_at(b,12)?!=1||u32_at(b,16)?!=0{return None;}
    let w=width as usize;let h=height.unsigned_abs() as usize;let bits=u16_at(b,14)? as usize;
    if ![1,4,8,24,32].contains(&bits){return None;}
    let colors=if bits<=8{let n=u32_at(b,32)? as usize;if n==0{1usize<<bits}else{n}}else{0};
    if colors>256{return None;}
    let base=head+colors*4;
    let stride=(w*bits).div_ceil(32)*4;
    b.get(base..base+stride*h)?;
    let mut rgba=Vec::with_capacity(w*h*4);
    for y in 0..h{
        let at=base+if height>0{h-1-y}else{y}*stride;
        for x in 0..w{
            let rgb=if bits<=8{
                let ix=match bits{1=>(b[at+x/8]>>(7-x%8))&1,4=>if x%2==0{b[at+x/2]>>4}else{b[at+x/2]&15},_=>b[at+x]}as usize;
                if ix>=colors{return None;}
                b.get(head+ix*4..head+ix*4+3)?
            }else{let at=at+x*(bits/8);b.get(at..at+3)?};
            rgba.extend_from_slice(&[rgb[2],rgb[1],rgb[0],255]);
        }
    }
    Some(Bitmap{width:w as u32,height:h as u32,rgba})
}
fn crop(b:&Bitmap,index:usize,w:usize,h:usize)->Option<Bitmap>{
    if b.height as usize!=h||(index+1)*w>b.width as usize{return None;}
    let mut rgba=Vec::with_capacity(w*h*4);
    for y in 0..h{let i=(y*b.width as usize+index*w)*4;rgba.extend_from_slice(b.rgba.get(i..i+w*4)?);}
    Some(Bitmap{width:w as u32,height:h as u32,rgba})
}
// Exact known labels only, not inferred order or uncertain numeric IDs.
// Native menu accelerators and shortcut suffixes are presentation, not semantics.
fn action(label:&str)->Option<u8>{
    let text=label.split('\t').next()?.replace('&',"").trim().trim_end_matches(['.','…']).trim().to_lowercase();
    Some(match text.as_str(){
        "new"|"new map"|"nowa"|"nowa mapa"=>0,
        "open"|"open map"|"otwórz"|"otwórz mapę"=>1,
        "save"|"save map"|"zapisz"|"zapisz mapę"=>2,
        "select"|"select objects"|"zaznaczanie"|"zaznacz obiekty"=>3,
        "delete"|"delete object"|"delete objects"|"usuń"|"usuń obiekt"|"usuń obiekty"|"usuń zaznaczenie"=>4,
        "object properties"|"właściwości obiektu"|"właściwości"=>5,
        "workspace"|"object catalog"|"object catalogue"|"katalog obiektów"|"obszar roboczy"=>6,
        "minimap"|"mini map"|"mini-map"|"minimapa"|"mini-mapa"=>7,
        "undo"|"cofnij"=>8,
        "redo"|"ponów"=>9,
        "whole map"|"fit map"|"cała mapa"=>10,
        "help"|"help topics"|"pomoc"=>11,
        "pan"|"hand tool"|"move view"|"przesuwanie mapy"=>12,
        "object locator"|"lokalizator obiektów"=>13,
        "obróć w lewo"|"rotate left"=>14,
        "obróć w prawo"|"rotate right"=>15,
        _=>return None,
    })
}
#[cfg(not(windows))]
pub fn load(_: &Path)->OriginalArt{OriginalArt{report:"Odczyt zasobów TzarEdit dostępny na Windows.".into(),..Default::default()}}
#[cfg(windows)]
pub fn load(root:&Path)->OriginalArt{
    use std::{ffi::c_void,os::windows::ffi::OsStrExt,ptr::null_mut};
    type H=*mut c_void;
    type Callback=unsafe extern "system" fn(H,*const u16,*mut u16,isize)->i32;
    #[link(name="kernel32")]
    unsafe extern "system"{
        fn LoadLibraryExW(path:*const u16,file:H,flags:u32)->H;
        fn FreeLibrary(module:H)->i32;
        fn EnumResourceNamesW(module:H,kind:*const u16,callback:Callback,ctx:isize)->i32;
        fn FindResourceW(module:H,name:*const u16,kind:*const u16)->H;
        fn SizeofResource(module:H,res:H)->u32;
        fn LoadResource(module:H,res:H)->H;
        fn LockResource(data:H)->*const u8;
    }
    #[link(name="user32")]
    unsafe extern "system"{
        fn LoadMenuW(module:H,name:*const u16)->H;
        fn DestroyMenu(menu:H)->i32;
        fn GetMenuItemCount(menu:H)->i32;
        fn GetMenuItemID(menu:H,pos:i32)->u32;
        fn GetSubMenu(menu:H,pos:i32)->H;
        fn GetMenuStringW(menu:H,id:u32,text:*mut u16,max:i32,flags:u32)->i32;
    }
    struct Module(H);
    impl Drop for Module{fn drop(&mut self){unsafe{FreeLibrary(self.0);}}}
    struct Menu(H);
    impl Drop for Menu{fn drop(&mut self){unsafe{DestroyMenu(self.0);}}}
    fn integer(n:u16)->*const u16{n as usize as *const u16}
    // Numeric and named resource identifiers; copy names before callback returns.
    unsafe extern "system" fn collect(_:H,_:*const u16,name:*mut u16,ctx:isize)->i32{
        let names=unsafe{&mut *(ctx as *mut Vec<Vec<u16>>)};
        if names.len()>=1024{return 0;}
        if name as usize<=65535{names.push(vec![name as usize as u16]);}
        else{
            let mut s=Vec::new();
            for i in 0..256{let ch=unsafe{*name.add(i)};s.push(ch);if ch==0{names.push(s);return 1;}}
        }
        1
    }
    fn names(m:H,kind:u16)->Vec<Vec<u16>>{
        let mut v=Vec::new();unsafe{EnumResourceNamesW(m,integer(kind),collect,&mut v as *mut _ as isize);};v
    }
    fn ptr(n:&[u16])->*const u16{if n.len()==1{integer(n[0])}else{n.as_ptr()}}
    fn resource(m:H,name:&[u16],kind:u16)->Option<Vec<u8>>{
        unsafe{
            let r=FindResourceW(m,ptr(name),integer(kind));if r.is_null(){return None;}
            let n=SizeofResource(m,r)as usize;if n==0||n>8*1024*1024{return None;}
            let data=LoadResource(m,r);if data.is_null(){return None;}
            let p=LockResource(data);if p.is_null(){return None;}
            Some(std::slice::from_raw_parts(p,n).to_vec())
        }
    }
    fn walk(menu:H,depth:usize,commands:&mut BTreeMap<u32,BTreeSet<u8>>){
        if depth>=16{return;}
        unsafe{
            let count=GetMenuItemCount(menu).clamp(0,512);
            for i in 0..count{
                let sub=GetSubMenu(menu,i);
                if !sub.is_null(){walk(sub,depth+1,commands);continue;}
                let id=GetMenuItemID(menu,i);
                if id==0||id==u32::MAX{continue;}
                let mut buf=[0u16;512];
                let n=GetMenuStringW(menu,i as u32,buf.as_mut_ptr(),512,0x400);
                if n>0{
                    let label=String::from_utf16_lossy(&buf[..n as usize]);
                    // Unknown labels for the same ID also make it ambiguous.
                    commands.entry(id).or_default().insert(action(&label).unwrap_or(255));
                }
            }
        }
    }
    let mut out=OriginalArt::default();
    let path=if root.join("Tzar.dll").is_file(){root.join("Tzar.dll")}else{root.join("TzarEdit.exe")};
    let is_dll=path.file_name().and_then(|n|n.to_str()).is_some_and(|n|n.eq_ignore_ascii_case("Tzar.dll"));
    if !path.is_file(){out.report="Brak TzarEdit.exe; bezpieczne ikony zastępcze.".into();return out;}
    if path.metadata().map_or(true,|m|m.len()>64*1024*1024){out.report="Nieobsługiwany rozmiar TzarEdit.exe.".into();return out;}
    let Ok(path)=path.canonicalize()else{out.report="Nie można ustalić pełnej ścieżki TzarEdit.exe.".into();return out;};
    let wide:Vec<_>=path.as_os_str().encode_wide().chain([0]).collect();
    let m=Module(unsafe{LoadLibraryExW(wide.as_ptr(),null_mut(),0x22)});
    if m.0.is_null(){out.report="Nie można odczytać zasobów TzarEdit.exe.".into();return out;}
    // Resource 128 is the map editor; resource 102 is the campaign editor.
    let menus=if is_dll{vec![vec![128]]}else{names(m.0,4)};let bars=if is_dll{vec![vec![128],vec![132],vec![319]]}else{names(m.0,241)};let mut commands=BTreeMap::new();
    for n in &menus{
        let menu=Menu(unsafe{LoadMenuW(m.0,ptr(n))});
        if !menu.0.is_null(){walk(menu.0,0,&mut commands);}
    }
    let mut ambiguous=BTreeSet::new();let mut mappings=BTreeMap::new();
    for name in &bars{
        let Some((w,h,ids))=resource(m.0,name,241).as_deref().and_then(toolbar)else{continue;};
        let Some(strip)=resource(m.0,name,2).as_deref().and_then(dib)else{continue;};
        let count=ids.iter().filter(|&&id|id!=0).count();
        if count*w!=strip.width as usize||h!=strip.height as usize||w>18||h>22{continue;}
        for (index,id) in ids.into_iter().filter(|&id|id!=0).enumerate(){
            let a=if is_dll && name==&[132] && w==16 && h==15 && count==6 {
                match id{32778=>30,32782=>31,32783=>32,32784=>33,32785=>34,_=>continue}
            }else if is_dll && name==&[319] && w==16 && h==15 && count==10 {
                match id{33223..=33230=>40+(id-33223)as u8,_=>continue}
            }else{
                let Some(set)=commands.get(&(id as u32))else{continue;};
                if set.len()!=1{continue;}
                *set.iter().next().unwrap()
            };
            if a==255||ambiguous.contains(&a){continue;}
            let Some(icon)=crop(&strip,index,w,h)else{continue;};
            if let Some(previous)=out.icons.get(&a){
                if previous.width!=icon.width||previous.height!=icon.height||previous.rgba!=icon.rgba{
                    out.icons.remove(&a);mappings.remove(&a);ambiguous.insert(a);
                }
            }else{out.icons.insert(a,icon);mappings.insert(a,id);}
        }
    }
    out.report=format!("{}: menu={}, RT_TOOLBAR={}, potwierdzone ikony={}\n{}\nNieznane, niejednoznaczne lub nieobsługiwane zasoby: ikony zastępcze.\n",path.file_name().unwrap_or_default().to_string_lossy(),menus.len(),bars.len(),out.icons.len(),mappings.iter().map(|(a,id)|format!("polecenie {id} -> funkcja {a}")).collect::<Vec<_>>().join("\n"));
    out
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn editor_original_toolbar_bounds_and_dib(){
        let mut b=Vec::new();for n in [1u16,2,1,3,101,0,102]{b.extend(n.to_le_bytes());}
        assert_eq!(toolbar(&b),Some((2,1,vec![101,0,102])));
        assert!(toolbar(&b[..b.len()-1]).is_none());
        let mut d=vec![0u8;40];d[0..4].copy_from_slice(&40u32.to_le_bytes());
        d[4..8].copy_from_slice(&4u32.to_le_bytes());d[8..12].copy_from_slice(&1u32.to_le_bytes());
        d[12..14].copy_from_slice(&1u16.to_le_bytes());d[14..16].copy_from_slice(&4u16.to_le_bytes());d[32..36].copy_from_slice(&2u32.to_le_bytes());
        d.extend([0,0,255,0,0,255,0,0,0x01,0x10,0,0]);
        let bmp=dib(&d).unwrap();
        assert_eq!((bmp.width,bmp.height),(4,1));
        assert_eq!(crop(&bmp,1,2,1).unwrap().rgba,vec![0,255,0,255,255,0,0,255]);
        assert!(crop(&bmp,2,2,1).is_none());
        assert!(dib(&d[..d.len()-1]).is_none());
    }
    #[cfg(windows)]
    #[test]
    fn editor_original_resource_module_fixture(){
        let Some(root)=std::env::var_os("OT_EDITOR_ART_FIXTURE")else{return;};
        let art=load(Path::new(&root));
        assert_eq!(art.icons.len(),2,"{}",art.report);
        let new=art.icon(0).expect("New icon");
        let open=art.icon(1).expect("Open icon");
        assert_eq!((new.width,new.height),(16,16));
        assert!(new.rgba.chunks_exact(4).all(|p|p==[255,0,0,255]));
        assert!(open.rgba.chunks_exact(4).all(|p|p==[0,255,0,255]));
        assert!(art.icon(2).is_none());
    }
    #[test]
    fn editor_original_toolbar_no_guessed_commands(){
        assert_eq!(action("&Open...\tCtrl+O"),Some(1));
        assert_eq!(action("Zapisz &jako..."),None);
        assert_eq!(action("Delete all"),None);
        assert_eq!(action("Właściwości obiektu"),Some(5));
        assert_eq!(action("&Usuń zaznaczenie\tDel"),Some(4));
        assert_eq!(action("&Mini-Mapa"),Some(7));
        assert_eq!(action("Obróć w &lewo"),Some(14));
    }
}
