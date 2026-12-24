//! How many people use RushStudio, without knowing who.
//!
//! Once a day, while the app is on the screen, a phone sends
//! `{"new": false, "once": "…"}` to [`branding::COUNT_URL`]. That is all:
//!
//! * `new` is true the first time this phone is counted, and never again.
//! * `once` is a random number made for that one day, so a message that is sent
//!   twice counts once. The next day's is a different one: two days of the same
//!   phone can't be told apart from two phones.
//!
//! No name, no account, no games, no device or advertising number, not even the
//! app's version. The day itself is the server's. The server adds one to two
//! counters and forgets the rest (`tools/rush/service`).
//!
//! Nothing is sent before the person has been told ([`told`]), and nothing
//! after they switch it off. Without internet it stays quiet and tries later.

use std::hash::{BuildHasher, Hasher};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};

use rustudio_core::branding;
use rustudio_core::rustudio_settings as rs;
use serde_json::{json, Value};

use super::contact::{agent, host, now};

const ON: &str = "rush_count";
const TOLD: &str = "rush_count_told";
/// This phone has been counted as new.
const COUNTED: &str = "rush_count_counted";
/// The last day it was counted.
const DAY: &str = "rush_count_day";
/// The day and random number of a count that is not known to have arrived.
const ONCE: &str = "rush_count_once";

/// What people are told, on the first start and in Settings.
pub const WORDS: &str = "Once a day, RushStudio tells Rushverse that one more person used it, and whether it was their first time. It never sends your name, your account, your games or which phone you have.";
/// The same in one breath, at the end of the introduction.
pub const SHORT: &str = "RushStudio counts how many people use it. No names, no accounts. You can turn it off in Settings.";

static SENDING: AtomicBool = AtomicBool::new(false);
/// Nothing to do before this second (it is asked on every frame).
static NOT_BEFORE: AtomicU64 = AtomicU64::new(0);
const AGAIN: u64 = 20 * 60;

/// Phones count. A computer only does when a tester names a server for it.
pub fn url() -> Option<String> {
    let set = if cfg!(target_os = "android") { branding::COUNT_URL.map(str::to_owned) } else { std::env::var("RUSH_COUNT_URL").ok() };
    set.filter(|u| host(u).is_some())
}

fn yes(k: &str, unset: bool) -> bool {
    rs::saved_value(k).and_then(|v| v.as_bool()).unwrap_or(unset)
}
pub fn on() -> bool {
    yes(ON, true)
}
pub fn set_on(on: bool) {
    rs::set(ON, Some(Value::Bool(on)));
    told(); // the switch stands under the same words
}
/// Do they still have to hear about it?
pub fn must_tell() -> bool {
    !yes(TOLD, false) && on() && url().is_some()
}
pub fn told() {
    rs::set(TOLD, Some(Value::Bool(true)));
    NOT_BEFORE.store(0, Relaxed);
}

/// Days begin at midnight in India, where the numbers are read.
fn day(t: u64) -> u64 {
    (t + 19_800) / 86_400
}

/// This count's random number: the one already used today, or a new one.
fn once(day: u64, kept: Option<&str>) -> String {
    let today = format!("{day}:");
    if let Some(n) = kept.and_then(|k| k.strip_prefix(&today)) {
        return n.to_owned();
    }
    let part = || std::collections::hash_map::RandomState::new().build_hasher().finish();
    format!("{:016x}{:016x}", part(), part())
}

fn message(new: bool, once: &str) -> String {
    json!({ "new": new, "once": once }).to_string()
}

/// Call on every frame the app draws. Costs nothing until something is due.
pub fn tick(ctx: &egui::Context) {
    if cfg!(test) {
        return; // tests never call home
    }
    let t = now();
    if t < NOT_BEFORE.load(Relaxed) || SENDING.load(Relaxed) {
        return;
    }
    NOT_BEFORE.store(t + 5, Relaxed);
    let Some(url) = url() else {
        NOT_BEFORE.store(u64::MAX, Relaxed);
        return;
    };
    let today = day(t);
    if !on() || !yes(TOLD, false) || rs::saved_value(DAY).and_then(|v| v.as_u64()) == Some(today) {
        return;
    }
    let n = once(today, rs::saved_value(ONCE).as_ref().and_then(|v| v.as_str()));
    rs::set(ONCE, Some(json!(format!("{today}:{n}"))));
    let body = message(!yes(COUNTED, false), &n);
    SENDING.store(true, Relaxed);
    let ctx = ctx.clone();
    std::thread::spawn(move || {
        let sent = agent(&url).post(&url).header("Content-Type", "application/json").send(body.as_bytes()).is_ok_and(|r| r.status().is_success());
        if sent {
            rs::set(COUNTED, Some(Value::Bool(true)));
            rs::set(DAY, Some(json!(today)));
            rs::set(ONCE, None);
            // A frame, so that this gets written to the phone.
            ctx.request_repaint_after(std::time::Duration::from_secs(2));
        } else {
            NOT_BEFORE.store(now() + AGAIN, Relaxed);
        }
        SENDING.store(false, Relaxed);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_says_two_things_and_no_more() {
        let v: Value = serde_json::from_str(&message(true, &once(1, None))).unwrap();
        let mut keys: Vec<_> = v.as_object().unwrap().keys().map(String::as_str).collect();
        keys.sort_unstable();
        assert_eq!(keys, ["new", "once"]);
        assert!(v["new"].as_bool().unwrap());
    }

    #[test]
    fn a_day_has_one_number_and_the_next_day_another() {
        let a = once(20_000, None);
        assert!(a.len() == 32 && a.bytes().all(|b| b.is_ascii_hexdigit()), "{a}");
        let kept = format!("20000:{a}");
        assert_eq!(once(20_000, Some(&kept)), a, "a second try is the same count");
        assert_ne!(once(20_001, Some(&kept)), a);
        assert_ne!(once(20_000, None), a);
        // "2000" must not pass for "20000".
        assert_ne!(once(2_000, Some(&kept)), a);
    }

    #[test]
    fn days_turn_at_midnight_in_india() {
        // 2026-12-24 18:29:59 and 18:30:00 UTC.
        assert_eq!(day(1_798_137_000) - day(1_798_136_999), 1);
    }

    #[test]
    fn a_computer_does_not_count_unless_told_where() {
        assert!(std::env::var("RUSH_COUNT_URL").is_ok() || url().is_none());
        assert!(host(branding::COUNT_URL.unwrap()).is_some());
    }
}
