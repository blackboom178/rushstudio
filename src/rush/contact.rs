//! Two of the three things RushStudio says to its makers' server: "is there a
//! newer version?", and "here is a problem" (the third is in `count`). Both need an address
//! ([`branding::NEW_VERSION_URL`], [`branding::PROBLEM_URL`]); while one is
//! empty its button does not exist anywhere in the app and nothing is sent.
//!
//! * A newer version is *announced*, once a day. What a tap on it does is in
//!   [`super::update`]; nothing is downloaded before one.
//! * A problem report is the text on the screen and nothing else: what the
//!   person wrote, and four facts about the phone they can leave out. No
//!   account, no project, no log, nothing in the background.

use std::io::Read;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use rustudio_core::branding;
use rustudio_core::rustudio_settings as rs;
use serde_json::{json, Value};

use super::update::{self, Package};

/// How long an answer about versions is good for.
const DAY: u64 = 24 * 3600;
/// How long to wait after a look that got no answer (no internet, usually).
const AGAIN: u64 = 10 * 60;
const ASKED: &str = "rush_version_asked";
const ANSWER: &str = "rush_version_answer";
const SKIPPED: &str = "rush_version_skipped";
const AUTO: &str = "rush_version_auto";
/// The longest report that is sent, in characters.
pub const LONGEST: usize = 1800;

/// This build's number, the same one Android compares.
pub fn build_number() -> u64 {
    include_str!("../../tools/android/.build-number").trim().parse().unwrap_or(0)
}

/// Another site in place of RushStudio's, such as `http://10.0.2.2:8080`: only
/// in an Android build made to try the updates (see `build-apk.sh`).
pub(super) const TEST_SITE: Option<&str> = option_env!("RUSH_TEST_SITE");

/// An address set in `branding`, or on a computer by a tester.
pub(super) fn address(set: Option<&str>, var: &str) -> Option<String> {
    let test = if cfg!(target_os = "android") { TEST_SITE.and_then(|t| Some(format!("{t}{}", &set?[set?.rfind('/')?..]))) } else { std::env::var(var).ok() };
    test.or(set.map(str::to_owned)).filter(|u| host(u).is_some())
}
pub fn version_url() -> Option<String> {
    address(branding::NEW_VERSION_URL, "RUSH_NEW_VERSION_URL")
}
pub fn problem_url() -> Option<String> {
    address(branding::PROBLEM_URL, "RUSH_PROBLEM_URL")
}
/// Is there anything to show at all?
pub fn any() -> bool {
    version_url().is_some() || problem_url().is_some() || super::count::url().is_some()
}

/// The host of a web address this app will talk to: https, or this same
/// computer when a tester runs a server on it.
pub(super) fn host(url: &str) -> Option<&str> {
    let (rest, local) = match url.strip_prefix("https://") {
        Some(r) => (r, false),
        None => (url.strip_prefix("http://")?, true),
    };
    let h = rest.split(['/', '?', '#']).next()?;
    let here = match TEST_SITE {
        Some(t) => t.strip_prefix("http://") == Some(h),
        None => !cfg!(target_os = "android") && h.starts_with("127.0.0.1:"),
    };
    if h.is_empty() || h.contains(['@', '\\', ' ']) || (local && !here) {
        return None;
    }
    Some(h)
}

pub(super) fn agent(url: &str) -> ureq::Agent {
    rustudio_account::http::agent_with_config(
        ureq::Agent::config_builder()
            .http_status_as_error(false)
            .https_only(url.starts_with("https://"))
            .max_redirects(3)
            .timeout_global(Some(Duration::from_secs(20)))
            .user_agent("RushStudio")
            .build(),
    )
}

// ── A newer version ─────────────────────────────────────────────────────────

/// What the server says is newest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Release {
    pub version: String,
    pub build: u64,
    pub notes: String,
    /// Where to get it. Empty while there is no download yet.
    pub page: String,
    /// Builds before this one have to be updated. 0: all may go on.
    pub oldest: u64,
    /// What the app can fetch and install by itself.
    pub file: Option<Package>,
}

impl Release {
    /// "0.12", or "0.11.2 (build 22)" when only the build moved on.
    pub fn name(&self) -> String {
        if self.version == env!("CARGO_PKG_VERSION") {
            format!("{} (build {})", self.version, self.build)
        } else {
            self.version.clone()
        }
    }
}

