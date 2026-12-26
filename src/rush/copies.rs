//! Copies of the games in a normal folder of the phone: Documents, RushStudio.
//!
//! The library lives in the app's own storage, which goes when the app is
//! uninstalled. These copies stay. They are made by themselves after every
//! save, one for each game, always the newest version; earlier versions are
//! kept in the library ([`super::library`]).
//!
//! * [`sync`] compares the library with what was copied (`.copies.json`) and
//!   makes up the difference. It never changes a game, and it takes a copy
//!   away only when the game was deleted for good.
//! * After installing the app again, Android no longer counts the old files as
//!   the app's own. "Bring back my games" has the person point at the folder;
//!   what is in it is added to the library ([`bring`]), nothing is replaced,
//!   and the new copies take the place of the old ones.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use egui::Ui;
use rustudio_core::rustudio_settings as rs;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::kit::{self, Trail};
use super::{library, tokens as t};
use crate::android_bridge::{haptic, HapticKind};
use crate::app::Editor;

const ON: &str = "rush_copies";
const TOLD: &str = "rush_copies_told";
const LIST: &str = ".copies.json";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trouble {
    /// The phone is full.
    Full,
    /// Android 9: the app may not write there yet.
    Ask,
    Failed,
}

/// Where the copies go.
trait Shelf {
    /// Copies `from` there as `name`, in place of the copy `old` (which goes
    /// only once the new one is whole). Returns the copy's address.
    fn put(&self, name: &str, from: &Path, old: &str) -> Result<String, Trouble>;
    fn drop(&self, id: &str);
    /// Those of these copies that are still there.
    fn alive(&self, ids: &[String]) -> Vec<String>;
}

/// A folder the app may write to by itself.
struct Folder(PathBuf);

impl Shelf for Folder {
    fn put(&self, name: &str, from: &Path, old: &str) -> Result<String, Trouble> {
        let why = |e: std::io::Error| match e.kind() {
            std::io::ErrorKind::StorageFull => Trouble::Full,
            std::io::ErrorKind::PermissionDenied => Trouble::Ask,
            _ => Trouble::Failed,
        };
        fs::create_dir_all(&self.0).map_err(why)?;
        let half = self.0.join(format!(".{name}.part"));
        let done = fs::copy(from, &half).and_then(|_| fs::File::open(&half)?.sync_all());
        if let Err(e) = done {
            let _ = fs::remove_file(&half);
            return Err(why(e));
        }
        if !old.is_empty() {
            self.drop(old);
        }
        let (stem, ext) = name.rsplit_once('.').unwrap_or((name, "rbxl"));
        let to = (1..).map(|n| self.0.join(if n == 1 { name.to_string() } else { format!("{stem} ({n}).{ext}") })).find(|p| !p.exists()).ok_or(Trouble::Failed)?;
        fs::rename(&half, &to).map_err(why)?;
        Ok(to.to_string_lossy().into_owned())
    }
    fn drop(&self, id: &str) {
        if id.starts_with("content:") {
            #[cfg(target_os = "android")]
            rustudio_core::android_ffi::copies_drop(id);
        } else if Path::new(id).parent() == Some(self.0.as_path()) {
            let _ = fs::remove_file(id);
        }
    }
    fn alive(&self, ids: &[String]) -> Vec<String> {
        ids.iter().filter(|i| Path::new(i).is_file()).cloned().collect()
    }
}

/// Android 10 and newer: Android keeps the files, and gives each an address.
#[cfg(target_os = "android")]
struct Store;

#[cfg(target_os = "android")]
impl Shelf for Store {
    fn put(&self, name: &str, from: &Path, old: &str) -> Result<String, Trouble> {
        match rustudio_core::android_ffi::copies_put(name, from, old).as_str() {
            "!full" => Err(Trouble::Full),
            "" => Err(Trouble::Failed),
            s if s.starts_with('!') => Err(Trouble::Failed),
            s => Ok(s.to_string()),
        }
    }
    fn drop(&self, id: &str) {
        rustudio_core::android_ffi::copies_drop(id);
    }
    fn alive(&self, ids: &[String]) -> Vec<String> {
        // No answer isn't "gone".
        rustudio_core::android_ffi::copies_alive(&ids.join("\n")).map_or(ids.to_vec(), |s| s.lines().map(str::to_string).collect())
    }
}

