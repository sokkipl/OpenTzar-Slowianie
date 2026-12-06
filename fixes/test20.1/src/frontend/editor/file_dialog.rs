//! Windows native WMP open/save dialogs; no shell or PowerShell dependency.
use std::path::{Path,PathBuf};
#[cfg(windows)]
fn choose_type(save:bool,initial:Option<&Path>,owner:isize,campaign:bool,portrait:bool,media:bool)->retzar::Result<Option<PathBuf>>{
    use std::{ffi::{c_void,OsString},os::windows::ffi::{OsStrExt,OsStringExt}};
    #[repr(C)]
    struct Ofn {
        size:u32,owner:*mut c_void,instance:*mut c_void,filter:*const u16,
        custom_filter:*mut u16,max_custom:u32,filter_index:u32,
        file:*mut u16,max_file:u32,file_title:*mut u16,max_title:u32,
        initial_dir:*const u16,title:*const u16,flags:u32,file_offset:u16,extension:u16,
        default_ext:*const u16,custom_data:isize,hook:*mut c_void,template:*const u16,
        reserved:*mut c_void,reserved_word:u32,flags_ex:u32,
    }
    #[link(name="comdlg32")]
    unsafe extern "system"{
        fn CommDlgExtendedError()->u32;
        fn GetOpenFileNameW(ofn:*mut Ofn)->i32;
        fn GetSaveFileNameW(ofn:*mut Ofn)->i32;
    }
    // Explorer shell extensions expect an STA on the dedicated open-dialog thread.
    #[link(name="ole32")]
    unsafe extern "system" {
        fn OleInitialize(reserved:*mut c_void)->i32;
        fn OleUninitialize();
    }
    struct Apartment;
    impl Drop for Apartment {
        fn drop(&mut self){unsafe{OleUninitialize()}}
    }
    let _apartment=if save{None}else{
        let hr=unsafe{OleInitialize(std::ptr::null_mut())};
        if hr<0{return Err(format!("Inicjalizacja okna wyboru pliku: 0x{hr:08X}").into());}
        Some(Apartment)
    };
    let filter:Vec<u16>=if media{"Zasoby narracji (*.bmp;*.wav;*.mid;*.midi)\0*.bmp;*.wav;*.mid;*.midi\0\0"}else if portrait{"Portret BMP (*.bmp)\0*.bmp\0\0"}else if campaign{"Kampanie Tzara (*.wcm)\0*.wcm\0\0"}else{"Mapy Tzara (*.wmp)\0*.wmp\0\0"}.encode_utf16().collect();
    let title:Vec<u16>=if media{"Importuj zasób narracji\0"}else if portrait{"Importuj portret BMP\0"}else{match (campaign,save){(true,true)=>"Zapisz kopię kampanii WCM\0",(true,false)=>"Otwórz kampanię WCM\0",(false,true)=>"Zapisz nową mapę\0",(false,false)=>"Otwórz mapę WMP\0"}}.encode_utf16().collect();
    let ext:Vec<u16>=if media{"\0"}else if portrait{"bmp\0"}else if campaign{"wcm\0"}else{"wmp\0"}.encode_utf16().collect();
    let directory=initial.map(|p|p.as_os_str().encode_wide().chain([0]).collect::<Vec<_>>());
    let mut buffer=vec![0u16;32768];
    let mut ofn:Ofn=unsafe{std::mem::zeroed()};
    ofn.owner=owner as *mut c_void;
    ofn.size=std::mem::size_of::<Ofn>()as u32;
    ofn.filter=filter.as_ptr();ofn.filter_index=1;
    ofn.file=buffer.as_mut_ptr();ofn.max_file=buffer.len()as u32;
    ofn.title=title.as_ptr();ofn.default_ext=ext.as_ptr();
    if let Some(dir)=&directory{ofn.initial_dir=dir.as_ptr();}
    ofn.flags=0x00080000|0x00000008|0x00000800|if save{0x00000002}else{0x00001000};
    let ok=unsafe{if save{GetSaveFileNameW(&mut ofn)}else{GetOpenFileNameW(&mut ofn)}};
    if ok==0{
        let code=unsafe{CommDlgExtendedError()};
        if code==0{return Ok(None);}
        return Err(format!("Windows nie otworzył okna wyboru pliku (0x{code:04X})").into());
    }
    let n=buffer.iter().position(|&x|x==0).ok_or("Nieprawidłowa nazwa pliku w oknie Windows")?;
    Ok(Some(PathBuf::from(OsString::from_wide(&buffer[..n]))))
}
#[cfg(not(windows))]
fn choose_type(save:bool,_initial:Option<&Path>,_owner:isize,campaign:bool,portrait:bool,media:bool)->retzar::Result<Option<PathBuf>>{
    let mut cmd=std::process::Command::new("zenity");
    cmd.args(["--file-selection",if media{"--file-filter=Zasoby narracji | *.bmp *.wav *.mid *.midi"}else if portrait{"--file-filter=Portret BMP | *.bmp"}else if campaign{"--file-filter=Kampanie Tzara | *.wcm"}else{"--file-filter=Mapy Tzara | *.wmp"}]);
    if save{cmd.args(["--save","--confirm-overwrite"]);}
    let out=cmd.output()?;
    if out.status.code()==Some(1){return Ok(None);}
    if !out.status.success(){return Err("Błąd okna wyboru pliku".into());}
    Ok(Some(PathBuf::from(String::from_utf8(out.stdout)?.trim_end())))
}


