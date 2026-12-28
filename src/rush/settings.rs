//! The Settings tab: eight plain categories over the settings the app
//! already keeps. Everything here is saved the moment it changes.
//!
//! Portrait pushes a category in from the side it came from; landscape shows
//! the list and the open category next to each other.

use egui::{pos2, vec2, Align2, Color32, Id, Rect, Sense, Ui, UiBuilder};
use rustudio_core::rustudio_settings as rs;
use rustudio_engine::ti;

use super::kit::{self, Kind, Trail, W};
use super::motion::{self, MotionPref, Spring};
use super::{contact, count, library, licences, tokens as t, EditorMode};
use crate::android_bridge::{self, haptic, HapticKind};
use crate::app::Editor;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cat {
    General,
    Appearance,
    Editor,
    Touch,
    Graphics,
    Account,
    Storage,
    Support,
    /// Newer versions and problem reports: only there while one has an address.
    Help,
    About,
}

impl Cat {
    pub const ALL: [Cat; 10] = [Cat::General, Cat::Appearance, Cat::Editor, Cat::Touch, Cat::Graphics, Cat::Account, Cat::Storage, Cat::Support, Cat::Help, Cat::About];

    fn label(self) -> &'static str {
        match self {
            Self::General => "General",
            Self::Appearance => "Appearance",
            Self::Editor => "Editor",
            Self::Touch => "Touch and controls",
            Self::Graphics => "Graphics",
            Self::Account => "Account",
            Self::Storage => "Storage",
            Self::Support => "Support Rushverse",
            Self::Help => "Updates and problems",
            Self::About => "About",
        }
    }

    fn sub(self) -> &'static str {
        match self {
            Self::General => "Easy or Pro, introduction",
            Self::Appearance => "Theme, text size, motion",
            Self::Editor => "Orientation, saving, layout",
            Self::Touch => "Vibration, camera, virtual mouse",
            Self::Graphics => "Quality, shadows, frame rate",
            Self::Account => "Roblox sign-in",
            Self::Storage => "Projects, versions, downloads",
            Self::Support => "YouTube and Instagram",
            Self::Help => "New versions, user count, reports",
            Self::About => "Version",
        }
    }

    fn icon(self) -> (&'static str, Color32) {
        match self {
            Self::General => ("adjustments", Color32::from_rgb(98, 108, 126)),
            Self::Appearance => ("palette", Color32::from_rgb(124, 86, 214)),
            Self::Editor => ("tools", Color32::from_rgb(34, 96, 232)),
            Self::Touch => ("hand-finger", Color32::from_rgb(22, 134, 106)),
            Self::Graphics => ("device-desktop", Color32::from_rgb(196, 84, 36)),
            Self::Account => ("user", Color32::from_rgb(196, 56, 92)),
            Self::Storage => ("database", Color32::from_rgb(140, 102, 24)),
            Self::Support => ("heart-filled", Color32::from_rgb(214, 52, 78)),
            Self::Help => ("message-report", Color32::from_rgb(22, 128, 158)),
            Self::About => ("info-circle", Color32::from_rgb(98, 108, 126)),
        }
    }

    fn shown(self) -> bool {
        self != Self::Help || contact::any()
    }

    pub fn parse(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|c| c.shown() && c.label().to_lowercase().starts_with(&s.to_lowercase()))
    }
}

pub struct SettingsState {
    /// The category on screen (stays while it slides away).
    cat: Option<Cat>,
    open: bool,
    /// The choice row showing its options.
    expanded: Option<&'static str>,
    confirm: Option<&'static str>,
    sizes: Option<Sizes>,
    problem: contact::Problem,
    /// The licences page, over About.
    licences: bool,
}

#[derive(Clone, Copy)]
struct Sizes {
    projects: u64,
    backups: u64,
    trash: u64,
    cache: u64,
}

impl Default for SettingsState {
    fn default() -> Self {
        let cat = std::env::var("RUSH_SETTINGS").ok().and_then(|s| Cat::parse(&s));
        Self { cat, open: cat.is_some(), expanded: None, confirm: None, sizes: None, problem: Default::default(), licences: std::env::var_os("RUSH_LICENCES").is_some() }
    }
}

impl SettingsState {
    #[cfg(not(any(target_os = "android", target_arch = "wasm32")))]
    pub(crate) fn open_on(&mut self, cat: Cat) {
        self.cat = Some(cat);
        self.open = true;
    }
    pub fn show(&mut self, c: Cat) {
        self.cat = Some(c);
        self.open = true;
        self.expanded = None;
        self.confirm = None;
        self.sizes = None;
        self.licences = false;
    }
    /// Leaves the open page. False when none is open.
    pub fn back(&mut self) -> bool {
        if std::mem::take(&mut self.licences) {
            return true;
        }
        std::mem::take(&mut self.open)
    }
    pub fn leave(&mut self) {
        self.open = false;
        self.cat = None;
        self.licences = false;
    }
}

