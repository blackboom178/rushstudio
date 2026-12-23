//! RushStudio design tokens: spacing, radii, type scale, touch targets and the
//! palette, in one place. Graphite neutrals carry the interface; one cobalt
//! blue marks what can be acted on.
//!
//! Colors used at run time come from the active UI theme (`theme::*`), so a
//! theme switch (RushStudio Dark / Light, or any addon theme) recolors every
//! Rush surface. The constants below are the RushStudio theme files'
//! source of truth (`crates/rustudio-addons/builtins/rush-*`); a test checks
//! they stay in sync. Replace them, and those two files, when official
//! Rushverse brand colors are supplied.

use egui::{Color32, CornerRadius, FontId, Stroke};
use rustudio_engine::theme;

/// The dark palette.
pub mod dark {
    use egui::Color32;
    pub const BG: Color32 = Color32::from_rgb(0x0B, 0x0C, 0x0F);
    pub const SURFACE: Color32 = Color32::from_rgb(0x17, 0x19, 0x1E);
    pub const ELEVATED: Color32 = Color32::from_rgb(0x22, 0x25, 0x2C);
    pub const ACCENT: Color32 = Color32::from_rgb(0x2D, 0x69, 0xFF);
    pub const ACCENT_2: Color32 = Color32::from_rgb(0x6B, 0x9B, 0xFF);
    pub const TEXT: Color32 = Color32::from_rgb(0xF5, 0xF6, 0xF8);
    pub const TEXT_DIM: Color32 = Color32::from_rgb(0x9B, 0xA1, 0xAC);
    pub const BORDER: Color32 = Color32::from_rgb(0x2C, 0x30, 0x38);
    pub const SUCCESS: Color32 = Color32::from_rgb(0x34, 0xC7, 0x7B);
    pub const WARNING: Color32 = Color32::from_rgb(0xFF, 0xB3, 0x40);
    pub const ERROR: Color32 = Color32::from_rgb(0xFF, 0x5A, 0x52);
}

// ── Spacing (dp) ─────────────────────────────────────────────────────────────
pub const SPACE_XS: f32 = 4.0;
pub const SPACE_SM: f32 = 8.0;
pub const SPACE_MD: f32 = 12.0;
pub const SPACE_LG: f32 = 16.0;
pub const SPACE_XL: f32 = 24.0;
pub const SPACE_2XL: f32 = 32.0;

// ── Radii ────────────────────────────────────────────────────────────────────
pub const RADIUS_SM: u8 = 8;
pub const RADIUS_MD: u8 = 12;
pub const RADIUS_LG: u8 = 20;
pub const RADIUS_PILL: u8 = 255;

// ── Touch targets ────────────────────────────────────────────────────────────
/// Minimum touch target (Android 48dp; iOS asks 44pt — the larger wins).
pub const TOUCH_MIN: f32 = 48.0;
/// Compact controls inside dense lists (still ≥ iOS's 44pt).
pub const TOUCH_COMPACT: f32 = 44.0;

// ── Type scale (logical px) ──────────────────────────────────────────────────
pub const TYPE_DISPLAY: f32 = 32.0;
pub const TYPE_TITLE: f32 = 21.0;
pub const TYPE_HEADING: f32 = 17.0;
pub const TYPE_BODY: f32 = 15.0;
pub const TYPE_LABEL: f32 = 13.0;
pub const TYPE_CAPTION: f32 = 12.0;

pub fn font(size: f32) -> FontId {
    FontId::proportional(size)
}

// ── Theme-derived semantic colors ────────────────────────────────────────────
pub fn bg() -> Color32 {
    theme::bg()
}
pub fn surface() -> Color32 {
    theme::panel()
}
pub fn elevated() -> Color32 {
    theme::panel_alt()
}
pub fn border() -> Color32 {
    theme::divider()
}
pub fn text() -> Color32 {
    theme::text()
}
pub fn text_dim() -> Color32 {
    theme::text_dim()
}
pub fn accent() -> Color32 {
    theme::accent()
}
pub fn on_accent() -> Color32 {
    theme::text_on(theme::accent())
}
/// Accent for text and icons on a surface (the fill accent is too dark there).
pub fn accent_ink() -> Color32 {
    theme::select()
}
/// A low-alpha accent wash for selected cards and chips.
pub fn accent_wash() -> Color32 {
    theme::accent().gamma_multiply(if theme::is_dark() { 0.18 } else { 0.10 })
}
pub fn success() -> Color32 {
    theme::success()
}
pub fn warning() -> Color32 {
    theme::warn()
}
pub fn danger() -> Color32 {
    theme::error()
}

