//! Native Windows popup menus. The engine owns every action and document.
//! No changes to the WMP format or gameplay, and no extra GUI process.
#[cfg(windows)]
pub fn choose(owner:isize,items:&[(&str,bool)])->Option<Option<usize>>{
    use std::ffi::c_void;
    type Handle=*mut c_void;
    #[repr(C)]struct Point{x:i32,y:i32}
    #[link(name="user32")]
    unsafe extern "system"{
        fn CreatePopupMenu()->Handle;
        fn AppendMenuW(menu:Handle,flags:u32,id:usize,text:*const u16)->i32;
        fn DestroyMenu(menu:Handle)->i32;
        fn GetCursorPos(point:*mut Point)->i32;
        fn TrackPopupMenu(menu:Handle,flags:u32,x:i32,y:i32,reserved:i32,owner:Handle,rect:*const c_void)->u32;
    }
    struct Menu(Handle);
    impl Drop for Menu{fn drop(&mut self){unsafe{DestroyMenu(self.0);}}}
    if owner==0{return None;}
    unsafe{
        let menu=Menu(CreatePopupMenu());
        if menu.0.is_null(){return None;}
        for (i,(label,checked)) in items.iter().enumerate(){
            let text:Vec<u16>=label.encode_utf16().chain([0]).collect();
            let flags=if *checked{8}else{0};
            if AppendMenuW(menu.0,flags,i+1,text.as_ptr())==0{return None;}
        }
        let mut point=Point{x:0,y:0};
        if GetCursorPos(&mut point)==0{return None;}
        // TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON.
        let id=TrackPopupMenu(menu.0,0x182,point.x,point.y+8,0,owner as Handle,std::ptr::null());
        Some(if id==0{None}else{let index=id as usize-1;(index<items.len()).then_some(index)})
    }
}
#[cfg(not(windows))]
pub fn choose(_:isize,_:&[(&str,bool)])->Option<Option<usize>>{None}