/// Text sizes offered, as the app's zoom.
pub const TEXT: [(&str, f32); 4] = [("Small", 0.9), ("Default", 1.0), ("Large", 1.12), ("Larger", 1.25)];

impl Editor {
    pub fn rush_settings_page(&mut self, ui: &mut Ui, top: f32, bottom: f32, pad: f32, wide: bool) {
        let ctx = ui.ctx().clone();
        let full = ui.max_rect();
        if wide {
            let list_w = (full.width() * 0.36).clamp(230.0, 320.0);
            let cat = self.rush.settings.cat.unwrap_or(Cat::General);
            let mut l = ui.new_child(UiBuilder::new().id_salt("settings_list").max_rect(Rect::from_min_size(full.min, vec2(list_w, full.height()))));
            l.set_clip_rect(l.max_rect());
            self.rush_settings_list(&mut l, top, bottom, 16.0, Some(cat));
            let r = Rect::from_min_max(pos2(full.left() + list_w, full.top()), full.max);
            ui.painter().line_segment([r.left_top(), r.left_bottom()], egui::Stroke::new(0.75, t::border()));
            let mut d = ui.new_child(UiBuilder::new().id_salt(("settings_cat", cat.label())).max_rect(r));
            d.set_clip_rect(r);
            self.rush_settings_detail(&mut d, cat, top, bottom, pad, false);
            return;
        }
        // 0 = list, 1 = category. The way back is the way in, reversed.
        let id = Id::new("rush_settings_push");
        let still = motion::reduced();
        let k = motion::spring(&ctx, id, if self.rush.settings.open { 1.0 } else { 0.0 }, Spring::MOVE);
        let k = if still { if self.rush.settings.open { 1.0 } else { 0.0 } } else { k };
        if k < 0.999 {
            let r = full.translate(vec2(-full.width() * 0.28 * k, 0.0));
            let mut l = ui.new_child(UiBuilder::new().id_salt("settings_list").max_rect(r));
            l.set_clip_rect(full);
            if self.rush.settings.open {
                l.disable();
            }
            self.rush_settings_list(&mut l, top, bottom, pad, None);
            ui.painter().rect_filled(full, 0, Color32::from_black_alpha((60.0 * k.clamp(0.0, 1.0)) as u8));
        }
        if k > 0.001 {
            if let Some(cat) = self.rush.settings.cat {
                let r = full.translate(vec2(full.width() * (1.0 - k), 0.0));
                ui.painter().rect_filled(r, 0, t::bg());
                let mut d = ui.new_child(UiBuilder::new().id_salt(("settings_cat", cat.label())).max_rect(r));
                d.set_clip_rect(full);
                self.rush_settings_detail(&mut d, cat, top, bottom, pad, true);
                self.rush_settings_edge_swipe(ui, full, id);
            }
        } else if !self.rush.settings.open {
            self.rush.settings.cat = None;
        }
    }

    /// Drag in from the left edge to go back, following the finger.
    fn rush_settings_edge_swipe(&mut self, ui: &mut Ui, full: Rect, id: Id) {
        let ctx = ui.ctx().clone();
        let edge = Rect::from_min_size(full.min + vec2(0.0, 60.0), vec2(22.0, full.height() - 60.0));
        kit::claim_drag(&ctx, edge);
        let r = ui.interact(edge, id.with("edge"), Sense::drag());
        if r.dragged() {
            let x = motion::now(&ctx, id).map_or(1.0, |m| m.x) - r.drag_delta().x / full.width();
            motion::hand_off(&ctx, id, x.min(1.0), 0.0);
        }
        if r.drag_stopped() {
            let v = -ctx.input(|i| i.pointer.velocity().x) / full.width();
            let x = motion::now(&ctx, id).map_or(1.0, |m| m.x);
            motion::hand_off(&ctx, id, x, v);
            self.rush.settings.open = motion::nearest(x + motion::project_with(v, 0.99), &[0.0, 1.0]) == 1.0;
        }
    }

    fn rush_settings_list(&mut self, ui: &mut Ui, top: f32, bottom: f32, pad: f32, sel: Option<Cat>) {
        let mut pick = None;
        kit::page(ui, "settings", "Settings", pad, top, bottom, |_, _| {}, |ui| {
            let compact = sel.is_some();
            for chunk in [&Cat::ALL[..2], &Cat::ALL[2..5], &Cat::ALL[5..]] {
                let chunk: Vec<Cat> = chunk.iter().copied().filter(|c| c.shown()).collect();
                kit::group(ui, "", "", |ui| {
                    for (i, c) in chunk.iter().enumerate() {
                        let (icon, col) = c.icon();
                        let bg = ui.painter().add(egui::Shape::Noop);
                        let r = kit::row(ui, Some((icon, col)), c.label(), if compact { "" } else { c.sub() }, if compact { Trail::None } else { Trail::Chevron }, i + 1 == chunk.len());
                        if sel == Some(*c) {
                            ui.painter().set(bg, egui::epaint::RectShape::filled(r.rect.shrink(4.0), t::radius(12), t::accent_wash()));
                        }
                        if r.clicked() {
                            pick = Some(*c);
                        }
                    }
                });
            }
        });
        if let Some(c) = pick {
            self.rush.settings.show(c);
        }
    }

