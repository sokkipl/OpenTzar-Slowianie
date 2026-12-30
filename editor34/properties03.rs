// Additional property sheets. Only return a proposal after every field validates.
use super::{Form,Kind,Dialog,show,identity_form,identity_values,native_stats_form,native_stats_values,Identity,NativeObjectStats};
use super::super::{Workspace,State,Edit,PlayerEdit,ObjectLibrary,race,world};
use retzar::Result;
use world::class;

fn read(owner:isize,f:Form)->Result<Option<Vec<u32>>>{
    match show(owner,f){
        Dialog::Accepted(v)=>Ok(Some(v)),Dialog::Cancelled=>Ok(None),
        Dialog::Unavailable=>Err("Nie udało się otworzyć właściwości".into())
    }
}
fn toggle(f:&mut Form,id:u16,y:i16,label:&str,on:bool){
    f.label([10,y+2,166,12],label);
    f.add(id,[180,y,147,65],"",Kind::Combo(vec!["Nie".into(),"Tak".into()],on as usize));
}
fn number(f:&mut Form,id:u16,y:i16,label:&str,v:u16){
    f.label([10,y+2,166,12],label);
    f.add(id,[180,y,147,14],"",Kind::Bounded(v as u32,65535));
}
fn unit_sheet(id:u16,label:&str,player:u8,stats:NativeObjectStats,identity:&Identity,small:&[String],large:&[String],carry:bool,story:bool)->Form{
    let mut f=Form{title:format!("Jednostka #{id} — {label}"),w:380,h:286,controls:vec![]};
    for (i,t) in ["Parametry","Nazwa i portrety","Scenariusz"].into_iter().enumerate(){
        f.add(9100+i as u16,[8+121*i as i16,6,119,17],t,Kind::Button);
    }
    let mut flags=Form{title:String::new(),w:370,h:200,controls:vec![]};
    toggle(&mut flags,1,10,"Przenieś do kolejnej misji",carry);
    toggle(&mut flags,2,34,"Jednostka fabularna",story);
    flags.label([10,62,342,36],"Bohater kampanii wymaga unikatowego imienia. Przedmioty dodasz przez Edycja → Ekwipunek startowy.");
    for (page,form) in [native_stats_form(label,id,player,stats),identity_form(id,identity,small,large),flags].into_iter().enumerate(){
        for (i,mut c) in form.controls.into_iter().filter(|c|!matches!(c.kind,Kind::Button)).enumerate(){
            c.id=9200+100*page as u16+i as u16;c.y+=25;
            f.controls.push(c);
        }
    }
    f.buttons([264,262,50,14],[322,262,50,14]);f
}
fn unit(owner:isize,w:&Workspace,id:u16,lib:&ObjectLibrary)->Result<Option<State>>{
    let stats=w.native_object_stats(id)?;
    let identity=w.object_identity(id)?;
    let carry=w.campaign_carry(id)?;
    let o=w.state.mission.objects.iter().find(|o|o.id==id).ok_or("Brak jednostki")?;
    let story=o.flags&world::FLAG_STORY!=0;
    let mut small=w.portrait_choices(48)?;let mut large=w.portrait_choices(96)?;
    for (list,prev) in [(&mut small,&identity.portrait),(&mut large,&identity.portrait_large)]{
        list.retain(|n|!n.is_empty());list.insert(0,String::new());
        if !list.contains(prev){list.push(prev.clone());}
    }
    let form=unit_sheet(id,&lib.class_label(o),o.owner,stats,&identity,&small,&large,carry,story);
    let Some(v)=read(owner,form)? else{return Ok(None)};
    if v.len()<19{return Err("Niepełne właściwości jednostki".into())}
    let after=native_stats_values(stats,&v[..13]).ok_or("Błędne parametry")?;
    let n=v.len()-2;
    let name=identity_values(&v[13..n],&small,&large).ok_or("Błędny opis jednostki")?;
    let (to_carry,to_story)=(v[n]!=0,v[n+1]!=0);
    if (after,&name,to_carry,to_story)==(stats,&identity,carry,story){return Ok(None)}
    let mut d=w.staged()?;
    if carry&&!to_carry{d.state=d.propose_campaign_carry(id,false)?;}
    if name!=identity{d.state=d.propose_identity(id,&name)?;}
    if stats!=after{d.state=d.propose_native_object_stats(id,after)?;}
    if story!=to_story{d.state=d.propose_batch(&[id],12,to_story as u32)?;}
    if !carry&&to_carry{d.state=d.propose_campaign_carry(id,true)?;}
    Ok(Some(d.state))
}
fn group(owner:isize,w:&Workspace,ids:&[u16])->Result<Option<State>>{
    if !ids.iter().all(|id|w.state.mission.objects.iter().any(|o|o.id==*id&&class::is_unit(o.class))){
        return super::workbench::batch(owner,w,ids)
    }
    let mut f=Form{title:format!("Wspólne właściwości • {} jednostek",ids.len()),w:360,h:256,controls:vec![]};
    f.label([9,7,340,26],"Zmień tylko wybrane pola. Bieżąca i maksymalna mana mają wspólny tryb, więc ustaw je razem.");
    for (i,label) in ["HP","Maks. HP","Atak","Obrona","Widzenie","Mana","Maks. mana","Poziom"].into_iter().enumerate(){
        let y=37+i as i16*23;
        f.label([10,y+2,92,12],label);
        f.add(9500+i as u16,[106,y,130,55],"",Kind::Combo(vec!["Bez zmian".into(),"Ustaw wartość".into()],0));
        f.add(9510+i as u16,[244,y,100,14],"",Kind::Bounded(0,if i==4{255}else{65535}));
    }
    f.buttons([235,231,50,14],[294,231,50,14]);
    let Some(v)=read(owner,f)? else{return Ok(None)};
    if v.len()!=16{return Err("Niepełne parametry grupy".into())}
    let changes=std::array::from_fn(|i|(v[2*i]!=0).then_some(v[2*i+1]as u16));
    if changes.iter().all(Option::is_none){return Ok(None)}
    Ok(Some(w.propose_group_stats(ids,changes)?))
}
fn item(owner:isize,w:&Workspace,id:u16,o:&world::MapObject,lib:&ObjectLibrary)->Result<Option<State>>{
    let book=o.class==class::ITEM_MAGIC;
    let mut f=Form{title:format!("{} #{id}",if book{"Księga zaklęć"}else{"Mikstura"}),w:340,h:200,controls:vec![]};
    let mut spells=Vec::new();
    let mut identity=w.object_identity(id).ok();
    if book{
        if !matches!(o.data.len(),106|112){return Err("Nieznany format księgi".into())}
        let mut names=Vec::new();
        for n in 0..=255u8{
            if let Some(key)=world::spell_key(n){spells.push(n);names.push(format!("{n} • {}",lib.locale.label("spell_names",key)));}
        }
        let pos=spells.iter().position(|&n|n==o.byte(96)).ok_or("Nieznane zaklęcie. Użyj parametrów obiektów.")?;
        f.label([10,9,83,12],"Zaklęcie");f.add(9550,[96,7,231,160],"",Kind::Combo(names,pos));
        toggle(&mut f,9551,32,"Wymaga many przy rzucaniu",o.byte(97)!=0);
        toggle(&mut f,9552,57,"Odnawianie",o.byte(98)!=0);
        number(&mut f,9553,82,"Czas odnowienia (s)",o.word(100));
        toggle(&mut f,9554,107,"Ograniczone ładunki",o.byte(99)!=0);
        number(&mut f,9555,132,"Liczba ładunków",o.word(102));
        f.add(9556,[10,154,144,15],"Przywróć ustawienia",Kind::Button);
    }else{
        if o.data.len()!=106{return Err("Nieznany format mikstury".into())}
        for (i,(label,at)) in [("Punkty życia",18),("Mana",36),("Atak",22),("Obrona",24),("Doświadczenie",28)].into_iter().enumerate(){
            number(&mut f,9560+i as u16,10+25*i as i16,label,o.word(at));
        }
        f.label([10,139,320,24],"Możesz łączyć efekty. Zero wyłącza dany efekt.");
    }
    if let Some(old)=&identity{
        f.label([10,180,92,12],"Nazwa");
        f.add(9570,[105,178,222,14],"",Kind::Text(old.name.clone()));
    }
    f.h=226;
    f.buttons([222,203,50,14],[282,203,50,14]);
    let Some(values)=read(owner,f)? else{return Ok(None)};
    let (v,mut tail)=values.split_at_checked(if book{6}else{5}).ok_or("Niepełne właściwości")?;
    let mut renamed=false;
    if let Some(old)=&mut identity{
        let name=take_text(&mut tail)?;
        renamed=name!=old.name;
        old.name=name;
    }
    if !tail.is_empty(){return Err("Błędny opis przedmiotu".into())}
    let mut edits=Vec::new();
    if book{
        if v.len()!=6{return Err("Niepełne dane księgi".into())}
        let spell=*spells.get(v[0]as usize).ok_or("Nieznane zaklęcie")?;
        if v[4]!=0&&v[5]==0{return Err("Wymagana dodatnia liczba ładunków".into())}
        if v[2]!=0&&v[3]==0{return Err("Wymagany dodatni czas odnowienia".into())}
        if spell!=o.byte(96){edits.push((19,spell as u32));}
        if v[1]!=(o.byte(97)!=0)as u32{edits.push((24,v[1]));}
        if v[3]!=u32::from(o.word(100)){edits.push((21,v[3]));}
        if v[2]!=(o.byte(98)!=0)as u32||v[3]!=u32::from(o.word(100)){edits.push((25,v[2]));}
        if v[5]!=u32::from(o.word(102)){edits.push((41,v[5]));}
        if v[4]!=(o.byte(99)!=0)as u32{edits.push((20,v[4]));}
    }else{
        if v.len()!=5{return Err("Niepełne dane mikstury".into())}
        for (i,at) in [18,36,22,24,28].into_iter().enumerate(){
            if v[i]!=u32::from(o.word(at)){edits.push((14+i,v[i]));}
        }
    }
    if edits.is_empty()&&!renamed{return Ok(None)}
    let mut d=w.staged()?;
    for (field,val) in edits{d.state=d.propose_batch(&[id],field,val)?;}
    if renamed && let Some(name)=identity{d.state=d.propose_identity(id,&name)?;}
    Ok(Some(d.state))
}
pub fn properties(owner:isize,w:&Workspace,ids:&[u16],lib:&ObjectLibrary)->Result<Option<State>>{
    if ids.len()>1{return group(owner,w,ids)}
    let id=*ids.first().ok_or("Zaznacz obiekt")?;
    let o=w.state.mission.objects.iter().find(|o|o.id==id).ok_or("Nie znaleziono obiektu")?;
    if class::is_unit(o.class){unit(owner,w,id,lib)}else{item(owner,w,id,o,lib)}
}