/// Reads `{"version": "0.12", "build": 30, "page": "https://…", "notes": "…"}`.
/// The page has to be on the same site as the answer. Without one there is
/// news but no button.
fn release(body: &str, from: &str) -> Option<Release> {
    let v: Value = serde_json::from_str(body).ok()?;
    let words = |k: &str, most: usize| -> String { v[k].as_str().unwrap_or("").chars().filter(|c| !c.is_control()).take(most).collect::<String>().trim().to_string() };
    let page = v["page"].as_str().unwrap_or("");
    if page.is_empty() {
        if !v["page"].is_null() {
            return None;
        }
    } else if page.len() > 400 || page.chars().any(|c| c.is_control() || c.is_whitespace()) || host(page)? != host(from)? {
        return None;
    }
    let version = words("version", 24);
    (!version.is_empty()).then(|| Release { version, build: v["build"].as_u64().unwrap_or(0), notes: words("notes", 160), page: page.to_string(), oldest: v["oldest"].as_u64().unwrap_or(0), file: Package::read(&v["file"], from) })
}

#[derive(Debug, Clone, Default, PartialEq)]
pub enum Look {
    #[default]
    Idle,
    Asking,
    Known(Release),
    Failed,
}

static LOOK: Mutex<Look> = Mutex::new(Look::Idle);
/// A look is on its way.
static ASKING: AtomicBool = AtomicBool::new(false);
/// Nothing to do by itself before this second (Home asks on every frame).
static NOT_BEFORE: AtomicU64 = AtomicU64::new(0);
/// The site itself answered since the app was started.
static ANSWERED: AtomicBool = AtomicBool::new(false);

pub(super) fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}
fn saved_u64(k: &str) -> u64 {
    rs::saved_value(k).and_then(|v| v.as_u64()).unwrap_or(0)
}
/// Do they want to hear about versions they don't have to take?
pub fn auto() -> bool {
    rs::saved_value(AUTO).and_then(|v| v.as_bool()).unwrap_or(true)
}
pub fn set_auto(on: bool) {
    rs::set(AUTO, Some(Value::Bool(on)));
}

pub fn look() -> Look {
    LOOK.lock().map(|l| l.clone()).unwrap_or_default()
}

/// What to do without being asked, `t` seconds into history.
#[derive(Debug, PartialEq)]
enum Now {
    /// The last answer is less than a day old: use it, and look again then.
    Use(Release, u64),
    Ask,
}
fn by_itself(t: u64, asked: u64, answer: Option<Release>) -> Now {
    match answer {
        // (A clock that was set back must not stop the looking for ever.)
        // A version that is said to be too old is worth asking about again.
        Some(r) if t.abs_diff(asked) < DAY && !update::needed(&r) => Now::Use(r, asked.min(t) + DAY),
        _ => Now::Ask,
    }
}

/// The last answer turned out to be out of date: ask again right away.
pub fn look_again() {
    rs::set(ASKED, None);
    NOT_BEFORE.store(0, Relaxed);
}

/// Asks once a day (or now, when `asked`) and wakes the screen when it knows.
/// A look without an answer doesn't use up the day.
pub fn check(ctx: &egui::Context, asked: bool) {
    if cfg!(test) {
        return; // tests never call home
    }
    let t = now();
    if !asked && t < NOT_BEFORE.load(Relaxed) {
        return;
    }
    let Some(url) = version_url() else { return };
    if ASKING.load(Relaxed) {
        return;
    }
    if !asked {
        NOT_BEFORE.store(t + AGAIN, Relaxed);
        let answer = rs::saved_value(ANSWER).and_then(|v| release(v.as_str()?, &url));
        if let Now::Use(r, until) = by_itself(t, saved_u64(ASKED), answer) {
            NOT_BEFORE.store(until, Relaxed);
            update::tidy_after(Some(&r));
            if let Ok(mut l) = LOOK.lock() {
                *l = Look::Known(r);
            }
            return;
        }
    }
    // News already on the screen stays there while we look again.
    if let Ok(mut l) = LOOK.lock() {
        if asked || !matches!(*l, Look::Known(_)) {
            *l = Look::Asking;
        }
    }
    ASKING.store(true, Relaxed);
    let ctx = ctx.clone();
    std::thread::spawn(move || {
        let body = (|| {
            let mut r = agent(&url).get(&url).call().ok()?;
            if !r.status().is_success() {
                return None;
            }
            let mut s = String::new();
            r.body_mut().as_reader().take(16 * 1024).read_to_string(&mut s).ok()?;
            Some(s)
        })();
        let known = body.as_deref().and_then(|b| release(b, &url));
        if known.is_some() {
            rs::set(ANSWER, body.map(Value::String));
            rs::set(ASKED, Some(json!(now())));
            NOT_BEFORE.store(now() + DAY, Relaxed);
            update::tidy_after(known.as_ref());
        }
        ANSWERED.store(known.is_some(), Relaxed);
        if let Ok(mut l) = LOOK.lock() {
            if known.is_some() || !matches!(*l, Look::Known(_)) {
                *l = known.map_or(Look::Failed, Look::Known);
            }
        }
        ASKING.store(false, Relaxed);
        ctx.request_repaint();
    });
}