    fn rush_settings_detail(&mut self, ui: &mut Ui, cat: Cat, top: f32, bottom: f32, pad: f32, back: bool) {
        let mut leave = false;
        let licences = cat == Cat::About && self.rush.settings.licences;
        let back = back || licences;
        kit::page(
            ui,
            if licences { "Licences" } else { cat.label() },
            if licences { "" } else { cat.label() },
            pad,
            top,
            bottom,
            |ui, r| {
                if back {
                    let c = Rect::from_min_size(pos2(r.left() - 12.0, r.top() + 2.0), vec2(44.0, 44.0));
                    let resp = ui.interact(c, Id::new("rush_settings_back"), Sense::click());
                    kit::paint_pressable(ui, c, &resp, if licences { "Back to About" } else { "Back to Settings" }, |ui, c, _| {
                        ti::paint(ui.painter(), Rect::from_center_size(c.center(), vec2(26.0, 26.0)), "chevron-left", t::accent_ink());
                    });
                    leave = resp.clicked();
                }
            },
            |ui| match cat {
                Cat::About if licences => licences::show(ui),
                Cat::General => self.rush_set_general(ui),
                Cat::Appearance => self.rush_set_appearance(ui),
                Cat::Editor => self.rush_set_editor(ui),
                Cat::Touch => self.rush_set_touch(ui),
                Cat::Graphics => self.rush_set_graphics(ui),
                Cat::Account => self.rush_set_account(ui),
                Cat::Storage => self.rush_set_storage(ui),
                Cat::Support => rush_set_support(ui),
                Cat::Help => self.rush_set_help(ui),
                Cat::About => self.rush_set_about(ui),
            },
        );
        if leave {
            haptic(HapticKind::Tick);
            self.rush.settings.back();
        }
    }

    /// A row that opens its options underneath. Returns the option picked.
    fn rush_choice(&mut self, ui: &mut Ui, key: &'static str, title: &str, sub: &str, options: &[&str], sel: usize, last: bool) -> Option<usize> {
        let open = self.rush.settings.expanded == Some(key);
        if kit::row(ui, None, title, sub, Trail::Value(options.get(sel).copied().unwrap_or("")), last && !open).clicked() {
            self.rush.settings.expanded = if open { None } else { Some(key) };
        }
        let mut out = None;
        if open {
            for (i, o) in options.iter().enumerate() {
                let r = ui.scope(|ui| {
                    ui.add_space(0.0);
                    kit::row(ui, Some((if i == sel { "point-filled" } else { "point" }, Color32::TRANSPARENT)), o, "", Trail::Check(i == sel), last && i + 1 == options.len())
                });
                if r.inner.clicked() {
                    out = Some(i);
                    self.rush.settings.expanded = None;
                }
            }
        }
        out
    }

    fn rush_set_general(&mut self, ui: &mut Ui) {
        let mode = self.rush.mode;
        kit::group(ui, "How you build", mode.blurb(), |ui| {
            for (i, m) in [EditorMode::Easy, EditorMode::Pro].into_iter().enumerate() {
                if kit::row(ui, None, m.label(), "", Trail::Check(mode == m), i == 1).clicked() && mode != m {
                    self.rush_set_mode(m);
                }
            }
        });
        kit::group(ui, "Getting started", "Setting up again keeps your projects.", |ui| {
            if kit::row(ui, None, "Introduction", "The four pages from the first start", Trail::Chevron, false).clicked() {
                self.rush.onboarding.open();
            }
            if self.rush.academy.active.is_some() && kit::row(ui, None, "Stop the current lesson", "Hides the lesson card in the editor", Trail::None, false).clicked() {
                self.rush.academy.active = None;
            }
            if kit::row(ui, None, "Set up RushStudio again", "Theme, layout and performance", Trail::Chevron, true).clicked() {
                self.ui.setup_open = true;
            }
        });
    }

