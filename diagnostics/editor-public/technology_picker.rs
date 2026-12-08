use std::collections::BTreeMap;
use retzar::world::editor_catalog::technology::{Lists,LABELS,valid_name};
use super::{Dialog,Kind,Form,campaign_combo};

pub type TechnologyCatalogueMap = [BTreeMap<String,String>;5];
pub struct TechnologyCatalogue { pub own: TechnologyCatalogueMap, pub all: TechnologyCatalogueMap }
pub fn technology_choice(owner:isize, players:&[(u8,u8,String,&str)])->Dialog<(u8,u8,usize)> {
    if players.is_empty(){return Dialog::Unavailable;}
    let labels=players.iter().map(|(id,_,name,race)|format!("G{id}: {name} ({race})")).collect();
    let (player,nation)=match campaign_combo(owner,"Technologie królestwa","Wybierz królestwo:",labels) {
        Dialog::Accepted(i)=>match players.get(i){Some((id,nation,..))=>(*id,*nation),None=>return Dialog::Unavailable},
        Dialog::Cancelled=>return Dialog::Cancelled,
        Dialog::Unavailable=>return Dialog::Unavailable,
    };
    match campaign_combo(owner,"Technologie królestwa","Wybierz listę:",LABELS.iter().map(|x|(*x).into()).collect()) {
        Dialog::Accepted(i) if i<LABELS.len()=>Dialog::Accepted((player,nation,i)),
        Dialog::Cancelled=>Dialog::Cancelled,
        _=>Dialog::Unavailable,
    }
}

