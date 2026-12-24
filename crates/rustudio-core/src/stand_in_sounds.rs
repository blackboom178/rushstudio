//! Sounds for games that play before Roblox's own files are here.
//!
//! The ready-made pieces and templates use sounds every Roblox client has
//! (`rbxasset://sounds/…`) and tracks from Roblox's music library. In the app
//! those come from Roblox, which needs the internet and, for music, an
//! account. Until they arrive these play in their place, so a game is never
//! silent. The published game always uses Roblox's own.
//!
//! Made by `tools/rush/make_sounds.py`; licences in THIRD_PARTY_NOTICES.md.

use std::sync::{Arc, OnceLock};

macro_rules! sounds {
    ($($name:literal: $($id:literal)|+;)+) => {
        static SOUNDS: &[(&str, &[u64], &[u8])] = &[$((
            $name,
            &[$($id),+],
            include_bytes!(concat!("../../../assets/rush/sounds/", $name, ".ogg")),
        )),+];
    };
}

// Ids are what `assets/legacy-content.tsv` gives for the built-in files.
sounds! {
    "ping": 911778514;        // electronicpingshort.mp3
    "victory": 911866487;     // victory.mp3
    "hit": 911784968;         // hit.mp3
    "spring": 12222124;       // Short spring sound.wav
    "whoosh": 12222095;       // Rocket whoosh 01.wav
    "switch": 911863037;      // switch.mp3
    "buy": 127645268874265;
    "slash": 911865258;       // swordslash.mp3
    "unsheath": 911865819;    // unsheath.mp3
    "smash": 911773180;       // collide.mp3
    "shot": 11900833;         // paintball.wav
    "splat": 911853182;       // splat.mp3
    "happy": 1843404009;
    "upbeat": 1841461968;
    "adventure": 9047876673;
    "battle": 1843397155;
    "relaxed": 1848354536;
    "spooky": 1838645170;
}

const MUSIC: [&str; 6] = ["happy", "upbeat", "adventure", "battle", "relaxed", "spooky"];

fn bytes(i: usize) -> Arc<Vec<u8>> {
    static LOADED: OnceLock<Vec<OnceLock<Arc<Vec<u8>>>>> = OnceLock::new();
    LOADED.get_or_init(|| (0..SOUNDS.len()).map(|_| OnceLock::new()).collect())[i].get_or_init(|| Arc::new(SOUNDS[i].2.to_vec())).clone()
}

/// The sound to play instead of asset `id`, which could not be had.
pub fn instead_of(id: u64) -> Option<Arc<Vec<u8>>> {
    SOUNDS.iter().position(|s| s.1.contains(&id)).map(bytes)
}

/// The same for an effect whose file is still on its way: a coin has to ring
/// when it is touched, not when the download ends. Music can wait for its own.
pub fn while_loading(id: u64) -> Option<Arc<Vec<u8>>> {
    SOUNDS.iter().position(|s| s.1.contains(&id) && !MUSIC.contains(&s.0)).map(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_stand_in_is_a_real_ogg_and_music_waits() {
        assert_eq!(SOUNDS.len(), 18);
        for (name, ids, data) in SOUNDS {
            assert!(data.starts_with(b"OggS"), "{name}");
            for &id in *ids {
                assert!(instead_of(id).is_some());
                assert_eq!(while_loading(id).is_none(), MUSIC.contains(name), "{name}");
            }
        }
        assert!(instead_of(1).is_none());
    }
}
