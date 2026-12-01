//! Windows native WMP open/save dialogs; no shell or PowerShell dependency.
use std::path::{Path,PathBuf};
#[cfg(windows)]
pub fn choose(save:bool,initial:Option<&Path>)->Option<PathBuf>{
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
        fn GetOpenFileNameW(ofn:*mut Ofn)->i32;
        fn GetSaveFileNameW(ofn:*mut Ofn)->i32;
    }
    let filter:Vec<u16>="Mapy Tzara (*.wmp)\0*.wmp\0\0".encode_utf16().collect();
    let title:Vec<u16>=if save{"Zapisz nowa mape\0"}else{"Otworz mape WMP\0"}.encode_utf16().collect();
    let ext:Vec<u16>="wmp\0".encode_utf16().collect();
    let directory=initial.map(|p|p.as_os_str().encode_wide().chain([0]).collect::<Vec<_>>());
    let mut buffer=vec![0u16;32768];
    let mut ofn:Ofn=unsafe{std::mem::zeroed()};
    ofn.size=std::mem::size_of::<Ofn>()as u32;
    ofn.filter=filter.as_ptr();ofn.filter_index=1;
    ofn.file=buffer.as_mut_ptr();ofn.max_file=buffer.len()as u32;
    ofn.title=title.as_ptr();ofn.default_ext=ext.as_ptr();
    if let Some(dir)=&directory{ofn.initial_dir=dir.as_ptr();}
    ofn.flags=0x00080000|0x00000008|0x00000800|if save{0x00000002}else{0x00001000};
    let ok=unsafe{if save{GetSaveFileNameW(&mut ofn)}else{GetOpenFileNameW(&mut ofn)}};
    if ok==0{return None;}
    let n=buffer.iter().position(|&x|x==0)?;
    Some(PathBuf::from(OsString::from_wide(&buffer[..n])))
}
#[cfg(not(windows))]
pub fn choose(save:bool,_initial:Option<&Path>)->Option<PathBuf>{
    let mut cmd=std::process::Command::new("zenity");
    cmd.args(["--file-selection","--file-filter=Mapy Tzara | *.wmp"]);
    if save{cmd.args(["--save","--confirm-overwrite"]);}
    let out=cmd.output().ok()?;
    if !out.status.success(){return None;}
    Some(PathBuf::from(String::from_utf8(out.stdout).ok()?.trim_end()))
}