    fn rush_set_appearance(&mut self, ui: &mut Ui) {
        let themes = [("Dark", rustudio_addons::builtins::RUSH_DARK_THEME_ID), ("Light", rustudio_addons::builtins::RUSH_LIGHT_THEME_ID)];
        let now = rs::addon_ui_theme();
        kit::label(ui, "Theme", t::TYPE_LABEL, W::Semibold, t::text_dim());
        ui.add_space(8.0);
        let w = ui.available_width();
        let cw = ((w - 12.0) * 0.5).min(230.0);
        let mut pick = None;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            for (name, id) in themes {
                let on = now == id;
                let resp = kit::pressable(ui, vec2(cw, 132.0), name, |ui, r, _| theme_card(ui, r, name, on));
                if resp.clicked() && !on {
                    pick = Some(id);
                }
            }
        });
        if let Some(id) = pick {
            haptic(HapticKind::Click);
            crate::addons::select_ui_theme(id);
            rustudio_engine::theme::apply(ui.ctx());
        }
        ui.add_space(26.0);
        kit::label(ui, "Text size", t::TYPE_LABEL, W::Semibold, t::text_dim());
        ui.add_space(8.0);
        let base = crate::studio_ui::default_ui_zoom();
        let names: Vec<&str> = TEXT.iter().map(|x| x.0).collect();
        let sel = (0..TEXT.len()).min_by(|&a, &b| (TEXT[a].1 * base - self.ui.zoom).abs().total_cmp(&(TEXT[b].1 * base - self.ui.zoom).abs())).unwrap_or(1);
        if let Some(i) = kit::segmented(ui, Id::new("rush_text_size"), &names, sel, w, 46.0) {
            self.ui.zoom = (TEXT[i].1 * base).clamp(0.6, 1.6);
            self.ui.layout_dirty = true;
        }
        ui.add_space(26.0);
        let pref = motion::preference();
        let opts = [MotionPref::System, MotionPref::Full, MotionPref::Reduced];
        kit::group(ui, "Comfort", "Reduced motion swaps slides and bounces for short fades.", |ui| {
            let names = ["Follow the phone", "Full", "Reduced"];
            if let Some(i) = self.rush_choice(ui, "motion", "Motion", "", &names, opts.iter().position(|o| *o == pref).unwrap_or(0), false) {
                motion::set_preference(opts[i]);
            }
            let solid = kit::reduce_transparency();
            if kit::row(ui, None, "Reduce transparency", "Solid bars and sheets", Trail::Switch(solid), false).clicked() {
                kit::set_reduce_transparency(!solid);
            }
            let more = kit::more_contrast();
            if kit::row(ui, None, "Increase contrast", "Outlines around buttons and cards", Trail::Switch(more), true).clicked() {
                kit::set_more_contrast(!more);
            }
        });
    }

    fn rush_set_editor(&mut self, ui: &mut Ui) {
        kit::group(ui, "Screen", "The editor has more room sideways. An orientation you pick here always wins.", |ui| {
            let on = self.rush.landscape_editor;
            if kit::row(ui, None, "Turn sideways to edit", "", Trail::Switch(on), false).clicked() {
                self.rush_set_landscape_editor(!on);
            }
            let names = ["Automatic", "Landscape", "Portrait", "Locked as it is"];
            if let Some(i) = self.rush_choice(ui, "orientation", "Orientation", "", &names, rs::rotation_lock_mode() as usize, true) {
                rs::set_rotation_lock_mode(i as u8);
                android_bridge::set_orientation(i as u8);
            }
        });
        kit::group(ui, "Controls on screen", "The custom layout lets you place every button yourself from the editor's menu.", |ui| {
            let custom = super::shell::custom_layout();
            if kit::row(ui, None, "RushStudio controls", "Made for Easy and Pro", Trail::Check(!custom), false).clicked() {
                super::shell::set_custom_layout(false);
            }
            if kit::row(ui, None, "My own layout", "Buttons where you put them", Trail::Check(custom), true).clicked() {
                super::shell::set_custom_layout(true);
            }
        });
        kit::group(ui, "Saving", "Projects save when you tap Save, play, or leave the editor. A recovery copy is kept in between.", |ui| {
            let on = crate::studio_settings::auto_recovery_enabled();
            if kit::row(ui, None, "Recovery copies", &format!("Every {} min while you edit", crate::studio_settings::auto_recovery_interval_minutes()), Trail::Switch(on), false).clicked() {
                crate::studio_settings::set("Studio", "Auto-Recovery Enabled", crate::studio_settings::Val::Bool(!on));
                crate::studio_settings::flush();
            }
            if kit::row(ui, None, "Recover unsaved work", "", Trail::Chevron, true).clicked() {
                self.autosave.open_browser();
            }
        });
        kit::group(ui, "Everything else", "", |ui| {
            if kit::row(ui, None, "All editor settings", "Scripts, camera, physics, plugins", Trail::Chevron, true).clicked() {
                self.ui.studio_settings.open = true;
            }
        });
    }

    fn rush_save_touch(&mut self) {
        android_bridge::save_mobile_layout(&self.mobile_ui.layout);
    }

    fn rush_set_touch(&mut self, ui: &mut Ui) {
        kit::group(ui, "Touch", "", |ui| {
            let on = self.mobile_ui.layout.haptics_enabled;
            if kit::row(ui, None, "Vibration", "A light tap when something reacts", Trail::Switch(on), false).clicked() {
                self.mobile_ui.layout.haptics_enabled = !on;
                android_bridge::set_haptics_enabled(!on);
                haptic(HapticKind::Click);
                self.rush_save_touch();
            }
            let on = self.mobile_ui.layout.double_tap_focus;
            if kit::row(ui, None, "Double tap to focus", "Flies the camera to a part", Trail::Switch(on), false).clicked() {
                self.mobile_ui.layout.double_tap_focus = !on;
                self.rush_save_touch();
            }
            let on = self.mobile_ui.layout.long_press_menu;
            if kit::row(ui, None, "Hold for quick actions", "On a part or empty space", Trail::Switch(on), true).clicked() {
                self.mobile_ui.layout.long_press_menu = !on;
                self.rush_save_touch();
            }
        });
        let mut v = rs::camera_sensitivity();
        kit::group(ui, "Camera", "", |ui| {
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                ui.add_space(16.0);
                kit::label(ui, "Look speed", t::TYPE_BODY + 0.5, W::Medium, t::text());
            });
            ui.horizontal(|ui| {
                ui.add_space(12.0);
                let w = ui.available_width() - 74.0;
                if kit::slider(ui, Id::new("rush_look"), &mut v, 0.25, 3.0, 0.05, w).changed() {
                    rs::set_float("camera_sensitivity", v, 1.0, 0.1, 10.0);
                }
                kit::label(ui, &format!("{v:.2}x"), t::TYPE_BODY, W::Regular, t::text_dim());
            });
            ui.add_space(6.0);
            let inv = rs::camera_invert_y();
            if kit::row(ui, None, "Invert up and down", "", Trail::Switch(inv), true).clicked() {
                rs::set_bool("camera_invert_y", !inv);
            }
        });
        kit::group(ui, "Precision", "", |ui| {
            let vm = rs::virtual_mouse_enabled();
            if kit::row(ui, None, "Virtual mouse", "A touchpad and pointer for exact clicks", Trail::Switch(vm), true).clicked() {
                rs::set_virtual_mouse_enabled(!vm);
                if !vm {
                    self.virtual_mouse.expand();
                }
            }
        });
    }

    fn rush_set_graphics(&mut self, ui: &mut Ui) {
        let auto = rs::performance_value("quality") == "automatic";
        kit::group(ui, "", "Automatic lowers detail when the phone runs warm or slow, and brings it back after.", |ui| {
            if kit::row(ui, None, "Automatic quality", "", Trail::Switch(auto), true).clicked() {
                rs::set_choice("quality", if auto { "manual" } else { "automatic" }, "");
            }
        });
        kit::group(ui, "", "For a phone that struggles. Automatic does this by itself when games run slowly, and makes the picture sharper when the phone has power to spare.", |ui| {
            let rs::OptKind::Choice(items) = rs::opt("lighter").kind else { return };
            let names: Vec<&str> = items.iter().map(|x| x.1).collect();
            let now = match (rs::performance_value("lighter"), rs::sharpness_step()) {
                ("auto", 1) => "Sharper on this phone",
                ("auto", -2..=-1) => "Lighter on this phone",
                _ => "Fewer pixels, simpler light",
            };
            if let Some(k) = self.rush_choice(ui, "lighter", "Lighter graphics", now, &names, rs::performance_choice("lighter"), true) {
                rs::set_choice("lighter", items[k].0, "auto");
            }
        });
        let rows: [(&'static str, &str, &str); 7] = [
            ("resolution", "3D sharpness", "The biggest effect on speed"),
            ("detail", "Shading", ""),
            ("shadows", "Shadows", ""),
            ("grass", "Grass", ""),
            ("bloom", "Glow", ""),
            ("ssao", "Soft corners", "Shade where surfaces meet"),
            ("fps", "Frame rate limit", "Lower saves battery"),
        ];
        kit::group(ui, "Detail", if auto { "Automatic may go below these." } else { "" }, |ui| {
            for (i, (key, title, sub)) in rows.iter().enumerate() {
                let rs::OptKind::Choice(items) = rs::opt(key).kind else { continue };
                let names: Vec<&str> = items.iter().map(|x| x.1).collect();
                if let Some(k) = self.rush_choice(ui, key, title, sub, &names, rs::performance_choice(key), i + 1 == rows.len()) {
                    rs::set_choice(key, items[k].0, "");
                }
            }
        });
    }

    fn rush_set_account(&mut self, ui: &mut Ui) {
        let signed = self.game.account.signed_in();
        let who = self.game.account.names().map(|(_, d)| d).unwrap_or_else(|| "Signed in".into());
        kit::group(ui, "Roblox", "You approve sign-in on roblox.com. RushStudio never asks for your password.", |ui| {
            let (title, sub) = if signed { (who.as_str(), "Manage or sign out") } else { ("Sign in to Roblox", "Open and publish your experiences") };
            let r = kit::row(ui, Some(("user", t::accent())), title, sub, Trail::Chevron, true);
            self.ui_rects.insert("account", r.rect);
            if r.clicked() {
                self.game.account.open = !self.game.account.open;
            }
        });
        kit::group(ui, "Without an account", "", |ui| {
            for (i, x) in ["Make and play games on this phone", "Use every RushStudio template", "Export .rbxl files"].into_iter().enumerate() {
                ui.add_enabled_ui(true, |ui| kit::row(ui, Some(("check", t::success().gamma_multiply(0.8))), x, "", Trail::None, i == 2));
            }
        });
    }

    fn rush_set_storage(&mut self, ui: &mut Ui) {
        let root = library::root();
        let sizes = *self.rush.settings.sizes.get_or_insert_with(|| Sizes {
            projects: library::list(&root).iter().map(|p| p.size).sum(),
            backups: library::folder_size(&root.join(".backups")),
            trash: library::folder_size(&root.join(".trash")),
            cache: library::folder_size(&rustudio_core::assets::cache_dir()),
        });
        let n = self.rush.library.items.len();
        let parts = [("Projects", sizes.projects, t::accent()), ("Earlier versions", sizes.backups, t::success()), ("Recently deleted", sizes.trash, t::danger()), ("Downloads", sizes.cache, t::warning())];
        let total: u64 = parts.iter().map(|p| p.1).sum();
        let w = ui.available_width();
        let (r, _) = ui.allocate_exact_size(vec2(w, 96.0), Sense::hover());
        let p = ui.painter();
        p.rect_filled(r, t::radius(20), t::surface());
        kit::text(p, pos2(r.left() + 18.0, r.top() + 28.0), Align2::LEFT_CENTER, &library::size_text(total), 24.0, W::Bold, t::text());
        kit::text(p, pos2(r.right() - 18.0, r.top() + 29.0), Align2::RIGHT_CENTER, "used by RushStudio", t::TYPE_LABEL, W::Regular, t::text_dim());
        let bar = Rect::from_min_max(pos2(r.left() + 18.0, r.top() + 56.0), pos2(r.right() - 18.0, r.top() + 72.0));
        p.rect_filled(bar, t::radius(5), t::elevated());
        let mut x = bar.left();
        for (_, size, c) in parts {
            let sw = bar.width() * size as f32 / total.max(1) as f32;
            if sw > 1.5 {
                p.rect_filled(Rect::from_min_size(pos2(x, bar.top()), vec2((sw - 2.0).max(1.5), bar.height())), t::radius(4), c);
            }
            x += sw;
        }
        ui.add_space(18.0);
        kit::group(ui, "", "Downloads are meshes, textures and sounds from Roblox. They come back when a place needs them.", |ui| {
            let count = if n == 1 { "1 project".to_string() } else { format!("{n} projects") };
            kit::row(ui, Some(("folder", parts[0].2)), "Projects", &count, Trail::Value(&library::size_text(sizes.projects)), false);
            kit::row(ui, Some(("history", parts[1].2)), "Earlier versions", "Up to 10 for each project", Trail::Value(&library::size_text(sizes.backups)), false);
            if self.rush_clear_row(ui, "trash", ("trash", parts[2].2), "Recently deleted", sizes.trash, "Removes them for good", false) {
                let _ = std::fs::remove_dir_all(root.join(".trash"));
                self.rush.library.refresh();
                self.rush.undo_delete = None;
            }
            if self.rush_clear_row(ui, "cache", ("cloud-download", parts[3].2), "Downloads", sizes.cache, "Frees the space", true) {
                clear_downloads();
            }
        });
        self.rush_copies_settings(ui);
    }

    /// A size with a Clear that asks once more. True when confirmed.
    fn rush_clear_row(&mut self, ui: &mut Ui, key: &'static str, icon: (&str, Color32), title: &str, size: u64, what: &str, last: bool) -> bool {
        let asking = self.rush.settings.confirm == Some(key);
        let sub = if asking { what } else { "" };
        let mut done = false;
        if kit::row(ui, Some(icon), title, sub, Trail::Value(&library::size_text(size)), last && !asking).clicked() && size > 0 {
            self.rush.settings.confirm = if asking { None } else { Some(key) };
        }
        if asking {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.add_space(12.0);
                let w = (ui.available_width() - 22.0) * 0.5;
                if kit::button_h(ui, vec2(w, 44.0), None, "Clear", Kind::Danger).clicked() {
                    haptic(HapticKind::Heavy);
                    self.rush.settings.confirm = None;
                    self.rush.settings.sizes = None;
                    done = true;
                }
                if kit::button_h(ui, vec2(w, 44.0), None, "Keep", Kind::Quiet).clicked() {
                    self.rush.settings.confirm = None;
                }
            });
            ui.add_space(12.0);
        }
        done
    }

    fn rush_set_help(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        let w = ui.available_width();
        if contact::version_url().is_some() {
            contact::check(&ctx, false);
            let have = format!("Version {} (build {})", env!("CARGO_PKG_VERSION"), contact::build_number());
            let auto = contact::auto();
            let newer = contact::newer(true);
            let foot = if newer.as_ref().is_some_and(|r| r.page.is_empty() && r.file.is_none()) {
                "The download isn't out yet. It will show up here."
            } else {
                "RushStudio looks once a day. It downloads and installs only after you tap Update, and your games stay."
            };
            kit::group(ui, "New versions", foot, |ui| {
                if let Some(r) = newer {
                    let sub = if r.notes.is_empty() { have.as_str() } else { r.notes.as_str() };
                    if self.rush_update_rows(ui, &r, false).is_some() {
                    } else if r.page.is_empty() {
                        kit::row(ui, Some(("sparkles", t::accent())), &format!("Version {} is coming", r.name()), sub, Trail::None, false);
                    } else if kit::row(ui, Some(("download", t::accent())), &format!("Get version {}", r.name()), sub, Trail::Chevron, false).clicked() {
                        open_place(ui, &r.page);
                    }
                } else {
                    let look = contact::look();
                    let (title, icon) = match look {
                        contact::Look::Asking => ("Looking...", "refresh"),
                        contact::Look::Failed => ("Couldn't look just now", "wifi-off"),
                        contact::Look::Known(_) => ("You have the newest version", "circle-check"),
                        contact::Look::Idle => ("Look for a newer version", "refresh"),
                    };
                    if kit::row(ui, Some((icon, t::accent())), title, &have, Trail::Value(if look == contact::Look::Asking { "" } else { "Look now" }), false).clicked() {
                        haptic(HapticKind::Tick);
                        contact::check(&ctx, true);
                    }
                }
                if kit::row(ui, None, "Tell me about new versions", "", Trail::Switch(auto), true).clicked() {
                    contact::set_auto(!auto);
                }
            });
        }
        super::notices::group(ui);
        if super::news::url().is_some() {
            kit::group(ui, "News", "New videos and updates from Rushverse, on Home. Looking for them sends nothing about you.", |ui| {
                let on = super::news::on();
                if kit::row(ui, None, "Show news on Home", "", Trail::Switch(on), true).clicked() {
                    super::news::set_on(!on);
                }
            });
        }
        if count::url().is_some() {
            kit::group(ui, "User count", count::WORDS, |ui| {
                let on = count::on();
                if kit::row(ui, None, "Count me", "", Trail::Switch(on), true).clicked() {
                    count::set_on(!on);
                }
            });
        }
        if contact::problem_url().is_none() {
            return;
        }
        let graphics = rustudio_core::log::gpu_name();
        let facts = contact::phone_facts(&graphics);
        let p = &mut self.rush.settings.problem;
        ui.horizontal(|ui| {
            ui.add_space(16.0);
            kit::label(ui, "Report a problem", t::TYPE_LABEL, W::Semibold, t::text_dim());
        });
        ui.add_space(4.0);
        if p.state() == contact::Sending::Sent {
            kit::group(ui, "", "", |ui| {
                kit::row(ui, Some(("circle-check", t::success().gamma_multiply(0.8))), "Sent. Thank you!", "It helps make RushStudio better.", Trail::None, true);
            });
            if kit::button(ui, w, None, "Report something else", Kind::Quiet).clicked() {
                *p = Default::default();
            }
            return;
        }
        let going = p.state() == contact::Sending::Going;
        ui.add_enabled_ui(!going, |ui| {
            kit::text_area(ui, "rush_problem", "What happened, and what were you doing?", &mut p.words, 5, contact::LONGEST);
        });
        ui.add_space(16.0);
        kit::group(ui, "Goes with it", "Only what you see here is sent. Not your name, your account or your games.", |ui| {
            let with = !p.without_phone;
            if kit::row(ui, None, "Say which phone this is", "", Trail::Switch(with), true).clicked() {
                p.without_phone = with;
            }
            if with {
                let all = facts.iter().map(|(k, v)| format!("{k}: {v}")).collect::<Vec<_>>().join("\n");
                ui.horizontal_top(|ui| {
                    ui.add_space(16.0);
                    ui.vertical(|ui| {
                        ui.set_width(w - 32.0);
                        kit::label(ui, &all, t::TYPE_LABEL + 1.0, W::Regular, t::text_dim());
                    });
                });
                ui.add_space(14.0);
            }
        });
        if p.state() == contact::Sending::Failed {
            kit::label(ui, "That didn't send. Check your internet and try again. Your words are still here.", t::TYPE_LABEL, W::Medium, t::danger());
            ui.add_space(12.0);
        } else if p.state() == contact::Sending::TooMany {
            kit::label(ui, "That's enough reports for now. Try again a bit later. Your words are still here.", t::TYPE_LABEL, W::Medium, t::danger());
            ui.add_space(12.0);
        }
        ui.add_enabled_ui(!going && !p.words.trim().is_empty(), |ui| {
            if kit::button(ui, w, Some("send"), if going { "Sending..." } else { "Send" }, Kind::Primary).clicked() {
                haptic(HapticKind::Click);
                p.send(&ctx, &facts);
            }
        });
    }

    fn rush_set_about(&mut self, ui: &mut Ui) {
        use rustudio_core::branding as b;
        let w = ui.available_width();
        let (r, _) = ui.allocate_exact_size(vec2(w, 150.0), Sense::hover());
        crate::icons::paint_logo(ui.painter(), Rect::from_center_size(pos2(r.center().x, r.top() + 46.0), vec2(84.0, 84.0)));
        kit::text(ui.painter(), pos2(r.center().x, r.top() + 108.0), Align2::CENTER_CENTER, b::PRODUCT_NAME, t::TYPE_TITLE, W::Bold, t::text());
        kit::text(ui.painter(), pos2(r.center().x, r.top() + 131.0), Align2::CENTER_CENTER, &format!("Version {} (build {}) by {}", env!("CARGO_PKG_VERSION"), include_str!("../../tools/android/.build-number").trim(), b::BRAND), t::TYPE_LABEL, W::Regular, t::text_dim());
        ui.add_space(20.0);
        kit::label(ui, b::DISCLAIMER, t::TYPE_CAPTION, W::Regular, t::text_dim());
        ui.add_space(24.0);
        if licences::line(ui, "Licences", "chevron-right").clicked() {
            haptic(HapticKind::Tick);
            self.rush.settings.licences = true;
        }
    }
}

