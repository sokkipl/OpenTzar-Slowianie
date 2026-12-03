//! Native object members, aligned with MissionWorld::read_original.
//! No HPFS disk writes, fabricated payloads or proxy objects.
use super::super::{class, CLASSES};
use std::collections::BTreeSet;

const BASE: [usize; 7] = [0, 0, 1, 3, 39, 44, 74];
type EditResult<T> = std::result::Result<T, &'static str>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
    pub marker: u8,
    pub code: u32,
    pub payload: Vec<u8>,
}
fn word(p: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([p[at], p[at+1]])
}
fn dword(p: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([p[at], p[at+1], p[at+2], p[at+3]])
}
impl Record {
    pub fn class(&self) -> EditResult<usize> {
        let c = BASE.get((self.code >> 16) as usize).ok_or("unknown object group")?
            + (self.code & 65535) as usize;
        if c >= CLASSES.len() { return Err("unknown engine class"); }
        Ok(c)
    }
    pub fn validate(&self) -> EditResult<()> {
        let p = &self.payload;
        let c = self.class()?;
        if !(56..=65536).contains(&p.len()) ||
            word(p, 0) as usize > p.len() ||
            word(p, 2) as usize != class::stored_base(c) {
            return Err("class/size mismatch");
        }
        Ok(())
    }
    pub fn id(&self) -> EditResult<u16> {
        self.validate()?;
        Ok(word(&self.payload, 14))
    }
}
pub fn decode(objects: &[u8], header: &[u8]) -> EditResult<Vec<Record>> {
    if header.len() < 12 { return Err("short mission header"); }
    let mut at = objects;
    let mut out = Vec::new();
    while !at.is_empty() {
        if at.len() < 9 { return Err("short record header"); }
        let len = dword(at, 5) as usize;
        if !(56..=65536).contains(&len) || len > at.len()-9 {
            return Err("invalid object length");
        }
        let r = Record { marker: at[0], code: dword(at, 1), payload: at[9..9+len].to_vec() };
        r.validate()?;
        out.push(r);
        at = &at[9+len..];
    }
    if out.len() != dword(header, 8) as usize { return Err("object count mismatch"); }
    Ok(out)
}
pub fn encode(records: &[Record], header: &[u8]) -> EditResult<(Vec<u8>, Vec<u8>)> {
    if header.len() < 12 { return Err("short mission header"); }
    let count = u32::try_from(records.len()).map_err(|_| "too many records")?;
    let mut objects = Vec::new();
    for r in records {
        r.validate()?;
        objects.push(r.marker);
        objects.extend(r.code.to_le_bytes());
        objects.extend((r.payload.len() as u32).to_le_bytes());
        objects.extend(&r.payload);
    }
    let mut h = header.to_vec();
    h[8..12].copy_from_slice(&count.to_le_bytes());
    Ok((objects, h))
}
pub fn set_nation(kingdoms: &[u8], player: u8, nation: u8, allowed: impl Fn(u8) -> bool) -> EditResult<Vec<u8>> {
    if kingdoms.len() != 8*152 || !(1..=8).contains(&player) ||
        nation == 0 || nation == 255 || !allowed(nation) {
        return Err("invalid player or unavailable nation");
    }
    let mut out = kingdoms.to_vec();
    out[(player as usize-1)*152+88] = nation;
    Ok(out)
}
/// The template must be an engine-validated native record of the precise
/// requested class, without references to other map objects. The caller must
/// check its terrain footprint and the active nation/class registry separately.
pub fn append_template(
    records: &mut Vec<Record>,
    template: &Record,
    owner: u8,
    nation: u8,
    cell: [u16; 2],
    side: usize,
    id: u16,
    allowed: impl Fn(u8, usize) -> bool,
) -> EditResult<()> {
    template.validate()?;
    if !(1..=8).contains(&owner) || nation == 0 || nation == 255 ||
        template.payload[13] != nation || !allowed(nation, template.class()?) ||
        side == 0 || cell.iter().any(|&v| v as usize >= side) || id == 0 {
        return Err("invalid placement");
    }
    let mut used = BTreeSet::new();
    for r in records.iter() { used.insert(r.id()?); }
    if used.contains(&id) { return Err("duplicate object id"); }
    let mut r = template.clone();
    r.payload[8..10].copy_from_slice(&cell[0].to_le_bytes());
    r.payload[10..12].copy_from_slice(&cell[1].to_le_bytes());
    r.payload[12] = owner;
    r.payload[14..16].copy_from_slice(&id.to_le_bytes());
    records.push(r);
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    fn record(c: usize, n: u8, id: u16) -> Record {
        let mut p = vec![0; 56];
        p[..2].copy_from_slice(&56u16.to_le_bytes());
        p[2..4].copy_from_slice(&(class::stored_base(c) as u16).to_le_bytes());
        p[13] = n;
        p[14..16].copy_from_slice(&id.to_le_bytes());
        Record { marker: 1, code: if c >= 74 { (6<<16) | (c as u32-74) } else { (3<<16) | (c as u32-3) }, payload:p }
    }
    #[test]
    fn editor_records_roundtrip_and_reject_invalid_placement() {
        let old = record(3, 1, 1);
        let tpl = record(class::TRIBAL, 4, 0);
        let mut objects = vec![old.clone()];
        let allow = |n, c| n == 4 && c == class::TRIBAL;
        append_template(&mut objects, &tpl, 1, 4, [7, 9], 64, 2, allow).unwrap();
        assert!(append_template(&mut objects, &tpl, 1, 4, [64, 9], 64, 3, allow).is_err());
        assert!(append_template(&mut objects, &tpl, 1, 4, [7, 9], 64, 2, allow).is_err());
        assert!(append_template(&mut objects, &tpl, 1, 1, [7, 9], 64, 3, allow).is_err());
        let header = [9u8; 24];
        let (encoded, h) = encode(&objects, &header).unwrap();
        let reread = decode(&encoded, &h).unwrap();
        assert_eq!(reread, objects);
        assert_eq!(reread[0], old);
        assert_eq!(tpl.id().unwrap(), 0);
        assert_eq!(&h[..8], &header[..8]);
        assert_eq!(&h[12..], &header[12..]);
        assert!(decode(&encoded[..encoded.len()-1], &h).is_err());
        let k = vec![0u8; 8*152];
        let changed = set_nation(&k, 1, 4, |n| n == 4).unwrap();
        assert_eq!(changed[88], 4);
        assert_eq!(k[88], 0);
        assert!(set_nation(&k, 1, 5, |n| n == 4).is_err());
    }
}
