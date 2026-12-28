//! The RushStudio home: five tabs (Home, Projects, Templates, Learn,
//! Settings) under a floating tab bar in portrait and beside a rail in
//! landscape. Replaces the mobile start page; Roblox places, sign-in and
//! template downloads keep using the start page's own machinery.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use egui::{pos2, vec2, Align2, Color32, CornerRadius, Id, Rect, Sense, Stroke, StrokeKind, Ui, Vec2};
use rustudio_account::ExperienceSource;
use rustudio_engine::{theme, ti};

use super::{Do, Editor};
use crate::android_bridge::{haptic, HapticKind};
use crate::rush::kit::{self, Glass, Kind, Trail, W};
use crate::rush::library::{self, Project};
use crate::rush::motion::{self, Spring};
use crate::rush::templates::{Difficulty, Genre};
use crate::rush::{academy, copies, news, onboarding, tokens as t, EditorMode, RushTemplate};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum HomeTab {
    #[default]
    Home,
    Projects,
    Templates,
    Learn,
    Settings,
}

impl HomeTab {
    pub const ALL: [HomeTab; 5] = [HomeTab::Home, HomeTab::Projects, HomeTab::Templates, HomeTab::Learn, HomeTab::Settings];
    fn label(self) -> &'static str {
        match self {
            Self::Home => "Home",
            Self::Projects => "Projects",
            Self::Templates => "Templates",
            Self::Learn => "Learn",
            Self::Settings => "Settings",
        }
    }
    fn icon(self) -> &'static str {
        match self {
            Self::Home => "home",
            Self::Projects => "folder",
            Self::Templates => "layout-grid",
            Self::Learn => "school",
            Self::Settings => "settings",
        }
    }
    pub fn parse(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|t| t.label().eq_ignore_ascii_case(s))
    }
}

/// What the home sheet is about.
#[derive(Debug, Clone, PartialEq)]
pub enum HomeSheet {
    Project(PathBuf),
    Rename(PathBuf, String, Option<String>),
    Backups(PathBuf),
    Delete(PathBuf),
    Template(RushTemplate, String),
    Trash,
    Lesson(usize),
    News,
}

pub struct HomeState {
    pub tab: HomeTab,
    pub sheet: Option<HomeSheet>,
    pub sheet_open: bool,
    genre: usize,
    place: usize,
    search: String,
    roblox_templates: bool,
}

impl Default for HomeState {
    fn default() -> Self {
        // Scripted screenshots can open on a tab.
        let tab = std::env::var("RUSH_HOME_TAB").ok().and_then(|s| HomeTab::parse(&s)).unwrap_or_default();
        Self { tab, sheet: None, sheet_open: false, genre: 0, place: 0, search: String::new(), roblox_templates: false }
    }
}

impl HomeState {
    #[cfg(not(any(target_os = "android", target_arch = "wasm32")))]
    pub(crate) fn on_roblox(&mut self) {
        self.place = 1;
    }
    pub fn show(&mut self, s: HomeSheet) {
        self.sheet = Some(s);
        self.sheet_open = true;
    }
}

/// Room around the page for the system bars and the tab bar.
#[derive(Clone, Copy)]
struct Room {
    top: f32,
    bottom: f32,
    pad: f32,
    wide: bool,
}

const SCRIM: Color32 = Color32::from_rgb(8, 10, 14);

// ── Pictures ─────────────────────────────────────────────────────────────────

fn template_jpg(tpl: RushTemplate) -> &'static [u8] {
    macro_rules! pic {
        ($f:literal) => {
            include_bytes!(concat!("../../assets/rush/templates/", $f, ".jpg"))
        };
    }
    match tpl {
        RushTemplate::Baseplate => pic!("baseplate"),
        RushTemplate::Obby => pic!("obby"),
        RushTemplate::TowerObby => pic!("tower-obby"),
        RushTemplate::Tycoon => pic!("tycoon"),
        RushTemplate::Simulator => pic!("simulator"),
        RushTemplate::Racing => pic!("racing"),
        RushTemplate::Survival => pic!("survival"),
        RushTemplate::Parkour => pic!("parkour"),
        RushTemplate::Showcase => pic!("showcase"),
        RushTemplate::OpenWorld => pic!("open-world"),
        RushTemplate::Clicker => pic!("clicker"),
        RushTemplate::Collect => pic!("collect"),
        RushTemplate::Grow => pic!("grow"),
        RushTemplate::TowerDefense => pic!("tower-defense"),
        RushTemplate::Horror => pic!("horror"),
        RushTemplate::Arena => pic!("arena"),
    }
}

/// A template's picture: a render of the template itself.
pub fn template_picture(ctx: &egui::Context, tpl: RushTemplate) -> (egui::TextureId, Vec2) {
    let id = Id::new(("rush_template_picture", tpl.slug()));
    if let Some(h) = ctx.data(|d| d.get_temp::<egui::TextureHandle>(id)) {
        return (h.id(), h.size_vec2());
    }
    let img = image::load_from_memory(template_jpg(tpl)).map(|i| i.to_rgb8()).unwrap_or_else(|_| image::RgbImage::from_pixel(3, 2, image::Rgb([40, 44, 54])));
    let size = [img.width() as usize, img.height() as usize];
    let h = ctx.load_texture(tpl.slug(), egui::ColorImage::from_rgb(size, img.as_raw()), egui::TextureOptions::LINEAR);
    let out = (h.id(), h.size_vec2());
    ctx.data_mut(|d| d.insert_temp(id, h));
    out
}

/// Fills `r` with a picture, cropped to fit, with rounded corners.
pub(crate) fn picture(p: &egui::Painter, r: Rect, cr: CornerRadius, (id, size): (egui::TextureId, Vec2), shift: f32) {
    let (rw, iw) = (r.width() / r.height().max(1.0), size.x / size.y.max(1.0));
    let uv = if iw > rw {
        let k = rw / iw;
        let x = ((1.0 - k) * 0.5 + shift).clamp(0.0, 1.0 - k);
        Rect::from_min_max(pos2(x, 0.0), pos2(x + k, 1.0))
    } else {
        let k = iw / rw;
        Rect::from_min_max(pos2(0.0, (1.0 - k) * 0.5), pos2(1.0, (1.0 + k) * 0.5))
    };
    p.add(egui::epaint::RectShape::filled(r, cr, Color32::WHITE).with_texture(id, uv));
}

/// Darkens the foot of a picture so words on it stay readable.
fn foot_scrim(p: &egui::Painter, r: Rect, radius: u8, h: f32, strength: f32) {
    let h = h.min(r.height());
    let body = Rect::from_min_max(pos2(r.left(), r.bottom() - h), pos2(r.right(), r.bottom() - radius as f32));
    let dark = SCRIM.gamma_multiply(strength);
    kit::scroll_edge(p, body, false, dark);
    p.rect_filled(Rect::from_min_max(pos2(r.left(), body.bottom()), r.max), CornerRadius { nw: 0, ne: 0, sw: radius, se: radius }, dark);
}

fn pill(p: &egui::Painter, at: egui::Pos2, words: &str, ink: Color32, bg: Color32) -> Rect {
    let g = kit::galley(p, words, t::TYPE_CAPTION, W::Semibold, ink, f32::INFINITY, 1);
    let r = Rect::from_min_size(at, g.size() + vec2(18.0, 8.0));
    p.rect_filled(r, CornerRadius::same(255), bg);
    p.galley(r.min + vec2(9.0, 4.0), g, ink);
    r
}

fn level_color(d: Difficulty) -> Color32 {
    match d {
        Difficulty::Beginner => t::success(),
        Difficulty::Intermediate => t::warning(),
        Difficulty::Advanced => t::danger(),
    }
}

/// A heading with an optional link on the right. True when the link is tapped.
fn section(ui: &mut Ui, title: &str, link: Option<&str>) -> bool {
    let mut hit = false;
    let h = 44.0;
    ui.horizontal(|ui| {
        ui.set_height(h);
        let w = ui.available_width();
        let (r, _) = ui.allocate_exact_size(vec2(w - if link.is_some() { 74.0 } else { 0.0 }, h), Sense::hover());
        // A long title gets a little smaller before it loses words.
        let size = kit::fit_size(ui.painter(), title, t::TYPE_TITLE, W::Bold, r.width());
        kit::text_in(ui.painter(), r.left_center(), Align2::LEFT_CENTER, title, size, W::Bold, t::text(), r.width());
        if let Some(l) = link {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| hit = kit::link(ui, l).clicked());
        }
    });
    hit
}

/// A strip that scrolls sideways, running to the screen's edges.
fn strip(ui: &mut Ui, id: &str, pad: f32, h: f32, gap: f32, body: impl FnOnce(&mut Ui)) {
    let w = ui.available_width() + pad * 2.0;
    let r = Rect::from_min_size(ui.cursor().min - vec2(pad, 6.0), vec2(w, h + 12.0));
    ui.allocate_space(vec2(ui.available_width(), h));
    let mut c = ui.new_child(egui::UiBuilder::new().max_rect(r));
    c.set_clip_rect(r.intersect(ui.clip_rect()));
    c.style_mut().spacing.scroll = egui::style::ScrollStyle::floating();
    egui::ScrollArea::horizontal()
        .id_salt(("rush_strip", id))
        .auto_shrink([false, false])
        .scroll_source(egui::scroll_area::ScrollSource::ALL)
        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
        .show(&mut c, |ui| {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                ui.add_space(pad);
                ui.vertical(|ui| {
                    ui.add_space(6.0);
                    ui.horizontal_top(body);
                });
                ui.add_space(pad);
            });
        });
}

/// Lays out `n` cells in columns. `cell` draws one in the size it is given.
fn grid(ui: &mut Ui, n: usize, cols: usize, gap: f32, h: f32, mut cell: impl FnMut(&mut Ui, usize, Vec2)) {
    let w = ((ui.available_width() - gap * (cols as f32 - 1.0)) / cols as f32).floor();
    let mut i = 0;
    while i < n {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for _ in 0..cols {
                if i < n {
                    cell(ui, i, vec2(w, h));
                    i += 1;
                }
            }
        });
        ui.add_space(gap);
    }
}

