//! Getting a newer RushStudio without leaving the app.
//!
//! The answer to "is there a newer version?" ([`super::contact`]) can name a
//! package on the same site: its size, its SHA-256, and the parts it comes in.
//! Tapping Update fetches the parts one after the other, so a lost connection
//! costs at most one of them, checks the whole, and hands it to Android.
//!
//! * Nothing is fetched before a tap. Nothing is installed that isn't the size
//!   and SHA-256 the site named, isn't RushStudio, isn't newer, or isn't signed
//!   by the key of the app that is running (`RushStudioActivity.installUpdate`).
//!   Android itself checks the signature once more.
//! * Android asks the person. From Android 12 on it may let an app update
//!   itself without asking again.
//! * A version can be *required*: Home then shows only the update. That needs
//!   an answer from the site in this very run and a package to install, never
//!   touches an open game, always leaves a way to save copies of the games, and
//!   gives way when the update can't be had ([`Why::theirs`]).

use std::fs::{self, File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use egui::{pos2, vec2, Align2, Color32, Rect, Sense, Ui};
use serde_json::Value;
use sha2::{Digest, Sha256};

use super::contact::{self, Release};
use super::kit::{self, Kind, Trail, W};
use super::{settings::open_place, tokens as t};
use crate::android_bridge::{haptic, HapticKind};
use crate::app::Editor;

const MB: u64 = 1_000_000;
/// No byte for this long: the connection is gone, whatever the phone says.
const STALLED: Duration = Duration::from_secs(40);
/// How often one part is tried before the download stops.
const TRIES: u32 = 4;

/// The file behind a version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Package {
    pub bytes: u64,
    pub sha256: String,
    /// Every part has this many bytes, the last one the rest.
    pub part: u64,
    /// The address of the parts: a number from 0 up goes behind it.
    pub at: String,
}

impl Package {
    /// Reads `{"bytes": 43000000, "sha256": "…", "part": 4194304, "at": "https://…/"}`
    /// from the site `from`. Anything odd means there is no package.
    pub(super) fn read(v: &Value, from: &str) -> Option<Self> {
        let at = v["at"].as_str()?;
        let sha256 = v["sha256"].as_str()?;
        let (bytes, part) = (v["bytes"].as_u64()?, v["part"].as_u64()?);
        let hex = sha256.len() == 64 && sha256.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'));
        let plain = at.len() < 300 && at.ends_with('/') && at.bytes().all(|b| b.is_ascii_alphanumeric() || b"-._:/".contains(&b));
        let sizes = (1_000..=400 * MB).contains(&bytes) && (1_000..=25 * 1024 * 1024).contains(&part) && bytes / part < 500;
        (hex && plain && sizes && contact::host(at)? == contact::host(from)?).then(|| Self { bytes, sha256: sha256.into(), part, at: at.into() })
    }

    fn parts(&self) -> u64 {
        self.bytes.div_ceil(self.part)
    }
    fn part_size(&self, n: u64) -> u64 {
        self.part.min(self.bytes - n * self.part)
    }
    fn size(&self) -> String {
        mb(self.bytes)
    }
}

