//! The project library: every game made in RushStudio, kept in the app's own
//! storage as ordinary `.rbxl` files.
//!
//! - `projects/<name>.rbxl`: one file per project; the file name is its name.
//! - `projects/.backups/<name>/<unix>.rbxl`: the version before each save.
//! - `projects/.trash/<unix>~<name>.rbxl`: deleted projects, kept 30 days.
//!
//! The file work is plain functions over a root folder (tested below); the
//! editor glue is at the end.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

#[cfg(any(target_os = "ios", target_os = "android"))]
use rustudio_core::ios_dialog as rfd;

use crate::app::Editor;
use rustudio_core::doc::{DocKind, Document};

const EXT: &str = "rbxl";
const KEEP_BACKUPS: usize = 10;
/// Saves closer together than this share one backup.
const BACKUP_EVERY: Duration = Duration::from_secs(120);
const KEEP_TRASH: Duration = Duration::from_secs(30 * 24 * 3600);

#[derive(Debug, Clone, PartialEq)]
pub struct Project {
    pub file: PathBuf,
    pub name: String,
    pub modified: SystemTime,
    pub size: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Deleted {
    pub file: PathBuf,
    pub name: String,
    pub at: SystemTime,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Backup {
    pub file: PathBuf,
    pub at: SystemTime,
    pub size: u64,
}

pub fn root() -> PathBuf {
    if let Some(d) = std::env::var_os("RUSH_LIBRARY_DIR") {
        return d.into();
    }
    rustudio_core::paths::data().join(if cfg!(target_os = "android") { "projects" } else { "rushstudio/projects" })
}

fn backups_dir(root: &Path, name: &str) -> PathBuf {
    root.join(".backups").join(name)
}
fn trash_dir(root: &Path) -> PathBuf {
    root.join(".trash")
}

fn stem(p: &Path) -> String {
    p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default()
}

fn is_place(p: &Path) -> bool {
    p.extension().is_some_and(|e| e.eq_ignore_ascii_case(EXT) || e.eq_ignore_ascii_case("rbxlx"))
}

/// Whether `file` is a project in this library.
pub fn contains_in(root: &Path, file: &Path) -> bool {
    file.parent() == Some(root) && is_place(file)
}
pub fn contains(file: &Path) -> bool {
    contains_in(&root(), file)
}

/// A name that is safe as a file name on every platform, or why it isn't.
pub fn clean_name(name: &str) -> Result<String, &'static str> {
    let s: String = name.trim().chars().filter(|c| !c.is_control()).collect();
    let s = s.trim_matches('.').trim().to_string();
    if s.is_empty() {
        return Err("Give your project a name.");
    }
    if s.chars().any(|c| r#"\/:*?"<>|"#.contains(c)) {
        return Err(r#"Names can't use \ / : * ? " < > |"#);
    }
    if s.chars().count() > 60 || s.len() > 180 {
        return Err("That name is too long.");
    }
    Ok(s)
}

fn taken(root: &Path, name: &str) -> bool {
    let want = name.to_lowercase();
    std::fs::read_dir(root).into_iter().flatten().flatten().any(|e| is_place(&e.path()) && stem(&e.path()).to_lowercase() == want)
}

/// `name`, or `name 2`, `name 3`… when it is in use.
pub fn free_name(root: &Path, name: &str) -> String {
    let base = clean_name(name).unwrap_or_else(|_| "My game".into());
    if !taken(root, &base) {
        return base;
    }
    // "Tycoon 2" copied again is "Tycoon 3", not "Tycoon 2 2".
    let (head, mut n) = match base.rsplit_once(' ') {
        Some((h, d)) if !h.is_empty() && d.parse::<u32>().is_ok_and(|n| n < 1000) => (h.to_string(), d.parse::<u32>().unwrap_or(1)),
        _ => (base, 1),
    };
    loop {
        n += 1;
        let s = format!("{head} {n}");
        if !taken(root, &s) {
            return s;
        }
    }
}

pub fn file_for(root: &Path, name: &str) -> PathBuf {
    root.join(format!("{name}.{EXT}"))
}

/// Projects, most recently changed first.
pub fn list(root: &Path) -> Vec<Project> {
    let mut v: Vec<Project> = std::fs::read_dir(root)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let file = e.path();
            let m = e.metadata().ok()?;
            (m.is_file() && is_place(&file)).then(|| Project { name: stem(&file), modified: m.modified().unwrap_or(UNIX_EPOCH), size: m.len(), file })
        })
        .collect();
    v.sort_by(|a, b| b.modified.cmp(&a.modified).then_with(|| a.name.cmp(&b.name)));
    v
}