impl Editor {
    /// The whole home for touch and narrow windows.
    pub(super) fn rush_start_ui(&mut self, ui: &mut Ui, screen: Rect, ins: [f32; 4], ime: f32, todo: &mut Vec<Do>) {
        let ctx = ui.ctx().clone();
        self.rush.library.ensure();
        self.rush_copies_tick();
        crate::rush::contact::check(&ctx, false);
        if let Some(r) = crate::rush::update::required() {
            egui::CentralPanel::default().frame(egui::Frame::NONE.fill(t::bg())).show(ui, |ui| {
                let full = ui.max_rect();
                let room = Rect::from_min_max(pos2(full.left() + ins[0], full.top() + ins[1]), pos2(full.right() - ins[2], full.bottom() - ins[3]));
                let mut c = ui.new_child(egui::UiBuilder::new().max_rect(room).id_salt("rush_required"));
                self.rush_required_ui(&mut c, &r, room, 24.0);
            });
            self.rush_home_note(&ctx, screen, ins, true);
            return;
        }
        let wide = screen.width() >= 680.0;
        let tab = self.rush.home.tab;
        let rail = if wide { 92.0 + ins[0] } else { 0.0 };
        egui::CentralPanel::default().frame(egui::Frame::NONE.fill(t::bg())).show(ui, |ui| {
            let full = ui.max_rect();
            let body = Rect::from_min_max(pos2(full.left() + rail, full.top()), pos2(full.right(), full.bottom() - ime));
            let room = Room {
                top: ins[1].max(8.0),
                bottom: if wide { ins[3] + 24.0 } else { ins[3] + 104.0 },
                pad: if wide { 24.0 } else if screen.width() < 380.0 { 16.0 } else { 20.0 },
                wide,
            };
            // Switching tabs cross-fades: tabs are places, not a direction.
            let fid = Id::new("rush_tab_fade");
            let last = ctx.data(|d| d.get_temp::<HomeTab>(fid));
            if last != Some(tab) {
                ctx.data_mut(|d| d.insert_temp(fid, tab));
                if last.is_some() {
                    motion::hand_off(&ctx, fid, 0.25, 0.0);
                }
            }
            let a = motion::spring(&ctx, fid, 1.0, Spring::UI);
            // The page also settles upwards by a few points as it appears.
            let rise = if motion::reduced() { 0.0 } else { (1.0 - a).clamp(0.0, 1.0) * 14.0 };
            let mut c = ui.new_child(egui::UiBuilder::new().max_rect(body.translate(vec2(0.0, rise))).id_salt(("rush_tab", tab.label())));
            c.set_clip_rect(body);
            c.multiply_opacity(a.clamp(0.0, 1.0));
            match tab {
                HomeTab::Home => self.rush_tab_home(&mut c, room, todo),
                HomeTab::Projects => self.rush_tab_projects(&mut c, room, todo),
                HomeTab::Templates => self.rush_tab_templates(&mut c, room, todo),
                HomeTab::Learn => self.rush_tab_learn(&mut c, room, todo),
                HomeTab::Settings => self.rush_settings_page(&mut c, room.top, room.bottom, room.pad, wide),
            }
        });
        if ime < 40.0 {
            self.rush_tab_bar(&ctx, screen, ins, wide);
        }
        self.rush_home_note(&ctx, screen, ins, wide);
        self.rush_home_sheet(&ctx, todo);
    }

    fn rush_tab_bar(&mut self, ctx: &egui::Context, screen: Rect, ins: [f32; 4], wide: bool) {
        let tabs = HomeTab::ALL;
        let bar = if wide {
            Rect::from_min_max(pos2(screen.left() + ins[0] + 10.0, screen.top() + ins[1].max(10.0)), pos2(screen.left() + ins[0] + 88.0, screen.bottom() - ins[3].max(10.0)))
        } else {
            let w = (screen.width() - 28.0).min(460.0);
            Rect::from_center_size(pos2(screen.center().x, screen.bottom() - ins[3].max(12.0) - 33.0), vec2(w, 66.0))
        };
        egui::Area::new(Id::new("rush_tab_bar")).order(egui::Order::Middle).fixed_pos(bar.min).constrain(false).show(ctx, |ui| {
            // Over the page, but under any window.
            if egui::containers::fit::windows_up(ctx) {
                ctx.move_to_bottom(ui.layer_id());
            } else {
                ctx.move_to_top(ui.layer_id());
            }
            ui.allocate_rect(bar, Sense::click());
            if !wide {
                // Content softens into the page before it meets the bar.
                kit::scroll_edge(ui.painter(), Rect::from_min_max(pos2(screen.left(), bar.top() - 26.0), screen.max), false, t::bg().gamma_multiply(0.92));
            }
            kit::glass(ui.painter(), bar, if wide { 26 } else { 33 }, Glass::Bar);
            let n = tabs.len() as f32;
            let sel = tabs.iter().position(|x| *x == self.rush.home.tab).unwrap_or(0);
            let x = motion::spring(ctx, Id::new("rush_tab_pill"), sel as f32, Spring::UI);
            let cell = |i: f32| {
                if wide {
                    let h = (bar.height() - 12.0) / n;
                    Rect::from_min_size(pos2(bar.left() + 6.0, bar.top() + 6.0 + h * i), vec2(bar.width() - 12.0, h))
                } else {
                    let w = (bar.width() - 12.0) / n;
                    Rect::from_min_size(pos2(bar.left() + 6.0 + w * i, bar.top() + 6.0), vec2(w, bar.height() - 12.0))
                }
            };
            ui.painter().rect_filled(cell(x).shrink(if wide { 2.0 } else { 0.0 }), t::radius(if wide { 20 } else { 27 }), t::text().gamma_multiply(0.10));
            for (i, tab) in tabs.into_iter().enumerate() {
                let r = cell(i as f32);
                let resp = ui.interact(r, Id::new(("rush_tab_item", i)), Sense::click());
                let on = i == sel;
                kit::paint_pressable(ui, r, &resp, tab.label(), |ui, r, _| {
                    let col = if on { t::accent_ink() } else { t::text().gamma_multiply(0.72) };
                    let p = ui.painter();
                    ti::paint(p, Rect::from_center_size(pos2(r.center().x, r.center().y - 9.0), Vec2::splat(23.0)), tab.icon(), col);
                    kit::text(p, pos2(r.center().x, r.center().y + 14.0), Align2::CENTER_CENTER, tab.label(), 11.0, if on { W::Semibold } else { W::Medium }, col);
                });
                if resp.clicked() && !on {
                    haptic(HapticKind::Tick);
                    self.rush.home.tab = tab;
                    self.rush.home.search.clear();
                    self.rush.settings.leave();
                    ctx.memory_mut(|m| if let Some(f) = m.focused() { m.surrender_focus(f) });
                }
            }
        });
    }

    /// A short message with an optional Undo, above the tab bar.
    fn rush_home_note(&mut self, ctx: &egui::Context, screen: Rect, ins: [f32; 4], wide: bool) {
        let live = self.rush.note.as_ref().is_some_and(|(_, at)| at.elapsed().as_secs_f32() < if self.rush.undo_delete.is_some() { 7.0 } else { 2.6 });
        let id = Id::new("rush_home_note");
        let k = motion::spring_from(ctx, id, 0.0, if live { 1.0 } else { 0.0 }, Spring::SHEET);
        let Some((words, _)) = self.rush.note.clone() else { return };
        if !live && k < 0.01 {
            self.rush.note = None;
            self.rush.undo_delete = None;
            return;
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(200));
        let undo = self.rush.undo_delete.clone();
        let g = kit::galley(&ctx.debug_painter(), &words, t::TYPE_BODY, W::Medium, t::text(), 260.0, 1);
        let w = g.size().x + 40.0 + if undo.is_some() { 66.0 } else { 0.0 };
        let y = screen.bottom() - ins[3].max(12.0) - if wide { 30.0 } else { 104.0 } + 24.0 * (1.0 - k);
        let r = Rect::from_center_size(pos2(screen.center().x, y), vec2(w, 48.0));
        egui::Area::new(id).order(egui::Order::Foreground).fixed_pos(r.min).constrain(false).show(ctx, |ui| {
            ui.multiply_opacity(k.clamp(0.0, 1.0));
            ui.allocate_rect(r, Sense::click());
            kit::glass(ui.painter(), r, 24, Glass::Thick);
            ui.painter().galley(pos2(r.left() + 20.0, r.center().y - g.size().y * 0.5), g, t::text());
            if let Some(d) = undo {
                let u = Rect::from_min_max(pos2(r.right() - 76.0, r.top()), r.max);
                let resp = ui.interact(u, id.with("undo"), Sense::click());
                kit::paint_pressable(ui, u, &resp, "Undo", |ui, r, _| {
                    kit::text(ui.painter(), r.center(), Align2::CENTER_CENTER, "Undo", t::TYPE_BODY, W::Semibold, t::accent_ink());
                });
                if resp.clicked() {
                    haptic(HapticKind::Click);
                    self.rush_undelete(&d);
                }
            }
        });
    }

    // ── Home ─────────────────────────────────────────────────────────────────

