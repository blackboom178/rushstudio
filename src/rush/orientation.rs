//! Landscape editor: RushStudio's 3D editor is built for landscape, so on
//! phones and tablets it turns to landscape while a place is open (editing or
//! playing) and goes back to free rotation on the home screen.
//!
//! This only applies while the user's own orientation choice (Menu → Display
//! → Orientation) is **Auto**. Picking Landscape, Portrait or Rotation Lock
//! there always wins. The policy itself can be turned off in the RushStudio
//! menu ("Landscape editor").
//!
//! The request goes straight to the native shell (`android_ffi` / `ios_ffi`)
//! instead of through `android_bridge::set_orientation`, so the user's saved
//! choice and the value the layout store persists stay "Auto". Otherwise the
//! policy would turn into a permanent lock on the next launch.

use serde_json::Value;

const KEY: &str = "rush_editor_landscape";

/// Native orientation request codes (RushStudioActivity.setOrientationMode).
pub const FREE: u8 = 0;
pub const LANDSCAPE: u8 = 1;

/// Whether the landscape-editor policy is on (default: on).
pub fn enabled() -> bool {
    rustudio_core::rustudio_settings::saved_value(KEY).and_then(|v| v.as_bool()).unwrap_or(true)
}

pub fn set_enabled(on: bool) {
    rustudio_core::rustudio_settings::set(KEY, Some(Value::Bool(on)));
    rustudio_core::rustudio_settings::flush();
}

/// The orientation the policy wants, or `None` when it should stay out of
/// the way (user picked a fixed orientation, or the policy is off).
pub fn wanted(user_mode: u8, policy_on: bool, place_open: bool) -> Option<u8> {
    if user_mode != 0 || !policy_on {
        return None;
    }
    Some(if place_open { LANDSCAPE } else { FREE })
}

/// Sends a request to the native shell (no-op on desktop and web).
pub fn request(mode: u8) {
    #[cfg(target_os = "android")]
    rustudio_core::android_ffi::set_orientation(mode);
    #[cfg(target_os = "ios")]
    rustudio_core::ios_ffi::set_orientation(mode);
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    let _ = mode;
}

/// Tracks what was last sent so the shell is only called on changes.
#[derive(Default)]
pub struct OrientationState {
    applied: Option<u8>,
    last_user_mode: Option<u8>,
}

impl OrientationState {
    /// Call once per frame. Returns the request it sent, if any.
    pub fn tick(&mut self, user_mode: u8, policy_on: bool, place_open: bool) -> Option<u8> {
        if self.last_user_mode != Some(user_mode) {
            // The user changed their choice in the menu: the shell now holds
            // that choice, so forget what the policy sent before.
            self.last_user_mode = Some(user_mode);
            self.applied = None;
        }
        match wanted(user_mode, policy_on, place_open) {
            Some(m) if self.applied != Some(m) => {
                self.applied = Some(m);
                request(m);
                Some(m)
            }
            Some(_) => None,
            None => {
                // Policy just switched off while it had forced landscape:
                // hand control back to the user's choice.
                if self.applied == Some(LANDSCAPE) {
                    self.applied = None;
                    request(user_mode);
                    return Some(user_mode);
                }
                self.applied = None;
                None
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn editor_goes_landscape_home_rotates_freely() {
        let mut s = OrientationState::default();
        assert_eq!(s.tick(0, true, false), Some(FREE));
        assert_eq!(s.tick(0, true, false), None, "no repeat requests");
        assert_eq!(s.tick(0, true, true), Some(LANDSCAPE));
        assert_eq!(s.tick(0, true, true), None);
        assert_eq!(s.tick(0, true, false), Some(FREE));
    }

    #[test]
    fn a_fixed_user_choice_always_wins() {
        let mut s = OrientationState::default();
        assert_eq!(s.tick(0, true, true), Some(LANDSCAPE));
        // User picks Portrait in the menu: the policy steps aside.
        assert_eq!(s.tick(2, true, true), None);
        assert_eq!(s.tick(2, true, false), None);
        assert_eq!(wanted(3, true, true), None, "rotation lock wins too");
    }

    #[test]
    fn turning_the_policy_off_restores_the_user_choice() {
        let mut s = OrientationState::default();
        assert_eq!(s.tick(0, true, true), Some(LANDSCAPE));
        assert_eq!(s.tick(0, false, true), Some(0));
        assert_eq!(s.tick(0, false, true), None);
    }

    #[test]
    fn policy_defaults_on() {
        assert_eq!(wanted(0, true, true), Some(LANDSCAPE));
    }
}