/// The version to tell people about, if there is one they haven't put off.
pub fn newer(also_skipped: bool) -> Option<Release> {
    match look() {
        Look::Known(r) if r.build > build_number() && (also_skipped || (auto() && saved_u64(SKIPPED) < r.build)) => Some(r),
        _ => None,
    }
}
/// The answer, when the site gave it since the app was started and nothing
/// since has said otherwise.
pub(super) fn answered_now() -> Option<Release> {
    match look() {
        Look::Known(r) if ANSWERED.load(Relaxed) => Some(r),
        _ => None,
    }
}
pub fn skip(r: &Release) {
    rs::set(SKIPPED, Some(json!(r.build)));
}

// ── A problem ───────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Sending {
    #[default]
    No,
    Going,
    Sent,
    /// The server has had enough reports for now.
    TooMany,
    Failed,
}

#[derive(Default)]
pub struct Problem {
    pub words: String,
    /// They'd rather not say which phone this is.
    pub without_phone: bool,
    pub state: Arc<Mutex<Sending>>,
}

/// "Android 14", "Pixel 8" and so on, for the report. `graphics` is what draws.
pub fn phone_facts(graphics: &str) -> Vec<(&'static str, String)> {
    let mut v = vec![("App", format!("RushStudio {} (build {})", env!("CARGO_PKG_VERSION"), build_number()))];
    #[cfg(target_os = "android")]
    {
        let info = rustudio_core::android_ffi::device_info();
        v.push(("Phone", rustudio_core::android_ffi::device_model_tag().replace('_', " ")));
        v.push(("System", format!("Android {}", fact(&info, "rel").unwrap_or("?"))));
        if let Some(ram) = fact(&info, "ram") {
            v.push(("Memory", ram.replace("MiB", " MB")));
        }
    }
    #[cfg(not(target_os = "android"))]
    v.push(("System", std::env::consts::OS.to_string()));
    v.push(("Graphics", graphics.to_string()));
    v
}

/// `rel` in "mfr=… rel=14 abi=…".
#[cfg_attr(not(any(target_os = "android", test)), allow(dead_code))]
fn fact<'a>(info: &'a str, key: &str) -> Option<&'a str> {
    info.split(' ').find_map(|w| w.strip_prefix(key)?.strip_prefix('='))
}

impl Problem {
    /// Exactly what is sent: this text, and nothing besides.
    pub fn text(&self, facts: &[(&str, String)]) -> String {
        let mut s: String = self.words.trim().chars().filter(|c| *c == '\n' || !c.is_control()).take(LONGEST).collect();
        if !self.without_phone {
            s.push('\n');
            for (k, v) in facts {
                s.push_str(&format!("\n{k}: {v}"));
            }
        }
        s
    }

    pub fn state(&self) -> Sending {
        self.state.lock().map(|s| s.clone()).unwrap_or_default()
    }