    fn rush_tab_home(&mut self, ui: &mut Ui, room: Room, todo: &mut Vec<Do>) {
        ui.style_mut().spacing.scroll = egui::style::ScrollStyle::floating();
        let full = ui.max_rect();
        egui::ScrollArea::vertical().id_salt("rush_home").auto_shrink([false, false]).scroll_source(egui::scroll_area::ScrollSource::ALL).show(ui, |ui| {
            ui.add_space(room.top + 6.0);
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                ui.add_space(room.pad);
                ui.vertical(|ui| {
                    let w = full.width() - room.pad * 2.0;
                    ui.set_width(w);
                    ui.set_max_width(w);
                    self.rush_home_head(ui, todo);
                    ui.add_space(14.0);
                    self.rush_messages(ui);
                    if room.wide {
                        ui.horizontal_top(|ui| {
                            ui.spacing_mut().item_spacing.x = 14.0;
                            let hero = (w * 0.62).floor();
                            let h = (full.height() * 0.60).clamp(210.0, 360.0);
                            self.rush_hero(ui, vec2(hero, h), todo);
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 10.0;
                                self.rush_actions(ui, vec2(w - hero - 14.0, h), true, todo);
                            });
                        });
                    } else {
                        self.rush_hero(ui, vec2(w, (w * 0.82).min(360.0)), todo);
                        ui.add_space(12.0);
                        self.rush_actions(ui, vec2(w, 92.0), false, todo);
                    }
                    ui.add_space(22.0);
                    self.rush_news(ui);
                    if self.rush.library.items.len() > 1 {
                        if section(ui, "Recent", Some("See all")) {
                            self.rush.home.tab = HomeTab::Projects;
                        }
                        let items: Vec<Project> = self.rush.library.items.iter().skip(1).take(8).cloned().collect();
                        strip(ui, "recent", room.pad, 168.0, 12.0, |ui| {
                            for p in &items {
                                self.rush_project_card(ui, p, vec2(172.0, 168.0), todo);
                            }
                        });
                        ui.add_space(26.0);
                    }
                    if section(ui, "Start from a game that plays", Some("See all")) {
                        self.rush.home.tab = HomeTab::Templates;
                    }
                    ui.add_space(2.0);
                    strip(ui, "templates", room.pad, 292.0, 12.0, |ui| {
                        for tpl in RushTemplate::ALL.into_iter().take(8) {
                            self.rush_poster(ui, tpl, vec2(226.0, 292.0));
                        }
                    });
                    ui.add_space(30.0);
                    section(ui, "How do you want to build?", None);
                    ui.add_space(4.0);
                    self.rush_mode_cards(ui);
                    ui.add_space(30.0);
                    self.rush_next_lesson(ui);
                    ui.add_space(28.0);
                    rush_support_card(ui);
                    ui.add_space(22.0);
                    kit::label(ui, rustudio_core::branding::DISCLAIMER, t::TYPE_CAPTION, W::Regular, t::text_dim());
                    ui.add_space(room.bottom);
                });
            });
        });
        // Whatever scrolls under the clock softens away.
        if room.top > 12.0 {
            kit::scroll_edge(ui.painter(), Rect::from_min_size(full.min, vec2(full.width(), room.top + 10.0)), true, t::bg());
        }
    }

    fn rush_home_head(&mut self, ui: &mut Ui, todo: &mut Vec<Do>) {
        let w = ui.available_width();
        let (r, _) = ui.allocate_exact_size(vec2(w, 48.0), Sense::hover());
        crate::icons::paint_logo(ui.painter(), Rect::from_min_size(pos2(r.left(), r.top() + 4.0), Vec2::splat(40.0)));
        kit::text(ui.painter(), pos2(r.left() + 52.0, r.center().y - 9.0), Align2::LEFT_CENTER, rustudio_core::branding::PRODUCT_NAME, 19.0, W::Bold, t::text());
        kit::text(ui.painter(), pos2(r.left() + 52.0, r.center().y + 11.0), Align2::LEFT_CENTER, "by Rushverse", t::TYPE_CAPTION, W::Regular, t::text_dim());
        // Account: a face when signed in, a quiet button otherwise.
        let signed = self.game.account.signed_in();
        let name = if signed { "Roblox account" } else { "Sign in" };
        let bw = if signed { 44.0 } else { 88.0 };
        let a = Rect::from_min_size(pos2(r.right() - bw, r.top() + 2.0), vec2(bw, 44.0));
        let resp = ui.interact(a, Id::new("rush_account"), Sense::click());
        self.ui_rects.insert("account", a);
        let head = signed.then(|| (self.game.account.active_id(), self.game.account.profile().map(|p| p.name.clone()).unwrap_or_default()));
        kit::paint_pressable(ui, a, &resp, name, |ui, a, k| match &head {
            Some((Some(uid), uname)) => {
                let c = Rect::from_center_size(a.center(), Vec2::splat(38.0));
                self.game.account.paint_head(ui, c, *uid, uname);
            }
            // Signed in, but whose face it is isn't known yet.
            Some(_) => {
                let c = Rect::from_center_size(a.center(), Vec2::splat(38.0));
                ui.painter().rect_filled(c, t::radius(255), kit::pressed_fill(t::elevated(), k));
                rustudio_engine::ti::paint(ui.painter(), c.shrink(9.0), "user", t::text());
            }
            None => {
                let c = a.shrink2(vec2(0.0, 4.0));
                ui.painter().rect_filled(c, t::radius(255), kit::pressed_fill(t::elevated(), k));
                kit::text(ui.painter(), c.center(), Align2::CENTER_CENTER, name, t::TYPE_BODY, W::Semibold, t::text());
            }
        });
        if resp.clicked() {
            haptic(HapticKind::Tick);
            todo.push(Do::Account);
        }
    }

    /// Problems and unsaved work, only when there are any.
    fn rush_messages(&mut self, ui: &mut Ui) {
        self.mobile_error_banner(ui);
        crate::rush::contact::check(ui.ctx(), false);
        if let Some(r) = crate::rush::contact::newer(false) {
            kit::group(ui, "", "", |ui| {
                let ready = !r.page.is_empty();
                let sub = if !r.notes.is_empty() { r.notes.as_str() } else if ready { "Opens in your browser" } else { "The download isn't out yet" };
                let title = format!("Version {} is {}", r.name(), if ready { "out" } else { "coming" });
                let own = self.rush_update_rows(ui, &r, true);
                if own.is_none() && kit::row(ui, Some((if ready { "download" } else { "sparkles" }, t::accent())), &title, sub, if ready { Trail::Value("Get it") } else { Trail::None }, false).clicked() && ready {
                    crate::rush::settings::open_place(ui, &r.page);
                }
                if own != Some(false) && kit::row(ui, None, if ready || own.is_some() { "Not now" } else { "Got it" }, "", Trail::None, true).clicked() {
                    haptic(HapticKind::Tick);
                    crate::rush::contact::skip(&r);
                }
            });
        }
        self.rush_copies_home(ui);
        self.rush_notices_home(ui);
        if !self.autosave.pending_recoveries.is_empty() {
            let n = self.autosave.pending_recoveries.len();
            let words = if n == 1 { "1 project has unsaved work".to_string() } else { format!("{n} projects have unsaved work") };
            kit::group(ui, "", "", |ui| {
                if kit::row(ui, Some(("history", t::warning())), &words, "RushStudio closed before it was saved.", Trail::Chevron, true).clicked() {
                    self.autosave.open_browser();
                }
            });
        }
    }

    /// The newest thing Rushverse has to say, in one card. A tap opens it, the
    /// cross puts it away until there is something newer.
    fn rush_news(&mut self, ui: &mut Ui) {
        news::check(ui.ctx());
        let Some(n) = news::newest() else { return };
        if section(ui, "News from Rushverse", (news::all().len() > 1).then_some("See all")) {
            self.rush.home.show(HomeSheet::News);
        }
        ui.add_space(4.0);
        let w = ui.available_width();
        let h = 92.0;
        let pic = news::picture(ui.ctx(), &n);
        let mut away = None;
        let resp = kit::pressable(ui, vec2(w, h), &n.title, |ui, r, k| {
            let p = ui.painter();
            p.rect_filled(r, t::radius(20), kit::pressed_fill(t::surface(), k));
            p.rect_stroke(r, t::radius(20), Stroke::new(0.75, t::border()), StrokeKind::Inside);
            let q = if pic.is_some() { Rect::from_min_size(r.min + vec2(8.0, 8.0), vec2(135.0, h - 16.0)) } else { Rect::from_min_size(r.min + vec2(14.0, 24.0), Vec2::splat(44.0)) };
            news_picture(p, q, 14, pic, &n);
            let x = Rect::from_min_size(pos2(r.right() - 44.0, r.top()), Vec2::splat(44.0));
            away = Some(x);
            ti::paint(p, Rect::from_center_size(x.center(), Vec2::splat(16.0)), "x", t::text_dim());
            let (left, room) = (q.right() + 12.0, x.left() - q.right() - 12.0);
            let g = kit::galley(p, &n.title, t::TYPE_BODY, W::Semibold, t::text(), room, 2);
            let sub = if n.text.is_empty() || g.rows.len() > 1 { n.when() } else { n.text.clone() };
            let s = kit::galley(p, &sub, t::TYPE_LABEL, W::Regular, t::text_dim(), r.right() - left - 14.0, if g.rows.len() > 1 { 1 } else { 2 });
            let y = r.center().y - (g.size().y + s.size().y + 3.0) * 0.5;
            let below = y + g.size().y + 3.0;
            p.galley(pos2(left, y), g, t::text());
            p.galley(pos2(left, below), s, t::text_dim());
        });
        if let Some(x) = away.map(|r| ui.interact(r, Id::new("rush_news_away"), Sense::click())) {
            x.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "Put this away"));
            if x.clicked() {
                haptic(HapticKind::Tick);
                news::put_away(&n);
            } else if resp.clicked() {
                if n.link.is_empty() {
                    self.rush.home.show(HomeSheet::News);
                } else {
                    crate::rush::settings::open_place(ui, &n.link);
                }
            }
        }
        ui.add_space(26.0);
    }

    /// The first thing on Home: carry on where you were, or begin.
    fn rush_hero(&mut self, ui: &mut Ui, size: Vec2, todo: &mut Vec<Do>) {
        let last = self.rush.library.items.first().cloned();
        let ctx = ui.ctx().clone();
        let (pic, title, sub, action, icon) = match &last {
            Some(p) => (
                self.file_preview(&ctx, &p.file),
                p.name.clone(),
                format!("Edited {}", library::when(p.modified, SystemTime::now()).to_lowercase()),
                "Continue",
                "player-play-filled",
            ),
            None => (
                Some(template_picture(&ctx, RushTemplate::OpenWorld)),
                "Make your first game".into(),
                "Pick a world that already plays, then change everything in it.".into(),
                "Choose a world",
                "arrow-right",
            ),
        };
        let resp = kit::pressable(ui, size, &format!("{action}: {title}"), |ui, r, _| {
            let p = ui.painter();
            let cr = t::radius(26);
            p.add(egui::Shadow { offset: [0, 10], blur: 30, spread: 0, color: Color32::from_black_alpha(if theme::is_dark() { 90 } else { 40 }) }.as_shape(r, cr));
            match pic {
                Some(pic) => picture(p, r, cr, pic, 0.0),
                None => {
                    // No picture yet: the project's initial on a deep plate.
                    p.rect_filled(r, cr, Color32::from_rgb(26, 34, 58));
                    let c = title.chars().next().unwrap_or('R').to_uppercase().to_string();
                    kit::text(p, pos2(r.right() - 20.0, r.top() + r.height() * 0.42), Align2::RIGHT_CENTER, &c, r.height() * 0.9, W::Bold, Color32::from_rgb(45, 105, 255).gamma_multiply(0.55));
                }
            }
            foot_scrim(p, r, 26, 300.0, 0.95);
            p.rect_stroke(r, cr, Stroke::new(0.75, Color32::from_white_alpha(28)), StrokeKind::Inside);
            let g = kit::galley(p, action, t::TYPE_BODY + 0.5, W::Semibold, Color32::from_rgb(14, 17, 24), f32::INFINITY, 1);
            let b = Rect::from_min_size(pos2(r.left() + 18.0, r.bottom() - 62.0), vec2(g.size().x + 52.0, 44.0));
            p.rect_filled(b, t::radius(255), Color32::WHITE);
            ti::paint(p, Rect::from_center_size(pos2(b.left() + 23.0, b.center().y), Vec2::splat(17.0)), icon, Color32::from_rgb(14, 17, 24));
            p.galley(pos2(b.left() + 37.0, b.center().y - g.size().y * 0.5), g, Color32::BLACK);
            let sub_g = kit::galley(p, &sub, t::TYPE_BODY, W::Regular, Color32::from_white_alpha(214), r.width() - 36.0, 2);
            let tg = kit::galley(p, &title, 27.0, W::Bold, Color32::WHITE, r.width() - 36.0, 1);
            let y = b.top() - 14.0 - sub_g.size().y;
            let ty = y - tg.size().y - 2.0;
            p.galley(pos2(r.left() + 18.0, y), sub_g, Color32::WHITE);
            p.galley(pos2(r.left() + 18.0, ty), tg, Color32::WHITE);
        });
        if resp.clicked() {
            haptic(HapticKind::Click);
            match last {
                Some(p) => self.rush_open_from_home(&p.file, todo),
                None => self.rush.home.tab = HomeTab::Templates,
            }
        }
        if resp.long_touched() || resp.secondary_clicked() {
            if let Some(p) = self.rush.library.items.first() {
                haptic(HapticKind::Click);
                self.rush.home.show(HomeSheet::Project(p.file.clone()));
            }
        }
    }

    fn rush_open_from_home(&mut self, file: &Path, todo: &mut Vec<Do>) {
        todo.push(Do::OpenFile(Some(file.to_path_buf())));
    }

    /// New, Import and Roblox: one filled, two quiet.
    fn rush_actions(&mut self, ui: &mut Ui, size: Vec2, stacked: bool, todo: &mut Vec<Do>) {
        let items = [("plus", "New game", "Pick a template"), ("file-import", "Import", "From a .rbxl file"), ("world", "Roblox", "Your experiences")];
        let gap = 10.0;
        let cell = if stacked { vec2(size.x, (size.y - gap * 2.0) / 3.0) } else { vec2((size.x - gap * 2.0) / 3.0, size.y) };
        let mut hit = None;
        let size = items.iter().map(|i| kit::fit_size(ui.painter(), i.1, t::TYPE_BODY + 0.5, W::Semibold, cell.x - 22.0)).fold(f32::INFINITY, f32::min);
        let mut draw = |ui: &mut Ui| {
            for (i, (icon, name, sub)) in items.into_iter().enumerate() {
                let main = i == 0;
                let resp = kit::pressable(ui, cell, name, |ui, r, k| {
                    let p = ui.painter();
                    let (bg, ink, dim) = if main { (t::accent(), t::on_accent(), t::on_accent().gamma_multiply(0.86)) } else { (t::surface(), t::text(), t::text_dim()) };
                    p.rect_filled(r, t::radius(20), kit::pressed_fill(bg, k));
                    if stacked {
                        ti::paint(p, Rect::from_center_size(pos2(r.left() + 30.0, r.center().y), Vec2::splat(25.0)), icon, ink);
                        kit::text_in(p, pos2(r.left() + 58.0, r.center().y - 9.0), Align2::LEFT_CENTER, name, t::TYPE_BODY + 1.0, W::Semibold, ink, r.width() - 68.0);
                        kit::text_in(p, pos2(r.left() + 58.0, r.center().y + 11.0), Align2::LEFT_CENTER, sub, t::TYPE_LABEL, W::Regular, dim, r.width() - 68.0);
                    } else {
                        ti::paint(p, Rect::from_center_size(pos2(r.left() + 27.0, r.top() + 29.0), Vec2::splat(26.0)), icon, ink);
                        kit::text_in(p, pos2(r.left() + 14.0, r.bottom() - 23.0), Align2::LEFT_CENTER, name, size, W::Semibold, ink, r.width() - 20.0);
                    }
                });
                if resp.clicked() {
                    hit = Some(i);
                }
            }
        };
        if stacked {
            draw(ui);
        } else {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                draw(ui);
            });
        }
        if let Some(i) = hit {
            haptic(HapticKind::Tick);
            match i {
                0 => self.rush.home.tab = HomeTab::Templates,
                1 => todo.push(Do::OpenFile(None)),
                _ => {
                    self.rush.home.tab = HomeTab::Projects;
                    self.rush.home.place = 1;
                }
            }
        }
    }

    /// Easy and Pro side by side, each showing what it looks like.
    fn rush_mode_cards(&mut self, ui: &mut Ui) {
        let w = ui.available_width();
        let gap = 12.0;
        let cw = ((w - gap) * 0.5).floor();
        let mut pick = None;
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for m in [EditorMode::Easy, EditorMode::Pro] {
                let on = self.rush.mode == m;
                let sel = motion::fade(ui.ctx(), Id::new(("rush_mode_card", m.label())), on);
                let blurb = match m {
                    EditorMode::Easy => "Big buttons, plain words, ready-made behaviors.",
                    EditorMode::Pro => "Every panel: scripts, terrain, animation, plugins.",
                };
                let g = kit::galley(ui.painter(), blurb, t::TYPE_LABEL, W::Regular, t::text_dim(), cw - 28.0, 4);
                let resp = kit::pressable(ui, vec2(cw, 156.0 + g.size().y), m.label(), |ui, r, k| {
                    let p = ui.painter();
                    p.rect_filled(r, t::radius(22), kit::pressed_fill(t::surface(), k));
                    let art = Rect::from_min_max(r.min + vec2(10.0, 10.0), pos2(r.right() - 10.0, r.top() + 104.0));
                    mode_art(p, art, m);
                    kit::text(p, pos2(r.left() + 14.0, r.top() + 124.0), Align2::LEFT_CENTER, m.label(), t::TYPE_HEADING, W::Semibold, t::text());
                    p.galley(pos2(r.left() + 14.0, r.top() + 138.0), g, t::text_dim());
                    p.rect_stroke(r, t::radius(22), Stroke::new(2.5, t::accent_ink().gamma_multiply(sel)), StrokeKind::Inside);
                    if sel > 0.01 {
                        let c = pos2(r.right() - 24.0, r.top() + 124.0);
                        p.circle_filled(c, 11.0 * sel, t::accent());
                        ti::paint(p, Rect::from_center_size(c, Vec2::splat(14.0 * sel)), "check", t::on_accent());
                    }
                });
                if resp.clicked() && !on {
                    pick = Some(m);
                }
            }
        });
        if let Some(m) = pick {
            haptic(HapticKind::Click);
            self.rush_set_mode(m);
        }
    }

    fn rush_next_lesson(&mut self, ui: &mut Ui) {
        let next = (0..academy::LESSONS.len()).find(|&i| {
            let (d, n) = self.rush.academy.progress(i);
            d < n
        });
        let Some(i) = next else { return };
        section(ui, "Next lesson", None);
        ui.add_space(4.0);
        self.rush_lesson_card(ui, i, true);
    }

    // ── Cards ────────────────────────────────────────────────────────────────

    /// A saved project: picture, name, when it changed, and its menu.
    fn rush_project_card(&mut self, ui: &mut Ui, pr: &Project, size: Vec2, todo: &mut Vec<Do>) {
        let ctx = ui.ctx().clone();
        let pic = self.file_preview(&ctx, &pr.file);
        let ph = size.y - 52.0;
        let mut menu = false;
        let resp = kit::pressable(ui, size, &format!("Open {}", pr.name), |ui, r, k| {
            let p = ui.painter();
            let pr_rect = Rect::from_min_size(r.min, vec2(r.width(), ph));
            match pic {
                Some(pic) => picture(p, pr_rect, t::radius(16), pic, 0.0),
                None => {
                    let hue = blake3::hash(pr.name.as_bytes()).as_bytes()[0] as usize % PLATES.len();
                    p.rect_filled(pr_rect, t::radius(16), PLATES[hue]);
                    let c = pr.name.chars().next().unwrap_or('R').to_uppercase().to_string();
                    kit::text(p, pr_rect.center(), Align2::CENTER_CENTER, &c, ph * 0.52, W::Bold, Color32::from_white_alpha(230));
                }
            }
            p.rect_stroke(pr_rect, t::radius(16), Stroke::new(0.75, Color32::from_white_alpha(22)), StrokeKind::Inside);
            if k > 0.0 {
                p.rect_filled(pr_rect, t::radius(16), Color32::from_black_alpha((26.0 * k.clamp(0.0, 1.0)) as u8));
            }
            kit::text_in(p, pos2(r.left() + 3.0, r.top() + ph + 18.0), Align2::LEFT_CENTER, &pr.name, t::TYPE_BODY, W::Semibold, t::text(), r.width() - 44.0);
            kit::text_in(p, pos2(r.left() + 3.0, r.top() + ph + 37.0), Align2::LEFT_CENTER, &library::when(pr.modified, SystemTime::now()), t::TYPE_LABEL, W::Regular, t::text_dim(), r.width() - 44.0);
        });
        let m = Rect::from_min_size(pos2(resp.rect.right() - 40.0, resp.rect.bottom() - 48.0), Vec2::splat(44.0));
        let mr = ui.interact(m, resp.id.with("menu"), Sense::click());
        kit::paint_pressable(ui, m, &mr, &format!("More for {}", pr.name), |ui, r, _| {
            ti::paint(ui.painter(), Rect::from_center_size(r.center(), Vec2::splat(20.0)), "dots", t::text_dim());
        });
        menu |= mr.clicked() || resp.long_touched() || resp.secondary_clicked();
        if menu {
            haptic(HapticKind::Click);
            self.rush.home.show(HomeSheet::Project(pr.file.clone()));
        } else if resp.clicked() {
            haptic(HapticKind::Click);
            self.rush_open_from_home(&pr.file, todo);
        }
    }

    /// A tall template card: the world itself with its name on it.
    fn rush_poster(&mut self, ui: &mut Ui, tpl: RushTemplate, size: Vec2) {
        let pic = template_picture(ui.ctx(), tpl);
        let resp = kit::pressable(ui, size, tpl.name(), |ui, r, _| {
            let p = ui.painter();
            picture(p, r, t::radius(22), pic, 0.0);
            foot_scrim(p, r, 22, 160.0, 0.84);
            p.rect_stroke(r, t::radius(22), Stroke::new(0.75, Color32::from_white_alpha(26)), StrokeKind::Inside);
            let blurb = kit::galley(p, tpl.mechanics()[..tpl.mechanics().len().min(3)].join(", ").as_str(), t::TYPE_LABEL, W::Regular, Color32::from_white_alpha(205), r.width() - 32.0, 2);
            let y = r.bottom() - 16.0 - blurb.size().y;
            p.galley(pos2(r.left() + 16.0, y), blurb, Color32::WHITE);
            kit::text_in(p, pos2(r.left() + 16.0, y - 15.0), Align2::LEFT_CENTER, tpl.name(), t::TYPE_TITLE, W::Bold, Color32::WHITE, r.width() - 32.0);
        });
        if resp.clicked() {
            haptic(HapticKind::Tick);
            self.rush_show_template(tpl);
        }
    }

    pub(crate) fn rush_show_template(&mut self, tpl: RushTemplate) {
        let name = library::free_name(&library::root(), if tpl == RushTemplate::Baseplate { "My game" } else { tpl.name() });
        self.rush.home.show(HomeSheet::Template(tpl, name));
    }

    /// Template in the browse grid: picture, name, level, what's inside.
    fn rush_template_card(&mut self, ui: &mut Ui, tpl: RushTemplate, size: Vec2) {
        let pic = template_picture(ui.ctx(), tpl);
        let resp = kit::pressable(ui, size, tpl.name(), |ui, r, k| {
            let p = ui.painter();
            p.rect_filled(r, t::radius(20), kit::pressed_fill(t::surface(), k));
            let ph = r.height() - 74.0;
            picture(p, Rect::from_min_size(r.min, vec2(r.width(), ph)), CornerRadius { nw: 20, ne: 20, sw: 0, se: 0 }, pic, 0.0);
            kit::text_in(p, pos2(r.left() + 13.0, r.top() + ph + 20.0), Align2::LEFT_CENTER, tpl.name(), t::TYPE_BODY + 0.5, W::Semibold, t::text(), r.width() - 26.0);
            let d = tpl.difficulty();
            p.circle_filled(pos2(r.left() + 17.0, r.top() + ph + 41.0), 3.5, level_color(d));
            kit::text(p, pos2(r.left() + 26.0, r.top() + ph + 41.0), Align2::LEFT_CENTER, d.label(), t::TYPE_LABEL, W::Regular, t::text_dim());
            kit::text_in(p, pos2(r.left() + 13.0, r.top() + ph + 59.0), Align2::LEFT_CENTER, &tpl.mechanics().join(", "), t::TYPE_CAPTION, W::Regular, t::text_dim(), r.width() - 26.0);
        });
        if resp.clicked() {
            haptic(HapticKind::Tick);
            self.rush_show_template(tpl);
        }
    }

    // ── Projects ─────────────────────────────────────────────────────────────

    fn rush_tab_projects(&mut self, ui: &mut Ui, room: Room, todo: &mut Vec<Do>) {
        let mut add = false;
        let mut place = self.rush.home.place;
        kit::page(
            ui,
            "projects",
            "Projects",
            room.pad,
            room.top,
            room.bottom,
            |ui, r| {
                let c = Rect::from_center_size(pos2(r.right() - 20.0, r.center().y), Vec2::splat(44.0));
                let resp = ui.interact(c, Id::new("rush_projects_add"), Sense::click());
                kit::paint_pressable(ui, c, &resp, "New game", |ui, c, k| {
                    ui.painter().circle_filled(c.center(), 18.0, kit::pressed_fill(t::accent(), k));
                    ti::paint(ui.painter(), Rect::from_center_size(c.center(), Vec2::splat(20.0)), "plus", t::on_accent());
                });
                add = resp.clicked();
            },
            |ui| {
                let w = ui.available_width();
                if let Some(i) = kit::segmented(ui, Id::new("rush_projects_place"), &["On this phone", "Roblox"], place, w.min(460.0), 42.0) {
                    place = i;
                }
                ui.add_space(14.0);
                self.rush_messages(ui);
                if place == 0 {
                    self.rush_local_projects(ui, room, todo);
                } else {
                    self.rush_roblox_projects(ui, todo);
                }
            },
        );
        self.rush.home.place = place;
        if add {
            haptic(HapticKind::Tick);
            self.rush.home.tab = HomeTab::Templates;
        }
    }

    fn rush_local_projects(&mut self, ui: &mut Ui, room: Room, todo: &mut Vec<Do>) {
        let all = self.rush.library.items.clone();
        if all.is_empty() {
            kit::empty(ui, "folder", "No projects yet", "Games you make are kept here, on this phone. Start one from a template or import a .rbxl file.");
            ui.add_space(14.0);
            let w = ui.available_width();
            if kit::button(ui, w, Some("plus"), "Choose a template", Kind::Primary).clicked() {
                self.rush.home.tab = HomeTab::Templates;
            }
            ui.add_space(10.0);
            if kit::button(ui, w, Some("file-import"), "Import a file", Kind::Quiet).clicked() {
                todo.push(Do::OpenFile(None));
            }
            if copies::can() {
                ui.add_space(10.0);
                kit::group(ui, "", "", |ui| self.rush_bring_row(ui, "Bring back my games", "The copies in this phone's Documents folder", true));
            }
        } else {
            if all.len() > 5 {
                search_field(ui, "rush_project_search", "Search projects", &mut self.rush.home.search);
                ui.add_space(14.0);
            }
            let q = self.rush.home.search.trim().to_lowercase();
            let shown: Vec<Project> = all.into_iter().filter(|p| q.is_empty() || p.name.to_lowercase().contains(&q)).collect();
            if shown.is_empty() {
                kit::label(ui, "No project has that name.", t::TYPE_BODY, W::Regular, t::text_dim());
            }
            let cols = if room.wide { ((ui.available_width() / 200.0) as usize).clamp(3, 6) } else { 2 };
            let cw = (ui.available_width() - 14.0 * (cols as f32 - 1.0)) / cols as f32;
            grid(ui, shown.len(), cols, 14.0, cw * 0.70 + 52.0, |ui, i, s| self.rush_project_card(ui, &shown[i], s, todo));
        }
        ui.add_space(14.0);
        let gone = self.rush.library.trash.len();
        let import_row = !self.rush.library.items.is_empty();
        let shared = crate::rush::share::any();
        if gone > 0 || import_row || shared {
            kit::group(ui, "", "", |ui| {
                if shared && kit::row(ui, Some(("link", t::accent())), "Open a shared game", "Paste a link a friend sent you", Trail::Chevron, gone == 0 && !import_row).clicked() {
                    self.rush.share.show(crate::rush::share::Page::Type(String::new(), None));
                }
                if import_row && kit::row(ui, Some(("file-import", t::accent())), "Import a file", "A .rbxl or .rbxlx place", Trail::Chevron, gone == 0).clicked() {
                    todo.push(Do::OpenFile(None));
                }
                if gone > 0 && kit::row(ui, Some(("trash", t::danger())), "Recently deleted", "", Trail::Value(&gone.to_string()), true).clicked() {
                    self.rush.home.show(HomeSheet::Trash);
                }
            });
        }
    }

    fn rush_roblox_projects(&mut self, ui: &mut Ui, todo: &mut Vec<Do>) {
        let compact = ui.available_width() < 360.0;
        if !self.game.account.signed_in() {
            kit::empty(ui, "world", "Open your Roblox places", "Sign in to list your experiences, or paste a place link below.");
            ui.add_space(14.0);
            let w = ui.available_width();
            if kit::button(ui, w, Some("login"), "Sign in to Roblox", Kind::Primary).clicked() {
                todo.push(Do::Account);
            }
        }
        ui.add_space(14.0);
        self.mobile_url_bar(ui, todo);
        ui.add_space(18.0);
        if self.game.account.signed_in() {
            self.mobile_experience_view(ui, compact, "mine", "My experiences", ExperienceSource::Mine, "world", "No experiences yet", "Experiences your Roblox account owns show up here.", todo);
            ui.add_space(18.0);
            self.mobile_experience_view(ui, compact, "shared", "Shared with me", ExperienceSource::Shared, "share", "Nothing shared yet", "Team Create experiences shared with you show up here.", todo);
            let groups = self.mobile_visible_groups();
            if !groups.is_empty() {
                ui.add_space(18.0);
                self.mobile_groups_view(ui, compact, &groups, todo);
            }
        }
        if cfg!(not(any(target_os = "android", target_os = "ios"))) {
            let files = self.ui.recent.clone();
            let outside: Vec<PathBuf> = files.into_iter().filter(|f| !library::contains(f)).collect();
            if !outside.is_empty() {
                ui.add_space(18.0);
                section(ui, "Files on this computer", None);
                self.start_files(ui, &outside, todo);
            }
        }
    }

    // ── Templates ────────────────────────────────────────────────────────────

    fn rush_tab_templates(&mut self, ui: &mut Ui, room: Room, todo: &mut Vec<Do>) {
        kit::page(ui, "templates", "Templates", room.pad, room.top, room.bottom, |_, _| {}, |ui| {
            let w = ui.available_width();
            let mut names = vec!["All"];
            names.extend(Genre::ALL.iter().map(|g| g.label()));
            if let Some(i) = kit::segmented(ui, Id::new("rush_genre"), &names, self.rush.home.genre, w.min(520.0), 42.0) {
                self.rush.home.genre = i;
            }
            ui.add_space(16.0);
            let genre = self.rush.home.genre;
            let list: Vec<RushTemplate> = RushTemplate::ALL.into_iter().filter(|x| genre == 0 || x.genre() == Genre::ALL[genre - 1]).collect();
            let cols = if room.wide { ((w / 215.0) as usize).clamp(3, 5) } else { 2 };
            let mut rest = list.as_slice();
            if !room.wide {
                if let Some((first, others)) = list.split_first() {
                    self.rush_feature(ui, *first, vec2(w, w * 0.66));
                    ui.add_space(14.0);
                    rest = others;
                }
            }
            let cw = (w - 14.0 * (cols as f32 - 1.0)) / cols as f32;
            grid(ui, rest.len(), cols, 14.0, cw * 0.68 + 74.0, |ui, i, s| self.rush_template_card(ui, rest[i], s));
            ui.add_space(14.0);
            kit::group(ui, "", "Every RushStudio template works offline and plays as it is.", |ui| {
                let on = self.rush.home.roblox_templates;
                if kit::row(ui, Some(("cloud-download", t::accent())), "Templates from Roblox", "Downloaded when you're online", Trail::Switch(on), true).clicked() {
                    self.rush.home.roblox_templates = !on;
                }
            });
            if self.rush.home.roblox_templates {
                self.mobile_templates_view(ui, w < 360.0, todo);
            }
        });
    }

    fn rush_feature(&mut self, ui: &mut Ui, tpl: RushTemplate, size: Vec2) {
        let pic = template_picture(ui.ctx(), tpl);
        let resp = kit::pressable(ui, size, tpl.name(), |ui, r, _| {
            let p = ui.painter();
            picture(p, r, t::radius(24), pic, 0.0);
            foot_scrim(p, r, 24, 130.0, 0.84);
            let g = kit::galley(p, tpl.description(), t::TYPE_LABEL + 0.5, W::Regular, Color32::from_white_alpha(214), r.width() - 36.0, 2);
            let y = r.bottom() - 16.0 - g.size().y;
            p.galley(pos2(r.left() + 18.0, y), g, Color32::WHITE);
            kit::text(p, pos2(r.left() + 18.0, y - 17.0), Align2::LEFT_CENTER, tpl.name(), 24.0, W::Bold, Color32::WHITE);
        });
        if resp.clicked() {
            haptic(HapticKind::Tick);
            self.rush_show_template(tpl);
        }
    }

    // ── Learn ────────────────────────────────────────────────────────────────

    fn rush_tab_learn(&mut self, ui: &mut Ui, room: Room, _todo: &mut Vec<Do>) {
        kit::page(ui, "learn", "Learn", room.pad, room.top, room.bottom, |_, _| {}, |ui| {
            kit::label(ui, "Short lessons you do in the editor. Steps tick themselves as you go.", t::TYPE_BODY, W::Regular, t::text_dim());
            ui.add_space(16.0);
            let n = academy::LESSONS.len();
            if room.wide {
                let w = ui.available_width();
                grid(ui, n, 2, 12.0, 92.0, |ui, i, s| {
                    ui.allocate_ui(s, |ui| {
                        ui.set_width((w - 12.0) * 0.5);
                        self.rush_lesson_card(ui, i, false)
                    });
                });
            } else {
                for i in 0..n {
                    self.rush_lesson_card(ui, i, i == 0);
                    ui.add_space(12.0);
                }
            }
            ui.add_space(16.0);
            kit::group(ui, "More", "", |ui| {
                if kit::row(ui, Some(("brand-youtube", t::danger())), "Rushverse on YouTube", "Longer tutorials", Trail::Chevron, false).clicked() {
                    ui.ctx().open_url(egui::OpenUrl::new_tab(rustudio_core::branding::YOUTUBE_URL));
                }
                if kit::row(ui, Some(("player-play", t::accent())), "Watch the introduction again", "", Trail::Chevron, true).clicked() {
                    self.rush.onboarding.open();
                }
            });
        });
    }

    /// One lesson: a progress ring, its title and what you'll do.
    fn rush_lesson_card(&mut self, ui: &mut Ui, i: usize, strong: bool) {
        let l = &academy::LESSONS[i];
        let (done, total) = self.rush.academy.progress(i);
        let w = ui.available_width();
        let g = kit::galley(ui.painter(), l.summary, t::TYPE_LABEL, W::Regular, t::text_dim(), w - 120.0, 2);
        let resp = kit::pressable(ui, vec2(w, (62.0 + g.size().y).max(88.0)), l.title, |ui, r, k| {
            let p = ui.painter();
            p.rect_filled(r, t::radius(20), kit::pressed_fill(t::surface(), k));
            let c = pos2(r.left() + 40.0, r.center().y);
            ring(p, c, 23.0, done as f32 / total.max(1) as f32);
            if done == total {
                ti::paint(p, Rect::from_center_size(c, Vec2::splat(22.0)), "check", t::success());
            } else {
                kit::text(p, c, Align2::CENTER_CENTER, &(i + 1).to_string(), t::TYPE_HEADING, W::Bold, t::text());
            }
            let h = 22.0 + g.size().y + 18.0;
            let y = r.center().y - h * 0.5;
            kit::text_in(p, pos2(r.left() + 78.0, y + 10.0), Align2::LEFT_CENTER, l.title, t::TYPE_BODY + 1.0, W::Semibold, t::text(), r.width() - 110.0);
            let gy = g.size().y;
            p.galley(pos2(r.left() + 78.0, y + 22.0), g, t::text_dim());
            let left = if done == total { "Done".to_string() } else if done > 0 { format!("{done} of {total} steps") } else { format!("{} min", l.minutes) };
            kit::text(p, pos2(r.left() + 78.0, y + 22.0 + gy + 10.0), Align2::LEFT_CENTER, &left, t::TYPE_CAPTION, W::Semibold, if done == total { t::success() } else { t::accent_ink() });
            ti::paint(p, Rect::from_center_size(pos2(r.right() - 22.0, r.center().y), Vec2::splat(18.0)), "chevron-right", t::text_dim());
        });
        let _ = strong;
        if resp.clicked() {
            haptic(HapticKind::Tick);
            self.rush.home.show(HomeSheet::Lesson(i));
        }
    }

    // ── Sheets ───────────────────────────────────────────────────────────────

    fn rush_home_sheet(&mut self, ctx: &egui::Context, todo: &mut Vec<Do>) {
        let Some(sheet) = self.rush.home.sheet.clone() else { return };
        let name_of = |p: &Path| p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        let (title, tall) = match &sheet {
            HomeSheet::Project(p) => (name_of(p), 0.62),
            HomeSheet::Rename(..) => ("Rename".into(), 0.62),
            HomeSheet::Backups(_) => ("Earlier versions".into(), 0.7),
            HomeSheet::Delete(p) => (format!("Delete {}?", name_of(p)), 0.42),
            HomeSheet::Template(x, _) => (x.name().to_string(), 0.92),
            HomeSheet::Trash => ("Recently deleted".into(), 0.7),
            HomeSheet::Lesson(i) => (academy::LESSONS[*i].title.to_string(), 0.86),
            HomeSheet::News => ("News from Rushverse".into(), 0.86),
        };
        let mut open = self.rush.home.sheet_open;
        let mut next: Option<HomeSheet> = None;
        let shown = kit::sheet(ctx, kit::Sheet { id: "home", title: &title, tall }, &mut open, |ui, open| {
            egui::ScrollArea::vertical().id_salt("rush_sheet_body").auto_shrink([false, false]).scroll_source(egui::scroll_area::ScrollSource::ALL).show(ui, |ui| {
                ui.style_mut().spacing.scroll = egui::style::ScrollStyle::floating();
                ui.add_space(4.0);
                match &sheet {
                    HomeSheet::Project(p) => self.rush_sheet_project(ui, p, open, &mut next, todo),
                    HomeSheet::Rename(p, text, err) => self.rush_sheet_rename(ui, p, text, err.as_deref(), open, &mut next),
                    HomeSheet::Backups(p) => self.rush_sheet_backups(ui, p, open),
                    HomeSheet::Delete(p) => {
                        kit::label(ui, "It moves to Recently deleted, where you can bring it back for 30 days.", t::TYPE_BODY, W::Regular, t::text_dim());
                        ui.add_space(18.0);
                        let w = ui.available_width();
                        if kit::button(ui, w, Some("trash"), "Delete project", Kind::Danger).clicked() {
                            haptic(HapticKind::Heavy);
                            *open = false;
                            self.rush_delete_project(p);
                        }
                        ui.add_space(10.0);
                        if kit::button(ui, w, None, "Keep it", Kind::Quiet).clicked() {
                            *open = false;
                        }
                    }
                    HomeSheet::Template(x, name) => self.rush_sheet_template(ui, *x, name, open, &mut next),
                    HomeSheet::Trash => self.rush_sheet_trash(ui),
                    HomeSheet::Lesson(i) => self.rush_sheet_lesson(ui, *i, open),
                    HomeSheet::News => rush_sheet_news(ui),
                }
                ui.add_space(crate::android_bridge::safe_insets_for(ui.ctx())[3] + 24.0);
            });
        });
        self.rush.home.sheet_open = open;
        if let Some(n) = next {
            self.rush.home.sheet = Some(n);
        }
        if shown.is_none() && !open {
            self.rush.home.sheet = None;
        }
    }

    fn rush_sheet_project(&mut self, ui: &mut Ui, file: &Path, open: &mut bool, next: &mut Option<HomeSheet>, todo: &mut Vec<Do>) {
        let info = self.rush.library.items.iter().find(|p| p.file == file).cloned();
        let backups = library::backups(&library::root(), file);
        if let Some(i) = &info {
            kit::label(ui, &format!("Edited {}, {}", library::when(i.modified, SystemTime::now()).to_lowercase(), library::size_text(i.size)), t::TYPE_BODY, W::Regular, t::text_dim());
            ui.add_space(14.0);
        }
        let blue = t::accent();
        kit::group(ui, "", "", |ui| {
            if kit::row(ui, Some(("player-play", blue)), "Open", "", Trail::None, false).clicked() {
                *open = false;
                self.rush_open_from_home(file, todo);
            }
            if kit::row(ui, Some(("pencil", blue)), "Rename", "", Trail::None, false).clicked() {
                let n = file.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
                *next = Some(HomeSheet::Rename(file.to_path_buf(), n, None));
            }
            if kit::row(ui, Some(("copy", blue)), "Duplicate", "", Trail::None, false).clicked() {
                *open = false;
                self.rush_duplicate_project(file);
            }
            if crate::rush::share::any() && kit::row(ui, Some(("share-3", blue)), "Share by link", "A friend opens it and makes their own version", Trail::None, false).clicked() {
                *open = false;
                self.rush_share(file);
            }
            if kit::row(ui, Some(("file-export", blue)), "Export", "Save a .rbxl copy for Roblox Studio", Trail::None, false).clicked() {
                *open = false;
                self.rush_export(file);
            }
            let n = backups.len().to_string();
            let sub = if backups.is_empty() { "None yet. One is kept each time you save." } else { "Go back to an earlier save" };
            ui.add_enabled_ui(!backups.is_empty(), |ui| {
                if kit::row(ui, Some(("history", blue)), "Earlier versions", sub, Trail::Value(&n), true).clicked() {
                    *next = Some(HomeSheet::Backups(file.to_path_buf()));
                }
            });
        });
        kit::group(ui, "", "", |ui| {
            if kit::row(ui, Some(("trash", t::danger())), "Delete", "", Trail::None, true).clicked() {
                *next = Some(HomeSheet::Delete(file.to_path_buf()));
            }
        });
    }

    fn rush_sheet_rename(&mut self, ui: &mut Ui, file: &Path, text: &str, err: Option<&str>, open: &mut bool, next: &mut Option<HomeSheet>) {
        let mut s = text.to_string();
        let r = kit::text_field(ui, "rush_rename", "Project name", &mut s);
        if !ui.ctx().data(|d| d.get_temp::<bool>(Id::new("rush_rename_focused")).unwrap_or(false)) {
            r.request_focus();
            ui.ctx().data_mut(|d| d.insert_temp(Id::new("rush_rename_focused"), true));
        }
        let mut err = if s == text { err.map(str::to_owned) } else { None };
        let enter = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        if let Some(e) = &err {
            ui.add_space(8.0);
            kit::label(ui, e, t::TYPE_LABEL, W::Medium, t::danger());
        }
        ui.add_space(16.0);
        let w = ui.available_width();
        if kit::button(ui, w, None, "Save name", Kind::Primary).clicked() || enter {
            match self.rush_rename_project(file, &s) {
                Ok(_) => {
                    haptic(HapticKind::Click);
                    *open = false;
                    ui.ctx().data_mut(|d| d.remove::<bool>(Id::new("rush_rename_focused")));
                }
                Err(e) => err = Some(e),
            }
        }
        if *open {
            *next = Some(HomeSheet::Rename(file.to_path_buf(), s, err));
        } else {
            ui.ctx().data_mut(|d| d.remove::<bool>(Id::new("rush_rename_focused")));
        }
    }

    fn rush_sheet_backups(&mut self, ui: &mut Ui, file: &Path, open: &mut bool) {
        kit::label(ui, "Restoring one keeps today's version in this list too.", t::TYPE_BODY, W::Regular, t::text_dim());
        ui.add_space(14.0);
        let list = library::backups(&library::root(), file);
        let n = list.len();
        let mut pick = None;
        kit::group(ui, "", "", |ui| {
            for (i, b) in list.iter().enumerate() {
                if kit::row(ui, Some(("history", t::accent())), &library::when(b.at, SystemTime::now()), &library::size_text(b.size), Trail::Value("Restore"), i + 1 == n).clicked() {
                    pick = Some(b.clone());
                }
            }
        });
        if let Some(b) = pick {
            haptic(HapticKind::Click);
            *open = false;
            self.rush_restore_backup(file, &b);
        }
    }

    fn rush_sheet_trash(&mut self, ui: &mut Ui) {
        let list = self.rush.library.trash.clone();
        if list.is_empty() {
            kit::label(ui, "Nothing here.", t::TYPE_BODY, W::Regular, t::text_dim());
            return;
        }
        kit::label(ui, "Projects stay here for 30 days, then they are removed for good.", t::TYPE_BODY, W::Regular, t::text_dim());
        ui.add_space(14.0);
        let n = list.len();
        let mut pick = None;
        kit::group(ui, "", "", |ui| {
            for (i, d) in list.iter().enumerate() {
                if kit::row(ui, Some(("folder", t::accent())), &d.name, &format!("Deleted {}", library::when(d.at, SystemTime::now()).to_lowercase()), Trail::Value("Bring back"), i + 1 == n).clicked() {
                    pick = Some(d.clone());
                }
            }
        });
        if let Some(d) = pick {
            haptic(HapticKind::Click);
            self.rush_undelete(&d);
        }
    }

    fn rush_sheet_template(&mut self, ui: &mut Ui, tpl: RushTemplate, name: &str, open: &mut bool, next: &mut Option<HomeSheet>) {
        let w = ui.available_width();
        let pic = template_picture(ui.ctx(), tpl);
        let side = ui.ctx().content_rect().height() < 620.0;
        let (r, _) = ui.allocate_exact_size(vec2(w, if side { w * 0.46 } else { w * 0.64 }), Sense::hover());
        picture(ui.painter(), r, t::radius(20), pic, 0.0);
        let d = tpl.difficulty();
        pill(ui.painter(), r.left_top() + vec2(12.0, 12.0), d.label(), Color32::WHITE, SCRIM.gamma_multiply(0.66));
        ui.add_space(14.0);
        kit::label(ui, tpl.description(), t::TYPE_BODY + 0.5, W::Regular, t::text());
        ui.add_space(14.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
            for m in tpl.mechanics() {
                let g = kit::galley(ui.painter(), m, t::TYPE_LABEL, W::Medium, t::text(), f32::INFINITY, 1);
                let (r, _) = ui.allocate_exact_size(g.size() + vec2(22.0, 13.0), Sense::hover());
                ui.painter().rect_filled(r, t::radius(255), t::elevated());
                ui.painter().galley(r.min + vec2(11.0, 6.5), g, t::text());
            }
        });
        ui.add_space(20.0);
        let mut s = name.to_string();
        // The row of tags above can end past the edge; the field may not.
        ui.scope(|ui| {
            ui.set_max_width(w);
            kit::text_field(ui, "rush_new_name", "Name your game", &mut s);
        });
        ui.add_space(12.0);
        let problem = library::clean_name(&s).err();
        if let Some(e) = problem {
            kit::label(ui, e, t::TYPE_LABEL, W::Medium, t::danger());
            ui.add_space(8.0);
        }
        ui.add_enabled_ui(problem.is_none(), |ui| {
            if kit::button(ui, w, Some("plus"), "Create game", Kind::Primary).clicked() {
                haptic(HapticKind::Click);
                *open = false;
                self.rush_create(tpl, &s);
            }
        });
        if s != name {
            *next = Some(HomeSheet::Template(tpl, s));
        }
    }

    fn rush_sheet_lesson(&mut self, ui: &mut Ui, i: usize, open: &mut bool) {
        let l = &academy::LESSONS[i];
        kit::label(ui, l.summary, t::TYPE_BODY, W::Regular, t::text_dim());
        ui.add_space(16.0);
        let w = ui.available_width();
        let (done, total) = self.rush.academy.progress(i);
        let label = if done == total { "Do it again" } else if done > 0 { "Carry on" } else { "Start lesson" };
        if kit::button(ui, w, Some("player-play"), label, Kind::Primary).clicked() {
            haptic(HapticKind::Click);
            if done == total {
                self.rush.academy.restart(i);
            }
            self.rush.academy.follow(i);
            *open = false;
            // Lessons happen in a project: open the last one, or offer one.
            match self.rush.library.items.first().map(|p| p.file.clone()) {
                Some(f) if i > 0 => self.rush_open_project(&f),
                _ => {
                    self.rush.home.tab = HomeTab::Templates;
                    self.rush_note("Pick a template to start in");
                }
            }
        }
        ui.add_space(20.0);
        for (si, step) in l.steps.iter().enumerate() {
            let ok = self.rush.academy.is_done(i, si);
            ui.horizontal_top(|ui| {
                let (c, resp) = ui.allocate_exact_size(vec2(36.0, 40.0), if step.check == academy::Check::Manual { Sense::click() } else { Sense::hover() });
                let m = pos2(c.left() + 14.0, c.top() + 13.0);
                if ok {
                    ui.painter().circle_filled(m, 12.0, t::success());
                    ti::paint(ui.painter(), Rect::from_center_size(m, Vec2::splat(15.0)), "check", Color32::from_rgb(8, 30, 18));
                } else {
                    ui.painter().circle_filled(m, 12.0, t::elevated());
                    kit::text(ui.painter(), m, Align2::CENTER_CENTER, &(si + 1).to_string(), t::TYPE_LABEL, W::Semibold, t::text());
                }
                if resp.clicked() && !ok {
                    self.rush.academy.tick_step(i, si);
                }
                ui.vertical(|ui| {
                    kit::label(ui, step.text, t::TYPE_BODY + 0.5, W::Medium, if ok { t::text_dim() } else { t::text() });
                    kit::label(ui, step.hint, t::TYPE_LABEL, W::Regular, t::text_dim());
                });
            });
            ui.add_space(12.0);
        }
    }

    /// Makes a project from a template, saves it at once and opens it.
    pub fn rush_create(&mut self, tpl: RushTemplate, name: &str) {
        self.rush_new_from_template(tpl);
        match self.rush_adopt_document(name) {
            Ok(file) => self.start.seed_file_preview(&file, template_jpg(tpl)),
            Err(e) => {
                self.error(format!("Couldn't save the new project: {e}"));
                self.show_mobile_toast("alert-triangle", e, crate::mobile_ui::ActionToastTone::Warning);
            }
        }
    }

    /// Android back on the home screens. Returns whether it did something.
    pub fn rush_home_back(&mut self) -> bool {
        if self.rush.onboarding.visible {
            return false;
        }
        if self.rush.count_sheet {
            self.rush.count_sheet = false;
            crate::rush::count::told();
            return true;
        }
        if self.rush.home.sheet_open {
            self.rush.home.sheet_open = false;
            return true;
        }
        if self.rush.home.tab == HomeTab::Settings && self.rush.settings.back() {
            return true;
        }
        if self.rush.home.tab != HomeTab::Home {
            self.rush.home.tab = HomeTab::Home;
            return true;
        }
        false
    }
}

