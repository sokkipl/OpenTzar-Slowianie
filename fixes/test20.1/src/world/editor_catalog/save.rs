//! No-clobber publication of a verified WMP. Development only: an engine
//! verifier must be provided before a map can be published.
use std::{
    fs::{self, OpenOptions},
    io::{self, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

static NEXT_TEMP: AtomicU64 = AtomicU64::new(0);
struct Cleanup(PathBuf);
impl Drop for Cleanup {
    fn drop(&mut self) { let _ = fs::remove_file(&self.0); }
}

/// Write, sync, re-read and validate a temporary file in the destination
/// directory, then publish by creating a hard link. It never replaces an
/// existing destination. Filesystems without hard-link support fail safely.
/// No promise of crash-durability of directory metadata is made.
pub fn save_new(
    destination: &Path,
    bytes: &[u8],
    verify: impl FnOnce(&[u8]) -> io::Result<()>,
) -> io::Result<()> {
    let dir = destination.parent().filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let (temp, mut file) = loop {
        let n = NEXT_TEMP.fetch_add(1, Ordering::Relaxed);
        let path = dir.join(format!(".ot-wmp-{}-{n}.tmp", std::process::id()));
        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(f) => break (Cleanup(path), f),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    };
    let written = file.write_all(bytes).and_then(|_| file.sync_all());
    drop(file);
    written?;
    let reread = fs::read(&temp.0)?;
    if reread != bytes {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "temporary map bytes differ"));
    }
    verify(&reread)?;
    fs::hard_link(&temp.0, destination)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn editor_save_new_does_not_replace_existing() {
        let dir = std::env::temp_dir().join(format!(
            "ot-wmp-test-{}-{}", std::process::id(), NEXT_TEMP.fetch_add(1, Ordering::Relaxed)));
        fs::create_dir(&dir).unwrap();
        struct DirCleanup(PathBuf);
        impl Drop for DirCleanup {
            fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
        }
        let _dir = DirCleanup(dir.clone());
        let target = dir.join("test.wmp");
        let raw = super::super::hpfs::fixture(&[(b"map.objects", b"test")]);
        let verify = |b: &[u8]| super::super::hpfs::read(b).map(|_| ())
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e));
        save_new(&target, &raw, verify).unwrap();
        assert!(save_new(&target, b"other", |_| Ok(())).is_err());
        assert_eq!(fs::read(&target).unwrap(), raw);
        let rejected = dir.join("invalid.wmp");
        assert!(save_new(&rejected, b"bad", verify).is_err());
        assert!(!rejected.exists());
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
    }
}
