//! "Tell me when there's a new version, a new video or news": notifications
//! from the phone itself, for people who switch them on. No account, no push
//! service: Android lets `NewsJob.java` look at RushStudio's own site a few
//! times a day (`/ping`). The question says nothing about the person or the
//! phone, and at night nothing is shown.

use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

use rustudio_core::{branding, rustudio_settings as rs};
use serde_json::Value;

use super::contact::address;
use super::kit::{self, Trail};
use super::tokens as t;
use crate::android_bridge::{haptic, HapticKind};
use crate::app::Editor;

const ON: &str = "rush_notices";

fn url() -> Option<String> {
    address(branding::PING_URL, "RUSH_PING_URL")
}
/// Only a phone can do this. (The layout tests look at it on a computer.)
pub fn can() -> bool {
    (cfg!(target_os = "android") || cfg!(test)) && url().is_some()
}
fn said() -> Option<bool> {
    rs::saved_value(ON).and_then(|v| v.as_bool())
}
pub fn on() -> bool {
    said() == Some(true)
}

pub fn set(on: bool) {
    rs::set(ON, Some(Value::Bool(on)));
    tell(on, on);
}

#[allow(unused_variables)]
fn tell(on: bool, ask: bool) {
    #[cfg(target_os = "android")]
    rustudio_core::android_ffi::notices_set(url().filter(|_| on).as_deref(), ask);
}

/// Android says no, though they said yes here.
fn blocked() -> bool {
    #[cfg(target_os = "android")]
    {
        // (It has to be asked, so not on every frame.)
        static LAST: std::sync::Mutex<Option<(std::time::Instant, bool)>> = std::sync::Mutex::new(None);
        let mut l = LAST.lock().unwrap_or_else(|e| e.into_inner());
        if l.is_none_or(|(at, _)| at.elapsed().as_secs_f32() > 1.5) {
            *l = Some((std::time::Instant::now(), !rustudio_core::android_ffi::notices_allowed()));
        }
        l.is_some_and(|l| l.1)
    }
    #[cfg(not(target_os = "android"))]
    false
}

/// Once per start: Android forgets the plan when the app is updated or its
/// data is moved to another phone.
pub fn tick() {
    static TOLD: AtomicBool = AtomicBool::new(false);
    if can() && on() && !TOLD.swap(true, Relaxed) {
        tell(true, false);
    }
}

impl Editor {
    /// On Home, once, for people who have made something already.
    pub(crate) fn rush_notices_home(&mut self, ui: &mut egui::Ui) {
        if !can() || said().is_some() || self.rush.library.items.is_empty() {
            return;
        }
        kit::group(ui, "", "", |ui| {
            if kit::row(ui, Some(("bell", t::accent())), "Tell me about new versions and videos", "A notification when one comes out, never at night", Trail::Value("Turn on"), false).clicked() {
                haptic(HapticKind::Click);
                set(true);
                self.rush_note("Notifications are on");
            }
            if kit::row(ui, None, "Not now", "", Trail::None, true).clicked() {
                haptic(HapticKind::Tick);
                set(false);
            }
        });
    }
}

/// The switch in Settings.
pub(super) fn group(ui: &mut egui::Ui) {
    if !can() {
        return;
    }
    let (on, no) = (on(), blocked());
    let foot = "Your phone looks at our site a few times a day. It sends nothing about you, and stays quiet from 10 at night to 8 in the morning.";
    kit::group(ui, "Notifications", foot, |ui| {
        if kit::row(ui, None, "New versions, videos and news", "", Trail::Switch(on), !(on && no)).clicked() {
            set(!on);
        }
        if on && no && kit::row(ui, Some(("alert-triangle", t::warning())), "Android is keeping them back", "Tap to allow notifications from RushStudio", Trail::Chevron, true).clicked() {
            haptic(HapticKind::Tick);
            tell(true, true);
        }
    });
}