fn mb(b: u64) -> String {
    format!("{} MB", b.div_ceil(MB))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Why {
    Internet,
    Server,
    Full,
    Damaged,
    /// Another app, another signature or an older build.
    NotOurs,
    Cancelled,
    /// Android said no, for a reason of its own.
    Refused,
}

impl Why {
    fn words(self, p: &Package) -> (&'static str, String) {
        match self {
            Why::Internet => ("The download stopped", "Check your internet. It carries on where it was.".into()),
            Why::Server => ("The download isn't answering", "Try again in a little while.".into()),
            Why::Full => ("Not enough space", format!("It needs {} free on this phone while it installs.", mb(space_needed(p)))),
            Why::Damaged => ("The file came in damaged", "Nothing was installed. Try again.".into()),
            Why::NotOurs => ("That file isn't ours", "Nothing was installed. Please report this to us.".into()),
            Why::Cancelled => ("Not installed yet", "Tap Install when you're ready.".into()),
            Why::Refused => ("Android didn't install it", "Your games are fine. You can try again, or get it in your browser.".into()),
        }
    }
    /// Not the person's doing, and nothing they can mend: a required update
    /// doesn't hold them up then.
    fn theirs(self) -> bool {
        !matches!(self, Why::Cancelled | Why::Full)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Step {
    #[default]
    Idle,
    Getting(u64),
    /// Here and checked.
    Ready,
    /// Android has it.
    Installing,
    Stopped(Why),
}

#[derive(Default)]
struct Job {
    /// Which file this is about.
    of: String,
    step: Step,
    /// Goes up whenever what is running should stop.
    run: u64,
    moved: Option<Instant>,
    /// When it finished: with its button still on the screen, it goes on.
    done: Option<Instant>,
}

static JOB: Mutex<Job> = Mutex::new(Job { of: String::new(), step: Step::Idle, run: 0, moved: None, done: None });
/// "Carry on for now", until the app starts again.
static LET_IN: AtomicBool = AtomicBool::new(false);

fn job<R>(f: impl FnOnce(&mut Job) -> R) -> R {
    f(&mut JOB.lock().unwrap_or_else(|e| e.into_inner()))
}

/// Can this device install a package from inside the app?
pub fn can() -> bool {
    cfg!(target_os = "android") || (!cfg!(test) && std::env::var_os("RUSH_UPDATE_TRY").is_some())
}

/// What about this version right now? Also notices a connection that died.
fn step(r: &Release) -> Step {
    job(|j| {
        let of = r.file.as_ref().map_or("", |p| &p.sha256);
        if j.of != of {
            *j = Job { of: of.into(), run: j.run + 1, ..Default::default() };
        }
        if matches!(j.step, Step::Getting(_)) && j.moved.is_some_and(|m| m.elapsed() > STALLED) {
            j.run += 1;
            j.step = Step::Stopped(Why::Internet);
        }
        if j.step == Step::Installing {
            if let Some(w) = installer_said() {
                j.step = Step::Stopped(w);
            }
        }
        j.step.clone()
    })
}

/// Android's answer, once there is one. Success never arrives: the app is
/// closed and replaced first.
fn installer_said() -> Option<Why> {
    #[cfg(target_os = "android")]
    return match rustudio_core::android_ffi::install_status().as_str() {
        "" | "asking" | "done" => None,
        "cancelled" => Some(Why::Cancelled),
        "full" => Some(Why::Full),
        "damaged" => Some(Why::Damaged),
        "not-ours" => Some(Why::NotOurs),
        _ => Some(Why::Refused),
    };
    #[cfg(not(target_os = "android"))]
    match std::env::var("RUSH_UPDATE_TRY").as_deref() {
        Ok("cancelled") => Some(Why::Cancelled),
        Ok("wait") => None,
        _ => Some(Why::Refused),
    }
}

fn folder() -> PathBuf {
    rustudio_core::paths::cache().join("update")
}
fn file_of(p: &Package) -> PathBuf {
    folder().join(format!("{}.apk", &p.sha256[..16]))
}
/// The download, the copy Android makes, and the unpacked app.
fn space_needed(p: &Package) -> u64 {
    p.bytes * 5
}

/// Downloads that are no longer wanted: all but this one's.
fn tidy(keep: Option<&Path>) {
    for f in fs::read_dir(folder()).into_iter().flatten().flatten() {
        if keep != Some(f.path().as_path()) {
            let _ = fs::remove_file(f.path());
        }
    }
}
/// At the start of the app: what an update left behind goes.
pub fn tidy_after(newest: Option<&Release>) {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        let keep = newest.filter(|r| r.build > contact::build_number()).and_then(|r| r.file.as_ref()).map(file_of);
        std::thread::spawn(move || tidy(keep.as_deref()));
    });
}

/// How much of it is here already.
fn here(p: &Package) -> u64 {
    fs::metadata(file_of(p)).map_or(0, |m| m.len().min(p.bytes))
}

fn start(ctx: &egui::Context, r: &Release) {
    let Some(p) = r.file.clone() else { return };
    let run = job(|j| {
        j.run += 1;
        j.step = Step::Getting(here(&p));
        j.moved = Some(Instant::now());
        j.done = None;
        j.run
    });
    let ctx = ctx.clone();
    std::thread::spawn(move || {
        let ours = |f: &mut dyn FnMut(&mut Job)| job(|j| (j.run == run).then(|| f(j)).is_some());
        let result = fetch(&p, &file_of(&p), free_space(), &mut |got| ours(&mut |j| {
            j.step = Step::Getting(got);
            j.moved = Some(Instant::now());
        }));
        ours(&mut |j| {
            j.done = result.is_ok().then(Instant::now);
            j.step = match &result {
                Ok(()) => Step::Ready,
                Err(w) => Step::Stopped(*w),
            };
        });
        // Perhaps it was taken back, or replaced by a newer one.
        if result == Err(Why::Server) {
            contact::look_again();
        }
        ctx.request_repaint();
    });
}

fn stop() {
    job(|j| {
        j.run += 1;
        j.step = Step::Idle;
    });
}

fn free_space() -> Option<u64> {
    #[cfg(target_os = "android")]
    return Some(rustudio_core::android_ffi::free_space()).filter(|b| *b > 0);
    #[cfg(not(target_os = "android"))]
    None
}

/// Brings the whole package to `to`, from wherever an earlier try left off.
/// `tell` hears how far it is, and says whether to go on.
fn fetch(p: &Package, to: &Path, free: Option<u64>, tell: &mut dyn FnMut(u64) -> bool) -> Result<(), Why> {
    let disk = |e: std::io::Error| if e.kind() == std::io::ErrorKind::StorageFull { Why::Full } else { Why::Refused };
    if let Some(dir) = to.parent() {
        fs::create_dir_all(dir).map_err(disk)?;
        if dir == folder() {
            tidy(Some(to));
        }
    }
    let mut f = OpenOptions::new().create(true).truncate(false).read(true).write(true).open(to).map_err(disk)?;
    let len = f.metadata().map_err(disk)?.len();
    // Only whole parts count.
    let mut n = if len >= p.bytes { if len == p.bytes { p.parts() } else { 0 } } else { len / p.part };
    if free.is_some_and(|b| b + len < space_needed(p)) {
        return Err(Why::Full);
    }
    let agent = rustudio_account::http::agent_with_config(
        ureq::Agent::config_builder()
            .http_status_as_error(false)
            .https_only(p.at.starts_with("https://"))
            .max_redirects(0)
            .timeout_connect(Some(Duration::from_secs(20)))
            .timeout_recv_response(Some(Duration::from_secs(30)))
            .timeout_global(Some(Duration::from_secs(900)))
            .user_agent("RushStudio")
            .build(),
    );
    while n < p.parts() {
        let from = n * p.part;
        let mut tries = 0;
        loop {
            f.set_len(from).map_err(disk)?;
            f.seek(SeekFrom::Start(from)).map_err(disk)?;
            if !tell(from) {
                return Err(Why::Cancelled);
            }
            match one_part(&agent, p, n, &mut f, tell) {
                Ok(()) => break,
                Err(w) => {
                    let _ = f.set_len(from);
                    tries += 1;
                    if !matches!(w, Why::Internet | Why::Server) || tries == TRIES {
                        return Err(w);
                    }
                }
            }
            for _ in 0..tries * if cfg!(test) { 1 } else { 20 } {
                std::thread::sleep(Duration::from_millis(100));
                if !tell(from) {
                    return Err(Why::Cancelled);
                }
            }
        }
        n += 1;
    }
    f.sync_all().map_err(disk)?;
    drop(f);
    if !tell(p.bytes) {
        return Err(Why::Cancelled);
    }
    if sum(to).map_err(disk)? != p.sha256 {
        let _ = fs::remove_file(to);
        return Err(Why::Damaged);
    }
    Ok(())
}

fn one_part(agent: &ureq::Agent, p: &Package, n: u64, f: &mut File, tell: &mut dyn FnMut(u64) -> bool) -> Result<(), Why> {
    let mut answer = agent.get(format!("{}{n}", p.at)).call().map_err(|_| Why::Internet)?;
    if answer.status().as_u16() != 200 {
        return Err(Why::Server);
    }
    let want = p.part_size(n);
    let mut body = answer.body_mut().with_config().limit(want + 1).reader();
    let (mut got, mut buf) = (0u64, vec![0u8; 64 * 1024]);
    loop {
        let k = body.read(&mut buf).map_err(|_| Why::Internet)?;
        if k == 0 {
            break;
        }
        got += k as u64;
        if got > want {
            return Err(Why::Server);
        }
        if !tell(n * p.part + got) {
            return Err(Why::Cancelled);
        }
        f.write_all(&buf[..k]).map_err(|e| if e.kind() == std::io::ErrorKind::StorageFull { Why::Full } else { Why::Refused })?;
    }
    if got == want { Ok(()) } else { Err(Why::Internet) }
}

fn sum(file: &Path) -> std::io::Result<String> {
    let (mut f, mut h, mut buf) = (File::open(file)?, Sha256::new(), vec![0u8; 256 * 1024]);
    loop {
        let k = f.read(&mut buf)?;
        if k == 0 {
            return Ok(h.finalize().iter().map(|b| format!("{b:02x}")).collect());
        }
        h.update(&buf[..k]);
    }
}

/// The update people have to take before they can go on, if there is one.
pub fn required() -> Option<Release> {
    if LET_IN.load(Relaxed) || !can() {
        return None;
    }
    contact::answered_now().filter(needed)
}
/// Does this answer say that the running build is too old, and can it be helped?
/// A newer version that has to be installed.
#[cfg(test)]
pub(super) fn sample() -> Release {
    let mine = contact::build_number();
    let p = Package { bytes: 43_000_000, sha256: "ab".repeat(32), part: 4_194_304, at: "https://rush.example/p/".into() };
    Release { version: "2026.12.31".into(), build: mine + 2, notes: "Every window fits your phone now, and the bottom menu no longer covers them.".into(), page: "https://rush.example/get".into(), oldest: mine + 1, file: Some(p) }
}

pub(super) fn needed(r: &Release) -> bool {
    let mine = contact::build_number();
    r.oldest > mine && r.build >= r.oldest && r.file.is_some()
}

/// What a version's row or button says: title, line below, action, how far.
struct Say {
    title: String,
    sub: String,
    action: &'static str,
    far: Option<f32>,
}
fn say(r: &Release, p: &Package, s: &Step, here: u64) -> Say {
    let new = |sub: String| Say { title: "A new version is out".into(), sub, action: "Update", far: None };
    match s {
        Step::Idle if here >= p.bytes => Say { action: "Install", ..new("Downloaded and ready".into()) },
        Step::Idle if here >= p.part => new(format!("{} of {} is here already", mb(here), p.size())),
        Step::Idle if r.notes.is_empty() => new(p.size()),
        Step::Idle => new(format!("{} ({})", r.notes, p.size())),
        Step::Getting(b) if *b >= p.bytes => Say { title: "Checking the file".into(), sub: "Making sure it's the real one".into(), action: "", far: Some(1.0) },
        Step::Getting(b) => Say { title: "Getting the new version".into(), sub: format!("{} of {}", mb(*b).trim_end_matches(" MB"), p.size()), action: "Stop", far: Some(*b as f32 / p.bytes as f32) },
        Step::Ready => Say { title: "The new version is ready".into(), sub: "RushStudio closes while it installs. Your games stay.".into(), action: "Install", far: None },
        Step::Installing => Say { title: "Android is installing it".into(), sub: "If it asks, allow RushStudio, go back and tap Install or Update. The app closes; open it again after.".into(), action: "Ask again", far: None },
        Step::Stopped(w) => {
            let (title, sub) = w.words(p);
            Say { title: title.into(), sub, action: if *w == Why::Cancelled { "Install" } else { "Try again" }, far: None }
        }
    }
}

/// A thin bar that fills up.
fn bar(ui: &mut Ui, far: f32, w: f32) {
    let (r, _) = ui.allocate_exact_size(vec2(w, 6.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(r, t::radius(3), t::border());
    let on = Rect::from_min_size(r.min, vec2((r.width() * far.clamp(0.0, 1.0)).max(6.0), r.height()));
    p.rect_filled(on, t::radius(3), t::accent());
}

impl Editor {
    /// The tap on a version's button, whatever it says just now.
    fn rush_update_tap(&mut self, ctx: &egui::Context, r: &Release) {
        match step(r) {
            Step::Getting(b) if r.file.as_ref().is_some_and(|p| b < p.bytes) => stop(),
            Step::Getting(_) => {}
            Step::Ready | Step::Installing => self.rush_install(ctx, r),
            // Everything that is here is checked again before it goes on.
            Step::Idle | Step::Stopped(_) => start(ctx, r),
        }
    }

    /// Saves what is open and gives the package to Android.
    fn rush_install(&mut self, ctx: &egui::Context, r: &Release) {
        let Some(p) = &r.file else { return };
        if self.game.doc.dirty() {
            self.rush_save(true);
        }
        #[cfg(target_os = "android")]
        {
            // (A place that can't be saved by itself is kept as unsaved work.)
            let home = std::mem::replace(&mut self.start.visible, false);
            self.autosave_on_suspend();
            self.start.visible = home;
        }
        rustudio_core::rustudio_settings::flush();
        #[cfg(target_os = "android")]
        rustudio_core::android_ffi::install_reset();
        let run = job(|j| {
            j.run += 1;
            j.done = None;
            j.step = Step::Installing;
            j.run
        });
        let (ctx, file) = (ctx.clone(), file_of(p));
        std::thread::spawn(move || {
            #[cfg(target_os = "android")]
            rustudio_core::android_ffi::install_apk(&file);
            let _ = &file;
            if job(|j| j.run == run) {
                ctx.request_repaint();
            }
        });
    }

    /// Keeps the picture moving, and goes from the download to the install when
    /// the person is still looking at it.
    fn rush_update_tick(&mut self, ctx: &egui::Context, r: &Release) -> Step {
        let s = step(r);
        match s {
            Step::Getting(_) | Step::Installing => ctx.request_repaint_after(Duration::from_millis(250)),
            Step::Ready if job(|j| j.done.take()).is_some_and(|d| d.elapsed() < Duration::from_secs(3)) => {
                self.rush_install(ctx, r);
                return Step::Installing;
            }
            _ => {}
        }
        s
    }

    /// The rows about a newer version, for Home (`home`) and for Settings. None
    /// when this version has to be fetched another way; otherwise, whether it
    /// waits for the person, so that "Not now" makes sense.
    pub(crate) fn rush_update_rows(&mut self, ui: &mut Ui, r: &Release, home: bool) -> Option<bool> {
        let p = r.file.as_ref().filter(|_| can())?;
        let ctx = ui.ctx().clone();
        let s = self.rush_update_tick(&ctx, r);
        let y = say(r, p, &s, if s == Step::Idle { here(p) } else { 0 });
        let waits = matches!(s, Step::Idle | Step::Stopped(_));
        let last = home && !waits;
        let bad = matches!(s, Step::Stopped(w) if w != Why::Cancelled);
        let page = matches!(s, Step::Stopped(Why::Refused | Why::NotOurs | Why::Server)) && !r.page.is_empty();
        let trail = if y.action.is_empty() { Trail::None } else { Trail::Value(y.action) };
        let icon = if bad { ("alert-triangle", t::warning()) } else { ("download", t::accent()) };
        if kit::row(ui, Some(icon), &y.title, &y.sub, trail, y.far.is_some() || (last && !page)).clicked() {
            self.rush_update_tap(&ctx, r);
        }
        if let Some(far) = y.far {
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                ui.add_space(16.0);
                bar(ui, far, ui.available_width() - 16.0);
            });
            ui.add_space(14.0);
        }
        if page && kit::row(ui, Some(("world", t::accent())), "Get it in your browser", "", Trail::Chevron, last).clicked() {
            open_place(ui, &r.page);
        }
        Some(waits)
    }

    /// Home, while this version is too old to go on with.
    pub(crate) fn rush_required_ui(&mut self, ui: &mut Ui, r: &Release, room: Rect, pad: f32) {
        let Some(p) = r.file.clone() else { return };
        let ctx = ui.ctx().clone();
        let s = self.rush_update_tick(&ctx, r);
        let y = say(r, &p, &s, if s == Step::Idle { here(&p) } else { 0 });
        let w = (room.width() - pad * 2.0).min(420.0);
        let copies = self.rush.update_copies;
        egui::ScrollArea::vertical().id_salt("rush_required").auto_shrink([false, false]).scroll_source(egui::scroll_area::ScrollSource::ALL).show(ui, |ui| {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                ui.add_space((room.width() - w) * 0.5);
                ui.vertical(|ui| {
                    ui.set_width(w);
                    ui.set_max_width(w);
                    ui.add_space(((room.height() - 470.0) * 0.4).max(28.0));
                    let (l, _) = ui.allocate_exact_size(vec2(w, 164.0), Sense::hover());
                    crate::icons::paint_logo(ui.painter(), Rect::from_center_size(pos2(l.center().x, l.top() + 42.0), vec2(84.0, 84.0)));
                    kit::text(ui.painter(), pos2(l.center().x, l.top() + 116.0), Align2::CENTER_CENTER, "Time to update", t::TYPE_TITLE + 4.0, W::Bold, t::text());
                    kit::text(ui.painter(), pos2(l.center().x, l.top() + 144.0), Align2::CENTER_CENTER, &format!("Version {}, {}", r.name(), p.size()), t::TYPE_BODY, W::Regular, t::text_dim());
                    centred(ui, "The version you have is too old to go on. Updating takes a tap, and your games stay on this phone.", w, t::text());
                    if !r.notes.is_empty() {
                        ui.add_space(8.0);
                        centred(ui, &format!("New: {}", r.notes), w, t::text_dim());
                    }
                    ui.add_space(20.0);
                    let quiet = matches!(s, Step::Idle);
                    if !quiet {
                        let c = if matches!(s, Step::Stopped(x) if x != Why::Cancelled) { t::warning() } else { t::text() };
                        centred_as(ui, &y.title, w, W::Semibold, c);
                        centred(ui, &y.sub, w, t::text_dim());
                        ui.add_space(10.0);
                    }
                    if let Some(far) = y.far {
                        bar(ui, far, w);
                        ui.add_space(14.0);
                    }
                    if !y.action.is_empty() {
                        let going = matches!(s, Step::Getting(_) | Step::Installing);
                        let icon = if going { None } else { Some("download") };
                        if kit::button(ui, w, icon, y.action, if going { Kind::Quiet } else { Kind::Primary }).clicked() {
                            haptic(HapticKind::Click);
                            self.rush_update_tap(&ctx, r);
                        }
                    }
                    if let Step::Stopped(x) = s {
                        if x.theirs() {
                            ui.add_space(10.0);
                            if kit::button(ui, w, None, "Carry on for now", Kind::Quiet).clicked() {
                                haptic(HapticKind::Tick);
                                LET_IN.store(true, Relaxed);
                            }
                            if x != Why::Internet && !r.page.is_empty() {
                                ui.add_space(6.0);
                                ui.vertical_centered(|ui| {
                                    if kit::link(ui, "Get it in your browser").clicked() {
                                        open_place(ui, &r.page);
                                    }
                                });
                            }
                        }
                    }
                    self.rush.library.ensure();
                    let games = self.rush.library.items.clone();
                    if !games.is_empty() {
                        ui.add_space(22.0);
                        if copies {
                            kit::group(ui, "Save a copy of your games", "Pick a folder, like Downloads. Updating keeps your games anyway.", |ui| {
                                for (i, g) in games.iter().enumerate() {
                                    if kit::row(ui, Some(("file-export", t::accent())), &g.name, "", Trail::Value("Save"), i + 1 == games.len()).clicked() {
                                        self.rush_export(&g.file);
                                    }
                                }
                            });
                        } else {
                            ui.vertical_centered(|ui| {
                                if kit::link(ui, "Save a copy of my games first").clicked() {
                                    self.rush.update_copies = true;
                                }
                            });
                        }
                    }
                    if let Some(e) = self.start.open_error.clone() {
                        ui.add_space(8.0);
                        centred(ui, &e, w, t::danger());
                    }
                    ui.add_space(40.0);
                });
            });
        });
    }
}

