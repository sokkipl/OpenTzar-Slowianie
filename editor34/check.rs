    // Test only. Create the production Win32 controls and interrogate their actual values.
    #[cfg(test)]
    unsafe extern "system" fn audit39(hwnd:H,msg:u32,w:usize,l:isize)->isize{
        unsafe{
            let init = procedure(hwnd,msg,w,l);
            if msg!=0x110 {return init}
            let state=&*(l as *const State);
            for c in &state.form.controls {
                if matches!(c.kind,Kind::Label) {continue}
                let id=i32::from(c.id);
                let exists=!GetDlgItem(hwnd,id).is_null();
                let read=|| {
                    let mut buf=[0u16;1024];
                    let n=GetDlgItemTextW(hwnd,id,buf.as_mut_ptr(),1024) as usize;
                    String::from_utf16_lossy(&buf[..n])
                };
                let ok=exists && match &c.kind {
                    Kind::Combo(list,selected)=>
                        SendDlgItemMessageW(hwnd,id,0x146,0,0)==list.len() as isize &&
                        SendDlgItemMessageW(hwnd,id,0x147,0,0)==*selected as isize,
                    Kind::Number(v)|Kind::Bounded(v,_)=>read()==v.to_string(),
                    Kind::Text(t)|Kind::MultiText(t)|Kind::ReadOnly(t)=>read()==*t,
                    _=>true
                };
                if !ok {
                    eprintln!("Dialog {}: control {} did not initialize",state.form.title,id);
                    EndDialog(hwnd,-2);return 1
                }
            }
            procedure(hwnd,0x10,0,0)
        }
    }
    #[cfg(test)]
    let (parent,callback)=if owner == -39{(null_mut(),audit39 as Proc)}else{(parent,callback)};