const PLATES: [Color32; 5] = [
    Color32::from_rgb(38, 78, 190),
    Color32::from_rgb(24, 122, 98),
    Color32::from_rgb(176, 72, 62),
    Color32::from_rgb(112, 72, 176),
    Color32::from_rgb(168, 108, 34),
];

/// Progress ring starting at twelve o'clock.
pub(crate) fn ring(p: &egui::Painter, c: egui::Pos2, r: f32, k: f32) {
    p.circle_stroke(c, r, Stroke::new(4.0, t::elevated()));
    if k <= 0.0 {
        return;
    }
    let col = if k >= 1.0 { t::success() } else { t::accent_ink() };
    let n = (48.0 * k).ceil().max(2.0) as usize;
    let pts: Vec<_> = (0..=n)
        .map(|i| {
            let a = std::f32::consts::TAU * k * i as f32 / n as f32 - std::f32::consts::FRAC_PI_2;
            c + vec2(a.cos(), a.sin()) * r
        })
        .collect();
    for e in [pts[0], pts[n]] {
        p.circle_filled(e, 2.0, col);
    }
    p.add(egui::Shape::line(pts, Stroke::new(4.0, col)));
}

/// A drawing of each mode's screen: a few big controls, or dense panels.
pub(crate) fn mode_art(p: &egui::Painter, r: Rect, m: EditorMode) {
    let (name, jpg): (&str, &[u8]) = match m {
        EditorMode::Easy => ("rush_mode_easy", include_bytes!("../../assets/rush/modes/easy.jpg")),
        EditorMode::Pro => ("rush_mode_pro", include_bytes!("../../assets/rush/modes/pro.jpg")),
    };
    let ctx = p.ctx();
    let h = ctx.data(|d| d.get_temp::<egui::TextureHandle>(Id::new(name))).unwrap_or_else(|| {
        let img = image::load_from_memory(jpg).map(|i| i.to_rgb8()).unwrap_or_else(|_| image::RgbImage::from_pixel(3, 2, image::Rgb([40, 44, 54])));
        let h = ctx.load_texture(name, egui::ColorImage::from_rgb([img.width() as usize, img.height() as usize], img.as_raw()), egui::TextureOptions::LINEAR);
        ctx.data_mut(|d| d.insert_temp(Id::new(name), h.clone()));
        h
    });
    picture(p, r, t::radius(16), (h.id(), h.size_vec2()), 0.0);
}