fn centred(ui: &mut Ui, s: &str, w: f32, c: Color32) {
    centred_as(ui, s, w, W::Regular, c);
}
fn centred_as(ui: &mut Ui, s: &str, w: f32, weight: W, c: Color32) {
    let g = kit::galley_centred(ui.painter(), s, t::TYPE_BODY, weight, c, w, 8);
    let (r, resp) = ui.allocate_exact_size(vec2(w, g.size().y), Sense::hover());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Label, true, s));
    ui.painter().galley(pos2(r.center().x, r.top()), g, c);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;
    use std::sync::Arc;

    const SITE: &str = "https://rush.example/version";
    fn read(s: &str) -> Option<Package> {
        Package::read(&serde_json::from_str(s).unwrap(), SITE)
    }

    #[test]
    fn a_package_is_read_carefully() {
        let sha = "ab".repeat(32);
        let ok = format!(r#"{{"bytes":43000000,"sha256":"{sha}","part":4194304,"at":"https://rush.example/part/x/"}}"#);
        let p = read(&ok).unwrap();
        assert_eq!((p.parts(), p.part_size(0), p.part_size(10)), (11, 4194304, 43000000 - 10 * 4194304));
        for (a, b) in [
            ("https://rush.example/", "https://other.example/"),
            ("https://rush.example/", "http://rush.example/"),
            ("https://rush.example/", "https://rush.example@other.example/"),
            ("part/x/", "part/x"),
            ("part/x/", "part/x?a=/"),
            (&sha[..64], &sha[..62]),
            (&sha[..64], &"AB".repeat(32)[..64]),
            ("43000000", "0"),
            ("43000000", "-5"),
            ("43000000", "99999999999"),
            ("4194304", "0"),
            ("4194304", "10"),
        ] {
            assert_eq!(read(&ok.replacen(a, b, 1)), None, "{a} -> {b}");
        }
        assert_eq!(read("{}"), None);
        assert_eq!(read("null"), None);
    }

    #[test]
    fn a_required_version_needs_a_way_out() {
        let mine = contact::build_number();
        let p = Package { bytes: 5000, sha256: "ab".repeat(32), part: 1000, at: "https://rush.example/p/".into() };
        let r = Release { version: "9.9".into(), build: mine + 2, notes: String::new(), page: String::new(), oldest: mine + 1, file: Some(p) };
        assert!(needed(&r));
        assert!(!needed(&Release { oldest: mine, ..r.clone() }), "this build is still allowed");
        assert!(!needed(&Release { oldest: 0, ..r.clone() }));
        assert!(!needed(&Release { file: None, ..r.clone() }), "nothing to install");
        assert!(!needed(&Release { build: mine, ..r.clone() }), "nothing newer");
        assert!(!needed(&Release { oldest: mine + 9, ..r.clone() }), "the newest would be locked out too");
        // What the person can't mend lets them in; a no and a full phone don't.
        for (w, open) in [(Why::Internet, true), (Why::Server, true), (Why::Damaged, true), (Why::NotOurs, true), (Why::Refused, true), (Why::Cancelled, false), (Why::Full, false)] {
            assert_eq!(w.theirs(), open, "{w:?}");
        }
    }

    /// A small site: `/p/<n>` gives part n. `bad(count, n)` may answer instead.
    fn serve(data: Vec<u8>, part: usize, bad: impl Fn(usize, usize) -> Option<Vec<u8>> + Send + 'static) -> (String, Arc<Mutex<Vec<usize>>>) {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let at = format!("http://{}/p/", l.local_addr().unwrap());
        let asked = Arc::new(Mutex::new(Vec::new()));
        let log = asked.clone();
        std::thread::spawn(move || {
            for s in l.incoming() {
                let mut s = s.unwrap();
                let mut head = Vec::new();
                let mut b = [0u8; 1];
                while !head.ends_with(b"\r\n\r\n") && s.read(&mut b).unwrap_or(0) == 1 {
                    head.push(b[0]);
                }
                let head = String::from_utf8_lossy(&head).into_owned();
                let Some(n) = head.split_whitespace().nth(1).and_then(|p| p.rsplit('/').next()?.parse::<usize>().ok()) else { continue };
                let k = { let mut a = log.lock().unwrap(); a.push(n); a.len() };
                let answer = bad(k, n).unwrap_or_else(|| {
                    let body = data.chunks(part).nth(n).unwrap_or_default();
                    let mut a = format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len()).into_bytes();
                    a.extend_from_slice(body);
                    a
                });
                let _ = s.write_all(&answer);
            }
        });
        (at, asked)
    }
    fn file(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("rush-update-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        d.join("x.apk")
    }
    fn data() -> Vec<u8> {
        (0..10_500u32).map(|i| (i * 7 % 251) as u8).collect()
    }
    fn package(at: String, d: &[u8]) -> Package {
        Package { bytes: d.len() as u64, sha256: Sha256::digest(d).iter().map(|b| format!("{b:02x}")).collect(), part: 2000, at }
    }

    #[test]
    fn it_comes_in_whole_and_carries_on_after_a_cut() {
        // The third answer breaks off in the middle, the fifth is an error page.
        let (at, asked) = serve(data(), 2000, |k, _| match k {
            3 => Some(b"HTTP/1.1 200 OK\r\nContent-Length: 2000\r\nConnection: close\r\n\r\nshort".to_vec()),
            5 => Some(b"HTTP/1.1 503 No\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec()),
            _ => None,
        });
        let (p, to) = (package(at, &data()), file("cut"));
        let mut most = 0;
        fetch(&p, &to, None, &mut |b| { most = most.max(b); true }).unwrap();
        assert_eq!(fs::read(&to).unwrap(), data());
        assert_eq!(most, p.bytes);
        assert_eq!(*asked.lock().unwrap(), [0, 1, 2, 2, 3, 3, 4, 5]);
        // Already here: nothing is asked for, but it is checked.
        fetch(&p, &to, None, &mut |_| true).unwrap();
        assert_eq!(asked.lock().unwrap().len(), 8);
        // Closed after two and a half parts: the two are kept.
        fs::write(&to, &data()[..5000]).unwrap();
        fetch(&p, &to, None, &mut |_| true).unwrap();
        assert_eq!(asked.lock().unwrap()[8..], [2, 3, 4, 5]);
        assert_eq!(fs::read(&to).unwrap(), data());
    }

    #[test]
    fn a_changed_file_is_thrown_away() {
        let mut other = data();
        other[7000] ^= 1;
        let (at, _) = serve(other, 2000, |_, _| None);
        let (p, to) = (package(at, &data()), file("changed"));
        assert_eq!(fetch(&p, &to, None, &mut |_| true), Err(Why::Damaged));
        assert!(!to.exists());
        // More bytes than were announced never reach the end of the file.
        let (at, _) = serve(data(), 2000, |_, _| Some([b"HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n".to_vec(), vec![1; 9000]].concat()));
        assert_eq!(fetch(&package(at, &data()), &to, None, &mut |_| true), Err(Why::Server));
        assert_eq!(fs::metadata(&to).unwrap().len(), 0);
    }

    #[test]
    fn no_internet_no_space_and_a_stop_are_told_apart() {
        let to = file("told");
        let p = package("http://127.0.0.1:9/p/".into(), &data());
        assert_eq!(fetch(&p, &to, None, &mut |_| true), Err(Why::Internet));
        assert_eq!(fetch(&p, &to, Some(20_000), &mut |_| true), Err(Why::Full));
        let (at, asked) = serve(data(), 2000, |_, _| None);
        let p = package(at, &data());
        assert_eq!(fetch(&p, &to, Some(200_000), &mut |b| b < 4000), Err(Why::Cancelled));
        assert!(asked.lock().unwrap().len() <= 2);
        assert!(fs::metadata(&to).unwrap().len() <= 4000);
    }

    #[test]
    fn every_step_says_what_to_do() {
        let p = Package { bytes: 43_400_000, sha256: "ab".repeat(32), part: 4194304, at: "https://rush.example/p/".into() };
        let r = Release { version: "0.12".into(), build: 90, notes: "More enemies".into(), page: String::new(), oldest: 0, file: Some(p.clone()) };
        let y = say(&r, &p, &Step::Idle, 0);
        assert_eq!((y.title.as_str(), y.sub.as_str(), y.action), ("A new version is out", "More enemies (44 MB)", "Update"));
        assert_eq!(say(&r, &p, &Step::Idle, 9_000_000).sub, "9 MB of 44 MB is here already");
        assert_eq!(say(&r, &p, &Step::Idle, p.bytes).action, "Install");
        let y = say(&r, &p, &Step::Getting(21_700_000), 0);
        assert_eq!((y.sub.as_str(), y.action, y.far), ("22 of 44 MB", "Stop", Some(0.5)));
        for w in [Why::Internet, Why::Server, Why::Full, Why::Damaged, Why::NotOurs, Why::Cancelled, Why::Refused] {
            let y = say(&r, &p, &Step::Stopped(w), 0);
            assert!(!y.title.is_empty() && !y.sub.is_empty() && !y.action.is_empty());
        }
    }

    #[test]
    fn icons_exist() {
        for i in ["download", "world", "file-export", "alert-triangle"] {
            assert!(rustudio_engine::ti::has(i), "{i}");
        }
    }
}
