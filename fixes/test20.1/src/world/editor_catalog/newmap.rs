//! Fresh WMP maps: minimal native headers using only documented fields.
//! This is an OpenTzar-generated format; compatibility with the closed 1999
//! editor's allocator has not been established.
use super::hpfs;
use std::collections::BTreeMap;

pub const SIZES:[usize;7]=[64,96,128,192,256,384,512];
pub fn create(side:usize,biome:&str)->crate::Result<Vec<u8>>{
    if !SIZES.contains(&side)||biome.is_empty()||biome.len()>=64||
        !biome.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'_'){
        return Err("Nieprawidlowy rozmiar lub biom".into());
    }
    let mut h=vec![0;1570];
    h[..4].copy_from_slice(b"2mzt");
    h[6..8].copy_from_slice(&(side as u16).to_le_bytes());
    h[0x4c]=2;h[0x4d]=2;h[0x50]=1;
    h[0x56..0x56+13].copy_from_slice(b"OpenTzar mapa");
    h[0xd6..0xd6+biome.len()].copy_from_slice(biome.as_bytes());
    h[0x128..0x12a].copy_from_slice(&200u16.to_le_bytes());
    h[0x12a..0x12e].copy_from_slice(&30u32.to_le_bytes());
    h[0x12e..0x132].copy_from_slice(&100u32.to_le_bytes());
    let mut kingdoms=vec![0;8*152];
    for (i,p) in kingdoms.chunks_exact_mut(152).enumerate(){
        let name=format!("Gracz {}",i+1);
        p[..name.len()].copy_from_slice(name.as_bytes());
        p[64]=u8::from(i<2);
        p[66]=(i+1)as u8;p[67]=(i+1).min(4)as u8;p[88]=1;
        for j in 0..4{p[68+4*j..72+4*j].copy_from_slice(&2000u32.to_le_bytes());}
        let x=if i%2==0{side/4}else{side*3/4};
        let y=if i<2{side/4}else{side*3/4};
        p[84..86].copy_from_slice(&(x as u16).to_le_bytes());
        p[86..88].copy_from_slice(&(y as u16).to_le_bytes());
    }
    let mut diplomacy=Vec::new();
    for a in 0..8{for b in 0..8{
        diplomacy.extend(if a==b{0u32}else{0x10u32}.to_le_bytes());
    }}
    let mut files=BTreeMap::new();
    for (k,v) in [
        ("header",h),("objects",vec![]),
        ("tiles",(0..side*side).flat_map(|_|0x009fu16.to_le_bytes()).collect()),
        ("kingdominfo",kingdoms),("diplomacy",diplomacy),
        ("description",b"Mapa utworzona w OpenTzar\0".to_vec()),
        ("conv",vec![0;2]),("defeat.messages",(0..8).flat_map(|_|[0,1]).collect()),
        ("forbidden.units",vec![0;8]),("forbidden.buildings",vec![0;8]),
        ("forbidden.researches",vec![0;8]),("forbidden.upgrades",vec![0;8]),
        ("initial.researches",vec![0;8]),
    ]{files.insert(format!("opentzar.{k}"),v);}
    files.insert("maps.ini".into(),b"[MAPS]\r\nopentzar=yes\r\n".to_vec());
    files.insert("midis.ini".into(),b"[MUSIC]\r\nSONGSNUMBER=0\r\n".to_vec());
    let raw=hpfs::create_maps(&files)?;
    let c=crate::hpfs::Container::from_bytes(raw.clone())?;
    let g=crate::map::MapGrid::read(&c,"MAPS/opentzar.header")?;
    let m=crate::world::MissionWorld::read_original(&c,&g)?;
    if g.side!=side||m.objects.len()!=0||m.kingdoms.len()!=8||
        m.kingdoms.iter().filter(|k|k.active).count()!=2 {
        return Err("Kontrola nowej mapy nieudana".into());
    }
    Ok(raw)
}
#[cfg(test)]
mod tests{
    #[test]
    fn editor_newmap_native_reader(){
        for n in [64,128,512]{
            let raw=super::create(n,"grass").unwrap();
            let w=super::super::workspace::Workspace::open(raw).unwrap();
            assert_eq!(w.state.grid.side,n);
            assert!(w.state.grid.cells.iter().all(|&x|x==0x9f));
            assert_eq!(w.state.mission.kingdoms.len(),8);
            assert_eq!(w.state.mission.starting_positions[0],Some([(n/4)as u16,(n/4)as u16]));
        }
        assert!(super::create(63,"grass").is_err());
    }
}