/// `None` where there is no such folder: computers, and iPhones, whose Files
/// app shows the app's own folder.
fn shelf() -> Option<Result<Box<dyn Shelf>, Trouble>> {
    #[cfg(target_os = "android")]
    return Some(match rustudio_core::android_ffi::copies_place().as_str() {
        "store" => Ok(Box::new(Store)),
        "ask" | "" => Err(Trouble::Ask),
        folder => Ok(Box::new(Folder(folder.into()))),
    });
    #[cfg(not(target_os = "android"))]
    test_folder().map(|d| if d.as_os_str() == "ask" { Err(Trouble::Ask) } else { Ok(Box::new(Folder(d)) as Box<dyn Shelf>) })
}
#[cfg(not(target_os = "android"))]
fn test_folder() -> Option<PathBuf> {
    std::env::var_os("RUSH_COPIES_DIR").filter(|_| !cfg!(test)).map(PathBuf::from)
}

/// Does this device have copies at all?
pub fn can() -> bool {
    #[cfg(target_os = "android")]
    return true;
    #[cfg(not(target_os = "android"))]
    test_folder().is_some()
}

pub fn on() -> bool {
    rs::saved_value(ON).and_then(|v| v.as_bool()).unwrap_or(true)
}
pub fn set_on(on: bool) {
    rs::set(ON, Some(Value::Bool(on)));
    if on {
        soon();
    }
}

// ── What was copied ──────────────────────────────────────────────────────────

/// One copy: which version of which game, and where it is.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Copy {
    id: String,
    name: String,
    changed: u64,
    size: u64,
    at: u64,
}

/// By the game's place in the library: `Tycoon.rbxl`, `.trash/178~Race.rbxl`.
type List = BTreeMap<String, Copy>;

fn read(root: &Path) -> List {
    fs::read(root.join(LIST)).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}
fn write(root: &Path, l: &List) {
    if let Ok(b) = serde_json::to_vec_pretty(l) {
        let _ = crate::autosave::atomic_write_file(&root.join(LIST), &b);
    }
}
/// The list is changed by the copying thread and by the library.
static LISTED: Mutex<()> = Mutex::new(());
fn change<R>(root: &Path, f: impl FnOnce(&mut List) -> R) -> R {
    let _one = LISTED.lock().unwrap_or_else(|e| e.into_inner());
    let mut l = read(root);
    let was = l.clone();
    let out = f(&mut l);
    if l != was {
        write(root, &l);
    }
    out
}

