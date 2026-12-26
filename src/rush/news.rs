//! News from Rushverse on Home: a new video, an update, an event. The owner
//! writes it on the private page of the service (`tools/rush/service`), and
//! the app reads the last few every couple of hours while Home is open.
//!
//! Reading them sends nothing but the question. A picture comes from the
//! service too, so looking at Home never tells YouTube anything. A tap opens
//! the link in the browser or its own app.

use std::collections::HashMap;
use std::io::Read;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use rustudio_core::branding;
use rustudio_core::rustudio_settings as rs;
use serde_json::{json, Value};

use super::contact::{address, agent, host, now};

const EVERY: u64 = 3 * 3600;
/// After a look that got no answer.
const AGAIN: u64 = 15 * 60;
/// Home stops showing news that is older than this; "See all" still does.
const FRESH: u64 = 45 * 24 * 3600;
const MOST: usize = 5;
const MOST_PICTURE: u64 = 700 * 1024;
const ON: &str = "rush_news_on";
const ANSWER: &str = "rush_news_answer";
const ASKED: &str = "rush_news_asked";
/// The newest one that was put away.
const PUT_AWAY: &str = "rush_news_put_away";

#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    pub id: u64,
    pub title: String,
    pub text: String,
    /// https, or empty.
    pub link: String,
    pub picture: String,
    pub at: u64,
}

impl Item {
    pub fn when(&self) -> String {
        super::library::when(UNIX_EPOCH + Duration::from_secs(self.at), SystemTime::now())
    }
    /// "youtube.com", to say where a tap leads.
    pub fn site(&self) -> &str {
        let h = host(&self.link).unwrap_or("");
        h.strip_prefix("www.").or(h.strip_prefix("m.")).unwrap_or(h)
    }
    pub fn video(&self) -> bool {
        matches!(self.site(), "youtube.com" | "youtu.be")
    }
}

/// Reads the service's answer. Anything odd is left out, never repaired.
fn read(body: &str, from: &str) -> Option<Vec<Item>> {
    let v: Value = serde_json::from_str(body).ok()?;
    let plain = |u: &str| u.len() <= 400 && u.starts_with("https://") | (host(u) == host(from)) && !u.chars().any(|c| c.is_control() || c.is_whitespace()) && host(u).is_some();
    let mut out: Vec<Item> = v["news"]
        .as_array()?
        .iter()
        .take(20)
        .filter_map(|n| {
            let words = |k: &str, most: usize| -> String { n[k].as_str().unwrap_or("").chars().map(|c| if c.is_control() { ' ' } else { c }).take(most).collect::<String>().trim().to_string() };
            let title = words("title", 100);
            let (link, picture) = (n["link"].as_str().unwrap_or(""), n["picture"].as_str().unwrap_or(""));
            (!title.is_empty()).then(|| Item {
                id: n["id"].as_u64().unwrap_or(0),
                title,
                text: words("text", 300),
                link: if link.starts_with("https://") && plain(link) { link.into() } else { String::new() },
                picture: if plain(picture) && host(picture) == host(from) { picture.into() } else { String::new() },
                at: n["at"].as_u64().unwrap_or(0),
            })
        })
        .collect();
    out.sort_by_key(|n| std::cmp::Reverse(n.id));
    out.truncate(MOST);
    Some(out)
}

pub fn url() -> Option<String> {
    address(branding::NEWS_URL, "RUSH_NEWS_URL")
}
pub fn on() -> bool {
    rs::saved_value(ON).and_then(|v| v.as_bool()).unwrap_or(true)
}
pub fn set_on(on: bool) {
    rs::set(ON, Some(Value::Bool(on)));
    if on {
        NOT_BEFORE.store(0, Relaxed);
    }
}

static ALL: Mutex<Vec<Item>> = Mutex::new(Vec::new());
static ASKING: AtomicBool = AtomicBool::new(false);
static NOT_BEFORE: AtomicU64 = AtomicU64::new(0);