fn search_field(ui: &mut Ui, id: &str, hint: &str, s: &mut String) {
    let w = ui.available_width();
    egui::Frame::new().fill(t::elevated()).corner_radius(t::radius(13)).inner_margin(egui::Margin::symmetric(12, 0)).show(ui, |ui| {
        ui.set_width(w - 24.0);
        ui.horizontal(|ui| {
            ui.set_height(44.0);
            let (i, _) = ui.allocate_exact_size(Vec2::splat(18.0), Sense::hover());
            ti::paint(ui.painter(), i, "search", t::text_dim());
            let clear = !s.is_empty();
            ui.add_sized(
                vec2(ui.available_width() - if clear { 40.0 } else { 0.0 }, 40.0),
                egui::TextEdit::singleline(s).id(Id::new(id)).font(kit::font(t::TYPE_BODY + 0.5, W::Regular)).hint_text(egui::RichText::new(hint).color(t::text_dim())).frame(egui::Frame::NONE).vertical_align(egui::Align::Center),
            );
            if clear && kit::icon_button(ui, 24.0, "x", "Clear search").clicked() {
                s.clear();
            }
        });
    });
}

pub(crate) fn intro_seen() -> bool {
    onboarding::done()
}

/// The picture of a piece of news, or its icon when there is none.
fn news_picture(p: &egui::Painter, r: Rect, radius: u8, pic: Option<Option<(egui::TextureId, Vec2)>>, n: &news::Item) {
    match pic {
        Some(Some(pic)) => picture(p, r, t::radius(radius), pic, 0.0),
        Some(None) => _ = p.rect_filled(r, t::radius(radius), t::elevated()),
        None => return kit::tile(p, r, if n.video() { "brand-youtube-filled" } else { "speakerphone" }, if n.video() { Color32::from_rgb(214, 40, 40) } else { t::accent() }),
    }
    if n.video() {
        let d = if r.width() > 200.0 { 54.0 } else { 34.0 };
        p.circle_filled(r.center(), d * 0.5, Color32::from_black_alpha(150));
        ti::paint(p, Rect::from_center_size(r.center() + vec2(d * 0.03, 0.0), Vec2::splat(d * 0.5)), "player-play-filled", Color32::WHITE);
    }
}