fn io<T>(r: std::io::Result<T>, what: &str) -> Result<T, String> {
    r.map_err(|e| format!("Couldn't {what}: {e}"))
}

/// Where Play keeps this game's saved progress while it isn't published.
fn test_saves(file: &Path) -> PathBuf {
    rustudio_engine::runtime::domains::data::test_saves_file(file)
}

pub fn has_test_saves(file: &Path) -> bool {
    test_saves(file).is_file()
}

pub fn forget_test_saves(file: &Path) -> bool {
    std::fs::remove_file(test_saves(file)).is_ok()
}

/// A game that moves takes its test progress along; a new game that gets an
/// old name never finds somebody else's.
fn move_test_saves(from: &Path, to: &Path) {
    let (from, to) = (test_saves(from), test_saves(to));
    let _ = std::fs::remove_file(&to);
    let _ = std::fs::rename(from, to);
}

/// What belongs to a game goes where it goes.
fn take_along(root: &Path, from: &Path, to: &Path) {
    move_test_saves(from, to);
    super::copies::moved(root, from, to);
}

pub fn rename(root: &Path, file: &Path, to: &str) -> Result<PathBuf, String> {
    let to = clean_name(to)?;
    let from = stem(file);
    if to == from {
        return Ok(file.to_path_buf());
    }
    if to.to_lowercase() != from.to_lowercase() && taken(root, &to) {
        return Err(format!("You already have a project called {to}."));
    }
    let ext = file.extension().map(|e| e.to_string_lossy().into_owned()).unwrap_or(EXT.into());
    let target = root.join(format!("{to}.{ext}"));
    io(std::fs::rename(file, &target), "rename it")?;
    take_along(root, file, &target);
    let old = backups_dir(root, &from);
    if old.is_dir() {
        let new = backups_dir(root, &to);
        if !new.exists() {
            let _ = std::fs::rename(old, new);
        }
    }
    Ok(target)
}

pub fn duplicate(root: &Path, file: &Path) -> Result<PathBuf, String> {
    let name = free_name(root, &stem(file));
    let ext = file.extension().map(|e| e.to_string_lossy().into_owned()).unwrap_or(EXT.into());
    let target = root.join(format!("{name}.{ext}"));
    io(std::fs::copy(file, &target), "copy it")?;
    Ok(target)
}

fn unix(t: SystemTime) -> u64 {
    t.duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// Moves a project to Recently deleted.
pub fn trash(root: &Path, file: &Path, now: SystemTime) -> Result<PathBuf, String> {
    let dir = trash_dir(root);
    io(std::fs::create_dir_all(&dir), "delete it")?;
    let name = file.file_name().map(|n| n.to_string_lossy().into_owned()).ok_or("Couldn't delete it")?;
    let mut target = dir.join(format!("{}~{name}", unix(now)));
    let mut k = 1;
    while target.exists() {
        target = dir.join(format!("{}~{name}", unix(now) + k));
        k += 1;
    }
    io(std::fs::rename(file, &target), "delete it")?;
    take_along(root, file, &target);
    Ok(target)
}

pub fn deleted(root: &Path) -> Vec<Deleted> {
    let mut v: Vec<Deleted> = std::fs::read_dir(trash_dir(root))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let file = e.path();
            let s = stem(&file);
            let (at, name) = s.split_once('~')?;
            let at = UNIX_EPOCH + Duration::from_secs(at.parse().ok()?);
            Some(Deleted { name: name.to_string(), at, file })
        })
        .collect();
    v.sort_by(|a, b| b.at.cmp(&a.at));
    v
}

pub fn untrash(root: &Path, d: &Deleted) -> Result<PathBuf, String> {
    let ext = d.file.extension().map(|e| e.to_string_lossy().into_owned()).unwrap_or(EXT.into());
    let target = root.join(format!("{}.{ext}", free_name(root, &d.name)));
    io(std::fs::rename(&d.file, &target), "bring it back")?;
    take_along(root, &d.file, &target);
    Ok(target)
}

/// Removes what has been in Recently deleted for more than 30 days.
pub fn purge(root: &Path, now: SystemTime) {
    for d in deleted(root) {
        if now.duration_since(d.at).is_ok_and(|age| age > KEEP_TRASH) {
            let _ = std::fs::remove_file(&d.file);
            forget_test_saves(&d.file);
            if !file_for(root, &d.name).exists() {
                let _ = std::fs::remove_dir_all(backups_dir(root, &d.name));
            }
        }
    }
}