fn key(root: &Path, file: &Path) -> Option<String> {
    file.strip_prefix(root).ok().map(|p| p.to_string_lossy().replace('\\', "/"))
}
fn ms(t: SystemTime) -> u64 {
    t.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

/// The library moved a game (a new name, deleted, or back again): its copy
/// goes on belonging to it.
pub(super) fn moved(root: &Path, from: &Path, to: &Path) {
    let (Some(from), Some(to)) = (key(root, from), key(root, to)) else { return };
    if root.join(LIST).is_file() {
        change(root, |l| {
            if let Some(c) = l.remove(&from) {
                l.insert(to, c);
            }
        });
    }
}

/// Brings the copies up to date. Stops at the first game that can't be copied.
fn sync(root: &Path, shelf: &dyn Shelf, now: SystemTime, look: bool) -> Result<(), Trouble> {
    if look {
        // Someone may have deleted copies in the phone's Files app.
        let l = read(root);
        let ids: Vec<String> = l.values().map(|c| c.id.clone()).collect();
        if !ids.is_empty() {
            let there = shelf.alive(&ids);
            change(root, |l| l.retain(|_, c| there.contains(&c.id) || !ids.contains(&c.id)));
        }
    }
    let have = read(root);
    // Gone from Recently deleted: deleted for good.
    for (k, c) in &have {
        if k.starts_with(".trash/") && !root.join(k).exists() {
            shelf.drop(&c.id);
            change(root, |l| l.remove(k));
        }
    }
    let mut games: Vec<_> = library::list(root)
        .into_iter()
        .filter_map(|g| Some((key(root, &g.file)?, g.file.file_name()?.to_string_lossy().into_owned(), g)))
        .collect();
    // Those that leave a name behind go first: another game may want it.
    games.sort_by_key(|(k, name, _)| !have.get(k).is_some_and(|c| c.name != *name));
    for (k, name, g) in games {
        let old = have.get(&k);
        if g.size == 0 || old.is_some_and(|c| c.name == name && c.changed == ms(g.modified) && c.size == g.size) {
            continue;
        }
        let id = shelf.put(&name, &g.file, old.map_or("", |c| &c.id))?;
        let c = Copy { id, name, changed: ms(g.modified), size: g.size, at: ms(now) };
        // Renamed or deleted meanwhile? Then it is that game's copy.
        change(root, |l| {
            let mine = l.iter().find(|(x, y)| **x != k && old.is_some_and(|o| o.id == y.id)).map(|(x, _)| x.clone());
            l.insert(mine.unwrap_or_else(|| k.clone()), c);
        });
    }
    Ok(())
}

// ── Doing it in the background ───────────────────────────────────────────────

#[derive(Default)]
struct Work {
    busy: bool,
    again: bool,
    looked: bool,
    trouble: Option<Trouble>,
    done: bool,
    /// How many games came back, once they have.
    back: Option<Result<Back, ()>>,
    picking: bool,
    /// Android's question is up since then, and when it was last looked at.
    asked: Option<(Instant, Instant)>,
}
static WORK: Mutex<Work> = Mutex::new(Work { busy: false, again: false, looked: false, trouble: None, done: false, back: None, picking: false, asked: None });
fn work<R>(f: impl FnOnce(&mut Work) -> R) -> R {
    f(&mut WORK.lock().unwrap_or_else(|e| e.into_inner()))
}

/// Copies whatever changed, in the background. Cheap when nothing did.
pub fn soon() {
    if !can() || !on() {
        return;
    }
    let start = work(|w| {
        w.again = w.busy;
        !std::mem::replace(&mut w.busy, true)
    });
    if !start {
        return;
    }
    std::thread::spawn(|| loop {
        let look = work(|w| !std::mem::replace(&mut w.looked, true));
        let r = match shelf() {
            Some(Ok(s)) => sync(&library::root(), &*s, SystemTime::now(), look),
            Some(Err(t)) => Err(t),
            None => Ok(()),
        };
        let more = work(|w| {
            w.trouble = r.err();
            w.done = r.is_ok();
            w.busy = std::mem::take(&mut w.again);
            w.busy
        });
        if !more {
            break;
        }
    });
}

/// What went wrong last time, if anything did.
pub fn trouble() -> Option<Trouble> {
    if can() && on() { work(|w| w.trouble) } else { None }
}

impl Trouble {
    fn words(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Trouble::Full => ("Your phone is full", "New changes aren't copied until there is space.", "Try again"),
            Trouble::Ask => ("Keep copies of your games", "So they stay when RushStudio is uninstalled. Android asks once.", "Allow"),
            Trouble::Failed => ("Your games weren't copied", "They are safe in RushStudio.", "Try again"),
        }
    }
}

// ── Bringing games back ──────────────────────────────────────────────────────

