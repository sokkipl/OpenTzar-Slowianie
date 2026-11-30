//! In-memory WMP editing transaction. No on-disk replacement until the
//! original game maps and independent engine reader have been verified.
use super::{hpfs, records};
use std::collections::BTreeMap;

pub struct Placement {
    pub template: records::Record,
    pub owner: u8,
    pub cell: [u16; 2],
    pub id: u16,
}
pub struct Draft {
    /// Actual map side obtained from the engine's decoded terrain.
    pub side: usize,
    pub nations: BTreeMap<u8, u8>,
    pub placements: Vec<Placement>,
}
/// The caller supplies the current nation/class availability and native
/// reference-free templates. Terrain footprint, object references and actual
/// availability remain caller responsibilities. The original bytes never change.
pub fn apply(
    raw: &[u8],
    draft: &Draft,
    nation_allowed: impl Fn(u8) -> bool,
    class_allowed: impl Fn(u8, usize) -> bool,
) -> Result<Vec<u8>, &'static str> {
    if draft.side == 0 || draft.side > 65536 { return Err("invalid map side"); }
    let archive = hpfs::read(raw)?;
    let mut prefixes = archive.files.keys().filter_map(|k| k.strip_suffix(b".objects"));
    let prefix = prefixes.next().ok_or("missing mission objects")?;
    if prefixes.next().is_some() { return Err("multiple missions"); }
    let name = |suffix: &[u8]| {
        let mut v = prefix.to_vec();
        v.extend_from_slice(suffix);
        v
    };
    let on = name(b".objects");
    let hn = name(b".header");
    let kn = name(b".kingdominfo");
    let objects = &archive.files.get(&on).ok_or("missing objects")?.data;
    let header = &archive.files.get(&hn).ok_or("missing header")?.data;
    let mut kingdoms = archive.files.get(&kn).ok_or("missing kingdoms")?.data.clone();
    if kingdoms.len() != 8*152 { return Err("invalid kingdoms"); }
    let mut recs = records::decode(objects, header)?;
    for (&player, &nation) in &draft.nations {
        kingdoms = records::set_nation(&kingdoms, player, nation, &nation_allowed)?;
    }
    for p in &draft.placements {
        if !(1..=8).contains(&p.owner) { return Err("unsupported owner"); }
        let nation = kingdoms[(p.owner as usize-1)*152+88];
        if !nation_allowed(nation) { return Err("owner nation unavailable"); }
        records::append_template(&mut recs, &p.template, p.owner, nation, p.cell,
            draft.side, p.id, &class_allowed)?;
    }
    let mut replacements = BTreeMap::new();
    if !draft.placements.is_empty() {
        let (o,h) = records::encode(&recs, header)?;
        replacements.insert(on, o);
        replacements.insert(hn, h);
    }
    if !draft.nations.is_empty() { replacements.insert(kn, kingdoms); }
    hpfs::rewrite(raw, &replacements)
}
#[cfg(test)]
mod tests {
    use super::*;
    use super::super::super::class;
    #[test]
    fn editor_draft_transaction_roundtrip() {
        let header = vec![0u8; 24];
        let mut kingdoms = vec![0u8; 8*152];
        kingdoms[88] = 1;
        let raw = hpfs::fixture(&[
            (b"map.objects", b""), (b"map.header", &header),
            (b"map.kingdominfo", &kingdoms), (b"map.terrain", b"unchanged"),
        ]);
        let mut p = vec![0; 56];
        p[..2].copy_from_slice(&56u16.to_le_bytes());
        p[2..4].copy_from_slice(&(class::TRIBAL as u16).to_le_bytes());
        p[13] = 4;
        let template = records::Record {
            marker: 1, code: (6<<16) | (class::TRIBAL as u32-74), payload:p,
        };
        let mut draft = Draft {
            side: 64, nations: BTreeMap::from([(1,4)]),
            placements: vec![Placement { template, owner:1, cell:[7,9], id:1 }],
        };
        let nations = |n| n == 1 || n == 4;
        let classes = |n,c| n == 4 && c == class::TRIBAL;
        let out = apply(&raw, &draft, nations, classes).unwrap();
        let a = hpfs::read(&out).unwrap();
        let o = records::decode(&a.files[b"map.objects".as_slice()].data,
            &a.files[b"map.header".as_slice()].data).unwrap();
        assert_eq!(o.len(), 1);
        assert_eq!(o[0].class().unwrap(), class::TRIBAL);
        assert_eq!(a.files[b"map.kingdominfo".as_slice()].data[88], 4);
        assert_eq!(a.files[b"map.terrain".as_slice()].data, b"unchanged");
        assert_eq!(hpfs::read(&raw).unwrap().files[b"map.kingdominfo".as_slice()].data[88], 1);
        draft.placements[0].cell = [64,9];
        assert!(apply(&raw, &draft, nations, classes).is_err());
    }
}