/// Where Rushverse is. Following is all it asks: nothing is sold here.
pub(crate) const PLACES: [(&str, &str, &str, Color32, &str); 2] = {
    use rustudio_core::branding as b;
    [
        ("YouTube", "Videos from Rushverse", "brand-youtube-filled", Color32::from_rgb(214, 40, 40), b::YOUTUBE_URL),
        ("Instagram", b::INSTAGRAM_NAME, "brand-instagram", Color32::from_rgb(196, 48, 128), b::INSTAGRAM_URL),
    ]
};

pub(crate) fn open_place(ui: &Ui, url: &str) {
    haptic(HapticKind::Tick);
    ui.ctx().open_url(egui::OpenUrl::new_tab(url));
}

fn rush_set_support(ui: &mut Ui) {
    kit::group(ui, "", "RushStudio is free. If it helps you, following Rushverse helps it grow. These open in their own app, or in your browser.", |ui| {
        for (i, (name, sub, icon, color, url)) in PLACES.into_iter().enumerate() {
            if kit::row(ui, Some((icon, color)), name, sub, Trail::Chevron, i + 1 == PLACES.len()).clicked() {
                open_place(ui, url);
            }
        }
    });
}

/// Removes downloaded Roblox files. Pictures of projects live elsewhere and
/// stay.
fn clear_downloads() {
    let dir = rustudio_core::assets::cache_dir();
    for e in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
        let p = e.path();
        if p.file_name().is_some_and(|n| n == "recent-previews") {
            continue;
        }
        let _ = if p.is_dir() { std::fs::remove_dir_all(&p) } else { std::fs::remove_file(&p) };
    }
}