pub fn hairline() -> Stroke {
    Stroke::new(1.0, border())
}

pub fn radius(r: u8) -> CornerRadius {
    CornerRadius::same(r)
}

/// A card surface frame.
pub fn card_frame() -> egui::Frame {
    egui::Frame::new()
        .fill(surface())
        .stroke(hairline())
        .corner_radius(radius(RADIUS_MD))
        .inner_margin(egui::Margin::same(SPACE_MD as i8))
}

/// A filled primary button with a full touch-height.
pub fn primary_button(label: &str) -> egui::Button<'static> {
    egui::Button::new(egui::RichText::new(label.to_string()).size(TYPE_BODY).strong().color(on_accent()))
        .fill(accent())
        .corner_radius(radius(RADIUS_MD))
        .min_size(egui::vec2(0.0, TOUCH_COMPACT))
}

/// A quiet secondary button with a full touch-height.
pub fn secondary_button(label: &str) -> egui::Button<'static> {
    egui::Button::new(egui::RichText::new(label.to_string()).size(TYPE_BODY).color(text()))
        .fill(elevated())
        .stroke(hairline())
        .corner_radius(radius(RADIUS_MD))
        .min_size(egui::vec2(0.0, TOUCH_COMPACT))
}

/// A destructive button.
pub fn danger_button(label: &str) -> egui::Button<'static> {
    egui::Button::new(egui::RichText::new(label.to_string()).size(TYPE_BODY).strong().color(theme::text_on(danger())))
        .fill(danger())
        .corner_radius(radius(RADIUS_MD))
        .min_size(egui::vec2(0.0, TOUCH_COMPACT))
}

/// Section heading in the Rush type scale.
pub fn heading(ui: &mut egui::Ui, text_: &str) {
    ui.label(egui::RichText::new(text_).size(TYPE_HEADING).strong().color(text()));
}

/// Small dim caption.
pub fn caption(ui: &mut egui::Ui, text_: &str) {
    ui.label(egui::RichText::new(text_).size(TYPE_CAPTION).color(text_dim()));
}

/// WCAG relative-luminance contrast ratio between two colors.
pub fn contrast_ratio(a: Color32, b: Color32) -> f32 {
    fn lum(c: Color32) -> f32 {
        let ch = |v: u8| {
            let s = v as f32 / 255.0;
            if s <= 0.03928 { s / 12.92 } else { ((s + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * ch(c.r()) + 0.7152 * ch(c.g()) + 0.0722 * ch(c.b())
    }
    let (la, lb) = (lum(a), lum(b));
    let (hi, lo) = if la > lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(c: Color32) -> String {
        format!("#{:02x}{:02x}{:02x}", c.r(), c.g(), c.b())
    }

    #[test]
    fn theme_file_matches_tokens() {
        let toml = include_str!("../../crates/rustudio-addons/builtins/rush-dark/themes/rush-dark-ui.toml");
        for (key, c) in [
            ("bg", dark::BG),
            ("panel", dark::SURFACE),
            ("panel_alt", dark::ELEVATED),
            ("accent", dark::ACCENT),
            ("text", dark::TEXT),
            ("text_dim", dark::TEXT_DIM),
            ("divider", dark::BORDER),
            ("success", dark::SUCCESS),
            ("warn", dark::WARNING),
            ("error", dark::ERROR),
        ] {
            let line = format!("{key} = \"{}\"", hex(c));
            assert!(toml.contains(&line), "rush-dark-ui.toml is missing `{line}`");
        }
    }

    #[test]
    fn palette_meets_wcag_contrast() {
        // Body text on every surface: AA (4.5:1).
        for s in [dark::BG, dark::SURFACE, dark::ELEVATED] {
            assert!(contrast_ratio(dark::TEXT, s) >= 4.5);
            assert!(contrast_ratio(dark::TEXT_DIM, s) >= 4.5, "dim text on {}", hex(s));
        }
        // White label on the accent fill.
        assert!(contrast_ratio(Color32::WHITE, dark::ACCENT) >= 4.5);
        // Accent text on every surface.
        for s in [dark::BG, dark::SURFACE, dark::ELEVATED] {
            assert!(contrast_ratio(dark::ACCENT_2, s) >= 4.5, "accent text on {}", hex(s));
        }
    }

    #[test]
    fn touch_targets_meet_platform_minimums() {
        assert!(TOUCH_MIN >= 48.0);
        assert!(TOUCH_COMPACT >= 44.0);
    }
}