fn take_text(v:&mut &[u32])->Result<String>{
    let (&n,rest)=v.split_first().ok_or("Brak długości tekstu")?;
    let (chars,next)=rest.split_at_checked(n as usize).ok_or("Niepełny tekst")?;
    *v=next;
    Ok(String::from_utf16(&chars.iter().map(|&u|u as u16).collect::<Vec<_>>())?)
}
pub fn kingdoms(owner:isize,w:&Workspace,lib:&ObjectLibrary)->Result<Option<State>>{
    let kingdoms=&w.state.mission.kingdoms;
    if kingdoms.len()!=8{return Err("Wymagana tabela ośmiu królestw".into())}
    let mut f=Form{title:"Królestwa • ustawienia graczy".into(),w:542,h:248,controls:vec![]};
    for (x,label) in [(7,"Gracz"),(44,"Królestwo"),(165,"Władca"),(286,"Nacja"),(386,"Aktywny"),(455,"Sterowanie")]{
        f.label([x,8,79,11],label);
    }
    let mut choices=Vec::new();
    for (i,k) in kingdoms.iter().enumerate(){
        let y=25+22*i as i16;let id=9600+5*i as u16;
        f.label([8,y+2,33,12],&format!("G{}",i+1));
        f.add(id,[44,y,117,14],"",Kind::Text(k.name.clone()));
        f.add(id+1,[165,y,117,14],"",Kind::Text(k.leader.clone()));
        let mut ns=world::editor_catalog::selectable_nations();
        ns.retain(|&n|n!=k.civilization);ns.insert(0,k.civilization);
        f.add(id+2,[286,y,96,96],"",Kind::Combo(ns.iter().map(|&n|race(n).to_owned()).collect(),0));
        choices.push(ns);
        f.add(id+3,[386,y,65,56],"",Kind::Combo(vec!["Nie".into(),"Tak".into()],k.active as usize));
        f.add(id+4,[455,y,79,56],"",Kind::Combo(vec!["Gracz".into(),"Komputer".into()],k.computer as usize));
    }
    f.label([8,206,390,34],"Nazwa i władca do 31 bajtów. Zmiana nacji nie zmienia pochodzenia jednostek. Surowce i technologie są dostępne w menu Mapa.");
    f.buttons([420,221,50,14],[480,221,50,14]);
    let Some(values)=read(owner,f)? else{return Ok(None)};
    let mut v=values.as_slice();let mut d=w.staged()?;let mut changed=false;
    for (i,k) in kingdoms.iter().enumerate(){
        let name=take_text(&mut v)?;let leader=take_text(&mut v)?;
        let (row,rest)=v.split_at_checked(3).ok_or("Niepełny wiersz")?;v=rest;
        let nation=*choices[i].get(row[0]as usize).ok_or("Nieznana nacja")?;
        let id=i as u8+1;
        if name!=k.name||leader!=k.leader{
            d.state=d.propose_labels(Some(id),&name,&leader)?;changed=true;
        }
        for (different,change) in [(nation!=k.civilization,PlayerEdit::Nation(nation)),((row[1]!=0)!=k.active,PlayerEdit::Active(row[1]!=0)),((row[2]!=0)!=k.computer,PlayerEdit::Computer(row[2]!=0))]{
            if different{d.state=d.propose(Edit::Player{owner:id,change},lib)?.state;changed=true;}
        }
    }
    if !v.is_empty(){return Err("Nadmiarowe dane tabeli".into())}
    Ok(changed.then_some(d.state))
}