/// A game that was read from the folder.
#[derive(Debug, Clone, PartialEq)]
struct Found {
    file: PathBuf,
    id: String,
    changed: u64,
    name: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Back {
    came: usize,
    here: usize,
    broken: usize,
}

fn found(lines: &str) -> Vec<Found> {
    lines
        .lines()
        .filter_map(|l| {
            let mut p = l.splitn(4, '\t');
            Some(Found { file: p.next()?.into(), id: p.next()?.into(), changed: p.next()?.parse().ok()?, name: p.next()?.into() })
        })
        .collect()
}

/// "Tycoon (1).rbxl", a second file of that name, is a "Tycoon" again.
fn plain(name: &str) -> &str {
    let stem = name.rsplit_once('.').map_or(name, |x| x.0).trim();
    match stem.strip_suffix(')').and_then(|s| s.rsplit_once(" (")) {
        Some((head, n)) if !head.is_empty() && !n.is_empty() && n.len() < 4 && n.bytes().all(|b| b.is_ascii_digit()) => head,
        _ => stem,
    }
}

fn is_a_place(b: &[u8]) -> bool {
    b.starts_with(b"<roblox")
}

/// Adds them to the library. A game that is there already, letter for letter,
/// stays as it is; another one with the same name gets the next free name.
fn bring(root: &Path, mut games: Vec<Found>) -> Result<Back, ()> {
    fs::create_dir_all(root).map_err(|_| ())?;
    let mut have: Vec<(PathBuf, Vec<u8>)> = Vec::new();
    for g in library::list(root) {
        have.push((g.file, Vec::new()));
    }
    let mut out = Back { came: 0, here: 0, broken: 0 };
    // The oldest first, so that the newest ends up on top.
    games.sort_by_key(|g| g.changed);
    for g in games {
        let Ok(bytes) = fs::read(&g.file) else {
            out.broken += 1;
            continue;
        };
        let _ = fs::remove_file(&g.file);
        if !is_a_place(&bytes) {
            out.broken += 1;
            continue;
        }
        let size = bytes.len() as u64;
        let same = have.iter().find(|(f, _)| fs::metadata(f).is_ok_and(|m| m.len() == size) && fs::read(f).is_ok_and(|b| b == bytes)).map(|x| x.0.clone());
        let file = match same {
            Some(f) => {
                out.here += 1;
                f
            }
            None => {
                let ext = if g.name.to_lowercase().ends_with('x') { "rbxlx" } else { "rbxl" };
                let to = root.join(format!("{}.{ext}", library::free_name(root, plain(&g.name))));
                crate::autosave::atomic_write_file(&to, &bytes).map_err(|_| ())?;
                if g.changed > 0 {
                    let when = UNIX_EPOCH + Duration::from_millis(g.changed);
                    let _ = fs::File::options().write(true).open(&to).and_then(|f| f.set_modified(when));
                }
                out.came += 1;
                have.push((to.clone(), Vec::new()));
                to
            }
        };
        // The next copy takes this one's place, so that there is one of each.
        if let Some(k) = key(root, &file) {
            change(root, |l| {
                l.entry(k).or_insert(Copy { id: g.id.clone(), name: String::new(), changed: 0, size: 0, at: 0 });
            });
        }
    }
    Ok(out)
}

/// Asks for the folder and reads it, in the background.
fn pick(ctx: &egui::Context) {
    if work(|w| std::mem::replace(&mut w.picking, true)) {
        return;
    }
    let ctx = ctx.clone();
    std::thread::spawn(move || {
        #[cfg(target_os = "android")]
        let lines = {
            let l = rustudio_core::android_ffi::file_dialog(4, "", "", "");
            (!l.is_empty()).then(|| l.iter().map(|p| p.to_string_lossy().into_owned()).collect::<Vec<_>>().join("\n"))
        };
        #[cfg(not(target_os = "android"))]
        let lines = std::env::var_os("RUSH_COPIES_PICK").map(|d| test_pick(Path::new(&d)));
        let r = lines.map(|l| bring(&library::root(), found(&l)));
        work(|w| {
            w.picking = false;
            w.back = r;
        });
        ctx.request_repaint();
    });
}
#[cfg(not(target_os = "android"))]
fn test_pick(dir: &Path) -> String {
    let tmp = std::env::temp_dir().join("rush-copies-pick");
    let _ = fs::create_dir_all(&tmp);
    let mut out = String::new();
    for (i, g) in library::list(dir).into_iter().enumerate() {
        let to = tmp.join(format!("g{i}"));
        if fs::copy(&g.file, &to).is_ok() {
            out += &format!("{}\t{}\t{}\t{}\n", to.display(), g.file.display(), ms(g.modified), g.file.file_name().unwrap_or_default().to_string_lossy());
        }
    }
    out
}

/// Whether copies from an earlier install seem to be there. Asked once.
fn seen() -> bool {
    static SEEN: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *SEEN.get_or_init(|| {
        #[cfg(target_os = "android")]
        return rustudio_core::android_ffi::copies_seen();
        #[cfg(not(target_os = "android"))]
        std::env::var_os("RUSH_COPIES_PICK").is_some()
    })
}

fn games(n: usize) -> String {
    if n == 1 { "1 game".into() } else { format!("{n} games") }
}

impl Back {
    fn words(self) -> String {
        match self {
            Back { came: 0, here: 0, broken: 0 } => "No games in that folder".into(),
            Back { came: 0, here: 0, .. } => "Those files can't be read".into(),
            Back { came: 0, .. } => "You have all of them already".into(),
            Back { came: 1, .. } => "1 game is back".into(),
            Back { came, .. } => format!("{came} games are back"),
        }
    }
}

impl Editor {
    /// Once a frame on Home: says what happened, and that there are copies.
    pub fn rush_copies_tick(&mut self) {
        if !can() {
            return;
        }
        if let Some(r) = work(|w| w.back.take()) {
            match r {
                Ok(b) => {
                    haptic(HapticKind::Click);
                    self.rush_note(b.words());
                }
                Err(()) => self.start.open_error = Some("Your games couldn't be brought back. Is the phone full?".into()),
            }
            self.rush.library.refresh();
            if self.rush.library.items.len() > 1 {
                self.rush.home.tab = crate::start_page::HomeTab::Projects;
            }
        }
        // They answered Android's question: begin, or leave the row as it is.
        if let Some((since, looked)) = work(|w| w.asked) {
            if looked.elapsed().as_millis() > 700 {
                let yes = matches!(shelf(), Some(Ok(_)));
                work(|w| w.asked = (!yes && since.elapsed().as_secs() < 90).then(|| (since, Instant::now())));
                if yes {
                    work(|w| w.trouble = None);
                    soon();
                }
            }
        }
        // Said once, when the first copies are there.
        if self.rush.note.is_none() && work(|w| std::mem::take(&mut w.done)) && rs::saved_value(TOLD).is_none() && !self.rush.library.items.is_empty() {
            rs::set(TOLD, Some(Value::Bool(true)));
            self.rush_note("Games are copied to Documents now");
        }
    }

