//! Sharing a game by link: "send it to a friend, they make their own version".
//!
//! The game is one file on RushStudio's own site under ten random letters. Who
//! has the link can open a copy; nobody can list the games or guess one. It is
//! there for 90 days, or until its owner takes it away: the key for that stays
//! on the phone that shared it. The link says nothing about who shared it.
//!
//! What a stranger's game may do here is decided when it is *opened*, on the
//! phone that opens it ([`make_safe`]), because the site can't be trusted to
//! know. Its scripts run only in Play, inside the engine, and there:
//!
//! * the internet is switched off for them (`HttpEnabled`),
//! * scripts that fetch code from elsewhere, hide code, send players to another
//!   game or sell something that isn't this person's are switched off, and the
//!   person is told which,
//! * numbers of someone else's Robux items are taken out.
//!
//! The same is done to the numbers before a game is sent.

use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::Mutex;
use std::time::Duration;

use egui::Ui;
use rbx_dom_weak::types::Variant;
use rbx_dom_weak::{ustr, WeakDom};
use rustudio_core::doc::Document;
use rustudio_core::{branding, rustudio_settings as rs};
use serde_json::{json, Value};

use super::kit::{self, Kind, Trail, W};
use super::{behaviors, contact, library, tokens as t};
use crate::android_bridge::{haptic, HapticKind};
use crate::app::Editor;

/// The biggest game that can be shared, as a file.
pub const MOST: usize = 4 * 1024 * 1024;
/// The biggest that is opened, unpacked: a small file can hide a huge one.
const MOST_UNPACKED: u64 = 96 * 1024 * 1024;
const MOST_THINGS: u32 = 150_000;
const DEEPEST: usize = 200;
const KEPT: &str = "rush_shared";
const DAYS: u64 = 90;

fn site() -> Option<String> {
    contact::address(branding::SHARE_URL, "RUSH_SHARE_URL")
}
/// Is there sharing at all?
pub fn any() -> bool {
    site().is_some()
}
fn link(code: &str) -> Option<String> {
    Some(format!("{}/g/{code}", site()?.strip_suffix("/share")?))
}

/// The ten letters in what someone pasted: a link, or the code itself.
pub fn code_in(s: &str) -> Option<String> {
    let s = s.trim();
    let last = s.split(['?', '#']).next()?.trim_end_matches('/').rsplit('/').next()?.trim();
    let ok = last.len() == 10 && last.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit());
    // Of our site only: another address with ten letters at its end is not a game.
    let ours = !s.contains("://") || s.starts_with("rushstudio://g/") || contact::host(s).is_some_and(|h| site().as_deref().and_then(contact::host) == Some(h));
    (ok && ours).then(|| last.to_string())
}

/// A game this phone shared.
#[derive(Debug, Clone, PartialEq)]
pub struct Mine {
    pub code: String,
    key: String,
    pub name: String,
    /// The project it came from.
    file: String,
    until: u64,
}

pub fn mine() -> Vec<Mine> {
    let now = contact::now();
    let v = rs::saved_value(KEPT).unwrap_or(Value::Null);
    v.as_array()
        .into_iter()
        .flatten()
        .filter_map(|m| {
            let s = |k: &str| m[k].as_str().map(str::to_owned);
            Some(Mine { code: s("code")?, key: s("key")?, name: s("name")?, file: s("file")?, until: m["until"].as_u64()? })
        })
        .filter(|m| m.until > now)
        .collect()
}
fn keep(list: &[Mine]) {
    rs::set(KEPT, Some(Value::Array(list.iter().map(|m| json!({"code": m.code, "key": m.key, "name": m.name, "file": m.file, "until": m.until})).collect())));
}

// ── Making a file safe ──────────────────────────────────────────────────────

/// What was done to a game that someone else made.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Report {
    pub scripts: usize,
    /// Scripts that were switched off, and why.
    pub off: Vec<(String, &'static str)>,
}

/// Looks at a file before it is read: is it a Roblox place, and how big is it
/// once unpacked?
fn worth_reading(b: &[u8]) -> Result<(), &'static str> {
    const ODD: &str = "That file isn't a game.";
    const BIG: &str = "That game is too big to open here.";
    let u32_at = |at: usize| b.get(at..at + 4).map(|x| u32::from_le_bytes([x[0], x[1], x[2], x[3]]));
    if b.len() > MOST {
        return Err(BIG);
    }
    if !b.starts_with(b"<roblox!\x89\xff\r\n\x1a\n") {
        return Err(ODD);
    }
    let (classes, things) = (u32_at(16).ok_or(ODD)?, u32_at(20).ok_or(ODD)?);
    if classes > 4_000 || things > MOST_THINGS {
        return Err(BIG);
    }
    let (mut at, mut all) = (32usize, 0u64);
    loop {
        let name = b.get(at..at + 4).ok_or(ODD)?;
        let (packed, open) = (u32_at(at + 4).ok_or(ODD)?, u32_at(at + 8).ok_or(ODD)?);
        all += u64::from(open);
        if all > MOST_UNPACKED {
            return Err(BIG);
        }
        let len = if packed == 0 { open } else { packed } as usize;
        at = at.checked_add(16).and_then(|a| a.checked_add(len)).filter(|a| *a <= b.len()).ok_or(ODD)?;
        if name == b"END\0" {
            return Ok(());
        }
    }
}