const SOURCE:u16=6600; const TARGET:u16=6601; const ADD:u16=6602;
const REMOVE:u16=6603; const SCOPE:u16=6604; const HEADER:u16=6605;
const ALL_LABEL:[&str;5]=["Wszystkie budynki","Wszystkie jednostki","Wszystkie technologie","Wszystkie ulepszenia","Wszystkie technologie"];
fn picker_form(player:u8,race:&str,category:usize)->Form {
    let mut f=Form{title:format!("G{player} ({race}) – {}",LABELS[category]),w:446,h:250,controls:vec![]};
    f.add(HEADER,[8,7,182,12],"",Kind::Label);
    f.label([254,7,184,12],LABELS[category]);
    f.add(SOURCE,[8,21,184,179],"",Kind::List);
    f.add(TARGET,[254,21,184,179],"",Kind::List);
    f.add(ADD,[198,78,50,16],"Dodaj >",Kind::Button);
    f.add(REMOVE,[198,101,50,16],"< Usuń",Kind::Button);
    f.add(SCOPE,[8,204,184,16],ALL_LABEL[category],Kind::Button);
    f.label([8,230,260,12],"Dwuklik też przenosi wpis. OK zapisuje zmiany.");
    f.buttons([332,228,50,16],[388,228,50,16]); f
}
struct Picker<'a>{
    own:&'a BTreeMap<String,String>,
    all:&'a BTreeMap<String,String>,
    race:&'a str,
    category:usize,
    expanded:bool,
    offered:Vec<String>,
    chosen:Vec<String>,
}
impl Picker<'_>{
    fn refresh(&mut self){
        let occupied=self.chosen.iter().collect::<std::collections::BTreeSet<_>>();
        let source=if self.expanded{self.all}else{self.own};
        self.offered=source.keys().filter(|key|!occupied.contains(key)).cloned().collect();
        self.offered.sort_by_cached_key(|key|source[key].to_lowercase());
    }
    fn add(&mut self,i:usize)->bool{
        let Some(key)=self.offered.get(i) else{return false;};
        if self.chosen.len()>=2048||!valid_name(key)||self.chosen.contains(key){return false;}
        self.chosen.push(key.clone()); true
    }
    fn remove(&mut self,i:usize)->bool{
        if i>=self.chosen.len(){return false;}
        self.chosen.remove(i);true
    }
    fn label(&self,key:&str)->String{
        self.all.get(key).or_else(||self.own.get(key)).cloned().unwrap_or_else(||format!("{key} (z mapy)"))
    }
}
pub fn technology_dialog(owner:isize,player:u8,race:&str,category:usize,catalogue:&TechnologyCatalogue,lists:&Lists)->Dialog<(u8,Lists)> {
    if !(1..=8).contains(&player)||category>=LABELS.len(){return Dialog::Unavailable;}
    let p=player as usize-1;
    let mut data=Picker{own:&catalogue.own[category],all:&catalogue.all[category],race,category,expanded:false,offered:Vec::new(),chosen:lists[category][p].clone()};
    match show(owner,picker_form(player,race,category),&mut data){
        Dialog::Accepted(())=>{let mut result=lists.clone();result[category][p]=data.chosen;Dialog::Accepted((player,result))}
        Dialog::Cancelled=>Dialog::Cancelled,
        Dialog::Unavailable=>Dialog::Unavailable,
    }
}
#[cfg(not(windows))]
fn show(_:isize,_:Form,_:&mut Picker<'_>)->Dialog<()>{Dialog::Unavailable}
#[cfg(windows)]
fn show(owner:isize,form:Form,data:&mut Picker<'_>)->Dialog<()> {
    use std::{ffi::c_void,ptr::null_mut};
    type H=*mut c_void;
    type Proc=unsafe extern "system" fn(H,u32,usize,isize)->isize;
    #[link(name="user32")]
    unsafe extern "system"{
        fn DialogBoxIndirectParamW(module:H,template:*const c_void,parent:H,proc:Proc,arg:isize)->isize;
        fn EndDialog(hwnd:H,result:isize)->i32;
        fn SetWindowLongPtrW(hwnd:H,index:i32,value:isize)->isize;
        fn GetWindowLongPtrW(hwnd:H,index:i32)->isize;
        fn SendDlgItemMessageW(hwnd:H,id:i32,msg:u32,w:usize,l:isize)->isize;
        fn SetDlgItemTextW(hwnd:H,id:i32,text:*const u16)->i32;
    }
    #[link(name="kernel32")]
    unsafe extern "system"{fn GetModuleHandleW(name:*const u16)->H;}
    fn wide(s:&str)->Vec<u16>{s.encode_utf16().chain([0]).collect()}
    fn paint(hwnd:H,data:&mut Picker<'_>,left:usize,right:usize)->bool {
        data.refresh();
        unsafe {
            let mut ok=true;
            for (id,keys,sel) in [(SOURCE,&data.offered,left),(TARGET,&data.chosen,right)] {
                SendDlgItemMessageW(hwnd,id as i32,0x184,0,0); // LB_RESETCONTENT
                for key in keys {
                    let s=wide(&data.label(key));
                    ok &= SendDlgItemMessageW(hwnd,id as i32,0x180,0,s.as_ptr()as isize)>=0;
                }
                if !keys.is_empty(){SendDlgItemMessageW(hwnd,id as i32,0x186,sel.min(keys.len()-1),0);}
            }
            let header=if data.expanded {"Katalog wszystkich nacji".to_owned()}else{format!("Katalog: {}",data.race)};
            let scope=if data.expanded{"Tylko wybrana nacja"}else{ALL_LABEL[data.category]};
            SetDlgItemTextW(hwnd,HEADER as i32,wide(&header).as_ptr());
            SetDlgItemTextW(hwnd,SCOPE as i32,wide(scope).as_ptr());
            ok
        }
    }
    unsafe extern "system" fn proc(hwnd:H,msg:u32,w:usize,l:isize)->isize {
        unsafe {
            if msg==0x110 {
                SetWindowLongPtrW(hwnd,-21,l);
                if !paint(hwnd,&mut *(l as *mut Picker<'_>),0,0){EndDialog(hwnd,-2);}
                return 1;
            }
            if msg==0x10{EndDialog(hwnd,2);return 1;}
            if msg!=0x111{return 0;}
            let command=w as u16;
            let notification=(w>>16) as u16;
            if command==2{EndDialog(hwnd,2);return 1;}
            if command==1{EndDialog(hwnd,1);return 1;}
            let ptr=GetWindowLongPtrW(hwnd,-21)as *mut Picker<'_>;
            let Some(data)=ptr.as_mut()else{return 0;};
            let left=SendDlgItemMessageW(hwnd,SOURCE as i32,0x188,0,0) as usize; // LB_GETCURSEL; -1 fails bounds check
            let right=SendDlgItemMessageW(hwnd,TARGET as i32,0x188,0,0) as usize;
            let redraw=match (command,notification){
                (ADD,0)|(SOURCE,2)=>data.add(left),
                (REMOVE,0)|(TARGET,2)=>data.remove(right),
                (SCOPE,0)=>{data.expanded=!data.expanded; true}
                _=>return 0,
            };
            let (left,right)=match (command,notification){
                (ADD,0)|(SOURCE,2)=>(left,data.chosen.len().saturating_sub(1)),
                (SCOPE,0)=>(0,right),
                _=>(left,right),
            };
            if redraw&&!paint(hwnd,data,left,right){EndDialog(hwnd,-2);}
            1
        }
    }
    if owner==0{return Dialog::Unavailable;}
    let words=super::template(&form);
    match unsafe{DialogBoxIndirectParamW(GetModuleHandleW(null_mut()),words.as_ptr().cast(),owner as H,proc,data as *mut _ as isize)}{
        1=>Dialog::Accepted(()),2=>Dialog::Cancelled,_=>Dialog::Unavailable,
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn editor_scenario_technology_picker_uses_same_two_lists_for_all_categories(){
        for category in 0..5{
            let f=picker_form(1,"Azja",category);
            assert_eq!(f.controls.iter().filter(|c|matches!(c.kind,Kind::List)).count(),2);
            assert!(f.controls.iter().all(|c|c.x>=0&&c.y>=0&&c.x+c.w<=f.w&&c.y+c.h<=f.h));
            assert!(!super::super::template(&f).is_empty());
        }
    }
    #[test]
    fn editor_scenario_technology_picker_scopes_catalogue_without_losing_existing_names(){
        let own=BTreeMap::from([("own".into(),"Własna".into())]);
        let all=BTreeMap::from([("own".into(),"Własna".into()),("other".into(),"Inna".into())]);
        let mut pick=Picker{own:&own,all:&all,race:"Europa",category:4,expanded:false,offered:vec![],chosen:vec!["old".into()]};
        pick.refresh();assert_eq!(pick.offered,["own"]);
        assert!(pick.add(0));assert!(!pick.add(0));
        pick.expanded=true;pick.refresh();assert_eq!(pick.offered,["other"]);
        assert!(pick.add(0));assert!(!pick.add(usize::MAX));
        pick.expanded=false;pick.refresh();assert!(pick.offered.is_empty());
        assert_eq!(pick.chosen,["old","own","other"]);
        assert_eq!(pick.label("old"),"old (z mapy)");
        assert!(pick.remove(1));pick.refresh();assert_eq!(pick.offered,["own"]);
        assert_eq!(pick.chosen,["old","other"]);
    }
}