    fn rush_copies_fix(&mut self, x: Trouble) {
        haptic(HapticKind::Tick);
        if x == Trouble::Ask {
            #[cfg(target_os = "android")]
            rustudio_core::android_ffi::copies_ask();
            work(|w| w.asked = Some((Instant::now(), Instant::now())));
            return;
        }
        work(|w| w.trouble = None);
        soon();
    }

    /// The rows on Home: only when something is wrong, or games may be waiting.
    pub fn rush_copies_home(&mut self, ui: &mut Ui) {
        if let Some(x) = trouble().filter(|_| !self.rush.library.items.is_empty()) {
            let (title, sub, action) = x.words();
            kit::group(ui, "", "", |ui| {
                let tint = if x == Trouble::Ask { t::accent() } else { t::warning() };
                if kit::row(ui, Some(("folder", tint)), title, sub, Trail::Value(action), x != Trouble::Ask).clicked() {
                    self.rush_copies_fix(x);
                }
                if x == Trouble::Ask && kit::row(ui, None, "Not now", "", Trail::None, true).clicked() {
                    haptic(HapticKind::Tick);
                    set_on(false);
                }
            });
        }
        if can() && self.rush.library.items.is_empty() && seen() {
            kit::group(ui, "", "", |ui| self.rush_bring_row(ui, "Had games here before?", "Bring them back from this phone's Documents folder", true));
        }
    }

    pub fn rush_bring_row(&mut self, ui: &mut Ui, title: &str, sub: &str, last: bool) {
        if kit::row(ui, Some(("folder", t::accent())), title, sub, Trail::Chevron, last).clicked() {
            haptic(HapticKind::Tick);
            pick(ui.ctx());
        }
    }

