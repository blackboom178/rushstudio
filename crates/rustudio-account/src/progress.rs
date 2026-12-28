//! How far each asset's download is, for whoever waits for a big one
//! (RushStudio: MCP's `insert_asset` and `check_progress`).

use std::collections::BTreeMap;
use std::io::Read;
use std::sync::Mutex;

static NOW: Mutex<BTreeMap<u64, (u64, u64)>> = Mutex::new(BTreeMap::new());

fn with<R>(f: impl FnOnce(&mut BTreeMap<u64, (u64, u64)>) -> R) -> R {
    f(&mut NOW.lock().unwrap_or_else(|e| e.into_inner()))
}

/// (asset id, bytes here, bytes in all or 0) of the downloads under way.
pub fn downloads() -> Vec<(u64, u64, u64)> {
    with(|m| m.iter().map(|(id, (got, all))| (*id, *got, *all)).collect())
}

/// Reads a download to its end, counting as it comes in.
pub(crate) fn read_all(id: u64, all: Option<u64>, mut from: impl Read) -> std::io::Result<Vec<u8>> {
    struct Over(u64);
    impl Drop for Over {
        fn drop(&mut self) {
            with(|m| m.remove(&self.0));
        }
    }
    let all = all.unwrap_or(0);
    with(|m| m.insert(id, (0, all)));
    let _over = Over(id);
    let mut out = Vec::with_capacity(all.min(32 << 20) as usize);
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        match from.read(&mut buf) {
            Ok(0) => return Ok(out),
            Ok(n) => {
                out.extend_from_slice(&buf[..n]);
                with(|m| m.insert(id, (out.len() as u64, all)));
            }
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(e) => return Err(e),
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn counts_while_it_reads_and_is_gone_after() {
        struct Slow(u32);
        impl std::io::Read for Slow {
            fn read(&mut self, b: &mut [u8]) -> std::io::Result<usize> {
                if self.0 == 3 {
                    assert!(super::downloads().contains(&(77, 30, 30)));
                    return Ok(0);
                }
                assert!(super::downloads().contains(&(77, self.0 as u64 * 10, 30)));
                self.0 += 1;
                b[..10].fill(1);
                Ok(10)
            }
        }
        assert_eq!(super::read_all(77, Some(30), Slow(0)).unwrap().len(), 30);
        assert!(!super::downloads().iter().any(|d| d.0 == 77));
    }
}