fn theme_card(ui: &mut Ui, r: Rect, name: &str, on: bool) {
    let dark = name == "Dark";
    let (bg, card, ink) = if dark {
        (Color32::from_rgb(11, 12, 15), Color32::from_rgb(34, 37, 44), Color32::from_rgb(245, 246, 248))
    } else {
        (Color32::from_rgb(232, 235, 242), Color32::WHITE, Color32::from_rgb(20, 23, 30))
    };
    let p = ui.painter();
    p.rect_filled(r, t::radius(20), bg);
    let q = Rect::from_min_size(r.min + vec2(14.0, 14.0), vec2(r.width() - 28.0, 56.0));
    p.rect_filled(q, t::radius(12), card);
    p.rect_filled(Rect::from_min_size(q.min + vec2(10.0, 12.0), vec2(q.width() * 0.45, 8.0)), t::radius(4), ink.gamma_multiply(0.85));
    p.rect_filled(Rect::from_min_size(q.min + vec2(10.0, 30.0), vec2(q.width() * 0.66, 6.0)), t::radius(3), ink.gamma_multiply(0.35));
    p.rect_filled(Rect::from_min_size(pos2(q.right() - 34.0, q.top() + 14.0), vec2(24.0, 24.0)), t::radius(8), Color32::from_rgb(45, 105, 255));
    kit::text(p, pos2(r.left() + 16.0, r.bottom() - 28.0), Align2::LEFT_CENTER, name, t::TYPE_BODY + 1.0, W::Semibold, ink);
    let k = motion::fade(ui.ctx(), Id::new(("rush_theme_card", name)), on);
    p.rect_stroke(r, t::radius(20), egui::Stroke::new(3.0, t::accent_ink().gamma_multiply(k)), egui::StrokeKind::Inside);
    if k > 0.0 {
        let c = pos2(r.right() - 26.0, r.bottom() - 28.0);
        p.circle_filled(c, 11.0 * k, t::accent());
        ti::paint(p, Rect::from_center_size(c, vec2(14.0, 14.0) * k), "check", t::on_accent());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_category_has_words_and_an_icon() {
        for c in Cat::ALL {
            assert!(!c.label().is_empty() && !c.sub().is_empty());
            assert!(ti::has(c.icon().0), "{} icon", c.label());
            assert_eq!(Cat::parse(c.label()), c.shown().then_some(c));
            // White on the icon tile stays readable.
            assert!(t::contrast_ratio(Color32::WHITE, c.icon().1) >= 3.0, "{}", c.label());
        }
    }

    #[test]
    fn back_leaves_a_category_once() {
        let mut s = SettingsState { cat: None, open: false, expanded: None, confirm: None, sizes: None, problem: Default::default(), licences: false };
        assert!(!s.back());
        s.show(Cat::Graphics);
        assert!(s.back() && !s.back());
    }
}
