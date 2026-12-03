//! Editor-only text. Rasterize the installed Windows Segoe UI font via GDI
//! at normal weight; never replace the game's bitmap font or share font files.
use retzar::font::BitmapFont;
use std::{collections::BTreeMap,sync::Mutex};
struct Run{width:usize,height:usize,coverage:Vec<u8>}
pub struct UiFont{fallback:BitmapFont,pixel_height:i32,runs:Mutex<BTreeMap<String,Run>>}
impl UiFont{
    pub fn new(fallback:BitmapFont)->Self{Self{fallback,pixel_height:14,runs:Mutex::new(BTreeMap::new())}}
    pub fn set_scale(&mut self,scale:f32){
        let height=(14.*scale).round().clamp(9.,64.) as i32;
        if height!=self.pixel_height{
            self.pixel_height=height;
            self.runs.get_mut().unwrap().clear();
        }
    }
    fn cached<T>(&self,s:&str,f:impl FnOnce(&Run)->T)->Option<T>{
        if s.is_empty()||s.len()>4096{return None;}
        let mut runs=self.runs.lock().ok()?;
        if !runs.contains_key(s){
            // Bound cache growth from moving cursor coordinates and status text.
            if runs.len()>=512{runs.clear();}
            runs.insert(s.to_owned(),rasterize(s,self.pixel_height)?);
        }
        runs.get(s).map(f)
    }
    pub fn measure(&self,s:&str)->usize{
        if s.is_empty(){return 0;}
        self.cached(s,|r|r.width).unwrap_or_else(||self.fallback.measure(s))
    }
    pub fn draw(&self,rgba:&mut [u8],width:usize,height:usize,s:&str,x:i32,y:i32,color:[u8;3]){
        if s.is_empty(){return;}
        if self.cached(s,|r|{
            for sy in 0..r.height{for sx in 0..r.width{
                let dx=x+sx as i32;let dy=y+sy as i32;
                if dx<0||dy<0||dx as usize>=width||dy as usize>=height{continue;}
                let a=r.coverage[sy*r.width+sx]as u32;
                if a==0{continue;}
                let i=(dy as usize*width+dx as usize)*4;
                for k in 0..3{rgba[i+k]=((color[k]as u32*a+rgba[i+k]as u32*(255-a)+127)/255)as u8;}
                rgba[i+3]=255;
            }}
        }).is_none(){self.fallback.draw(rgba,width,height,s,x,y,color);}
    }
}
#[cfg(not(windows))]
fn rasterize(_: &str,_height:i32)->Option<Run>{None}
#[cfg(windows)]
fn rasterize(s:&str,pixel_height:i32)->Option<Run>{
    use std::{ffi::c_void,ptr::null_mut};
    type Handle=*mut c_void;
    #[repr(C)]struct Size{cx:i32,cy:i32}
    #[repr(C)]struct Header{size:u32,width:i32,height:i32,planes:u16,bits:u16,compression:u32,image_size:u32,xppm:i32,yppm:i32,used:u32,important:u32}
    #[repr(C)]struct Info{header:Header,colors:[u32;1]}
    #[link(name="gdi32")]
    unsafe extern "system"{
        fn CreateCompatibleDC(dc:Handle)->Handle;
        fn DeleteDC(dc:Handle)->i32;
        fn CreateFontW(height:i32,width:i32,escapement:i32,orientation:i32,weight:i32,
            italic:u32,underline:u32,strike:u32,charset:u32,out_precision:u32,clip_precision:u32,
            quality:u32,pitch_family:u32,face:*const u16)->Handle;
        fn SelectObject(dc:Handle,object:Handle)->Handle;
        fn DeleteObject(object:Handle)->i32;
        fn GetTextExtentPoint32W(dc:Handle,text:*const u16,count:i32,size:*mut Size)->i32;
        fn CreateDIBSection(dc:Handle,info:*const Info,usage:u32,bits:*mut *mut c_void,section:Handle,offset:u32)->Handle;
        fn SetTextColor(dc:Handle,color:u32)->u32;
        fn SetBkColor(dc:Handle,color:u32)->u32;
        fn SetBkMode(dc:Handle,mode:i32)->i32;
        fn TextOutW(dc:Handle,x:i32,y:i32,text:*const u16,count:i32)->i32;
        fn GdiFlush()->i32;
    }
    let text=s.encode_utf16().collect::<Vec<_>>();
    let face="Segoe UI\0".encode_utf16().collect::<Vec<_>>();
    // All GDI resources live on the calling thread only, with deterministic
    // cleanup on every path. The shared UI resource stores only byte masks.
    unsafe{
        let dc=CreateCompatibleDC(null_mut());
        if dc.is_null(){return None;}
        let font=CreateFontW(-pixel_height,0,0,0,400,0,0,0,1,0,0,4,0,face.as_ptr());
        if font.is_null(){DeleteDC(dc);return None;}
        let old_font=SelectObject(dc,font);
        let result=(||{
            if old_font.is_null()||old_font as isize == -1{return None;}
            let mut size=Size{cx:0,cy:0};
            if GetTextExtentPoint32W(dc,text.as_ptr(),text.len()as i32,&mut size)==0||
                size.cx<0||size.cx>8192||size.cy<=0||size.cy>64{return None;}
            let width=size.cx as usize;
            let height=size.cy as usize;
            if width==0{return Some(Run{width,height,coverage:vec![]});}
            let info=Info{header:Header{size:40,width:size.cx,height:-size.cy,planes:1,bits:32,
                compression:0,image_size:0,xppm:0,yppm:0,used:0,important:0},colors:[0]};
            let mut pixels=null_mut();
            let bmp=CreateDIBSection(dc,&info,0,&mut pixels,null_mut(),0);
            if bmp.is_null(){return None;}
            if pixels.is_null(){DeleteObject(bmp);return None;}
            let old_bmp=SelectObject(dc,bmp);
            let run=if !old_bmp.is_null()&&old_bmp as isize!=-1{
                std::ptr::write_bytes(pixels as *mut u8,0,width*height*4);
                SetTextColor(dc,0x00ffffff);SetBkColor(dc,0);SetBkMode(dc,2);
                let ok=TextOutW(dc,0,0,text.as_ptr(),text.len()as i32);
                GdiFlush();
                let run=if ok!=0{
                    let bytes=std::slice::from_raw_parts(pixels as *const u8,width*height*4);
                    Some(Run{width,height,coverage:bytes.chunks_exact(4).map(|p|((p[0]as u32+p[1]as u32+p[2]as u32)/3)as u8).collect()})
                }else{None};
                SelectObject(dc,old_bmp);run
            }else{None};
            DeleteObject(bmp);run
        })();
        if !old_font.is_null()&&old_font as isize!=-1{SelectObject(dc,old_font);}
        DeleteObject(font);DeleteDC(dc);
        result
    }
}
#[cfg(all(test,windows))]
mod tests{
    #[test]
    fn editor_system_font_polish(){
        let run=super::rasterize("Słowianie – Łódź, Święty las",14).expect("Windows system font");
        assert!(run.width>50 && run.height<=20);
        assert!(run.coverage.iter().any(|&v|v>0));
        assert_eq!(run.coverage.len(),run.width*run.height);
    }
}
