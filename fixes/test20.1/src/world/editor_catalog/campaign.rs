//! Native WCM editor, built on the same HPFS and WMP readers as the game.
//! Existing WMP payloads are preserved verbatim. Unknown WCM metadata is
//! not silently discarded; such archives remain read-only in this candidate.
use super::{hpfs,save,triggers,workspace::Workspace};
use crate::{assets::{Ini,legacy_bytes,legacy_text},hpfs::Container,script::{self,Action,Script},Result};
use std::{collections::{BTreeMap,BTreeSet},path::Path,fs,io};

pub const MAX_MISSIONS:usize=128;
pub const MAX_BYTES:usize=128*1024*1024;
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Mission{
    pub name:String,
    pub start:bool,
    pub raw:Vec<u8>,
}
#[derive(Clone,Debug,Default,PartialEq,Eq)]
pub struct Draft{
    pub description:String,
    pub missions:Vec<Mission>,
}
fn normalize(path:&str)->String{path.replace('\\',"/").to_ascii_lowercase()}
fn mission_path(name:&str)->String{format!("maps/{name}.wmp").to_ascii_lowercase()}
fn encoded(text:&str,max:usize)->Result<Vec<u8>>{
    if text.contains('\0')||text.chars().count()>max{return Err("Nieprawidłowa długość opisu".into());}
    let bytes=legacy_bytes(text);
    if legacy_text(&bytes)!=text{return Err("Opis nie mieści się w kodowaniu Tzara".into());}
    Ok(bytes)
}
fn inspect(raw:&[u8])->Result<(String,String,usize,Script)>{
    if raw.len()>MAX_BYTES{return Err("Mapa przekracza limit edytora".into());}
    let w=Workspace::open(raw.to_vec())?;
    let c=Container::from_bytes(raw.to_vec())?;
    let a=hpfs::read(raw)?;
    let base=w.state.grid.name.replace('\\',"/").to_ascii_lowercase();
    let member=|suffix:&str|a.files.get(format!("{base}.{suffix}").as_bytes()).map(|m|m.data.as_slice()).unwrap_or(&[]);
    let header=member("header");
    if header.len()<0x96{return Err("Niepełny nagłówek misji".into());}
    let title=legacy_text(header[0x56..0x96].split(|&b|b==0).next().unwrap_or(&[])).trim().to_owned();
    let description=legacy_text(member("description")).trim_end_matches('\0').to_owned();
    let parsed=Script::parse(script::counts(header),member("events"),member("actions"),member("rules"))?;
    if c.entries.iter().filter(|e|e.name.to_ascii_lowercase().ends_with(".header")).count()!=1{return Err("Wymagana pojedyncza mapa WMP".into());}
    if parsed.rules.iter().any(|r|r.actions.iter().any(|n|parsed.action(n).is_none())){return Err("Misja ma nierozwiązane odwołanie do akcji".into());}
    Ok((title,description,w.state.grid.side,parsed))
}
impl Mission{
    pub fn details(&self)->Result<(String,String,usize,Vec<String>)>{
        let (title,description,side,script)=inspect(&self.raw)?;
        let links=script.actions.iter().filter_map(|a|match &a.value{Action::LoadMap(path)=>Some(path.clone()),_=>None}).collect();
        Ok((title,description,side,links))
    }
    pub fn set_description(&mut self,title:&str,description:&str)->Result<()>{
        let title=encoded(title,63)?;let mut desc=encoded(description,500)?;
        if title.is_empty()||title.len()>63{return Err("Tytuł misji: 1–63 bajtów".into());}
        desc.push(0);
        let w=Workspace::open(self.raw.clone())?;
        let base=w.state.grid.name.replace('\\',"/").to_ascii_lowercase();
        let archive=hpfs::read(&self.raw)?;
        let header=format!("{base}.header").into_bytes();
        let description=format!("{base}.description").into_bytes();
        let mut h=archive.files.get(&header).ok_or("Brak nagłówka mapy")?.data.clone();
        if h.len()<0x96||!archive.files.contains_key(&description){return Err("Brak obsługiwanego pola opisu".into());}
        h[0x56..0x96].fill(0);h[0x56..0x56+title.len()].copy_from_slice(&title);
        let next=hpfs::rewrite(&self.raw,&BTreeMap::from([(header,h),(description,desc)]))?;
        inspect(&next)?;
        self.raw=next;Ok(())
    }
    pub fn export(&self,path:&Path)->Result<()>{
        save::save_new(path,&self.raw,|b|inspect(b).map(|_|()).map_err(|e|io::Error::new(io::ErrorKind::InvalidData,e.to_string())))?;
        Ok(())
    }
}
impl Draft{
    pub fn import(&mut self,name:&str,raw:Vec<u8>)->Result<()>{
        if !triggers::valid_mission_name(name)||self.missions.len()>=MAX_MISSIONS||self.missions.iter().any(|m|m.name.eq_ignore_ascii_case(name)){
            return Err("Nieprawidłowa lub powtórzona nazwa misji".into());
        }
        let total=self.missions.iter().try_fold(raw.len(),|n,m|n.checked_add(m.raw.len())).ok_or("Za duża kampania")?;
        if total>MAX_BYTES{return Err("Kampania przekracza limit 128 MB".into());}
        inspect(&raw)?;
        self.missions.push(Mission{name:name.into(),start:self.missions.is_empty(),raw});Ok(())
    }
    pub fn move_mission(&mut self,index:usize,to:usize)->Result<()>{
        if index>=self.missions.len()||to>=self.missions.len(){return Err("Brak misji".into());}
        let m=self.missions.remove(index);self.missions.insert(to,m);Ok(())
    }
    pub fn victory_choices(&self,index:usize)->Result<Vec<(String,String)>>{
        let mission=self.missions.get(index).ok_or("Brak misji")?;
        Workspace::open(mission.raw.clone())?.campaign_transition_choices()
    }
    pub fn link_victory(&mut self,source:usize,rule:&str,target:usize)->Result<()>{
        if source==target{return Err("Wybierz inną misję docelową".into());}
        let target=self.missions.get(target).ok_or("Brak misji docelowej")?.name.clone();
        let m=self.missions.get_mut(source).ok_or("Brak misji źródłowej")?;
        let next=Workspace::open(m.raw.clone())?.campaign_link(rule,&target)?;
        inspect(&next)?;
        m.raw=next;Ok(())
    }
    pub fn links(&self)->Result<Vec<Vec<usize>>>{
        let mut result=Vec::new();
        for m in &self.missions{
            let (_,_,_,links)=m.details()?;
            let mut found=Vec::new();
            for link in links{
                let target=normalize(&link);
                let index=self.missions.iter().position(|m|mission_path(&m.name)==target).ok_or_else(||format!("Misja {}: brak celu przejścia {link}",m.name))?;
                if !found.contains(&index){found.push(index);}
            }
            result.push(found);
        }
        Ok(result)
    }
    /// Carry-over uses case-insensitive names, not object IDs. Missing
    /// heroes are warnings: a story can deliberately retire a character.
    pub fn hero_report(&self)->Result<String>{
        use std::fmt::Write as _;
        let links=self.links()?;
        let mut maps=Vec::new();
        let mut report=String::from("Bohaterowie przenoszeni między misjami\n");
        for mission in &self.missions{
            let w=Workspace::open(mission.raw.clone())?;
            let mut names:BTreeMap<String,Vec<String>>=BTreeMap::new();
            for o in &w.state.mission.objects{
                if o.flags&crate::world::FLAG_CARRIED==0{continue;}
                let label=format!("#{}: {}",o.id,o.name);
                if o.name.trim().is_empty(){let _=writeln!(report,"{}: brak nazwy ({label})",mission.name);continue;}
                names.entry(o.name.to_ascii_lowercase()).or_default().push(label);
            }
            let _=writeln!(report,"\n{}: {} nazw bohaterów",mission.name,names.len());
            for group in names.values(){
                let _=writeln!(report,"  {}{}",group.join(", "),if group.len()>1{" – UWAGA: powtórzona nazwa"}else{""});
            }
            maps.push(names);
        }
        for (i,targets) in links.iter().enumerate(){
            for &j in targets{
                let _=writeln!(report,"\n{} → {}",self.missions[i].name,self.missions[j].name);
                for (name,group) in &maps[i]{
                    let status=match maps[j].get(name){
                        Some(next) if next.len()==1&&group.len()==1=>"dopasowanie",
                        Some(_)=>"niejednoznaczne dopasowanie",
                        None=>"brak odpowiednika w kolejnej misji",
                    };
                    let _=writeln!(report,"  {name}: {status}");
                }
            }
        }
        Ok(report)
    }
    pub fn validate(&self)->Result<()>{
        if self.description.trim().is_empty(){return Err("Wpisz tytuł kampanii w pierwszej linii opisu".into());}
        encoded(&self.description,500)?;
        if self.missions.is_empty()||self.missions.len()>MAX_MISSIONS||!self.missions.iter().any(|m|m.start){return Err("Wybierz przynajmniej jedną misję początkową".into());}
        let mut names=BTreeSet::new();
        if self.missions.iter().any(|m|!triggers::valid_mission_name(&m.name)||!names.insert(m.name.to_ascii_lowercase())){return Err("Powtórzona lub błędna nazwa misji".into());}
        if self.missions.iter().try_fold(0usize,|n,m|n.checked_add(m.raw.len())).is_none_or(|n|n>MAX_BYTES){return Err("Za duża kampania".into());}
        let links=self.links()?;
        let mut reached=self.missions.iter().enumerate().filter_map(|(i,m)|m.start.then_some(i)).collect::<BTreeSet<_>>();
        let mut queue=reached.iter().copied().collect::<Vec<_>>();
        while let Some(i)=queue.pop(){for &j in &links[i]{if reached.insert(j){queue.push(j);}}}
        if reached.len()!=self.missions.len(){return Err("Kampania zawiera nieosiągalne misje. Dodaj przejście LoadMap lub zaznacz je jako początkowe.".into());}
        Ok(())
    }
    /// Exact native MAPS/maps.ini and nested .wmp files, not a JSON substitute.
    pub fn build(&self)->Result<Vec<u8>>{
        self.validate()?;
        let mut files=BTreeMap::new();
        let mut ini=String::from("[MAPS]\r\n");
        for m in &self.missions{
            ini.push_str(&format!("{}={}\r\n",m.name,if m.start{"yes"}else{"no"}));
            files.insert(format!("{}.wmp",m.name),m.raw.clone());
        }
        let mut desc=encoded(&self.description,500)?;desc.push(0);
        files.insert("campaign description.ini".into(),desc);
        files.insert("maps.ini".into(),ini.into_bytes());
        let raw=hpfs::create_maps(&files)?;
        let check=Self::open(&raw)?;
        if check!=*self{return Err("Kontrola zapisu WCM nieudana".into());}
        Ok(raw)
    }
    pub fn open(raw:&[u8])->Result<Self>{
        if raw.len()>MAX_BYTES+8*1024*1024{return Err("Kampania przekracza limit edytora".into());}
        let archive=hpfs::read(raw)?;
        let c=Container::from_bytes(raw.to_vec())?;
        let description=legacy_text(&c.get("MAPS/campaign description.ini")?).trim_end_matches('\0').to_owned();
        let index=c.get("MAPS/maps.ini")?;
        let ini=Ini::parse(&index);
        let text=legacy_text(&index);
        let mut entries=Vec::new();let mut section=false;
        for line in text.trim_end_matches('\0').lines().map(str::trim){
            if line.is_empty()||line.starts_with(';'){continue;}
            if line.eq_ignore_ascii_case("[maps]"){if section{return Err("Powtórzona sekcja MAPS".into());}section=true;continue;}
            if !section{return Err("Nierozpoznana sekcja indeksu kampanii".into());}
            let (name,available)=line.split_once('=').ok_or("Nieprawidłowy indeks kampanii")?;
            entries.push((name.trim().to_owned(),available.trim().to_owned()));
        }
        let normalize_entries=|items:Vec<(String,String)>|items.into_iter().map(|(n,v)|(n.to_ascii_lowercase(),v.to_ascii_lowercase())).collect::<BTreeMap<_,_>>();
        if normalize_entries(ini.entries("maps").into_iter().map(|(n,v)|(n.to_owned(),v.to_owned())).collect())!=normalize_entries(entries.clone()){
            return Err("Indeks kampanii niezgodny z parserem silnika".into());
        }
        let mut result=Draft{description,missions:vec![]};
        let mut names=BTreeSet::new();
        for (name,available) in entries{
            if !available.eq_ignore_ascii_case("yes")&&!available.eq_ignore_ascii_case("no"){return Err("Nieobsługiwana dostępność misji".into());}
            let key=mission_path(&name);
            if !names.insert(key.clone()){return Err("Powtórzona misja".into());}
            let raw=archive.files.get(key.as_bytes()).ok_or("Brak zagnieżdżonej mapy")?.data.clone();
            c.open_nested(&key)?;
            result.import(&name,raw)?;
            result.missions.last_mut().unwrap().start=available.eq_ignore_ascii_case("yes");
        }
        if archive.files.len()!=result.missions.len()+2{return Err("WCM zawiera dodatkowe elementy; edycja zablokowana, aby ich nie utracić".into());}
        result.validate()?;
        Ok(result)
    }
    pub fn open_file(path:&Path)->Result<Self>{
        if fs::metadata(path)?.len()>(MAX_BYTES+8*1024*1024)as u64{return Err("Kampania przekracza limit edytora".into());}
        Self::open(&fs::read(path)?)
    }
    pub fn save_as(&self,path:&Path)->Result<()>{
        let raw=self.build()?;
        save::save_new(path,&raw,|b|Self::open(b).map(|_|()).map_err(|e|io::Error::new(io::ErrorKind::InvalidData,e.to_string())))?;
        Ok(())
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    use super::super::newmap;
    #[test]
    fn editor_campaign_wcm_roundtrip(){
        let a=newmap::create(64,"grass").unwrap();
        let b=newmap::create(96,"grass").unwrap();
        let mut d=Draft{description:"Kampania testowa".into(),missions:vec![]};
        d.import("01 Pierwsza",a.clone()).unwrap();
        d.import("02 Druga",b.clone()).unwrap();
        assert!(d.build().is_err());
        d.missions[1].start=true;
        d.move_mission(1,0).unwrap();
        assert!(d.import("02 druga",b.clone()).is_err());
        let raw=d.build().unwrap();
        let reopened=Draft::open(&raw).unwrap();
        assert_eq!(reopened,d);
        assert_eq!(reopened.missions[0].raw,b);
        assert_eq!(reopened.missions[1].raw,a);
        let c=Container::from_bytes(raw).unwrap();
        assert!(c.open_nested("MAPS/01 Pierwsza.wmp").is_ok());
        d.missions[0].set_description("Obrona","Opis misji").unwrap();
        let (title,description,side,_)=d.missions[0].details().unwrap();
        assert_eq!((title.as_str(),description.as_str(),side),("Obrona","Opis misji",96));
    }
    #[test]
    fn editor_campaign_linked_two_missions(){
        use crate::world::editor_catalog::triggers::{Trigger,TriggerWhen,TriggerAction};
        let raw=newmap::create(64,"grass").unwrap();
        let archive=hpfs::read(&raw).unwrap();
        let h=&archive.files[b"maps/opentzar.header".as_slice()].data;
        let player=Workspace::open(raw.clone()).unwrap().state.mission.player();
        assert!((1..=8).contains(&player));
        let members=triggers::append(h,&[],&[],&[],&Trigger{when:TriggerWhen::After(5),action:TriggerAction::Win(player)}).unwrap();
        let linked_source=hpfs::rewrite(&raw,&BTreeMap::from([(b"maps/opentzar.header".to_vec(),members.header)])).unwrap();
        let linked_source=hpfs::add_script_members(&linked_source,b"maps/opentzar.header",&BTreeMap::from([
            (b"maps/opentzar.events".to_vec(),members.events),(b"maps/opentzar.actions".to_vec(),members.actions),(b"maps/opentzar.rules".to_vec(),members.rules),
        ])).unwrap();
        let mut d=Draft{description:"Test przejścia".into(),missions:vec![]};
        d.import("Pierwsza",linked_source.clone()).unwrap();
        d.import("Druga",newmap::create(96,"grass").unwrap()).unwrap();
        assert!(d.build().is_err());
        let choices=d.victory_choices(0).unwrap();
        assert_eq!(choices.len(),1);
        d.link_victory(0,&choices[0].0,1).unwrap();
        assert_eq!(d.links().unwrap(),vec![vec![1],vec![]]);
        let raw=d.build().unwrap();
        let c=Container::from_bytes(raw.clone()).unwrap();
        let map=c.open_nested("MAPS/Pierwsza.wmp").unwrap();
        let parsed=Script::parse(script::counts(&map.get("MAPS/opentzar.header").unwrap()),&map.get("MAPS/opentzar.events").unwrap(),&map.get("MAPS/opentzar.actions").unwrap(),&map.get("MAPS/opentzar.rules").unwrap()).unwrap();
        assert_eq!(parsed.actions[1].value,Action::LoadMap("MAPS\\Druga.wmp".into()));
        let original=Workspace::open(linked_source).unwrap();
        assert!(matches!(&original.state.mission.script.actions[1].value,Action::Win(..)));
        assert_eq!(Draft::open(&raw).unwrap(),d);
    }
    #[test]
    fn editor_campaign_empty_hero_report(){
        let mut d=Draft{description:"Test".into(),missions:vec![]};
        d.import("Pierwsza",newmap::create(64,"grass").unwrap()).unwrap();
        assert!(d.hero_report().unwrap().contains("Pierwsza: 0 nazw bohaterów"));
    }
    #[test]
    fn editor_campaign_missing_link_rejected(){
        let a=newmap::create(64,"grass").unwrap();
        let b=newmap::create(64,"grass").unwrap();
        let mut d=Draft{description:"Kampania testowa".into(),missions:vec![]};
        d.import("Pierwsza",a).unwrap();d.import("Druga",b).unwrap();
        assert!(d.validate().is_err());
        assert!(d.link_victory(0,"missing",1).is_err());
        assert!(d.link_victory(0,"missing",0).is_err());
    }
}