pub fn backups(root: &Path, file: &Path) -> Vec<Backup> {
    let mut v: Vec<Backup> = std::fs::read_dir(backups_dir(root, &stem(file)))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let file = e.path();
            let at = UNIX_EPOCH + Duration::from_secs(stem(&file).parse().ok()?);
            Some(Backup { at, size: e.metadata().ok()?.len(), file })
        })
        .collect();
    v.sort_by(|a, b| b.at.cmp(&a.at));
    v
}

fn keep_backup(root: &Path, file: &Path, now: SystemTime, always: bool) {
    if !file.is_file() {
        return;
    }
    let old = backups(root, file);
    if !always && old.first().is_some_and(|b| now.duration_since(b.at).unwrap_or_default() < BACKUP_EVERY) {
        return;
    }
    let dir = backups_dir(root, &stem(file));
    if std::fs::create_dir_all(&dir).is_err() {
        return;
    }
    let ext = file.extension().map(|e| e.to_string_lossy().into_owned()).unwrap_or(EXT.into());
    let mut at = unix(now);
    while dir.join(format!("{at}.{ext}")).exists() {
        at += 1;
    }
    if std::fs::copy(file, dir.join(format!("{at}.{ext}"))).is_ok() {
        for b in backups(root, file).into_iter().skip(KEEP_BACKUPS) {
            let _ = std::fs::remove_file(b.file);
        }
    }
}

/// Puts an earlier version back; the current one becomes a backup itself.
pub fn restore(root: &Path, file: &Path, b: &Backup, now: SystemTime) -> Result<(), String> {
    let bytes = io(std::fs::read(&b.file), "read that version")?;
    keep_backup(root, file, now, true);
    crate::autosave::atomic_write_file(file, &bytes).map_err(|e| format!("Couldn't restore it: {e}"))
}

/// "Just now", "12 min ago", "Yesterday", "3 days ago", "14 Dec 2026".
pub fn when(t: SystemTime, now: SystemTime) -> String {
    let secs = now.duration_since(t).map(|d| d.as_secs()).unwrap_or(0);
    match secs {
        0..=59 => "Just now".into(),
        60..=3599 => format!("{} min ago", secs / 60),
        3600..=7199 => "1 hour ago".into(),
        7200..=86_399 => format!("{} hours ago", secs / 3600),
        86_400..=172_799 => "Yesterday".into(),
        172_800..=604_799 => format!("{} days ago", secs / 86_400),
        _ => {
            let (y, m, d) = civil((unix(t) / 86_400) as i64);
            const M: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
            format!("{d} {} {y}", M[(m - 1) as usize])
        }
    }
}

/// Days since 1970-01-01 to a calendar date.
fn civil(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (yoe + era * 400 + i64::from(m <= 2), m, d)
}

pub fn size_text(bytes: u64) -> String {
    match bytes {
        0..=1023 => format!("{bytes} B"),
        1024..=1_048_575 => format!("{} KB", bytes / 1024),
        _ => format!("{:.1} MB", bytes as f64 / 1_048_576.0),
    }
}

/// Every byte under `dir`.
pub fn folder_size(dir: &Path) -> u64 {
    std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| match e.metadata() {
            Ok(m) if m.is_dir() => folder_size(&e.path()),
            Ok(m) => m.len(),
            Err(_) => 0,
        })
        .sum()
}

// ── Editor glue ──────────────────────────────────────────────────────────────

#[derive(Default)]
pub struct LibraryState {
    pub items: Vec<Project>,
    pub trash: Vec<Deleted>,
    loaded: bool,
}

impl LibraryState {
    /// Reads the folder once; call [`refresh`](Self::refresh) after changes.
    pub fn ensure(&mut self) {
        if !self.loaded {
            purge(&root(), SystemTime::now());
            self.refresh();
        }
    }

    pub fn refresh(&mut self) {
        let root = root();
        self.items = list(&root);
        self.trash = deleted(&root);
        self.loaded = true;
        super::copies::soon();
    }
}

impl Editor {
    /// Whether the open document lives in the library.
    pub fn rush_in_library(&self) -> bool {
        self.game.doc.path.as_deref().is_some_and(contains)
    }

