//! Bridge between native WMP editing and the existing OpenTzar renderer.
//! No simulation ticks, recruitment, AI or game state mutation.
use super::{records::Record, session::Session, save};
use crate::{assets::GameAssets, map::MapGrid, world::{MissionWorld, ObjectLibrary, VisualScene, MapObject}};
use std::{io, path::Path};

type EditResult<T> = std::result::Result<T, &'static str>;

pub struct SceneSession {
    session: Session,
    base: MissionWorld,
    side: usize,
}

fn cell(r: &Record) -> [u16; 2] {
    [u16::from_le_bytes([r.payload[8],r.payload[9]]),
     u16::from_le_bytes([r.payload[10],r.payload[11]])]
}
fn record_matches(r: &Record, o: &MapObject) -> EditResult<bool> {
    let owner = if r.payload[12] == 255 { 0 } else { r.payload[12] };
    Ok(r.id()? == o.id && r.class()? == o.class && owner == o.owner &&
       r.payload[13] == o.civilization && cell(r) == [o.x,o.y])
}
impl SceneSession {
    /// Caller supplies the original, unstarted mission decoded by the game
    /// from this same WMP. We cross-check every serialized record in order.
    /// Additional synthesized sound objects may follow the native records.
    pub fn open(raw: &[u8], base: MissionWorld, grid: &MapGrid) -> EditResult<Self> {
        if base.simulation.is_some() { return Err("editor requires an unstarted mission"); }
        let session = Session::open(raw, grid.side)?;
        let recs = session.records();
        if base.objects.len() < recs.len() { return Err("mission records missing"); }
        for (r, o) in recs.iter().zip(&base.objects) {
            if !record_matches(r,o)? { return Err("mission differs from source map"); }
        }
        if base.objects[recs.len()..].iter().any(|o| o.class != crate::world::class::SOUND_OBJECT) {
            return Err("unexpected extra runtime objects");
        }
        Ok(Self { session, base, side:grid.side })
    }
    /// Project changes onto the real engine objects without replacing their
    /// graphics, data, scripts, kingdom colors or class-specific fields.
    pub fn mission(&self) -> MissionWorld {
        let mut world = self.base.clone();
        for (record,o) in self.session.records().iter().zip(&mut world.objects) {
            let [x,y] = cell(record);
            o.x=x; o.y=y;
            if o.data.len()>=12 {
                o.data[8..10].copy_from_slice(&x.to_le_bytes());
                o.data[10..12].copy_from_slice(&y.to_le_bytes());
            }
        }
        world
    }
    /// The caller also decides whether scenario/script semantics permit a move.
    /// Use the engine's own collision, footprint and terrain query, not a
    /// separate editor approximation. Special geometry stays disabled by Session.
    pub fn move_object(&mut self, id:u16, to:[u16;2], grid:&MapGrid,
        lib:&ObjectLibrary, policy:impl FnOnce(&MapObject)->bool) -> EditResult<()> {
        if grid.side!=self.side { return Err("map dimensions changed"); }
        let mission=self.mission();
        self.session.move_object(id,to,|_,index,cell| {
            mission.objects.get(index).is_some_and(policy) &&
                crate::gameplay::editor_can_move(grid,&mission,lib,index,cell)
        })
    }
    pub fn undo(&mut self)->bool { self.session.undo() }
    pub fn redo(&mut self)->bool { self.session.redo() }
    pub fn can_undo(&self)->bool { self.session.can_undo() }
    pub fn can_redo(&self)->bool { self.session.can_redo() }
    /// Uses the same existing sprite, mask, animation and anchor renderer as
    /// the game. The eventual native editor UI consumes this scene directly.
    pub fn render(&self, assets:&GameAssets, lib:&ObjectLibrary)->crate::Result<VisualScene> {
        lib.build(assets,&self.mission(),self.side)
    }
    pub fn candidate(&self)->EditResult<Vec<u8>> { self.session.candidate() }
    /// Save a new file only after independent verification. Never overwrite.
    pub fn save_as(&self,path:&Path,verify:impl FnOnce(&[u8])->io::Result<()>)->io::Result<()> {
        let raw=self.candidate().map_err(|e|io::Error::new(io::ErrorKind::InvalidData,e))?;
        save::save_new(path,&raw,verify)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn editor_scene_record_identity() {
        let mut payload=vec![0;56];
        payload[..2].copy_from_slice(&56u16.to_le_bytes());
        payload[2..4].copy_from_slice(&1u16.to_le_bytes());
        payload[8..10].copy_from_slice(&7u16.to_le_bytes());
        payload[10..12].copy_from_slice(&5u16.to_le_bytes());
        payload[12]=1; payload[13]=4;
        payload[14..16].copy_from_slice(&3u16.to_le_bytes());
        let r=Record{marker:0,code:2<<16,payload};
        let mut o=MapObject{class:1,id:3,owner:1,civilization:4,x:7,y:5,..Default::default()};
        assert!(record_matches(&r,&o).unwrap());
        o.civilization=1;
        assert!(!record_matches(&r,&o).unwrap());
        o.civilization=4;
        o.x=8;
        assert!(!record_matches(&r,&o).unwrap());
    }
}