/// Luau without its comments and the insides of its strings, so that words in
/// them don't count. Good enough to look for calls in; not a parser.
fn bare(src: &str) -> String {
    let b = src.as_bytes();
    let mut out = String::with_capacity(src.len());
    let mut i = 0;
    // "[[" or "[==[" at `i`: where it ends.
    let long = |i: usize| -> Option<usize> {
        let mut j = i + 1;
        while b.get(j) == Some(&b'=') {
            j += 1;
        }
        (b.get(i) == Some(&b'[') && b.get(j) == Some(&b'[')).then(|| {
            let close = format!("]{}]", "=".repeat(j - i - 1));
            src.get(j + 1..).and_then(|r| r.find(&close)).map_or(b.len(), |k| j + 1 + k + close.len())
        })
    };
    while i < b.len() {
        if b[i..].starts_with(b"--") {
            i = match long(i + 2) {
                Some(e) => e,
                None => b[i..].iter().position(|c| *c == b'\n').map_or(b.len(), |k| i + k),
            };
            out.push(' ');
        } else if let Some(e) = long(i) {
            out.push_str("\"\"");
            i = e;
        } else if matches!(b[i], b'"' | b'\'') {
            let q = b[i];
            i += 1;
            while i < b.len() && b[i] != q && b[i] != b'\n' {
                i += if b[i] == b'\\' { 2 } else { 1 };
            }
            i += 1;
            out.push_str("\"\"");
        } else {
            let c = src[i..].chars().next().unwrap_or(' ');
            out.push(c);
            i += c.len_utf8();
        }
    }
    out
}

/// Why a script from a stranger is better left off, if it is.
fn odd(src: &str) -> Option<&'static str> {
    let code = bare(src);
    let tight: String = code.chars().filter(|c| !c.is_whitespace()).collect();
    // What follows each `word` that is a name of its own.
    let after = |word: &str| -> Vec<&str> {
        let part = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '_');
        code.match_indices(word)
            .filter(|(i, _)| !part(code[..*i].chars().next_back()) && !part(code[i + word.len()..].chars().next()))
            .map(|(i, _)| code[i + word.len()..].trim_start())
            .collect()
    };
    let far = |arg: &str| {
        let arg = arg.trim_start_matches(|c: char| c.is_whitespace() || c == '(');
        arg.starts_with(|c: char| c.is_ascii_digit()) || arg.starts_with("tonumber")
    };
    // A long number next to `require` handed on as a value (`pcall(require, 123456)`).
    let long_number = code.split(|c: char| !c.is_ascii_digit()).any(|d| d.len() >= 6);
    if after("require").iter().any(|r| if r.starts_with('(') { far(r) } else { long_number && !r.starts_with('"') }) {
        return Some("loads code from somewhere else");
    }
    if ["loadstring", "getfenv", "setfenv"].iter().any(|w| !after(w).is_empty()) {
        return Some("hides what it does");
    }
    if tight.contains(":TeleportAsync(") || tight.contains(":Teleport(") || tight.contains(":TeleportToPlaceInstance(") || tight.contains(":TeleportToPrivateServer(") {
        return Some("sends players to another game");
    }
    let sells = ["PromptPurchase(", "PromptGamePassPurchase(", "PromptProductPurchase(", "PromptBundlePurchase(", "PromptPremiumPurchase("];
    if sells.iter().any(|s| tight.contains(s)) {
        return Some("sells something for Robux");
    }
    if tight.contains(":PostAsync(") || tight.contains(":RequestAsync(") || src.contains("HttpService") && tight.contains(":GetAsync(\"\"") {
        return Some("talks to a website");
    }
    // A line no person wrote: packed or scrambled code.
    if src.lines().any(|l| l.len() > 4_000 && l.matches("\\").count() + l.matches("0x").count() > 200) {
        return Some("hides what it does");
    }
    None
}

/// The code RushStudio itself puts in a script like this one, so it is known.
fn ours(src: &str, attrs: Option<&Variant>) -> bool {
    let Some(Variant::Attributes(a)) = attrs else { return false };
    behaviors::kind_of(a).is_some_and(|b| b.source() == src)
}

