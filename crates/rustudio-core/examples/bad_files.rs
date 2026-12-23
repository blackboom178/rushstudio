//! Opens many damaged copies of the given place files and reports what the
//! reader did with them: `bad_files N SEED FILE...`. A clean "can't open
//! this" is fine; a panic is counted, and an abort or a runaway allocation
//! ends the run (use `ulimit -v`).
use std::time::Instant;

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }
}

/// A binary place with its chunks stored unpacked, so damage reaches the
/// values inside instead of stopping at the unpacker.
fn unpacked(b: &[u8]) -> Option<Vec<u8>> {
    let mut out = b.get(..32)?.to_vec();
    let mut at = 32;
    while at + 16 <= b.len() {
        let size = |o: usize| u32::from_le_bytes(b[at + o..at + o + 4].try_into().unwrap()) as usize;
        let (packed, full) = (size(4), size(8));
        let len = if packed == 0 { full } else { packed };
        let body = b.get(at + 16..at + 16 + len)?;
        let body = match packed {
            0 => body.to_vec(),
            _ if body.starts_with(&[0x28, 0xb5, 0x2f, 0xfd]) => zstd::decode_all(body).ok()?,
            _ => lz4_flex::block::decompress(body, full).ok()?,
        };
        out.extend(&b[at..at + 4]);
        out.extend(0u32.to_le_bytes());
        out.extend((body.len() as u32).to_le_bytes());
        out.extend([0; 4]);
        out.extend(body);
        at += 16 + len;
    }
    Some(out)
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    if a[0] == "deep" {
        // Things inside things inside things, as XML.
        for n in [1_000usize, 20_000, 200_000] {
            let mut x = String::from("<roblox version=\"4\">");
            (0..n).for_each(|i| x.push_str(&format!("<Item class=\"Folder\" referent=\"R{i}\"><Properties><string name=\"Name\">F</string></Properties>")));
            (0..n).for_each(|_| x.push_str("</Item>"));
            x.push_str("</roblox>");
            let d = rustudio_core::doc::Document::from_place_bytes(x.as_bytes(), "x".into()).map(|_| ());
            println!("nested {n}: {d:?}");
        }
        return;
    }
    let n: usize = a[0].parse().unwrap();
    let mut r = Rng((a[1].parse::<u64>().unwrap() * 0x9e37_79b9) | 1);
    std::panic::set_hook(Box::new(|i| eprintln!("PANIC {i}")));
    let (mut ok, mut err, mut panics, mut slow) = (0, 0, 0, 0.0f64);
    let keep = std::env::temp_dir().join(format!("bad-{}.bin", std::process::id()));
    for f in &a[2..] {
        let whole = std::fs::read(f).unwrap();
        let open = unpacked(&whole);
        for i in 0..n {
            let mut b = open.clone().filter(|_| i % 3 != 0).unwrap_or_else(|| whole.clone());
            match r.below(5) {
                0 => b.truncate(r.below(b.len())),
                1 => (0..1 + r.below(8)).for_each(|_| { let k = r.below(b.len()); b[k] = r.next() as u8 }),
                2 => { let k = r.below(b.len() - 4); b[k..k + 4].copy_from_slice(&[0xff, 0xff, 0xff, 0x7f]) }
                3 => { let k = r.below(b.len() - 4); b[k..k + 4].copy_from_slice(&(r.next() as u32).to_le_bytes()) }
                _ => { let k = r.below(b.len()); let l = r.below(200).min(b.len() - k); b.drain(k..k + l); }
            }
            let _ = std::fs::write(&keep, &b);
            let t = Instant::now();
            match std::panic::catch_unwind(|| rustudio_core::doc::Document::from_place_bytes(&b, "x".into()).map(|_| ())) {
                Ok(Ok(())) => ok += 1,
                Ok(Err(_)) => err += 1,
                Err(_) => panics += 1,
            }
            slow = slow.max(t.elapsed().as_secs_f64());
        }
    }
    let _ = std::fs::remove_file(&keep);
    println!("opened={ok} refused={err} panics={panics} slowest={slow:.2}s");
}