    /// The part in Settings, Storage.
    pub fn rush_copies_settings(&mut self, ui: &mut Ui) {
        if !can() {
            return;
        }
        kit::group(ui, "Copies on this phone", "In the Documents folder, under RushStudio. They stay when RushStudio is uninstalled. Afterwards, bring them back here.", |ui| {
            let is = on();
            if kit::row(ui, None, "Copy my games by themselves", "After every save", Trail::Switch(is), false).clicked() {
                set_on(!is);
            }
            match trouble() {
                Some(x) => {
                    let (title, sub, action) = x.words();
                    if kit::row(ui, Some(("alert-triangle", t::warning())), title, sub, Trail::Value(action), false).clicked() {
                        self.rush_copies_fix(x);
                    }
                }
                None if is => {
                    let l = read(&library::root());
                    let (n, last) = (l.iter().filter(|(k, c)| !k.starts_with('.') && c.at > 0).count(), l.values().map(|c| c.at).max().unwrap_or(0));
                    let sub = if n == 0 { "Nothing copied yet".into() } else { format!("Last one {}", library::when(UNIX_EPOCH + Duration::from_millis(last), SystemTime::now()).to_lowercase()) };
                    kit::row(ui, Some(("check", t::success())), &games(n), &sub, Trail::None, false);
                }
                None => {}
            }
            self.rush_bring_row(ui, "Bring back my games", "Pick the folder, then tap Use this folder", true);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Dir(PathBuf);
    impl Dir {
        fn new(tag: &str) -> Self {
            let d = std::env::temp_dir().join(format!("rush-copies-{tag}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&d);
            fs::create_dir_all(d.join("lib")).unwrap();
            Dir(d)
        }
        fn lib(&self) -> PathBuf {
            self.0.join("lib")
        }
        fn out(&self) -> Folder {
            Folder(self.0.join("Documents/RushStudio"))
        }
        fn game(&self, name: &str, body: &str) -> PathBuf {
            let f = self.lib().join(format!("{name}.rbxl"));
            fs::write(&f, format!("<roblox!{body}")).unwrap();
            f
        }
        fn sync(&self) {
            sync(&self.lib(), &self.out(), SystemTime::now(), true).unwrap();
        }
        /// What is in the folder: name and body.
        fn there(&self) -> Vec<(String, String)> {
            let mut v: Vec<_> = fs::read_dir(self.0.join("Documents/RushStudio"))
                .into_iter()
                .flatten()
                .flatten()
                .map(|e| (e.file_name().to_string_lossy().into_owned(), fs::read_to_string(e.path()).unwrap().replace("<roblox!", "")))
                .collect();
            v.sort();
            v
        }
        fn found(&self) -> Vec<Found> {
            let l = test_pick_in(&self.0.join("Documents/RushStudio"), &self.0.join("tmp"));
            found(&l)
        }
    }
    impl Drop for Dir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    fn test_pick_in(dir: &Path, tmp: &Path) -> String {
        fs::create_dir_all(tmp).unwrap();
        library::list(dir)
            .into_iter()
            .enumerate()
            .map(|(i, g)| {
                let to = tmp.join(format!("g{i}"));
                fs::copy(&g.file, &to).unwrap();
                format!("{}\t{}\t{}\t{}\n", to.display(), g.file.display(), ms(g.modified), g.file.file_name().unwrap().to_string_lossy())
            })
            .collect()
    }
    fn is(v: &[(&str, &str)]) -> Vec<(String, String)> {
        v.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect()
    }
    fn later(f: &Path, secs: u64) {
        fs::File::options().write(true).open(f).unwrap().set_modified(SystemTime::now() + Duration::from_secs(secs)).unwrap();
    }

    #[test]
    fn copies_follow_the_games() {
        let d = Dir::new("follow");
        let a = d.game("Obby", "1");
        d.game("Tycoon", "t");
        d.sync();
        assert_eq!(d.there(), is(&[("Obby.rbxl", "1"), ("Tycoon.rbxl", "t")]));
        // A save replaces its copy, and there is still one of each.
        d.game("Obby", "2");
        later(&a, 5);
        d.sync();
        assert_eq!(d.there(), is(&[("Obby.rbxl", "2"), ("Tycoon.rbxl", "t")]));
        // A new name moves it along.
        library::rename(&d.lib(), &a, "Tower").unwrap();
        d.sync();
        assert_eq!(d.there(), is(&[("Tower.rbxl", "2"), ("Tycoon.rbxl", "t")]));
        // Deleted by hand in the phone's Files app: it comes back.
        fs::remove_file(d.out().0.join("Tower.rbxl")).unwrap();
        d.sync();
        assert_eq!(d.there(), is(&[("Tower.rbxl", "2"), ("Tycoon.rbxl", "t")]));
    }

    #[test]
    fn a_deleted_game_keeps_its_copy_until_it_is_gone_for_good() {
        let d = Dir::new("deleted");
        let a = d.game("Race", "old");
        d.sync();
        library::trash(&d.lib(), &a, SystemTime::now()).unwrap();
        // Another game takes the name: the old copy isn't written over.
        d.game("Race", "new");
        d.sync();
        assert_eq!(d.there(), is(&[("Race (2).rbxl", "new"), ("Race.rbxl", "old")]));
        let gone = library::deleted(&d.lib());
        let back = library::untrash(&d.lib(), &gone[0]).unwrap();
        d.sync();
        assert_eq!(d.there(), is(&[("Race (2).rbxl", "new"), ("Race 2.rbxl", "old")]));
        library::trash(&d.lib(), &back, SystemTime::now()).unwrap();
        fs::remove_dir_all(d.lib().join(".trash")).unwrap();
        d.sync();
        assert_eq!(d.there(), is(&[("Race (2).rbxl", "new")]));
    }

    #[test]
    fn a_game_that_vanished_in_another_way_keeps_its_copy() {
        let d = Dir::new("vanished");
        let a = d.game("Obby", "1");
        d.sync();
        fs::remove_file(a).unwrap();
        d.sync();
        assert_eq!(d.there(), is(&[("Obby.rbxl", "1")]));
    }

    #[test]
    fn games_come_back_after_installing_again() {
        let d = Dir::new("again");
        let a = d.game("Obby", "1");
        later(&a, 0);
        let when = fs::metadata(&a).unwrap().modified().unwrap();
        d.game("Tycoon", "t");
        d.sync();
        fs::remove_dir_all(d.lib()).unwrap();
        // Started a new game of the same name before looking for the old ones.
        fs::create_dir_all(d.lib()).unwrap();
        d.game("Obby", "other");
        fs::write(d.out().0.join("broken.rbxl"), "not a place").unwrap();
        assert_eq!(bring(&d.lib(), d.found()), Ok(Back { came: 2, here: 0, broken: 1 }));
        let names: Vec<String> = { let mut v: Vec<_> = library::list(&d.lib()).into_iter().map(|p| p.name).collect(); v.sort(); v };
        assert_eq!(names, ["Obby", "Obby 2", "Tycoon"]);
        let b = d.lib().join("Obby 2.rbxl");
        assert_eq!(ms(fs::metadata(&b).unwrap().modified().unwrap()) / 1000, ms(when) / 1000, "it says when it was edited");
        // One of each afterwards, not two; the broken file is left alone.
        d.sync();
        assert_eq!(d.there(), [("Obby 2.rbxl", "1"), ("Obby.rbxl", "other"), ("Tycoon.rbxl", "t"), ("broken.rbxl", "not a place")].map(|(a, b)| (a.to_string(), b.to_string())));
        // Once more changes nothing.
        assert_eq!(bring(&d.lib(), d.found()), Ok(Back { came: 0, here: 3, broken: 1 }));
        assert_eq!(library::list(&d.lib()).len(), 3);
    }

    #[test]
    fn a_full_phone_loses_nothing() {
        struct Fails(Folder);
        impl Shelf for Fails {
            fn put(&self, _: &str, _: &Path, _: &str) -> Result<String, Trouble> {
                Err(Trouble::Full)
            }
            fn drop(&self, id: &str) {
                self.0.drop(id);
            }
            fn alive(&self, ids: &[String]) -> Vec<String> {
                self.0.alive(ids)
            }
        }
        let d = Dir::new("full");
        let a = d.game("Obby", "1");
        d.sync();
        d.game("Obby", "2");
        later(&a, 5);
        assert_eq!(sync(&d.lib(), &Fails(d.out()), SystemTime::now(), true), Err(Trouble::Full));
        assert_eq!(d.there(), is(&[("Obby.rbxl", "1")]));
        d.sync();
        assert_eq!(d.there(), is(&[("Obby.rbxl", "2")]));
    }

    #[test]
    fn names_lose_the_number_android_gave_them() {
        assert_eq!([plain("Obby (1).rbxl"), plain("Obby.rbxl"), plain("Part (two).rbxlx"), plain("(3).rbxl"), plain("My game 2.rbxl")], ["Obby", "Obby", "Part (two)", "(3)", "My game 2"]);
    }
}