/// Takes out what doesn't belong in someone else's hands: the numbers of
/// passes and products that earn Robux for one person.
fn without_numbers(dom: &mut WeakDom) {
    let all: Vec<_> = dom.descendants().map(|i| i.referent()).collect();
    for r in all {
        let Some(i) = dom.get_by_ref_mut(r) else { continue };
        if let Some(Variant::Attributes(a)) = i.properties.get_mut(&ustr("Attributes")) {
            for k in ["PassId", "ProductId"] {
                if a.get(k).is_some() {
                    a.insert(k.to_string(), Variant::String(String::new().into()));
                }
            }
        }
    }
}

/// See the top of this file.
pub fn make_safe(dom: &mut WeakDom) -> Report {
    without_numbers(dom);
    let mut report = Report::default();
    let all: Vec<_> = dom.descendants().map(|i| i.referent()).collect();
    for r in all {
        let Some(i) = dom.get_by_ref_mut(r) else { continue };
        match i.class.as_str() {
            "HttpService" => {
                i.properties.insert(ustr("HttpEnabled"), Variant::Bool(false));
            }
            "ServerScriptService" => {
                i.properties.insert(ustr("LoadStringEnabled"), Variant::Bool(false));
            }
            "Script" | "LocalScript" | "ModuleScript" => {
                report.scripts += 1;
                // A script can also be only an address of one on Roblox.
                for k in ["LinkedSource", "SourceAssetId"] {
                    i.properties.remove(&ustr(k));
                }
                let src = match i.properties.get(&ustr("Source")) {
                    Some(Variant::String(s)) => s.clone(),
                    _ => continue,
                };
                if ours(&src, i.properties.get(&ustr("Attributes"))) {
                    continue;
                }
                let Some(why) = odd(&src) else { continue };
                report.off.push((i.name.chars().filter(|c| !c.is_control()).take(40).collect(), why));
                if i.class == "ModuleScript" {
                    // These have no switch: they answer nothing instead.
                    i.properties.insert(ustr("Source"), Variant::String(format!("-- Switched off by RushStudio: this {why}.\n-- Read it first. To switch it on, delete the next line.\ndo return {{}} end\n{src}")));
                } else {
                    i.properties.insert(ustr("Disabled"), Variant::Bool(true));
                    i.properties.insert(ustr("Enabled"), Variant::Bool(false));
                    i.properties.insert(ustr("Source"), Variant::String(format!("-- Switched off by RushStudio: this {why}.\n-- Read it first. Its Enabled property switches it on.\n{src}")));
                }
            }
            _ => {}
        }
    }
    report
}

fn too_deep(dom: &WeakDom) -> bool {
    let mut todo = vec![(dom.root_ref(), 0usize)];
    while let Some((r, d)) = todo.pop() {
        if d > DEEPEST {
            return true;
        }
        if let Some(i) = dom.get_by_ref(r) {
            todo.extend(i.children().iter().map(|c| (*c, d + 1)));
        }
    }
    false
}

/// The bytes that came over the internet, as a project file that is safe to open.
fn open_bytes(b: &[u8], name: &str) -> Result<(Vec<u8>, Report), &'static str> {
    worth_reading(b)?;
    let mut doc = Document::from_place_bytes(b, name.to_string()).map_err(|_| "That file isn't a game.")?;
    if too_deep(&doc.dom) {
        return Err("That game is too big to open here.");
    }
    let report = make_safe(&mut doc.dom);
    Ok((doc.encode_all(false).map_err(|_| "That file isn't a game.")?, report))
}

/// A project, as the file that is sent.
fn pack(file: &Path, name: &str) -> Result<Vec<u8>, String> {
    let odd = || "This game couldn't be read.".to_string();
    let mut doc = Document::open(file).map_err(|_| odd())?;
    doc.title = name.to_string();
    without_numbers(&mut doc.dom);
    let b = doc.encode_all(false).map_err(|_| odd())?;
    if b.len() > MOST {
        return Err(format!("This game is {}. Up to {} can be shared by link. Use Export instead.", library::size_text(b.len() as u64), library::size_text(MOST as u64)));
    }
    Ok(b)
}

// ── Talking to the site ─────────────────────────────────────────────────────

fn agent(url: &str) -> ureq::Agent {
    rustudio_account::http::agent_with_config(
        ureq::Agent::config_builder()
            .http_status_as_error(false)
            .https_only(url.starts_with("https://"))
            .max_redirects(0)
            .timeout_connect(Some(Duration::from_secs(20)))
            .timeout_global(Some(Duration::from_secs(180)))
            .user_agent("RushStudio")
            .build(),
    )
}
const OFFLINE: &str = "No answer. Check your internet and try again.";