fn rush_sheet_news(ui: &mut Ui) {
    let all = news::all();
    if all.is_empty() {
        kit::empty(ui, "speakerphone", "Nothing new right now", "New videos and updates from Rushverse show up here.");
    }
    for n in &all {
        let w = ui.available_width();
        let pic = news::picture(ui.ctx(), n);
        let title = kit::galley(ui.painter(), &n.title, t::TYPE_HEADING, W::Semibold, t::text(), w - 32.0, 3);
        let text = kit::galley(ui.painter(), &n.text, t::TYPE_BODY, W::Regular, t::text_dim(), w - 32.0, 8);
        let foot = if n.link.is_empty() { n.when() } else { format!("{}, opens {}", n.when(), n.site()) };
        let top = if pic.is_some() { (w * 9.0 / 16.0).min(300.0) } else { 0.0 };
        let words = title.size().y + if n.text.is_empty() { 0.0 } else { text.size().y + 5.0 };
        let resp = kit::pressable(ui, vec2(w, top + words + 58.0), &n.title, |ui, r, k| {
            let p = ui.painter();
            p.rect_filled(r, t::radius(22), kit::pressed_fill(t::elevated(), k));
            if pic.is_some() {
                news_picture(p, Rect::from_min_size(r.min, vec2(w, top)).shrink(6.0), 17, pic, n);
            }
            let mut at = pos2(r.left() + 16.0, r.top() + top + 14.0);
            let h = title.size().y;
            p.galley(at, title, t::text());
            at.y += h + 5.0;
            if !n.text.is_empty() {
                p.galley(at, text, t::text_dim());
            }
            kit::text_in(p, pos2(at.x, r.bottom() - 20.0), Align2::LEFT_CENTER, &foot, t::TYPE_LABEL, W::Medium, if n.link.is_empty() { t::text_dim() } else { t::accent() }, w - 32.0);
        });
        if resp.clicked() && !n.link.is_empty() {
            crate::rush::settings::open_place(ui, &n.link);
        }
        ui.add_space(14.0);
    }
}