    pub fn send(&self, ctx: &egui::Context, facts: &[(&str, String)]) {
        let Some(url) = problem_url() else { return };
        if self.state() == Sending::Going || self.words.trim().is_empty() {
            return;
        }
        let body = json!({ "content": self.text(facts) }).to_string();
        let state = self.state.clone();
        if let Ok(mut s) = state.lock() {
            *s = Sending::Going;
        }
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let status = agent(&url).post(&url).header("Content-Type", "application/json").send(body.as_bytes()).map_or(0, |r| r.status().as_u16());
            if let Ok(mut s) = state.lock() {
                *s = match status {
                    200..=299 => Sending::Sent,
                    429 => Sending::TooMany,
                    _ => Sending::Failed,
                };
            }
            ctx.request_repaint();
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn no_address_means_no_buttons() {
        // RushStudio's own two are safe to use.
        assert!(host(branding::NEW_VERSION_URL.unwrap()).is_some() && host(branding::PROBLEM_URL.unwrap()).is_some());
        assert_eq!(address(None, "RUSH_NOT_SET"), None);
        assert!(address(Some("https://example.com/v.json"), "RUSH_NOT_SET").is_some());
    }

    #[test]
    fn only_safe_addresses_count() {
        assert_eq!(host("https://example.com/a?b"), Some("example.com"));
        for bad in ["http://example.com/", "ftp://example.com", "https://", "https://a@b.com/", "http://127.0.0.1.evil.com/", "javascript:alert(1)", ""] {
            assert_eq!(host(bad), None, "{bad}");
        }
    }

    #[test]
    fn an_answer_is_read_carefully() {
        let from = "https://rush.example/version.json";
        let r = release(r#"{"version":"0.12","build":30,"page":"https://rush.example/get","notes":"New\u0007 enemies"}"#, from).unwrap();
        assert_eq!((r.version.as_str(), r.build, r.notes.as_str()), ("0.12", 30, "New enemies"));
        assert_eq!(release(r#"{"version":"0.12","build":30,"page":null}"#, from).unwrap().page, "");
        // Older answers have no file and lock nobody out; a wrong file is no file.
        assert_eq!((r.oldest, r.file), (0, None));
        let sha = "ab".repeat(32);
        for (at, ok) in [("https://rush.example/part/1/", true), ("https://other.example/part/1/", false)] {
            let r = release(&format!(r#"{{"version":"0.12","build":30,"page":null,"oldest":29,"file":{{"bytes":43000000,"sha256":"{sha}","part":4194304,"at":"{at}"}}}}"#), from).unwrap();
            assert_eq!((r.oldest, r.file.is_some()), (29, ok));
        }
        // Another site, plain http, not an address, not JSON: nothing to show.
        for bad in [
            r#"{"version":"0.12","build":30,"page":"https://other.example/get"}"#,
            r#"{"version":"0.12","build":30,"page":"http://rush.example/get"}"#,
            r#"{"version":"0.12","build":30,"page":"https://rush.example@other.example/get"}"#,
            r#"{"version":"0.12","build":30,"page":7}"#,
            r#"{"build":30,"page":"https://rush.example/get"}"#,
            "<html>",
        ] {
            assert_eq!(release(bad, from), None, "{bad}");
        }
    }

    #[test]
    fn one_look_a_day_unless_it_got_no_answer() {
        let r = release(r#"{"version":"0.12","build":30,"page":null}"#, "https://rush.example/v").unwrap();
        let t = 1_800_000_000;
        assert_eq!(by_itself(t, t - 100, Some(r.clone())), Now::Use(r.clone(), t - 100 + DAY));
        assert_eq!(by_itself(t, t - DAY, Some(r.clone())), Now::Ask);
        // The last answer says this build is too old: is that still so?
        let sha = "ab".repeat(32);
        let hard = release(&format!(r#"{{"version":"9","build":9000,"page":null,"oldest":9000,"file":{{"bytes":43000000,"sha256":"{sha}","part":4194304,"at":"https://rush.example/p/"}}}}"#), "https://rush.example/v").unwrap();
        assert_eq!(by_itself(t, t - 100, Some(hard)), Now::Ask);
        // Asked, but nothing came back (an older build noted the time anyway).
        assert_eq!(by_itself(t, t - 100, None), Now::Ask);
        // The clock was years ahead when it last asked.
        assert_eq!(by_itself(t, t + 400 * DAY, Some(r)), Now::Ask);
    }

    #[test]
    fn a_report_is_the_words_and_nothing_hidden() {
        let facts = [("Phone", "Pixel 8".to_string())];
        let mut p = Problem { words: "  It closed when I pressed Play.  ".into(), ..Default::default() };
        assert_eq!(p.text(&facts), "It closed when I pressed Play.\n\nPhone: Pixel 8");
        p.without_phone = true;
        assert_eq!(p.text(&facts), "It closed when I pressed Play.");
        assert_eq!(fact("mfr=x rel=14 abi=y", "rel"), Some("14"));
    }

    /// One answer from a server on this computer; gives back what it was sent.
    fn serve(answer: &'static str) -> (String, std::thread::JoinHandle<String>) {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/x", l.local_addr().unwrap());
        (
            url,
            std::thread::spawn(move || {
                let (mut s, _) = l.accept().unwrap();
                s.set_read_timeout(Some(Duration::from_millis(400))).unwrap();
                let (mut got, mut buf) = (Vec::new(), [0u8; 4096]);
                while let Ok(n) = s.read(&mut buf) {
                    if n == 0 {
                        break;
                    }
                    got.extend_from_slice(&buf[..n]);
                }
                s.write_all(answer.as_bytes()).unwrap();
                String::from_utf8_lossy(&got).into_owned()
            }),
        )
    }

    #[test]
    fn a_report_arrives_as_shown_and_carries_no_name() {
        let (url, got) = serve("HTTP/1.1 204 No Content\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
        let body = json!({ "content": Problem { words: "Stuck".into(), without_phone: true, ..Default::default() }.text(&[]) }).to_string();
        assert!(agent(&url).post(&url).header("Content-Type", "application/json").send(body.as_bytes()).unwrap().status().is_success());
        let got = got.join().unwrap();
        let (head, sent) = got.split_once("\r\n\r\n").unwrap();
        assert_eq!(sent, r#"{"content":"Stuck"}"#);
        let head = head.to_lowercase();
        assert!(head.contains("user-agent: rushstudio") && !head.contains("cookie") && !head.contains("authorization"), "{head}");
    }
}