fn send(name: &str, bytes: &[u8]) -> Result<(String, String, u64), String> {
    let url = site().ok_or(OFFLINE)?;
    let q: String = name.bytes().map(|b| if b.is_ascii_alphanumeric() { (b as char).to_string() } else { format!("%{b:02X}") }).collect();
    let mut r = agent(&url).post(format!("{url}?name={q}")).header("Content-Type", "application/octet-stream").send(bytes).map_err(|_| OFFLINE)?;
    match r.status().as_u16() {
        200 => {}
        429 => return Err("That's a lot of links in a short time. Try again in ten minutes.".into()),
        503 | 507 => return Err("Sharing is full for today. Try again tomorrow, or use Export.".into()),
        413 => return Err("This game is too big to share by link. Use Export instead.".into()),
        _ => return Err("Sharing doesn't answer just now. Try again later.".into()),
    }
    let mut s = String::new();
    r.body_mut().as_reader().take(4096).read_to_string(&mut s).map_err(|_| OFFLINE)?;
    let v: Value = serde_json::from_str(&s).map_err(|_| OFFLINE)?;
    let code = v["code"].as_str().and_then(code_in).ok_or(OFFLINE)?;
    let key = v["key"].as_str().filter(|k| k.len() <= 64).ok_or(OFFLINE)?;
    Ok((code, key.into(), v["until"].as_u64().unwrap_or(contact::now() + DAYS * 86400)))
}

/// What the site says about a shared game.
#[derive(Debug, Clone, PartialEq)]
pub struct About {
    pub code: String,
    pub name: String,
    pub bytes: u64,
    pub at: u64,
}

fn ask(code: &str) -> Result<About, String> {
    let url = site().ok_or(OFFLINE)?;
    let mut r = agent(&url).get(format!("{url}/{code}")).call().map_err(|_| OFFLINE)?;
    match r.status().as_u16() {
        200 => {}
        404 | 410 => return Err("This game isn't shared any more. Links stop working after 90 days, or when their owner takes them back.".into()),
        _ => return Err("Sharing doesn't answer just now. Try again later.".into()),
    }
    let mut s = String::new();
    r.body_mut().as_reader().take(4096).read_to_string(&mut s).map_err(|_| OFFLINE)?;
    let v: Value = serde_json::from_str(&s).map_err(|_| OFFLINE)?;
    let name: String = v["name"].as_str().unwrap_or("").chars().filter(|c| !c.is_control()).take(48).collect();
    Ok(About { code: code.into(), name: library::clean_name(&name).unwrap_or_else(|_| "Shared game".into()), bytes: v["bytes"].as_u64().unwrap_or(0), at: v["at"].as_u64().unwrap_or(0) })
}

fn fetch(code: &str) -> Result<Vec<u8>, String> {
    let url = site().ok_or(OFFLINE)?;
    let mut r = agent(&url).get(format!("{url}/{code}/file")).call().map_err(|_| OFFLINE)?;
    if !r.status().is_success() {
        return Err("This game isn't shared any more.".into());
    }
    let mut b = Vec::new();
    r.body_mut().as_reader().take(MOST as u64 + 1).read_to_end(&mut b).map_err(|_| OFFLINE)?;
    Ok(b)
}

fn tell(code: &str, what: &str, body: Value) -> bool {
    let Some(url) = site() else { return false };
    agent(&url).post(format!("{url}/{code}/{what}")).header("Content-Type", "application/json").send(body.to_string().as_bytes()).is_ok_and(|r| r.status().is_success() || r.status().as_u16() == 404)
}

// ── The sheet ───────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq)]
pub enum Page {
    /// Share this project.
    Share { file: PathBuf, name: String },
    Sending,
    Shared(Mine),
    /// Type or paste a link.
    Type(String, Option<String>),
    Looking,
    Found(About, bool),
    Getting,
    /// The file is in Projects, and what was switched off in it.
    Here(PathBuf, Report),
    Sorry(String),
}

#[derive(Default)]
pub struct ShareState {
    page: Option<Page>,
    pub open: bool,
}

/// What a thread found out, for the page it was started from.
static DONE: Mutex<Option<(u64, Page)>> = Mutex::new(None);
static RUN: AtomicU64 = AtomicU64::new(0);

impl ShareState {
    pub fn show(&mut self, p: Page) {
        self.page = Some(p);
        self.open = true;
    }
    fn work(&mut self, ctx: &egui::Context, now: Page, job: impl FnOnce() -> Page + Send + 'static) {
        let run = RUN.fetch_add(1, Relaxed) + 1;
        self.show(now);
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let p = job();
            if let Ok(mut d) = DONE.lock() {
                *d = Some((run, p));
            }
            ctx.request_repaint();
        });
    }
}

impl Editor {
    /// "Share" on a project, or in the open game.
    pub fn rush_share(&mut self, file: &Path) {
        let name = file.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        let key = file.to_string_lossy();
        self.rush.share.show(match mine().into_iter().find(|m| m.file == key) {
            Some(m) => Page::Shared(m),
            None => Page::Share { file: file.to_path_buf(), name },
        });
    }

