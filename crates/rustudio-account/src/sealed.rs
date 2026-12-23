//! Files that hold a secret (the Roblox session, API keys). Where the system
//! offers a key that can't leave the device (Android's Keystore) the content
//! is sealed with it, so a copied or backed-up file is worth nothing.

use std::io;
use std::path::Path;
use std::sync::OnceLock;

/// Seals or opens bytes; `None` when the system can't.
pub type Turn = fn(&[u8]) -> Option<Vec<u8>>;

static SEALER: OnceLock<(Turn, Turn)> = OnceLock::new();
const MARK: &[u8] = b"RSSEAL1\n";

/// Set once at start-up, before anything is read: (seal, open).
pub fn set_sealer(seal: Turn, open: Turn) {
    let _ = SEALER.set((seal, open));
}

/// Writes `secret` to `path`, readable by this app only. Falls back to the
/// plain content when the system key is unavailable, so signing in still works.
pub fn write(path: &Path, secret: &[u8]) -> io::Result<()> {
    write_with(SEALER.get().map(|s| s.0), path, secret)
}

/// The secret in `path`. A plain file from an older version is sealed on the
/// way; one that can't be opened (its key is gone) counts as absent.
pub fn read(path: &Path) -> io::Result<Option<Vec<u8>>> {
    read_with(SEALER.get().copied(), path)
}

fn write_with(seal: Option<Turn>, path: &Path, secret: &[u8]) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let body = match seal.and_then(|f| f(secret)) {
        Some(sealed) => [MARK, &sealed].concat(),
        None => secret.to_vec(),
    };
    // Never half a file: written beside it, then swapped in.
    let tmp = path.with_extension("tmp");
    {
        let mut o = std::fs::OpenOptions::new();
        o.write(true).create(true).truncate(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            o.mode(0o600);
        }
        let mut f = o.open(&tmp)?;
        io::Write::write_all(&mut f, &body)?;
        f.sync_all()?;
    }
    std::fs::rename(&tmp, path).inspect_err(|_| {
        let _ = std::fs::remove_file(&tmp);
    })
}

fn read_with(sealer: Option<(Turn, Turn)>, path: &Path) -> io::Result<Option<Vec<u8>>> {
    let raw = match std::fs::read(path) {
        Ok(v) => v,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e),
    };
    match raw.strip_prefix(MARK) {
        Some(sealed) => Ok(sealer.and_then(|s| (s.1)(sealed))),
        None => {
            if let Some((seal, _)) = sealer.filter(|_| !raw.is_empty()) {
                let _ = write_with(Some(seal), path, &raw);
            }
            Ok(Some(raw))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flip(b: &[u8]) -> Option<Vec<u8>> {
        Some(b.iter().rev().map(|x| x ^ 0x5a).collect())
    }
    fn gone(_: &[u8]) -> Option<Vec<u8>> {
        None
    }

    #[test]
    fn sealed_files() {
        let dir = std::env::temp_dir().join(format!("rush-sealed-{}", std::process::id()));
        let p = dir.join("a").join("secret");
        assert_eq!(read_with(None, &p).unwrap(), None);
        // Sealed on disk, whole again when read.
        write_with(Some(flip), &p, b"cookie-value").unwrap();
        let disk = std::fs::read(&p).unwrap();
        assert!(disk.starts_with(MARK) && !disk.windows(6).any(|w| w == b"cookie"));
        assert_eq!(read_with(Some((flip, flip)), &p).unwrap().as_deref(), Some(&b"cookie-value"[..]));
        // The key is gone: signed out, not an error.
        assert_eq!(read_with(Some((flip, gone)), &p).unwrap(), None);
        // A plain file from the version before is read, then sealed.
        std::fs::write(&p, b"old-plain").unwrap();
        assert_eq!(read_with(Some((flip, flip)), &p).unwrap().as_deref(), Some(&b"old-plain"[..]));
        assert!(std::fs::read(&p).unwrap().starts_with(MARK));
        assert_eq!(read_with(Some((flip, flip)), &p).unwrap().as_deref(), Some(&b"old-plain"[..]));
        // No system key: still saved, and read back.
        write_with(Some(gone), &p, b"x").unwrap();
        assert_eq!(read_with(None, &p).unwrap().as_deref(), Some(&b"x"[..]));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