    /// The name shown for the open project.
    pub fn rush_project_name(&self) -> String {
        match self.game.doc.path.as_deref() {
            Some(p) if contains(p) => stem(p),
            _ => self.game.doc.title.trim_end_matches(".rbxlx").trim_end_matches(".rbxl").to_string(),
        }
    }

    /// Puts the open (unsaved) place into the library under a free name.
    pub fn rush_adopt_document(&mut self, name: &str) -> Result<PathBuf, String> {
        let root = root();
        io(std::fs::create_dir_all(&root), "make the projects folder")?;
        let file = file_for(&root, &free_name(&root, name));
        self.rush_write_project(&file)?;
        if let Some(old) = crate::studio_ui::remember_recent(&mut self.ui, &file) {
            if !contains(&old) {
                self.start.forget_file_preview(&old);
            }
        }
        self.queue_file_preview(&file);
        Ok(file)
    }

    fn rush_write_project(&mut self, file: &Path) -> Result<(), String> {
        self.game.sync_camera_to_doc();
        keep_backup(&root(), file, SystemTime::now(), false);
        self.with_restored_anim_pose(|ed| ed.game.doc.save_to(file))?;
        self.autosave.on_manual_save(self.game.doc.id);
        self.flush_clip_scene();
        self.save_camera_state_now();
        self.rush.library.refresh();
        Ok(())
    }

    /// Save for library projects (and, on phones, for anything without a
    /// place of its own yet). Returns false when the ordinary Save applies.
    pub fn rush_save(&mut self, quiet: bool) -> bool {
        if self.game.doc.kind != DocKind::Place || self.game.doc.cloud.is_some() || self.project.is_some() {
            return false;
        }
        let result = if self.rush_in_library() {
            let file = self.game.doc.path.clone().expect("in library");
            if !self.game.doc.dirty() && file.is_file() && quiet {
                return true;
            }
            self.rush_write_project(&file).map(|()| {
                self.queue_file_preview(&file);
                file
            })
        } else if rustudio_core::rustudio_settings::mobile_ui() && (self.game.doc.path.is_none() || cfg!(any(target_os = "android", target_os = "ios"))) {
            let name = self.rush_project_name();
            let name = if name.is_empty() || name.starts_with("Untitled") { "My game".to_string() } else { name };
            self.rush_adopt_document(&name)
        } else {
            return false;
        };
        if result.is_ok() {
            super::copies::soon();
        }
        match result {
            Ok(_) if quiet => {}
            Ok(_) => {
                let name = self.rush_project_name();
                self.system(format!("Saved {name}"));
                self.show_mobile_toast("check", format!("Saved {name}"), crate::mobile_ui::ActionToastTone::Success);
            }
            Err(e) => {
                self.error(format!("Save failed: {e}"));
                self.show_mobile_toast("alert-triangle", e, crate::mobile_ui::ActionToastTone::Warning);
            }
        }
        true
    }

    /// Copies a place file from elsewhere into the library and opens it.
    pub fn rush_import(&mut self, from: PathBuf) {
        if self.refuse_during_play("open a place") {
            return;
        }
        if !is_place(&from) || contains(&from) {
            return self.open_path(from);
        }
        let root = root();
        let ext = from.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or(EXT.into());
        let name = free_name(&root, &stem(&from));
        let target = root.join(format!("{name}.{ext}"));
        match std::fs::create_dir_all(&root).and_then(|()| std::fs::copy(&from, &target)) {
            Ok(_) => {
                self.rush.library.refresh();
                self.open_path(target);
            }
            Err(e) => self.start.open_error = Some(format!("Couldn't import {}: {e}", stem(&from))),
        }
    }

    pub fn rush_open_project(&mut self, file: &Path) {
        if file.is_file() {
            self.request(crate::app::PendingAction::Open(Some(file.to_path_buf())));
        } else {
            self.rush.library.refresh();
        }
    }

    /// Hands a copy of a project to the system's save dialog.
    pub fn rush_export(&mut self, file: &Path) {
        let ext = file.extension().map(|e| e.to_string_lossy().into_owned()).unwrap_or(EXT.into());
        let d = rfd::AsyncFileDialog::new().add_filter("Roblox place", &[ext.as_str()]).set_file_name(format!("{}.{ext}", stem(file)));
        self.dialogs.start(crate::file_dialog::Purpose::ExportProject(file.to_path_buf()), d, crate::file_dialog::Kind::SaveFile);
    }