    /// A link was tapped somewhere on the phone, or pasted here.
    pub fn rush_open_shared(&mut self, ctx: &egui::Context, code: &str) {
        let Some(code) = code_in(code) else { return };
        self.rush.share.work(ctx, Page::Looking, move || ask(&code).map_or_else(Page::Sorry, |a| Page::Found(a, false)));
    }

    pub(super) fn rush_share_ui(&mut self, ctx: &egui::Context) {
        if let Ok(mut d) = DONE.lock() {
            if let Some((run, p)) = d.take() {
                // (An answer to a question that was put away says nothing.)
                if run == RUN.load(Relaxed) && self.rush.share.open {
                    if let Page::Here(file, r) = &p {
                        haptic(HapticKind::Double);
                        self.rush.library.refresh();
                        if r.off.is_empty() {
                            self.rush.share.open = false;
                            self.rush_open_project(&file.clone());
                        }
                    }
                    self.rush.share.page = Some(p);
                }
            }
        }
        let Some(page) = self.rush.share.page.clone() else { return };
        let title = match &page {
            Page::Share { .. } | Page::Sending => "Share this game",
            Page::Shared(_) => "Your link",
            Page::Here(..) => "Before you start",
            _ => "Open a shared game",
        };
        let mut open = self.rush.share.open;
        let was = open;
        let shown = kit::sheet(ctx, kit::Sheet { id: "share", title, tall: 0.7 }, &mut open, |ui, open| {
            egui::ScrollArea::vertical().id_salt("rush_share_body").auto_shrink([false, false]).scroll_source(egui::scroll_area::ScrollSource::ALL).show(ui, |ui| {
                ui.style_mut().spacing.scroll = egui::style::ScrollStyle::floating();
                ui.add_space(4.0);
                self.rush_share_page(ui, &page, open);
                ui.add_space(crate::android_bridge::safe_insets_for(ui.ctx())[3] + 24.0);
            });
        });
        // (A page may have opened another one meanwhile.)
        self.rush.share.open = open && self.rush.share.open;
        if was && !open {
            RUN.fetch_add(1, Relaxed);
        }
        if shown.is_none() && !self.rush.share.open {
            self.rush.share.page = None;
        }
    }