/// The last thing on Home, for whoever scrolls that far: where Rushverse is.
fn rush_support_card(ui: &mut Ui) {
    let w = ui.available_width();
    let (r, _) = ui.allocate_exact_size(vec2(w, 64.0), Sense::hover());
    ui.painter().rect_filled(r, t::radius(18), t::surface());
    ui.painter().rect_stroke(r, t::radius(18), Stroke::new(0.75, t::border()), StrokeKind::Inside);
    kit::text_in(ui.painter(), pos2(r.left() + 16.0, r.center().y - 9.0), Align2::LEFT_CENTER, "Support Rushverse", t::TYPE_BODY, W::Semibold, t::text(), w - 140.0);
    kit::text_in(ui.painter(), pos2(r.left() + 16.0, r.center().y + 10.0), Align2::LEFT_CENTER, "Follow along, if you like", t::TYPE_LABEL, W::Regular, t::text_dim(), w - 140.0);
    for (i, (name, _, icon, color, url)) in crate::rush::settings::PLACES.into_iter().rev().enumerate() {
        let b = Rect::from_center_size(pos2(r.right() - 36.0 - i as f32 * 52.0, r.center().y), Vec2::splat(44.0));
        let resp = ui.interact(b, Id::new(("rush_support", name)), Sense::click());
        kit::paint_pressable(ui, b, &resp, &format!("Rushverse on {name}"), |ui, b, k| {
            ui.painter().rect_filled(b.shrink(1.0), t::radius(13), kit::pressed_fill(t::elevated(), k));
            let ink = if theme::is_dark() { t::text() } else { color };
            ti::paint(ui.painter(), Rect::from_center_size(b.center(), Vec2::splat(22.0)), icon, ink);
        });
        if resp.clicked() {
            crate::rush::settings::open_place(ui, url);
        }
    }
}