#[test]
fn editor_test03_sheet_layout(){
    let stats=NativeObjectStats{values:[0;7],defaults:0xbc0,level:0,resistance:None};
    let names=vec![String::new()];
    let f=unit_sheet(1,"Woj",1,stats,&Identity::default(),&names,&names,false,false);
    let ids=f.controls.iter().map(|c|c.id).collect::<std::collections::BTreeSet<_>>();
    assert_eq!(ids.len(),f.controls.len());
    for page in [9200,9300,9400]{assert!(ids.contains(&page));}
    assert!(!super::template(&f).is_empty());
    let mut text=Vec::new();
    for name in ["Łowca","Świętopełk"]{
        text.push(name.encode_utf16().count()as u32);text.extend(name.encode_utf16().map(u32::from));
    }
    let mut v=text.as_slice();assert_eq!(take_text(&mut v).unwrap(),"Łowca");
    assert_eq!(take_text(&mut v).unwrap(),"Świętopełk");assert!(v.is_empty());
}

#[cfg(all(test,windows))]
#[test]
fn editor_test03_windows_tabs(){
    let stats=NativeObjectStats{values:[100,100,10,5,7,0,0],defaults:0,level:2,resistance:None};
    let names=vec![String::new()];
    let f=unit_sheet(1,"Woj",1,stats,&Identity::default(),&names,&names,false,false);
    let Dialog::Accepted(v)=show(-1,f) else{panic!("Nie udało się przełączyć zakładek")};
    assert_eq!(native_stats_values(stats,&v[..13]),Some(stats));
    assert_eq!(identity_values(&v[13..v.len()-2],&names,&names).unwrap().name,"Łowca");
    assert_eq!(&v[v.len()-2..],&[1,0]);
}