    fn rush_share_page(&mut self, ui: &mut Ui, page: &Page, open: &mut bool) {
        let ctx = ui.ctx().clone();
        let w = ui.available_width();
        let blue = t::accent();
        let say = |ui: &mut Ui, s: &str| kit::label(ui, s, t::TYPE_BODY, W::Regular, t::text_dim());
        match page {
            Page::Share { file, name } => {
                say(ui, "You get a link to send to a friend. They open it in RushStudio and make their own version. Your game stays as it is.");
                ui.add_space(16.0);
                kit::group(ui, "", "", |ui| {
                    kit::row(ui, Some(("link", blue)), "Only people with the link", "Nobody can find it in a list, and it doesn't say who made it.", Trail::None, false);
                    kit::row(ui, Some(("code", blue)), "They get everything in it", "Also the scripts, so leave out what should stay secret.", Trail::None, false);
                    kit::row(ui, Some(("clock", blue)), "It works for 90 days", "You can take it back any time.", Trail::None, true);
                });
                if kit::button(ui, w, Some("share-3"), "Make a link", Kind::Primary).clicked() {
                    haptic(HapticKind::Click);
                    let (file, name) = (file.clone(), name.clone());
                    self.rush.share.work(&ctx, Page::Sending, move || {
                        let made = pack(&file, &name).and_then(|b| send(&name, &b));
                        match made {
                            Ok((code, key, until)) => {
                                let m = Mine { code, key, name, file: file.to_string_lossy().into_owned(), until };
                                let mut all = mine();
                                all.push(m.clone());
                                keep(&all);
                                Page::Shared(m)
                            }
                            Err(e) => Page::Sorry(e),
                        }
                    });
                }
            }
            Page::Sending | Page::Looking | Page::Getting => {
                ui.add_space(18.0);
                ui.vertical_centered(|ui| {
                    ui.add(egui::Spinner::new().size(30.0).color(blue));
                    ui.add_space(14.0);
                    say(ui, match page {
                        Page::Sending => "Putting your game online...",
                        Page::Looking => "Looking for the game...",
                        _ => "Getting the game...",
                    });
                });
                ui.add_space(18.0);
            }
            Page::Shared(m) => {
                let url = link(&m.code).unwrap_or_default();
                say(ui, &format!("Send this to a friend. It opens a copy of {}.", m.name));
                ui.add_space(14.0);
                kit::card(ui, |ui| {
                    // (it breaks where it must on a phone with very large text)
                    egui::Frame::new().inner_margin(egui::Margin::symmetric(14, 12)).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        kit::label(ui, url.trim_start_matches("https://"), t::TYPE_BODY, W::Semibold, t::text());
                    });
                });
                ui.add_space(14.0);
                #[cfg(target_os = "android")]
                {
                    if kit::button(ui, w, Some("share-3"), "Send it", Kind::Primary).clicked() {
                        haptic(HapticKind::Click);
                        rustudio_core::android_ffi::share_text("Share your game", &format!("Try my game \"{}\" in RushStudio and make your own version: {url}", m.name));
                    }
                    ui.add_space(10.0);
                }
                if kit::button(ui, w, Some("copy"), "Copy the link", if cfg!(target_os = "android") { Kind::Quiet } else { Kind::Primary }).clicked() {
                    haptic(HapticKind::Tick);
                    ctx.copy_text(url.clone());
                    self.rush_said("Link copied");
                }
                ui.add_space(20.0);
                let days = m.until.saturating_sub(contact::now()).div_ceil(86400);
                kit::group(ui, "", &format!("It works for {days} more days. Changes you make now aren't in it: take it back and make a new link."), |ui| {
                    if kit::row(ui, Some(("trash", t::danger())), "Take it back", "The link stops working. Copies people made stay theirs.", Trail::None, true).clicked() {
                        haptic(HapticKind::Heavy);
                        let m = m.clone();
                        self.rush.share.work(&ctx, Page::Sending, move || {
                            if tell(&m.code, "stop", json!({"key": m.key})) {
                                let left: Vec<_> = mine().into_iter().filter(|x| x.code != m.code).collect();
                                keep(&left);
                                Page::Share { file: m.file.clone().into(), name: m.name }
                            } else {
                                Page::Sorry(OFFLINE.into())
                            }
                        });
                    }
                });
            }
            Page::Type(text, err) => {
                say(ui, "Paste the link a friend sent you.");
                ui.add_space(14.0);
                let mut s = text.clone();
                let r = kit::text_field(ui, "rush_share_link", "Link", &mut s);
                let mut wrong = err.clone();
                if let Some(e) = &wrong {
                    ui.add_space(8.0);
                    kit::label(ui, e, t::TYPE_LABEL, W::Medium, t::danger());
                }
                ui.add_space(16.0);
                let go = kit::button(ui, w, None, "Look", Kind::Primary).clicked() || r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                if r.changed() {
                    wrong = None;
                }
                if go {
                    match code_in(&s) {
                        Some(c) => return self.rush_open_shared(&ctx, &c),
                        None => wrong = Some("That isn't a link to a shared game.".into()),
                    }
                }
                self.rush.share.page = Some(Page::Type(s, wrong));
            }
            Page::Found(a, reported) => {
                kit::label(ui, &a.name, t::TYPE_HEADING, W::Semibold, t::text());
                ui.add_space(4.0);
                let when = library::when(std::time::UNIX_EPOCH + Duration::from_secs(a.at), std::time::SystemTime::now());
                say(ui, &format!("Shared {}, {}", when.to_lowercase(), library::size_text(a.bytes)));
                ui.add_space(16.0);
                kit::group(ui, "", "", |ui| {
                    kit::row(ui, Some(("copy", blue)), "You get your own copy", "Change anything. Theirs stays as it is.", Trail::None, false);
                    kit::row(ui, Some(("shield", blue)), "Someone else made it", "Scripts run only when you press Play, and can't reach the internet. Ones that look unsafe start switched off.", Trail::None, true);
                });
                if kit::button(ui, w, Some("download"), "Open a copy", Kind::Primary).clicked() {
                    haptic(HapticKind::Click);
                    if self.refuse_during_play("open a game") {
                        *open = false;
                        return;
                    }
                    let a = a.clone();
                    self.rush.share.work(&ctx, Page::Getting, move || get(&a, &library::root()).map_or_else(Page::Sorry, |(f, r)| Page::Here(f, r)));
                }
                ui.add_space(20.0);
                kit::group(ui, "", "", |ui| {
                    if *reported {
                        kit::row(ui, Some(("check", t::success())), "Thanks, we'll look at it", "", Trail::None, true);
                    } else if kit::row(ui, Some(("flag-3", t::danger())), "Report this game", "Something in it is wrong for others", Trail::None, true).clicked() {
                        haptic(HapticKind::Tick);
                        let code = a.code.clone();
                        std::thread::spawn(move || tell(&code, "report", json!({})));
                        self.rush.share.page = Some(Page::Found(a.clone(), true));
                    }
                });
            }
            Page::Here(file, r) => {
                let n = r.off.len();
                say(ui, &format!("{} in this game start switched off, because they do things a stranger's game shouldn't. Everything else works.", if n == 1 { "1 script".into() } else { format!("{n} scripts") }));
                ui.add_space(16.0);
                kit::group(ui, "", "You can read them, and switch them on, in Pro mode.", |ui| {
                    let some = r.off.iter().take(8).collect::<Vec<_>>();
                    for (i, (name, why)) in some.iter().enumerate() {
                        kit::row(ui, Some(("shield", t::warning())), name, &format!("It {why}"), Trail::None, i + 1 == some.len());
                    }
                });
                if kit::button(ui, w, None, "Open the game", Kind::Primary).clicked() {
                    haptic(HapticKind::Click);
                    *open = false;
                    self.rush_open_project(file);
                }
            }
            Page::Sorry(why) => {
                say(ui, why);
                ui.add_space(18.0);
                if kit::button(ui, w, None, "OK", Kind::Primary).clicked() {
                    *open = false;
                }
            }
        }
    }

    /// A short word, wherever they are.
    fn rush_said(&mut self, s: &str) {
        if self.start.visible {
            self.rush_note(s);
        } else {
            self.show_mobile_toast("check", s, crate::mobile_ui::ActionToastTone::Neutral);
        }
    }
}

