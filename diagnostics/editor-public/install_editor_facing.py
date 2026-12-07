"""Random native facing for newly placed units and selected groups."""
from pathlib import Path
import sys
root=Path(sys.argv[1])/"src"
def once(s,a,b):
    assert s.count(a)==1,f"Facing anchor {a[:110]!r}: {s.count(a)}"
    return s.replace(a,b,1)
p=root/"world/editor_catalog/templates.rs"
s=p.read_text(encoding="utf-8")
s=once(s,"    prepare_geometry(&mut o,orientation);",'''    prepare_geometry(&mut o,orientation);
    // High bit marks a chosen native 8-way direction, not a sprite frame.
    if class::is_unit(class_id)&&orientation&0x80!=0{
        o.variant=0x8000|u16::from(orientation&7);
        o.data[16..18].copy_from_slice(&o.variant.to_le_bytes());
    }''')
p.write_text(s,encoding="utf-8")
p=root/"world/editor_catalog/workspace.rs"
s=p.read_text(encoding="utf-8")
s=once(s,"    pub attack:Option<u16>,pub defense:Option<u16>,pub level:Option<u16>,","    pub attack:Option<u16>,pub defense:Option<u16>,pub level:Option<u16>,pub facing_seed:Option<u64>,")
s=once(s,"pub const MAX_WALL_SEGMENTS:usize=512;",'''pub const MAX_WALL_SEGMENTS:usize=512;
pub fn random_facing(seed:u64,id:u64)->u8{
    // Stable per object; no dependency or random state in gameplay.
    let mut x=seed.wrapping_add(id.wrapping_mul(0x9e3779b97f4a7c15));
    x=(x^(x>>30)).wrapping_mul(0xbf58476d1ce4e5b9);
    x=(x^(x>>27)).wrapping_mul(0x94d049bb133111eb);
    ((x^(x>>31))&7)as u8
}
#[cfg(test)]
#[test]
fn editor_random_facing_varies_and_stays_native(){
    let dirs=(0..100).map(|id|random_facing(42,id)).collect::<std::collections::BTreeSet<_>>();
    assert_eq!(dirs.len(),8);assert_eq!(random_facing(42,5),random_facing(42,5));
}''')
s=once(s,"            if let Some(owner)=change.owner{r.payload[12]=owner;}",'''            if let Some(seed)=change.facing_seed{
                if !class::is_unit(o.class){return Err("Losowy kierunek wymaga grupy jednostek".into());}
                put_word(&mut r.payload,16,0x8000|u16::from(random_facing(seed,u64::from(id))));
            }
            if let Some(owner)=change.owner{r.payload[12]=owner;}''')
s=once(s,"            out.flags=u32::from_le_bytes(r.payload[4..8].try_into().unwrap());","            out.flags=u32::from_le_bytes(r.payload[4..8].try_into().unwrap());\n            out.variant=u16::from_le_bytes(r.payload[16..18].try_into().unwrap());")
s=once(s,"o.variant=(o.variant&!7)|((o.variant+2)&7);","o.variant=(o.variant&!7)|(((o.variant&7)+2)&7);")
p.write_text(s,encoding="utf-8")
p=root/"frontend/editor/native_dialog.rs"
s=p.read_text(encoding="utf-8")
s=once(s,'w:310,h:179,controls:vec![]','w:310,h:202,controls:vec![]')
s=once(s,"    f.buttons([192,157,50,14],[250,157,50,14]);","""    f.label([8,143,130,10],"Kierunek jednostek");
    f.add(7606,[145,141,155,60],"",Kind::Combo(vec!["Bez zmian".into(),"Losowy".into()],0));
    f.buttons([192,180,50,14],[250,180,50,14]);""")
s=once(s,"Dialog::Accepted(v) if v.len()==6=>{\n            let value=|i:usize|u16::try_from(v[i]).ok();","Dialog::Accepted(v) if v.len()==7=>{\n            let value=|i:usize|u16::try_from(v[i]).ok();")
s=once(s,"level:value(5)})","level:value(5),facing_seed:(v[6]==1).then(||std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos()as u64)})")
p.write_text(s,encoding="utf-8")
p=root/"frontend/editor.rs"
s=p.read_text(encoding="utf-8")
s=once(s,"    Playtest,SaveTemplate,","    ToggleRandomFacing,Playtest,SaveTemplate,")
s=once(s,"    playtest:Option<PlaytestRun>,","    random_facing:bool,facing_counter:u64,\n    playtest:Option<PlaytestRun>,")
s=once(s,"        playtest:None,","        random_facing:false,facing_counter:std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos()as u64,\n        playtest:None,")
s=once(s,'("Obróć w prawo\\tR",Action::Rotate),','("Obróć w prawo\\tR",Action::Rotate),("Losowy kierunek jednostek",Action::ToggleRandomFacing),')
s=once(s,"        Action::Playtest=>start_playtest(w,e),","""        Action::ToggleRandomFacing=>{
            e.random_facing=!e.random_facing;
            e.status=format!("Losowy kierunek jednostek: {}",if e.random_facing{"włączony"}else{"wyłączony"});
        }
        Action::Playtest=>start_playtest(w,e),""")
s=once(s,"    Action::Pan=>e.pan_mode,_=>false,","    Action::Pan=>e.pan_mode,Action::ToggleRandomFacing=>e.random_facing,_=>false,")
s=once(s,"Brush::Place(nation,class_id)=>Some(Edit::Place{owner:e.owner,nation,class_id,cell,orientation:e.orientation}),","""Brush::Place(nation,class_id)=>{
                let orientation=if e.random_facing&&world::class::is_unit(class_id){
                    e.facing_counter=e.facing_counter.wrapping_add(1);
                    0x80|world::editor_catalog::workspace::random_facing(e.facing_counter,u64::from(cell[0])<<16|u64::from(cell[1]))
                }else{e.orientation};
                Some(Edit::Place{owner:e.owner,nation,class_id,cell,orientation})
            },""")
p.write_text(s,encoding="utf-8")
print("Random direction overlay applied")