pub fn choose(save:bool,initial:Option<&Path>,owner:isize)->retzar::Result<Option<PathBuf>>{
    choose_type(save,initial,owner,false,false,false)
}
pub fn choose_campaign(save:bool,initial:Option<&Path>,owner:isize)->retzar::Result<Option<PathBuf>>{
    choose_type(save,initial,owner,true,false,false)
}
pub fn choose_portrait(initial:Option<&Path>,owner:isize)->retzar::Result<Option<PathBuf>>{
    choose_type(false,initial,owner,false,true,false)
}
pub fn choose_story_asset(initial:Option<&Path>,owner:isize)->retzar::Result<Option<PathBuf>>{
    choose_type(false,initial,owner,false,false,true)
}
pub fn confirm(_owner:isize,text:&str)->bool{
    #[cfg(windows)] {message(_owner,text,0x134)==6}
    #[cfg(not(windows))] {retzar::picker::confirm(text)}
}

#[cfg(windows)]
pub fn owner(world:&mut bevy::prelude::World)->isize{
    use bevy::{prelude::With,window::{PrimaryWindow,RawHandleWrapper}};
    use winit::raw_window_handle::RawWindowHandle;
    let mut query=world.query_filtered::<&RawHandleWrapper,With<PrimaryWindow>>();
    match query.single(world).map(|handle|handle.get_window_handle()){
        Ok(RawWindowHandle::Win32(handle))=>handle.hwnd.get(),
        _=>0,
    }
}
#[cfg(not(windows))]
pub fn owner(_: &mut bevy::prelude::World)->isize{0}

#[cfg(windows)]
fn message(owner:isize,text:&str,style:u32)->i32{
    #[link(name="user32")]
    unsafe extern "system"{fn MessageBoxW(hwnd:*mut std::ffi::c_void,text:*const u16,title:*const u16,style:u32)->i32;}
    let text:Vec<u16>=text.encode_utf16().chain([0]).collect();
    let title:Vec<u16>="Edytor map OpenTzar".encode_utf16().chain([0]).collect();
    unsafe{MessageBoxW(owner as *mut _,text.as_ptr(),title.as_ptr(),style)}
}
pub fn discard(_owner:isize)->bool{
    let text="Otworzyć inną mapę i odrzucić niezapisane zmiany?";
    #[cfg(windows)] {message(_owner,text,0x134)==6}
    #[cfg(not(windows))] {retzar::picker::confirm(text)}
}
pub fn error(_owner:isize,text:&str){
    #[cfg(windows)] {message(_owner,text,0x10);}
    #[cfg(not(windows))] {retzar::picker::error(text);}
}

pub fn info(_owner:isize,text:&str){
    #[cfg(windows)] {message(_owner,text,0x40);}
    #[cfg(not(windows))] {retzar::picker::error(text);}
}