/// Fetches a game, makes it safe, and puts it in the projects.
fn get(a: &About, root: &Path) -> Result<(PathBuf, Report), String> {
    let (bytes, report) = open_bytes(&fetch(&a.code)?, &a.name)?;
    let put = || -> std::io::Result<PathBuf> {
        std::fs::create_dir_all(root)?;
        let to = library::file_for(root, &library::free_name(root, &a.name));
        let part = to.with_extension("part");
        std::fs::write(&part, &bytes)?;
        std::fs::rename(&part, &to)?;
        Ok(to)
    };
    Ok((put().map_err(|_| "There isn't enough space on this phone.".to_string())?, report))
}

/// For the screens in `show`.
pub(crate) fn sample(what: &str) -> Option<Page> {
    let m = Mine { code: "abcdefgh23".into(), key: String::new(), name: "Builder's Extremely Long Tower Defense Simulator".into(), file: String::new(), until: contact::now() + 80 * 86400 };
    let a = About { code: m.code.clone(), name: m.name.clone(), bytes: 1_234_567, at: contact::now() - 86400 };
    Some(match what {
        "share" => Page::Share { file: "/tmp/x.rbxl".into(), name: m.name },
        "share-sending" => Page::Sending,
        "share-link" => Page::Shared(m),
        "share-type" => Page::Type("https://example.com/something".into(), Some("That isn't a link to a shared game.".into())),
        "share-found" => Page::Found(a, false),
        "share-off" => Page::Here("/tmp/x.rbxl".into(), Report { scripts: 9, off: vec![("AVeryLongNameForAScriptInAGame".into(), "loads code from somewhere else"), ("Main".into(), "sells something for Robux")] }),
        "share-sorry" => Page::Sorry("Sharing doesn't answer just now. Try again later.".into()),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use rbx_dom_weak::InstanceBuilder;

    #[test]
    fn a_code_is_found_in_what_people_paste() {
        let c = Some("abcdefgh23".to_string());
        for s in ["abcdefgh23", " abcdefgh23 ", "rushstudio://g/abcdefgh23", "https://rushstudio-app.pages.dev/g/abcdefgh23", "https://rushstudio-app.pages.dev/g/abcdefgh23/?x=1#y"] {
            assert_eq!(code_in(s), c, "{s}");
        }
        for s in ["", "abc", "ABCDEFGH23", "https://evil.example/g/abcdefgh23", "http://rushstudio-app.pages.dev/g/abcdefgh23", "https://rushstudio-app.pages.dev/g/", "../../etc/pas"] {
            assert_eq!(code_in(s), None, "{s}");
        }
    }

    #[test]
    fn unsafe_scripts_are_seen_and_ordinary_ones_are_not() {
        for bad in [
            "require(123456789)",
            "local m = require( 0x1F )",
            "local x = loadstring(\"return 1\")()",
            "getfenv().print = nil",
            "return require(1234567)",
            "return\n  loadstring (x)",
            "local get = require\nget(987654321)",
            "pcall(require, 987654321)",
            "local run = getfenv()[\"load\" .. \"string\"]",
            "game:GetService(\"TeleportService\"):Teleport(1234, player)",
            "game:GetService('HttpService'):PostAsync(url, body)",
            "MarketplaceService:PromptGamePassPurchase(player, 5)",
        ] {
            assert!(odd(bad).is_some(), "{bad}");
        }
        for good in [
            "local m = require(script.Parent.Module)",
            "-- never use loadstring(x) or require(123)",
            "print(\"require(123) and loadstring(1)\") --[[ getfenv() ]]",
            "local text = [==[ loadstring(\"x\") ]==]",
            "store:GetAsync(\"\" .. player.UserId)",
            "local myloadstring_count = 1",
            "local ok, m = pcall(require, script.Parent.Module)",
        ] {
            assert_eq!(odd(good), None, "{good}");
        }
    }

    #[test]
    fn our_own_games_pass_untouched() {
        for t in super::super::RushTemplate::ALL {
            let doc = t.build();
            let (bytes, r) = open_bytes(&doc.encode_all(false).unwrap(), "x").unwrap();
            assert_eq!(r.off, vec![], "{t:?}");
            assert!(bytes.len() < MOST, "{t:?} is {}", bytes.len());
        }
        // Every ready-made script too, also the ones that sell.
        for b in behaviors::all() {
            let mut dom = WeakDom::new(InstanceBuilder::new("DataModel").with_child(b.script(&b.defaults())));
            assert_eq!(make_safe(&mut dom).off, vec![], "{}", b.id);
        }
    }

    /// Against a copy of the service on this computer:
    /// `RUSH_SHARE_URL=http://127.0.0.1:8791/share GAME=x.rbxl cargo test -- --ignored there_and_back`
    #[test]
    #[ignore]
    fn a_game_goes_there_and_back() {
        let file = PathBuf::from(std::env::var("GAME").unwrap());
        let sent = pack(&file, "My game & co").unwrap();
        let (code, key, until) = send("My game & co", &sent).unwrap();
        assert!(until > contact::now() + 89 * 86400);
        let a = ask(&code).unwrap();
        assert_eq!((a.name.as_str(), a.bytes), ("My game & co", sent.len() as u64));
        let back = fetch(&code).unwrap();
        assert_eq!(back, sent);
        let (b, report) = open_bytes(&back, "x").unwrap();
        println!("{} of {} bytes, {} scripts, {} off", b.len(), sent.len(), report.scripts, report.off.len());
        assert!(report.off.is_empty());
        assert!(tell(&code, "report", json!({})));
        assert!(tell(&code, "stop", json!({ "key": key })));
        assert!(ask(&code).unwrap_err().contains("isn't shared any more"));
        assert!(fetch(&code).is_err());
    }

    #[test]
    fn a_strangers_game_is_made_safe() {
        let script = |class: &str, name: &str, src: &str| InstanceBuilder::new(class).with_name(name).with_property("Source", src);
        let pass = behaviors::by_id("game_pass").unwrap();
        let mut v = pass.defaults();
        v.insert("PassId", behaviors::Value::Text("987654321".into()));
        // Someone may put their own code under our name.
        let mut fake = pass.script(&v);
        fake = fake.with_property("Source", "MarketplaceService:PromptPurchase(player, 5)").with_name("Fake");
        let mut dom = WeakDom::new(
            InstanceBuilder::new("DataModel")
                .with_child(InstanceBuilder::new("HttpService").with_property("HttpEnabled", true))
                .with_child(InstanceBuilder::new("ServerScriptService").with_property("LoadStringEnabled", true).with_child(script("Script", "Bad", "require(1234567)")).with_child(script("ModuleScript", "Mod", "return loadstring(x)")).with_child(script("Script", "Good", "print(1)")))
                .with_child(pass.script(&v))
                .with_child(fake),
        );
        let r = make_safe(&mut dom);
        assert_eq!(r.off.iter().map(|o| o.0.as_str()).collect::<std::collections::BTreeSet<_>>(), ["Bad", "Fake", "Mod"].into());
        let get = |name: &str, k: &str| dom.descendants().find(|i| i.name == name).and_then(|i| i.properties.get(&ustr(k)).cloned());
        assert_eq!(get("HttpService", "HttpEnabled"), Some(Variant::Bool(false)));
        assert_eq!(get("ServerScriptService", "LoadStringEnabled"), Some(Variant::Bool(false)));
        assert_eq!(get("Bad", "Disabled"), Some(Variant::Bool(true)));
        assert_eq!(get("Good", "Disabled"), None);
        assert!(matches!(get("Mod", "Source"), Some(Variant::String(s)) if s.contains("do return {} end")));
        for i in dom.descendants() {
            if let Some(Variant::Attributes(a)) = i.properties.get(&ustr("Attributes")) {
                assert_eq!(a.get("PassId").and_then(behaviors::attr_string).unwrap_or_default(), "", "{}", i.name);
            }
        }
    }

    #[test]
    fn odd_files_are_refused_before_they_are_read() {
        assert!(worth_reading(b"").is_err() && worth_reading(b"<html>").is_err() && worth_reading(&vec![0; MOST + 1]).is_err());
        let good = super::super::RushTemplate::Obby.build().encode_all(false).unwrap();
        assert_eq!(worth_reading(&good), Ok(()));
        // Cut short, a part that says it is huge, and too many things.
        assert!(worth_reading(&good[..good.len() - 40]).is_err());
        let mut b = good.clone();
        b[40..44].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(worth_reading(&b).is_err());
        let mut b = good;
        b[20..24].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(worth_reading(&b).is_err());
    }
}
