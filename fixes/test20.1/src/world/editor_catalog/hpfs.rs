//! Experimental append-only WMP container writer. The layout is inferred
//! from the existing HPFS reader and validated only on synthetic data so far.
use std::collections::{BTreeMap, BTreeSet};

pub type EditResult<T> = std::result::Result<T, &'static str>;
const PAGE: usize = 512;
const LIMIT: usize = 512 * 1024 * 1024;

fn u32_at(p: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([p[at], p[at+1], p[at+2], p[at+3]])
}
fn u16_at(p: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([p[at], p[at+1]])
}
fn put32(p: &mut [u8], at: usize, n: u32) {
    p[at..at+4].copy_from_slice(&n.to_le_bytes());
}
#[derive(Debug)]
pub struct Member {
    inode: usize,
    pub data: Vec<u8>,
}
struct Reader<'a> {
    raw: &'a [u8],
    used: BTreeSet<usize>,
    names: BTreeSet<Vec<u8>>,
    files: BTreeMap<Vec<u8>, Member>,
}
impl<'a> Reader<'a> {
    fn block(&mut self, i: usize) -> EditResult<&'a [u8]> {
        if i == 0 || i >= self.raw.len().div_ceil(PAGE) || !self.used.insert(i) {
            return Err("invalid or shared HPFS page");
        }
        let at = i * PAGE;
        Ok(&self.raw[at..(at+PAGE).min(self.raw.len())])
    }
    fn walk(&mut self, ptr: &[u8], depth: usize, size: usize, out: &mut Vec<u8>) -> EditResult<()> {
        for p in ptr.chunks_exact(4) {
            if out.len() == size { break; }
            let data = self.block(u32_at(p, 0) as usize)?;
            if depth == 0 {
                let n = (size-out.len()).min(PAGE);
                if data.len() < n { return Err("short data page"); }
                out.extend_from_slice(&data[..n]);
            } else {
                self.walk(data, depth-1, size, out)?;
            }
        }
        Ok(())
    }
    fn member(&mut self, i: usize) -> EditResult<Vec<u8>> {
        let inode = self.block(i)?;
        if inode.len() < 8 { return Err("short inode"); }
        let size = u32_at(inode, 0) as usize;
        let depth = u32_at(inode, 4) as usize;
        if size > self.raw.len() || depth > 3 { return Err("invalid inode size or depth"); }
        let mut out = Vec::new();
        self.walk(&inode[8..], depth, size, &mut out)?;
        if out.len() != size { return Err("incomplete member"); }
        Ok(out)
    }
    fn dir(&mut self, inode: usize, prefix: &[u8], depth: usize) -> EditResult<()> {
        if depth > 32 { return Err("directory depth exceeded"); }
        let data = self.member(inode)?;
        let mut p = data.as_slice();
        while !p.is_empty() {
            if p.len() < 8 { return Err("short directory entry"); }
            let i = u32_at(p, 0) as usize;
            let kind = u16_at(p, 4);
            let len = u16_at(p, 6) as usize;
            if len == 0 || len > p.len()-8 { return Err("invalid name length"); }
            let part = &p[8..8+len];
            if part == b"." || part == b".." ||
                part.iter().any(|&v| v == b'/' || v == 92 || v == 0) {
                return Err("invalid member name");
            }
            let mut name = prefix.to_vec();
            name.extend(part.iter().map(|b| b.to_ascii_lowercase()));
            if !self.names.insert(name.clone()) { return Err("duplicate member path"); }
            match kind {
                0 => {
                    let data = self.member(i)?;
                    self.files.insert(name, Member { inode: i, data });
                }
                1 => {
                    name.push(b'/');
                    self.dir(i, &name, depth+1)?;
                }
                _ => return Err("unknown directory type"),
            }
            p = &p[8+len..];
        }
        Ok(())
    }
}
pub struct Archive {
    pub files: BTreeMap<Vec<u8>, Member>,
    names: BTreeSet<Vec<u8>>,
}
pub fn read(raw: &[u8]) -> EditResult<Archive> {
    if raw.len() < 2*PAGE || raw.len() > LIMIT || &raw[..4] != b"HPFS" ||
        u32_at(raw, 4) as usize != PAGE ||
        u32_at(raw, 8) as usize != raw.len().div_ceil(PAGE) {
        return Err("invalid HPFS header");
    }
    let mut r = Reader { raw, used: BTreeSet::new(), names: BTreeSet::new(), files: BTreeMap::new() };
    r.dir(1, b"", 0)?;
    Ok(Archive { files: r.files, names: r.names })
}
fn append_page(raw: &mut Vec<u8>, p: &[u8]) -> EditResult<u32> {
    if p.len() > PAGE || raw.len() % PAGE != 0 || raw.len() > LIMIT-PAGE {
        return Err("HPFS capacity exceeded");
    }
    let at = raw.len();
    raw.resize(at+PAGE, 0);
    raw[at..at+p.len()].copy_from_slice(p);
    Ok((at/PAGE) as u32)
}
fn build_inode(raw: &mut Vec<u8>, data: &[u8]) -> EditResult<[u8; PAGE]> {
    if data.len() > LIMIT { return Err("member too large"); }
    let mut ids = Vec::new();
    for p in data.chunks(PAGE) {
        ids.push(append_page(raw, p)?);
    }
    let mut depth = 0u32;
    while ids.len() > 126 {
        if depth == 3 { return Err("pointer depth exceeded"); }
        let mut next = Vec::new();
        for group in ids.chunks(128) {
            let mut pointers = [0; PAGE];
            for (j, &id) in group.iter().enumerate() { put32(&mut pointers, j*4, id); }
            next.push(append_page(raw, &pointers)?);
        }
        ids = next;
        depth += 1;
    }
    let mut inode = [0; PAGE];
    put32(&mut inode, 0, data.len() as u32);
    put32(&mut inode, 4, depth);
    for (j, id) in ids.into_iter().enumerate() { put32(&mut inode, 8+j*4, id); }
    Ok(inode)
}
/// Return a new container without changing input bytes or unrelated named
/// members. Old data pages are left unreachable; unknown allocator metadata
/// is not interpreted. Real maps require validation before production use.
pub fn rewrite(raw: &[u8], replacements: &BTreeMap<Vec<u8>, Vec<u8>>) -> EditResult<Vec<u8>> {
    let old = read(raw)?;
    for key in replacements.keys() {
        if !old.files.contains_key(key) { return Err("missing replacement member"); }
    }
    let mut out = raw.to_vec();
    if replacements.is_empty() { return Ok(out); }
    let mut grew = false;
    for (key, data) in replacements {
        let member = &old.files[key];
        if &member.data == data { continue; }
        let at = member.inode * PAGE;
        if member.data.len() == data.len() {
            // The input page tree was validated by read(). Use the original
            // pointers, preserving all unused bytes and allocator metadata.
            fn copy_pages(raw: &[u8], out: &mut [u8], ptr: &[u8],
                          depth: usize, data: &[u8], pos: &mut usize) {
                for p in ptr.chunks_exact(4) {
                    if *pos == data.len() { break; }
                    let start = u32_at(p, 0) as usize * PAGE;
                    let end = (start + PAGE).min(raw.len());
                    if depth == 0 {
                        let n = (data.len() - *pos).min(end-start);
                        out[start..start+n].copy_from_slice(&data[*pos..*pos+n]);
                        *pos += n;
                    } else {
                        copy_pages(raw, out, &raw[start..end], depth-1, data, pos);
                    }
                }
            }
            let mut pos = 0;
            copy_pages(raw, &mut out, &raw[at+8..(at+PAGE).min(raw.len())],
                       u32_at(raw, at+4) as usize, data, &mut pos);
            if pos != data.len() { return Err("incomplete in-place write"); }
            continue;
        }
        let aligned = out.len().div_ceil(PAGE)*PAGE;
        out.resize(aligned, 0);
        let p = build_inode(&mut out, data)?;
        out[at..at+PAGE].copy_from_slice(&p);
        grew = true;
    }
    if grew {
        let count = (out.len()/PAGE) as u32;
        put32(&mut out, 8, count);
    }
    let new = read(&out)?;
    if new.names != old.names || new.files.len() != old.files.len() {
        return Err("member names changed");
    }
    for (name, member) in &old.files {
        let expected = replacements.get(name).unwrap_or(&member.data);
        if new.files.get(name).map(|m| &m.data) != Some(expected) {
            return Err("member verification failed");
        }
    }
    Ok(out)
}
/// Append one root directory entry, preserving the original directory bytes
/// (including order and case) and every existing member's inode and payload.
/// Only editor-owned, flat portrait member names are allowed in addition
/// to the preexisting compatibility manifest. No arbitrary path writes.
pub(super) fn portrait_member(name:&[u8])->bool{
    name.len()<=63&&name.starts_with(b"userotportrait_")&&name.ends_with(b".bmp")&&
        name[15..name.len()-4].iter().all(|b|b.is_ascii_digit()||*b==b'_')&&name.len()>19
}
pub(super) fn story_member(name:&[u8])->bool{
    let Some(rest)=name.strip_prefix(b"userotevent_")else{return false;};
    let number=rest.strip_suffix(b".wav").or_else(||rest.strip_suffix(b".mid")).or_else(||rest.strip_suffix(b".bmp"));
    number.is_some_and(|n|!n.is_empty()&&n.len()<=10&&n.iter().all(u8::is_ascii_digit))
}
pub(super) fn editor_asset_member(name:&[u8])->bool{portrait_member(name)||story_member(name)}
pub fn set_root_member(raw: &[u8], name: &str, bytes: Vec<u8>) -> EditResult<Vec<u8>> {
    let old = read(raw)?;
    let key = name.as_bytes().to_vec();
    if name != super::super::wmp_compat::MEMBER && !editor_asset_member(&key) { return Err("invalid extension name"); }
    if let Some(old)=old.files.get(&key) {
        if editor_asset_member(&key){
            if old.data==bytes{return Ok(raw.to_vec());}
            return Err("portrait member must not overwrite existing image");
        }
        return rewrite(raw, &BTreeMap::from([(key, bytes)]));
    }
    if old.names.contains(&key) { return Err("extension name conflicts with directory"); }
    let mut reader = Reader { raw, used: BTreeSet::new(), names: BTreeSet::new(), files: BTreeMap::new() };
    let mut directory = reader.member(1)?;
    let mut out = raw.to_vec();
    out.resize(out.len().div_ceil(PAGE)*PAGE, 0);
    let inode = build_inode(&mut out, &bytes)?;
    let number = append_page(&mut out, &inode)?;
    directory.extend(number.to_le_bytes());
    directory.extend(0u16.to_le_bytes());
    directory.extend((key.len() as u16).to_le_bytes());
    directory.extend(&key);
    let root = build_inode(&mut out, &directory)?;
    out[PAGE..2*PAGE].copy_from_slice(&root);
    let pages = (out.len()/PAGE) as u32;
    put32(&mut out, 8, pages);
    let check = read(&out)?;
    if check.files.len() != old.files.len()+1 || check.files.get(&key).map(|m| &m.data) != Some(&bytes)
        || old.files.iter().any(|(k,m)| check.files.get(k).map(|v| &v.data) != Some(&m.data)) {
        return Err("extension changed an unrelated map member");
    }
    Ok(out)
}
/// Append missing native script members beside an existing mission header.
/// Never rebuild the archive directory tree or change unrelated payloads.
pub fn add_script_members(raw:&[u8],header_key:&[u8],additions:&BTreeMap<Vec<u8>,Vec<u8>>)->EditResult<Vec<u8>>{
    if additions.is_empty(){return Ok(raw.to_vec());}
    let old=read(raw)?;
    let stem=header_key.strip_suffix(b".header").ok_or("invalid mission header key")?;
    if !old.files.contains_key(header_key){return Err("missing mission header");}
    let allowed=[b".events".as_slice(),b".actions",b".rules",b".forbidden.buildings",b".forbidden.units",b".forbidden.researches",b".forbidden.upgrades",b".initial.researches",b".objext",b".conv",b".otinventory"].map(|suffix|[stem,suffix].concat());
    if additions.keys().any(|k|!allowed.contains(k)||old.names.contains(k)){
        return Err("invalid or conflicting script member");
    }
    let parts:Vec<_>=header_key.split(|&v|v==b'/').collect();
    if parts.is_empty()||parts.len()>32{return Err("invalid mission path");}
    let mut reader=Reader{raw,used:BTreeSet::new(),names:BTreeSet::new(),files:BTreeMap::new()};
    let mut inode=1usize;
    for part in &parts[..parts.len()-1]{
        let directory=reader.member(inode)?;
        let mut p=directory.as_slice();let mut found=None;
        while !p.is_empty(){
            if p.len()<8{return Err("short directory entry");}
            let len=u16_at(p,6)as usize;
            if len==0||len>p.len()-8{return Err("invalid directory entry");}
            if p[8..8+len].eq_ignore_ascii_case(part){
                if u16_at(p,4)!=1||found.is_some(){return Err("ambiguous mission directory");}
                found=Some(u32_at(p,0)as usize);
            }
            p=&p[8+len..];
        }
        inode=found.ok_or("missing mission directory")?;
    }
    let mut directory=reader.member(inode)?;
    let mut out=raw.to_vec();out.resize(out.len().div_ceil(PAGE)*PAGE,0);
    for (name,data) in additions{
        let leaf=name.rsplit(|&v|v==b'/').next().ok_or("invalid script name")?;
        if leaf.is_empty()||leaf.len()>255{return Err("invalid script name");}
        let entry=build_inode(&mut out,data)?;let number=append_page(&mut out,&entry)?;
        directory.extend(number.to_le_bytes());directory.extend(0u16.to_le_bytes());
        directory.extend((leaf.len()as u16).to_le_bytes());directory.extend(leaf);
    }
    let updated=build_inode(&mut out,&directory)?;
    out[inode*PAGE..(inode+1)*PAGE].copy_from_slice(&updated);
    let count=(out.len()/PAGE)as u32;put32(&mut out,8,count);
    let check=read(&out)?;
    if check.files.len()!=old.files.len()+additions.len()||
        old.files.iter().any(|(k,m)|check.files.get(k).map(|v|&v.data)!=Some(&m.data))||
        additions.iter().any(|(k,m)|check.files.get(k).map(|v|&v.data)!=Some(m)){
        return Err("script insertion changed unrelated members");
    }
    Ok(out)
}
/// Construct a new native MAPS directory without copying any original
/// installation or user archive. OpenTzar's own reader verifies the result.
pub fn create_maps(files:&BTreeMap<String,Vec<u8>>)->EditResult<Vec<u8>>{
    if files.is_empty(){return Err("empty MAPS directory");}
    fn entry(raw:&mut Vec<u8>,dir:&mut Vec<u8>,name:&str,kind:u16,bytes:&[u8])->EditResult<()>{
        if name.is_empty() || name.len()>255 || !name.is_ascii() ||
            name=="." || name==".." || name.bytes().any(|b|b<32||b==b'/'||b==92||b==b':'){
            return Err("invalid new member name");
        }
        let inode=append_page(raw,b"")?;
        let p=build_inode(raw,bytes)?;
        let at=inode as usize*PAGE;
        raw[at..at+PAGE].copy_from_slice(&p);
        dir.extend(inode.to_le_bytes());dir.extend(kind.to_le_bytes());
        dir.extend((name.len()as u16).to_le_bytes());dir.extend(name.as_bytes());Ok(())
    }
    let mut raw=vec![0;2*PAGE];
    raw[..4].copy_from_slice(b"HPFS");put32(&mut raw,4,PAGE as u32);
    let mut maps=Vec::new();
    for (name,data) in files{entry(&mut raw,&mut maps,name,0,data)?;}
    let mut root=Vec::new();
    entry(&mut raw,&mut root,"MAPS",1,&maps)?;
    let root_inode=build_inode(&mut raw,&root)?;
    raw[PAGE..2*PAGE].copy_from_slice(&root_inode);
    let count=(raw.len()/PAGE)as u32;put32(&mut raw,8,count);
    let check=read(&raw)?;
    if check.files.len()!=files.len(){return Err("new member count mismatch");}
    for (name,data) in files{
        let key=format!("maps/{}",name.to_ascii_lowercase()).into_bytes();
        if check.files.get(&key).map(|m|&m.data)!=Some(data){return Err("new member mismatch");}
    }
    Ok(raw)
}
#[cfg(test)]
pub(crate) fn fixture(files: &[(&[u8], &[u8])]) -> Vec<u8> {
    let mut raw = vec![0; 2*PAGE];
    raw[..4].copy_from_slice(b"HPFS");
    put32(&mut raw, 4, PAGE as u32);
    let mut dir = Vec::new();
    for &(name, data) in files {
        let i = append_page(&mut raw, b"").unwrap();
        let p = build_inode(&mut raw, data).unwrap();
        raw[i as usize*PAGE..(i as usize+1)*PAGE].copy_from_slice(&p);
        dir.extend(i.to_le_bytes());
        dir.extend(0u16.to_le_bytes());
        dir.extend((name.len() as u16).to_le_bytes());
        dir.extend_from_slice(name);
    }
    let root = build_inode(&mut raw, &dir).unwrap();
    raw[PAGE..2*PAGE].copy_from_slice(&root);
    let count = (raw.len()/PAGE) as u32;
    put32(&mut raw, 8, count);
    raw
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn editor_hpfs_indirect_growth() {
        let raw = fixture(&[(b"map.objects", b"old"), (b"map.terrain", b"terrain")]);
        let big = vec![42; 160*PAGE];
        let changes = BTreeMap::from([(b"map.objects".to_vec(), big.clone())]);
        let rewritten = rewrite(&raw, &changes).unwrap();
        let a = read(&rewritten).unwrap();
        assert_eq!(a.files[b"map.objects".as_slice()].data, big);
        assert_eq!(a.files[b"map.terrain".as_slice()].data, b"terrain");
        assert_eq!(read(&raw).unwrap().files[b"map.objects".as_slice()].data, b"old");
        assert!(rewritten.len() > raw.len());
        assert!(read(&raw[..raw.len()-PAGE]).is_err());
        assert!(rewrite(&raw, &BTreeMap::from([(b"missing".to_vec(), vec![1])])).is_err());
        assert_eq!(rewrite(&raw, &BTreeMap::new()).unwrap(), raw);
        let same = rewrite(&raw, &BTreeMap::from([(b"map.objects".to_vec(), b"Old".to_vec())])).unwrap();
        assert_eq!(same.len(), raw.len());
        assert_eq!(same.iter().zip(&raw).filter(|(a,b)| a != b).count(), 1);
        assert_eq!(read(&same).unwrap().files[b"map.objects".as_slice()].data, b"Old");
    }
}

#[cfg(test)]
mod script_member_tests{
    use super::*;
    #[test]
    fn editor_trigger_insert_missing_members(){
        let input=create_maps(&BTreeMap::from([("map.header".into(),vec![1,2,3]),("map.objects".into(),vec![4,5])])).unwrap();
        let additions=BTreeMap::from([(b"maps/map.events".to_vec(),vec![]),(b"maps/map.actions".to_vec(),vec![8,9]),(b"maps/map.rules".to_vec(),vec![6])]);
        let out=add_script_members(&input,b"maps/map.header",&additions).unwrap();
        let a=read(&input).unwrap();let b=read(&out).unwrap();
        assert_eq!(b.files.len(),5);
        for (k,v) in &a.files{assert_eq!(b.files[k].data,v.data);}
        assert!(add_script_members(&out,b"maps/map.header",&additions).is_err());
        assert!(add_script_members(&input,b"maps/map.header",&BTreeMap::from([(b"maps/map.unknown".to_vec(),vec![0])])).is_err());
    }
}