    pub fn rush_finish_export(&mut self, from: &Path, mut to: PathBuf) {
        if Document::kind_for(&to).is_none() {
            let mut s = to.into_os_string();
            s.push(".");
            s.push(EXT);
            to = PathBuf::from(s);
        }
        match std::fs::copy(from, &to) {
            Ok(_) => self.rush_note(format!("Exported {}", stem(from))),
            Err(e) => self.start.open_error = Some(format!("Couldn't export {}: {e}", stem(from))),
        }
    }

    pub fn rush_rename_project(&mut self, file: &Path, to: &str) -> Result<PathBuf, String> {
        let root = root();
        let new = rename(&root, file, to)?;
        if new != file {
            self.start.move_file_preview(file, &new);
            for r in &mut self.ui.recent {
                if r == file {
                    *r = new.clone();
                }
            }
            crate::studio_ui::save_recent(&self.ui);
            if self.game.doc.path.as_deref() == Some(file) {
                self.game.doc.path = Some(new.clone());
                self.game.doc.title = new.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            }
        }
        self.rush.library.refresh();
        Ok(new)
    }

    pub fn rush_duplicate_project(&mut self, file: &Path) {
        match duplicate(&root(), file) {
            Ok(new) => {
                self.start.copy_file_preview(file, &new);
                self.rush.library.refresh();
                self.rush_note(format!("Made {}", stem(&new)));
            }
            Err(e) => self.start.open_error = Some(e),
        }
    }

    pub fn rush_delete_project(&mut self, file: &Path) {
        match trash(&root(), file, SystemTime::now()) {
            Ok(gone) => {
                self.ui.recent.retain(|r| r != file);
                crate::studio_ui::save_recent(&self.ui);
                self.rush.library.refresh();
                self.rush.undo_delete = self.rush.library.trash.iter().find(|d| d.file == gone).cloned();
                self.rush_note(format!("Deleted {}", stem(file)));
            }
            Err(e) => self.start.open_error = Some(e),
        }
    }

    pub fn rush_undelete(&mut self, d: &Deleted) {
        match untrash(&root(), d) {
            Ok(new) => {
                self.rush.undo_delete = None;
                self.rush.library.refresh();
                self.rush_note(format!("{} is back", stem(&new)));
            }
            Err(e) => self.start.open_error = Some(e),
        }
    }

