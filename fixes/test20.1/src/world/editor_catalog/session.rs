//! Small move-only editor session. Existing native records are kept intact
//! except for explicitly edited coordinates. No production UI or deletion.
use super::{hpfs, records};
use super::super::class;
use std::collections::BTreeMap;

type EditResult<T> = Result<T, &'static str>;
const MAX_HISTORY: usize = 1024;
#[derive(Clone, Copy)]
struct Move { index: usize, before: [u16; 2], after: [u16; 2] }
pub struct Session {
    raw: Vec<u8>,
    object_name: Vec<u8>,
    header_name: Vec<u8>,
    header: Vec<u8>,
    records: Vec<records::Record>,
    side: usize,
    undo: Vec<Move>,
    redo: Vec<Move>,
}
fn cell(r: &records::Record) -> [u16; 2] {
    [u16::from_le_bytes([r.payload[8],r.payload[9]]),
     u16::from_le_bytes([r.payload[10],r.payload[11]])]
}
fn set_cell(r: &mut records::Record, pos: [u16; 2]) {
    r.payload[8..10].copy_from_slice(&pos[0].to_le_bytes());
    r.payload[10..12].copy_from_slice(&pos[1].to_le_bytes());
}
impl Session {
    /// side must come from the engine's decoded terrain, not a UI estimate.
    /// Ambiguous nonzero object IDs are rejected in this experimental session.
    pub fn open(raw: &[u8], side: usize) -> EditResult<Self> {
        if side == 0 || side > 65536 { return Err("invalid map side"); }
        let a = hpfs::read(raw)?;
        let mut objects = a.files.keys().filter(|n| n.ends_with(b".objects"));
        let on = objects.next().ok_or("missing objects")?.clone();
        if objects.next().is_some() { return Err("multiple missions"); }
        let mut hn = on.strip_suffix(b".objects").ok_or("invalid member")?.to_vec();
        hn.extend_from_slice(b".header");
        let header = a.files.get(&hn).ok_or("missing header")?.data.clone();
        let recs = records::decode(&a.files.get(&on).ok_or("missing objects")?.data, &header)?;
        Ok(Self { raw: raw.to_vec(), object_name: on, header_name: hn, header,
            records: recs, side, undo: Vec::new(), redo: Vec::new() })
    }
    pub fn records(&self) -> &[records::Record] { &self.records }
    pub fn can_undo(&self) -> bool { !self.undo.is_empty() }
    pub fn can_redo(&self) -> bool { !self.redo.is_empty() }
    /// The caller validates full footprint, occupancy, terrain and any script
    /// semantics before accepting a move. Zero IDs and non-unit/building
    /// classes are excluded; complex walls/gates/bridges are deferred.
    pub fn move_object(&mut self, id: u16, to: [u16; 2],
        allowed: impl FnOnce(&[records::Record], usize, [u16; 2]) -> bool) -> EditResult<()> {
        if id == 0 || to.iter().any(|&v| v as usize >= self.side) { return Err("invalid move"); }
        let mut matches=self.records.iter().enumerate().filter(|(_,r)|r.id()==Ok(id));
        let (index,_)=matches.next().ok_or("object not found")?;
        if matches.next().is_some(){return Err("Powtarzające się ID obiektu");}
        let r = &self.records[index];
        let c = r.class()?;
        if class::is_marker(c) || [class::WALL_STONE,class::WALL_WOOD,class::GATE_STONE,
            class::GATE_WOOD,class::BRIDGE].contains(&c) ||
            !(class::is_unit(c) || (class::TOWER_STONE..=class::EVILCASTLE).contains(&c)
                || c == class::DUMMY) { return Err("class move unsupported"); }
        let before = cell(r);
        if before == to { return Ok(()); }
        if !allowed(&self.records,index,to) { return Err("placement rejected"); }
        if self.undo.len() == MAX_HISTORY { self.undo.remove(0); }
        set_cell(&mut self.records[index],to);
        self.undo.push(Move { index,before,after:to });
        self.redo.clear();
        Ok(())
    }
    pub fn undo(&mut self) -> bool {
        let Some(m) = self.undo.pop() else { return false; };
        set_cell(&mut self.records[m.index],m.before);
        self.redo.push(m);
        true
    }
    pub fn redo(&mut self) -> bool {
        let Some(m) = self.redo.pop() else { return false; };
        set_cell(&mut self.records[m.index],m.after);
        self.undo.push(m);
        true
    }
    /// Returns a new archive; does not touch disk. Only coordinate fields
    /// changed by this session can differ. The writer preserves page layout
    /// because move-only edits do not change member sizes.
    pub fn candidate(&self) -> EditResult<Vec<u8>> {
        let (o,h) = records::encode(&self.records,&self.header)?;
        hpfs::rewrite(&self.raw,&BTreeMap::from([
            (self.object_name.clone(),o),(self.header_name.clone(),h)]))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn editor_session_move_undo_redo() {
        let mut p = vec![0;56];
        p[..2].copy_from_slice(&56u16.to_le_bytes());
        p[2..4].copy_from_slice(&1u16.to_le_bytes());
        p[8..10].copy_from_slice(&7u16.to_le_bytes());
        p[10..12].copy_from_slice(&5u16.to_le_bytes());
        p[12]=1; p[13]=4;
        p[14..16].copy_from_slice(&1u16.to_le_bytes());
        let r=records::Record { marker:0,code:2<<16,payload:p };
        // Shipping multiplayer maps reuse IDs. Keep both records intact and
        // reject moves that would select an arbitrary one of the pair.
        let (o,h)=records::encode(&[r.clone(),r.clone()],&[0;24]).unwrap();
        let original=hpfs::fixture(&[(b"map.objects",&o),(b"map.header",&h)]);
        let mut repeated=Session::open(&original,128).unwrap();
        assert!(repeated.move_object(1,[8,9],|_,_,_|true).is_err());
        assert_eq!(repeated.candidate().unwrap(),original);
        let (o,h)=records::encode(&[r],&[0;24]).unwrap();
        let raw=hpfs::fixture(&[(b"map.objects",&o),(b"map.header",&h),(b"map.tiles",b"same")]);
        let mut session=Session::open(&raw,128).unwrap();
        assert_eq!(session.candidate().unwrap(),raw);
        assert!(session.move_object(1,[128,8],|_,_,_|true).is_err());
        assert!(session.move_object(1,[8,9],|_,_,_|false).is_err());
        assert!(!session.can_undo());
        session.move_object(1,[8,9],|recs,i,pos| recs.len()==1 && i==0 && pos==[8,9]).unwrap();
        let edited=session.candidate().unwrap();
        assert_eq!(edited.len(),raw.len());
        assert_eq!(edited.iter().zip(&raw).filter(|(a,b)|a!=b).count(),2);
        assert!(session.undo());
        assert_eq!(session.candidate().unwrap(),raw);
        assert!(session.redo());
        assert_eq!(session.candidate().unwrap(),edited);
        assert!(session.undo());
        session.move_object(1,[10,11],|_,_,_|true).unwrap();
        assert!(!session.can_redo());
    }
}