/// Everything the service told, newest first.
pub fn all() -> Vec<Item> {
    if !on() {
        return Vec::new();
    }
    ALL.lock().map(|l| l.clone()).unwrap_or_default()
}
/// What Home shows: the newest, unless it was put away or is old.
pub fn newest() -> Option<Item> {
    pick(&all(), rs::saved_value(PUT_AWAY).and_then(|v| v.as_u64()).unwrap_or(0), now())
}
fn pick(all: &[Item], put_away: u64, t: u64) -> Option<Item> {
    all.first().filter(|n| n.id > put_away && t.saturating_sub(n.at) < FRESH).cloned()
}
pub fn put_away(n: &Item) {
    rs::set(PUT_AWAY, Some(json!(n.id)));
}

fn fetch(url: &str, most: u64) -> Option<Vec<u8>> {
    let mut r = agent(url).get(url).call().ok()?;
    if !r.status().is_success() {
        return None;
    }
    let mut out = Vec::new();
    r.body_mut().as_reader().take(most + 1).read_to_end(&mut out).ok()?;
    (out.len() as u64 <= most).then_some(out)
}

/// Home calls this on every frame; it asks every few hours.
pub fn check(ctx: &egui::Context) {
    let t = now();
    if cfg!(test) || t < NOT_BEFORE.load(Relaxed) || !on() || ASKING.load(Relaxed) {
        return;
    }
    let Some(url) = url() else { return };
    let set = |list: Vec<Item>| {
        if let Ok(mut l) = ALL.lock() {
            *l = list;
        }
    };
    // What was said last time shows at once, also without internet.
    let asked = rs::saved_value(ASKED).and_then(|v| v.as_u64()).unwrap_or(0);
    if let Some(list) = rs::saved_value(ANSWER).and_then(|v| read(v.as_str()?, &url)) {
        set(list);
        if t.abs_diff(asked) < EVERY {
            NOT_BEFORE.store(asked.min(t) + EVERY, Relaxed);
            return;
        }
    }
    NOT_BEFORE.store(t + AGAIN, Relaxed);
    ASKING.store(true, Relaxed);
    let ctx = ctx.clone();
    std::thread::spawn(move || {
        let body = fetch(&url, 16 * 1024).and_then(|b| String::from_utf8(b).ok());
        if let Some((list, body)) = body.and_then(|b| Some((read(&b, &url)?, b))) {
            tidy(&list);
            set(list);
            rs::set(ANSWER, Some(Value::String(body)));
            rs::set(ASKED, Some(json!(now())));
            NOT_BEFORE.store(now() + EVERY, Relaxed);
        }
        ASKING.store(false, Relaxed);
        ctx.request_repaint();
    });
}

// ── Pictures ────────────────────────────────────────────────────────────────

enum Picture {
    Coming,
    Here(egui::TextureHandle),
    None,
}
fn pictures() -> &'static Mutex<HashMap<u64, Picture>> {
    static P: OnceLock<Mutex<HashMap<u64, Picture>>> = OnceLock::new();
    P.get_or_init(Mutex::default)
}
fn folder() -> PathBuf {
    rustudio_core::paths::cache().join("news")
}
/// Pictures of news that is gone go too.
fn tidy(list: &[Item]) {
    for f in std::fs::read_dir(folder()).into_iter().flatten().flatten() {
        let id = f.path().file_stem().and_then(|s| s.to_str()?.parse::<u64>().ok());
        if !id.is_some_and(|id| list.iter().any(|n| n.id == id)) {
            let _ = std::fs::remove_file(f.path());
        }
    }
}

fn decode(bytes: &[u8]) -> Option<egui::ColorImage> {
    let mut r = image::ImageReader::with_format(std::io::Cursor::new(bytes), image::ImageFormat::Jpeg);
    let mut most = image::Limits::default();
    (most.max_image_width, most.max_image_height, most.max_alloc) = (Some(2048), Some(2048), Some(32 * 1024 * 1024));
    r.limits(most);
    let img = r.decode().ok()?;
    // Sharp on a phone, and no bigger than that.
    let img = if img.width() > 960 { img.thumbnail(960, 960) } else { img }.to_rgb8();
    (img.width() >= 32 && img.height() >= 32).then(|| egui::ColorImage::from_rgb([img.width() as usize, img.height() as usize], img.as_raw()))
}