    pub fn rush_restore_backup(&mut self, file: &Path, b: &Backup) {
        match restore(&root(), file, b, SystemTime::now()) {
            Ok(()) => {
                self.start.forget_file_preview(file);
                self.rush.library.refresh();
                self.rush_note(format!("Restored {} from {}", stem(file), when(b.at, SystemTime::now()).to_lowercase()));
            }
            Err(e) => self.start.open_error = Some(e),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Dir(PathBuf);
    impl Dir {
        fn new(tag: &str) -> Self {
            let d = std::env::temp_dir().join(format!("rush-lib-{tag}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&d);
            std::fs::create_dir_all(&d).unwrap();
            Dir(d)
        }
        fn file(&self, name: &str, body: &str) -> PathBuf {
            let f = file_for(&self.0, name);
            std::fs::write(&f, body).unwrap();
            f
        }
    }
    impl Drop for Dir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    fn read(p: &Path) -> String {
        std::fs::read_to_string(p).unwrap()
    }

    #[test]
    fn names_are_checked_and_made_unique() {
        let d = Dir::new("names");
        assert!(clean_name("  ").is_err() && clean_name("a/b").is_err() && clean_name("..").is_err());
        assert_eq!(clean_name("  My game ").unwrap(), "My game");
        assert_eq!(free_name(&d.0, "Tycoon"), "Tycoon");
        d.file("Tycoon", "a");
        assert_eq!(free_name(&d.0, "tycoon"), "tycoon 2", "names differ by more than case");
        d.file("Tycoon 2", "b");
        assert_eq!(free_name(&d.0, "Tycoon 2"), "Tycoon 3");
    }

    #[test]
    fn rename_keeps_backups_and_refuses_a_taken_name() {
        let d = Dir::new("rename");
        let a = d.file("One", "1");
        d.file("Two", "2");
        keep_backup(&d.0, &a, SystemTime::now(), false);
        assert!(rename(&d.0, &a, "two").unwrap_err().contains("already"));
        assert!(a.exists(), "a refused rename changes nothing");
        let b = rename(&d.0, &a, "Three").unwrap();
        assert_eq!((stem(&b), read(&b)), ("Three".into(), "1".into()));
        assert_eq!(backups(&d.0, &b).len(), 1);
        let c = rename(&d.0, &b, "THREE").unwrap();
        assert_eq!(stem(&c), "THREE", "changing only the case works");
    }

    #[test]
    fn test_progress_stays_with_its_own_game() {
        let d = Dir::new("progress");
        let root = d.0.clone();
        let put = |f: &Path, what: &str| {
            let to = test_saves(f);
            std::fs::create_dir_all(to.parent().unwrap()).unwrap();
            std::fs::write(to, what).unwrap();
        };
        let kept = |f: &Path| std::fs::read_to_string(test_saves(f)).ok();
        let a = d.file("Obby", "x");
        put(&a, "a");
        let copy = duplicate(&root, &a).unwrap();
        assert!(!has_test_saves(&copy));
        let b = rename(&root, &a, "Tower").unwrap();
        assert!(!has_test_saves(&a));
        assert_eq!(kept(&b).as_deref(), Some("a"));
        trash(&root, &b, SystemTime::now()).unwrap();
        assert!(!has_test_saves(&b));
        let back = untrash(&root, &deleted(&root)[0]).unwrap();
        assert_eq!(kept(&back).as_deref(), Some("a"));
        assert!(forget_test_saves(&back) && !has_test_saves(&back));
    }

    #[test]
    fn duplicate_leaves_the_original_alone() {
        let d = Dir::new("dup");
        let a = d.file("Obby", "x");
        let b = duplicate(&d.0, &a).unwrap();
        assert_eq!((stem(&b), read(&b), read(&a)), ("Obby 2".into(), "x".into(), "x".into()));
    }

    #[test]
    fn deleted_projects_come_back_until_thirty_days() {
        let d = Dir::new("trash");
        let a = d.file("Race", "r");
        let now = SystemTime::now();
        trash(&d.0, &a, now).unwrap();
        assert!(list(&d.0).is_empty());
        let gone = deleted(&d.0);
        assert_eq!(gone[0].name, "Race");
        // A new project took the name meanwhile: nothing is overwritten.
        d.file("Race", "new");
        let back = untrash(&d.0, &gone[0]).unwrap();
        assert_eq!((stem(&back), read(&back)), ("Race 2".into(), "r".into()));
        trash(&d.0, &back, now).unwrap();
        purge(&d.0, now + Duration::from_secs(29 * 86_400));
        assert_eq!(deleted(&d.0).len(), 1);
        purge(&d.0, now + Duration::from_secs(31 * 86_400));
        assert!(deleted(&d.0).is_empty());
    }

    #[test]
    fn backups_restore_and_stay_limited() {
        let d = Dir::new("backup");
        let a = d.file("Game", "v0");
        let t0 = UNIX_EPOCH + Duration::from_secs(1_800_000_000);
        for i in 1..=14u64 {
            keep_backup(&d.0, &a, t0 + Duration::from_secs(i * 600), false);
            std::fs::write(&a, format!("v{i}")).unwrap();
        }
        // Two saves in a row share one backup.
        keep_backup(&d.0, &a, t0 + Duration::from_secs(14 * 600 + 5), false);
        let b = backups(&d.0, &a);
        assert_eq!(b.len(), KEEP_BACKUPS);
        assert_eq!(read(&b[0].file), "v13");
        restore(&d.0, &a, &b[2], t0 + Duration::from_secs(20_000)).unwrap();
        assert_eq!(read(&a), "v11");
        assert_eq!(read(&backups(&d.0, &a)[0].file), "v14", "what was there is kept too");
    }

    #[test]
    fn dates_read_naturally() {
        let now = UNIX_EPOCH + Duration::from_secs(1_798_000_000); // 2026-12-22
        let ago = |s: u64| when(now - Duration::from_secs(s), now);
        assert_eq!(ago(5), "Just now");
        assert_eq!(ago(600), "10 min ago");
        assert_eq!(ago(4000), "1 hour ago");
        assert_eq!(ago(90_000), "Yesterday");
        assert_eq!(ago(3 * 86_400), "3 days ago");
        assert_eq!(ago(30 * 86_400), "23 Nov 2026");
    }

    #[test]
    fn only_places_in_the_folder_count_as_projects() {
        let d = Dir::new("contains");
        let a = d.file("A", "a");
        assert!(contains_in(&d.0, &a));
        assert!(!contains_in(&d.0, &d.0.join("notes.txt")));
        assert!(!contains_in(&d.0, &d.0.join(".trash/1~A.rbxl")));
    }
}