/// The picture of one, and `Some(None)` while it is on its way.
pub fn picture(ctx: &egui::Context, n: &Item) -> Option<Option<(egui::TextureId, egui::Vec2)>> {
    if n.picture.is_empty() {
        return None;
    }
    let mut p = pictures().lock().ok()?;
    match p.get(&n.id) {
        Some(Picture::Here(h)) => return Some(Some((h.id(), h.size_vec2()))),
        Some(Picture::Coming) => return Some(None),
        Some(Picture::None) => return None,
        None => {}
    }
    p.insert(n.id, Picture::Coming);
    let (ctx, n) = (ctx.clone(), n.clone());
    std::thread::spawn(move || {
        let file = folder().join(format!("{}.jpg", n.id));
        let known = std::fs::read(&file).ok().and_then(|b| decode(&b));
        let img = known.or_else(|| {
            let b = fetch(&n.picture, MOST_PICTURE)?;
            let img = decode(&b)?;
            let _ = std::fs::create_dir_all(folder()).and_then(|()| std::fs::write(&file, &b));
            Some(img)
        });
        let done = img.map_or(Picture::None, |i| Picture::Here(ctx.load_texture(format!("news {}", n.id), i, egui::TextureOptions::LINEAR)));
        if let Ok(mut p) = pictures().lock() {
            p.insert(n.id, done);
        }
        ctx.request_repaint();
    });
    Some(None)
}

#[cfg(test)]
mod tests {
    use super::*;
    const HERE: &str = "https://rushstudio-app.pages.dev/news";

    #[test]
    fn news_reads_newest_first_and_leaves_odd_things_out() {
        let body = r#"{"news":[
            {"id":3,"title":"Old","at":10},
            {"id":9,"title":" New\nvideo ","text":"See it","link":"https://www.youtube.com/watch?v=a","picture":"https://rushstudio-app.pages.dev/news/pic/9","at":20},
            {"id":8,"title":"","link":"https://a.b"},
            {"id":7,"title":"Bad","link":"javascript:alert(1)","picture":"https://evil.example/x.jpg"},
            {"id":6,"title":"Http","link":"http://a.b"},
            {"id":5,"title":"Space","link":"https://a.b/ c"}]}"#;
        let l = read(body, HERE).unwrap();
        assert_eq!(l.iter().map(|n| n.id).collect::<Vec<_>>(), [9, 7, 6, 5, 3]);
        assert_eq!((l[0].title.as_str(), l[0].site(), l[0].video()), ("New video", "youtube.com", true));
        assert!(!l[0].picture.is_empty());
        for n in &l[1..4] {
            assert!(n.link.is_empty() && n.picture.is_empty(), "{}", n.title);
        }
        assert!(read("nope", HERE).is_none() && read("{}", HERE).is_none());
        assert_eq!(read(r#"{"news":[]}"#, HERE), Some(vec![]));
        let long = format!(r#"{{"news":[{{"id":1,"title":"{}","text":"{}"}}]}}"#, "a".repeat(500), "b".repeat(900));
        let l = read(&long, HERE).unwrap();
        assert_eq!((l[0].title.len(), l[0].text.len()), (100, 300));
    }

    #[test]
    fn home_shows_only_what_is_new() {
        let n = |id, at| Item { id, title: "x".into(), text: String::new(), link: String::new(), picture: String::new(), at };
        let all = [n(5, 1_000_000), n(4, 900_000)];
        assert_eq!(pick(&all, 0, 1_000_100).map(|n| n.id), Some(5));
        assert_eq!(pick(&all, 5, 1_000_100), None, "put away");
        assert_eq!(pick(&all, 4, 1_000_100).map(|n| n.id), Some(5), "something newer comes back");
        assert_eq!(pick(&all, 0, 1_000_000 + FRESH), None, "too old");
    }

    #[test]
    fn a_picture_that_is_no_picture_is_refused() {
        assert!(decode(b"<html>").is_none());
        let mut b = Vec::new();
        image::RgbImage::from_pixel(1280, 720, image::Rgb([9, 9, 9])).write_to(&mut std::io::Cursor::new(&mut b), image::ImageFormat::Jpeg).unwrap();
        assert_eq!(decode(&b).unwrap().size, [960, 540]);
    }
}
