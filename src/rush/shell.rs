//! The editor's touch controls: one shell with two faces.
//!
//! *Easy* has a dock of seven big, labelled jobs (Add, Move, Turn, Size,
//! Paint, Behaviors, Things) and nothing else until something is selected.
//! *Pro* has the full tool palette, a panel bar and quick actions for the
//! selection. Both share the top bar, the Add, Paint and More surfaces, and
//! the panels themselves, which stay the editor's own.
//!
//! People who arranged their own buttons keep the older layout-driven HUD
//! (Settings → Editor → My own layout).

use egui::{pos2, vec2, Align2, Color32, Context, CornerRadius, Id, Order, Rect, Sense, Stroke, StrokeKind, Ui, Vec2};
use rbx_dom_weak::types::{Color3uint8, Ref, Variant};
use rbx_dom_weak::ustr;
use rustudio_core::mobile_layout::MobileAction as A;
use rustudio_engine::ti;

use super::kit::{self, Glass, Kind, Trail, W};
use super::motion::{self, Spring};
use super::worlds::{self, PieceGroup};
use super::{library, tokens as t, EditorMode};
use crate::android_bridge::{haptic, HapticKind};
use crate::app::{Editor, Tool};
use crate::mobile_ui::{ActionToastTone, MobileDrawer};

const CUSTOM: &str = "rush_custom_layout";

/// Whether the person arranges every button themselves (the older HUD).
pub fn custom_layout() -> bool {
    rustudio_core::rustudio_settings::saved_value(CUSTOM).and_then(|v| v.as_bool()).unwrap_or(false)
}

pub fn set_custom_layout(on: bool) {
    rustudio_core::rustudio_settings::set(CUSTOM, on.then_some(serde_json::Value::Bool(true)));
    rustudio_core::rustudio_settings::flush();
}

#[derive(Debug, Clone, PartialEq)]
pub enum ShellSheet {
    Add,
    More,
    Rename(String, Option<String>),
    Versions,
    /// Before the first Play: Roblox's character and controls are on their way.
    GettingReady,
    /// What the game check found. `true`: on the way to Roblox.
    Check(bool),
    /// Ready-made scripts: the list, or one of them.
    Scripts(Option<usize>),
}

#[derive(Default)]
pub struct ShellState {
    pub sheet: Option<ShellSheet>,
    pub sheet_open: bool,
    /// The Paint panel is on (it shows while parts are selected).
    pub paint: bool,
    /// Settings over the editor.
    pub settings: bool,
    add_tab: usize,
    pieces: u32,
    /// They chose to play without Roblox's character this session.
    play_bare: bool,
    /// Custom layout, read once a frame.
    custom: Option<bool>,
    /// What the last game check found.
    pub report: Option<super::check::Report>,
    /// `RUSH_PANEL` / `RUSH_SELECT` were applied (pictures and checks).
    opened: bool,
}

impl ShellState {
    #[cfg(not(any(target_os = "android", target_arch = "wasm32")))]
    pub(crate) fn on_add_tab(&mut self, tab: usize) {
        self.add_tab = tab;
    }
    pub fn show(&mut self, s: ShellSheet) {
        self.sheet = Some(s);
        self.sheet_open = true;
    }
}

// Sizes shared with the camera stick, the view cube and the panels.
const TOP: f32 = 56.0;
const RAIL: f32 = 70.0;
const PALETTE: f32 = 56.0;
const NAV: f32 = 66.0;
const DOCK: f32 = 76.0;

// ── Pieces of the shell ──────────────────────────────────────────────────────

/// 0..1 presence of a control, sprung; a short fade with reduced motion.
fn presence(ctx: &Context, id: &str, on: bool) -> f32 {
    let id = Id::new(("rush_shell", id));
    if motion::reduced() {
        motion::fade(ctx, id, on)
    } else {
        motion::spring_from(ctx, id, 0.0, if on { 1.0 } else { 0.0 }, Spring::SHEET)
    }
}

/// A floating glass bar. `from` is where it comes in from when `k` < 1.
fn bar<R>(ctx: &Context, id: &str, r: Rect, radius: u8, k: f32, from: Vec2, body: impl FnOnce(&mut Ui, Rect) -> R) -> Option<R> {
    if k < 0.004 {
        return None;
    }
    let shift = if motion::reduced() { Vec2::ZERO } else { from * (1.0 - k) };
    let r = r.translate(shift);
    egui::Area::new(Id::new(("rush_bar", id)))
        .order(Order::Middle)
        .fixed_pos(r.min)
        .constrain(false)
        .interactable(k > 0.5)
        .show(ctx, |ui| {
            ui.multiply_opacity(k.clamp(0.0, 1.0));
            ui.allocate_rect(r, Sense::click_and_drag());
            kit::glass(ui.painter(), r, radius, Glass::Bar);
            Some(body(ui, r))
        })
        .inner
}

/// A plain icon target inside a bar.
fn icon_cell(ui: &mut Ui, r: Rect, key: &str, icon: &str, name: &str, on: bool, enabled: bool) -> bool {
    let resp = ui.interact(r, Id::new(("rush_cell", key)), if enabled { Sense::click() } else { Sense::hover() });
    kit::paint_pressable(ui, r, &resp, name, |ui, r, k| {
        let c = Rect::from_center_size(r.center(), Vec2::splat(r.width().min(r.height()) - 4.0));
        if on {
            ui.painter().rect_filled(c, t::radius(13), kit::pressed_fill(t::accent(), k));
        } else if k > 0.01 {
            ui.painter().rect_filled(c, t::radius(13), t::text().gamma_multiply(0.10 * k.clamp(0.0, 1.0)));
        }
        let col = if on { t::on_accent() } else if enabled { t::text() } else { t::text_dim().gamma_multiply(0.5) };
        ti::paint(ui.painter(), Rect::from_center_size(r.center(), Vec2::splat(22.0)), icon, col);
    });
    enabled && resp.clicked()
}

/// An icon over its word.
fn word_cell(ui: &mut Ui, r: Rect, key: &str, icon: &str, name: &str, on: bool, size: f32) -> bool {
    let resp = ui.interact(r, Id::new(("rush_cell", key)), Sense::click());
    kit::paint_pressable(ui, r, &resp, name, |ui, r, _| {
        let col = if on { t::accent_ink() } else { t::text() };
        let p = ui.painter();
        ti::paint(p, Rect::from_center_size(pos2(r.center().x, r.center().y - size * 0.68), Vec2::splat(size * 2.0)), icon, col);
        kit::text_in(p, pos2(r.center().x, r.center().y + size * 1.22), Align2::CENTER_CENTER, name, kit::fit_size(p, name, size, W::Semibold, r.width() - 1.0), if on { W::Semibold } else { W::Medium }, col, r.width() + 4.0);
    });
    resp.clicked()
}

fn highlight(ui: &Ui, id: &str, r: Rect, radius: u8) {
    // The selected cell's plate slides to the new choice.
    let ctx = ui.ctx();
    let x = motion::spring(ctx, Id::new(("rush_hl_x", id)), r.center().x, Spring::UI);
    let y = motion::spring(ctx, Id::new(("rush_hl_y", id)), r.center().y, Spring::UI);
    ui.painter().rect_filled(Rect::from_center_size(pos2(x, y), r.size()), t::radius(radius), t::text().gamma_multiply(0.10));
}

struct Job {
    icon: &'static str,
    name: &'static str,
    act: A,
}

const EASY: [Job; 7] = [
    Job { icon: "plus", name: "Add", act: A::Insert },
    Job { icon: "arrows-move", name: "Move", act: A::ToolMove },
    Job { icon: "rotate-clockwise", name: "Turn", act: A::ToolRotate },
    Job { icon: "resize", name: "Size", act: A::ToolScale },
    Job { icon: "palette", name: "Paint", act: A::PartColor },
    Job { icon: "bolt", name: "Behaviors", act: A::DrawerBehaviors },
    Job { icon: "list-tree", name: "Things", act: A::DrawerExplorer },
];

const PRO_TOOLS: [Job; 6] = [
    Job { icon: "pointer", name: "Select", act: A::ToolSelect },
    Job { icon: "arrows-move", name: "Move", act: A::ToolMove },
    Job { icon: "rotate-clockwise", name: "Rotate", act: A::ToolRotate },
    Job { icon: "resize", name: "Scale", act: A::ToolScale },
    Job { icon: "plus", name: "Insert", act: A::Insert },
    Job { icon: "marquee-2", name: "Select several", act: A::BoxSelect },
];

/// Pro's panel bar. `None` is Build: no panel, just the scene.
const PRO_NAV: [(&str, &str, Option<A>); 6] = [
    ("cube", "Build", None),
    ("list-tree", "Explorer", Some(A::DrawerExplorer)),
    ("list-details", "Properties", Some(A::DrawerProps)),
    ("photo", "Assets", Some(A::DrawerAssets)),
    ("code", "Scripts", Some(A::DrawerScripts)),
    ("dots", "More", None),
];

/// Every other panel, on Pro's More sheet.
const PRO_PANELS: [(MobileDrawer, A); 11] = [
    (MobileDrawer::Behaviors, A::DrawerBehaviors),
    (MobileDrawer::Output, A::DrawerOutput),
    (MobileDrawer::Toolbox, A::DrawerToolbox),
    (MobileDrawer::Terrain, A::DrawerTerrain),
    (MobileDrawer::Anim, A::DrawerAnim),
    (MobileDrawer::BeeAnimate, A::DrawerBeeAnimate),
    (MobileDrawer::Rigs, A::DrawerRigs),
    (MobileDrawer::Plugins, A::DrawerPlugins),
    (MobileDrawer::Assistant, A::DrawerAssistant),
    (MobileDrawer::Controller, A::DrawerController),
    (MobileDrawer::Profiler, A::DrawerProfiler),
];

/// The colour a material is known by, for when its picture is missing.
fn material_tint(name: &str) -> [u8; 3] {
    let has = |w: &str| name.contains(w);
    match () {
        _ if has("WoodPlanks") => [158, 116, 78],
        _ if has("Wood") => [134, 94, 62],
        _ if has("Grass") => [96, 146, 74],
        _ if has("Sandstone") => [186, 152, 110],
        _ if has("Sand") => [214, 194, 144],
        _ if has("Snow") => [238, 243, 248],
        _ if has("Glacier") || has("Ice") => [168, 212, 232],
        _ if has("Brick") => [156, 78, 62],
        _ if has("Rust") || has("Corroded") => [140, 88, 60],
        _ if has("Lava") => [200, 74, 30],
        _ if has("Mud") || has("Ground") => [106, 80, 58],
        _ if has("Leafy") => [82, 124, 62],
        _ if has("Neon") => [92, 236, 255],
        _ if has("ForceField") => [120, 170, 255],
        _ if has("Glass") => [184, 216, 230],
        _ if has("Fabric") || has("Carpet") => [142, 104, 150],
        _ if has("Leather") => [116, 70, 48],
        _ if has("Rubber") || has("Asphalt") || has("Basalt") => [58, 60, 66],
        _ if has("Marble") || has("Plaster") || has("Salt") => [226, 224, 220],
        _ if has("Granite") || has("Slate") || has("Rock") => [106, 110, 120],
        _ if has("Metal") || has("Foil") || has("Diamond") => [160, 168, 180],
        _ if has("Cobble") || has("Pebble") || has("Pavement") || has("Limestone") => [150, 146, 136],
        _ if has("Roof") || has("Tiles") => [172, 96, 72],
        _ if has("Cardboard") => [184, 146, 104],
        _ => [176, 180, 188],
    }
}

fn panel_word(d: MobileDrawer) -> &'static str {
    match d {
        MobileDrawer::Behaviors => "Behaviors",
        MobileDrawer::Output => "Output",
        MobileDrawer::Toolbox => "Toolbox",
        MobileDrawer::Terrain => "Terrain",
        MobileDrawer::Anim => "Animation",
        MobileDrawer::BeeAnimate => "Clips",
        MobileDrawer::Rigs => "Rigs",
        MobileDrawer::Plugins => "Plugins",
        MobileDrawer::Assistant => "AI helper",
        MobileDrawer::Controller => "Controller",
        MobileDrawer::Profiler => "Profiler",
        d => d.title(),
    }
}

/// Objects without a picture of their own, for Pro's Add sheet.
const OBJECTS: [(&str, &str, &str); 14] = [
    ("Script", "Script", "code"),
    ("LocalScript", "Local script", "code"),
    ("ModuleScript", "Module script", "package"),
    ("Folder", "Folder", "folder"),
    ("Model", "Model", "box-multiple"),
    ("SpawnLocation", "Spawn", "flag"),
    ("ScreenGui", "Screen GUI", "device-mobile"),
    ("PointLight", "Point light", "bulb"),
    ("SpotLight", "Spot light", "lamp-2"),
    ("ParticleEmitter", "Particles", "sparkles"),
    ("Sound", "Sound", "volume"),
    ("ProximityPrompt", "Prompt", "hand-click"),
    ("RemoteEvent", "Remote event", "arrows-exchange"),
    ("Attachment", "Attachment", "point"),
];

const SHAPES: [(&str, &str, &str); 6] = [
    ("shape-block", "Block", "part_block"),
    ("shape-ball", "Ball", "part_sphere"),
    ("shape-cylinder", "Cylinder", "part_cylinder"),
    ("shape-wedge", "Ramp", "part_wedge"),
    ("shape-corner", "Corner ramp", "part_corner"),
    ("shape-spawn", "Spawn", "insert_spawn"),
];

/// The colours offered first. Everything else is one tap further.
pub const COLORS: [[u8; 3]; 20] = [
    [255, 255, 255],
    [196, 202, 212],
    [104, 112, 128],
    [30, 33, 42],
    [255, 92, 92],
    [214, 40, 60],
    [255, 140, 56],
    [255, 200, 60],
    [250, 232, 140],
    [120, 208, 96],
    [36, 148, 92],
    [64, 214, 184],
    [98, 196, 255],
    [45, 105, 255],
    [32, 52, 140],
    [154, 104, 244],
    [244, 122, 204],
    [252, 206, 214],
    [168, 116, 72],
    [98, 62, 40],
];

fn piece_jpg(id: &str) -> Option<&'static [u8]> {
    macro_rules! pics {
        ($($f:literal)*) => {
            match id { $($f => Some(include_bytes!(concat!("../../assets/rush/pieces/", $f, ".jpg")).as_slice()),)* _ => None }
        };
    }
    pics!("shape-block" "shape-ball" "shape-cylinder" "shape-wedge" "shape-corner" "shape-spawn" "coin" "lava" "rounds" "round-arena" "round-start" "round-goal" "pass-speed" "pass-coins" "vip-door" "coin-pack" "skip-stage" "tip-jar" "checkpoint" "finish" "mover" "vanish" "spinner" "jump-pad" "speed-pad" "teleporter" "door" "upgrade" "shop" "music" "save" "villager" "quest" "dog" "cat" "dragon" "robot-pet" "slimes" "zombies" "robots" "ghosts" "boss" "waves" "sword" "hammer" "blaster" "health" "tree" "pine" "rock" "house" "palm" "lamp" "tent" "cloud")
}

fn piece_picture(ctx: &Context, id: &'static str) -> Option<egui::TextureId> {
    let key = Id::new(("rush_piece_picture", id));
    if let Some(h) = ctx.data(|d| d.get_temp::<egui::TextureHandle>(key)) {
        return Some(h.id());
    }
    let img = image::load_from_memory(piece_jpg(id)?).ok()?.to_rgb8();
    let h = ctx.load_texture(id, egui::ColorImage::from_rgb([img.width() as usize, img.height() as usize], img.as_raw()), egui::TextureOptions::LINEAR);
    let out = h.id();
    ctx.data_mut(|d| d.insert_temp(key, h));
    Some(out)
}

impl Editor {
    /// The shell draws the editor's controls (rather than the custom HUD).
    pub fn rush_shell_on(&self) -> bool {
        #[cfg(test)]
        if self.rush.shell.custom.is_none() {
            return false;
        }
        rustudio_core::rustudio_settings::mobile_ui() && !self.rush.shell.custom.unwrap_or(false) && !self.mobile_ui.customize_mode && !self.mobile_client_playing()
    }

    /// Safe-area insets grown by the shell's own bars, so the camera stick
    /// and the view cube keep clear of them.
    pub fn rush_hud_insets(&self, ctx: &Context) -> [f32; 4] {
        let mut i = crate::android_bridge::safe_insets_for(ctx);
        if !self.rush_shell_on() || self.mobile_ui.hud_hidden {
            return i;
        }
        let s = ctx.content_rect();
        let portrait = s.height() > s.width();
        let pro = self.rush.mode == EditorMode::Pro;
        i[1] = i[1].max(6.0) + TOP;
        if pro {
            i[0] = i[0].max(6.0) + PALETTE;
        }
        if portrait {
            i[3] = i[3].max(8.0) + if pro { NAV } else { DOCK } + 6.0;
        } else if pro {
            i[2] = i[2].max(6.0) + RAIL;
        } else {
            i[3] = i[3].max(8.0) + DOCK;
        }
        i
    }

    /// Insets a side panel lines up with (beside the rail in landscape Pro).
    pub fn rush_drawer_insets(&self, insets: [f32; 4], portrait: bool) -> [f32; 4] {
        let mut i = insets;
        if self.rush_shell_on() && !portrait && self.rush.mode == EditorMode::Pro {
            i[2] = i[2].max(6.0) + RAIL + 2.0;
        }
        i
    }

    /// How far below the safe area a panel may start.
    pub fn rush_drawer_top(&self, portrait: bool, old: f32) -> f32 {
        if !self.rush_shell_on() {
            old
        } else if portrait {
            TOP + 8.0
        } else {
            6.0
        }
    }

    /// Saves and goes back to the home screens.
    pub fn rush_go_home(&mut self) {
        if self.game.is_playing() {
            self.stop_play();
        }
        self.rush_save(true);
        self.mobile_ui.open_drawer = None;
        self.rush.shell.sheet_open = false;
        self.rush.shell.settings = false;
        self.rush.library.refresh();
        self.show_start_page();
    }

    /// Play, saving a library project first.
    fn rush_play(&mut self, ctx: &Context) {
        haptic(HapticKind::Double);
        if self.rush_in_library() {
            self.rush_save(true);
        }
        if self.harness.plain() && !self.rush.shell.play_bare && rustudio_core::default_scripts::studio_dir().is_none() {
            rustudio_core::studio_content::spawn_background_install_if_missing();
            self.rush.shell.show(ShellSheet::GettingReady);
            return;
        }
        self.mobile_ui.open_drawer = None;
        self.rush.shell.paint = false;
        self.ui_action(ctx, "test");
        ctx.request_repaint();
    }

    fn rush_do(&mut self, ctx: &Context, a: A) {
        let needs = matches!(a, A::ToolMove | A::ToolRotate | A::ToolScale | A::PartColor | A::DrawerBehaviors) && self.game.doc.selection.is_empty();
        match a {
            A::Insert => {
                haptic(HapticKind::Tick);
                self.rush.shell.show(ShellSheet::Add);
            }
            A::PartColor => {
                haptic(HapticKind::Tick);
                if !self.has_selected_parts() {
                    self.show_mobile_toast("palette", "Tap a part first, then paint it", ActionToastTone::Neutral);
                    return;
                }
                self.rush.shell.paint = !self.rush.shell.paint;
                if self.rush.shell.paint {
                    self.mobile_ui.open_drawer = None;
                }
            }
            // A second tap on a tool puts it down.
            A::ToolMove | A::ToolRotate | A::ToolScale if self.rush_tool_on(a) => self.execute_mobile_action(ctx, A::ToolSelect),
            _ => {
                if matches!(a, A::DrawerBehaviors | A::DrawerExplorer | A::DrawerProps | A::DrawerAssets | A::DrawerScripts) {
                    self.rush.shell.paint = false;
                }
                self.execute_mobile_action(ctx, a);
            }
        }
        if needs && self.rush.mode == EditorMode::Easy {
            let words = match a {
                A::ToolMove => "Now tap something to move it",
                A::ToolRotate => "Now tap something to turn it",
                A::ToolScale => "Now tap something to resize it",
                _ => return,
            };
            self.show_mobile_toast("hand-finger", words, ActionToastTone::Neutral);
        }
    }

    fn rush_tool_on(&self, a: A) -> bool {
        let several = self.mobile_ui.box_select_mode;
        match a {
            A::ToolSelect => self.tool == Tool::Select && !several,
            A::ToolMove => self.tool == Tool::Move && !several,
            A::ToolRotate => self.tool == Tool::Rotate && !several,
            A::ToolScale => self.tool == Tool::Scale && !several,
            A::BoxSelect => several,
            A::PartColor => self.rush.shell.paint && self.has_selected_parts(),
            A::DrawerExplorer => self.mobile_ui.open_drawer == Some(MobileDrawer::Explorer),
            A::DrawerProps => self.mobile_ui.open_drawer == Some(MobileDrawer::Properties),
            A::DrawerAssets => self.mobile_ui.open_drawer == Some(MobileDrawer::Assets),
            A::DrawerScripts => self.mobile_ui.open_drawer == Some(MobileDrawer::Scripts),
            A::DrawerBehaviors => self.mobile_ui.open_drawer == Some(MobileDrawer::Behaviors),
            _ => false,
        }
    }

    /// Reads the saved choice once and keeps it for the frame.
    pub fn rush_shell_tick(&mut self) {
        self.rush.shell.custom = Some(custom_layout());
        if !self.rush.shell.opened && self.game.frame_no > 12 {
            self.rush.shell.opened = true;
            self.rush_open_from_env();
        }
    }

    /// Opens a panel and selects things by name, for pictures and checks:
    /// `RUSH_PANEL=Properties RUSH_SELECT=Door,Coin`.
    fn rush_open_from_env(&mut self) {
        if let Ok(names) = std::env::var("RUSH_SELECT") {
            let dom = &self.game.doc.dom;
            let mut found = Vec::new();
            for n in names.split(',') {
                let mut queue = std::collections::VecDeque::from([dom.root_ref()]);
                while let Some(r) = queue.pop_front() {
                    let Some(i) = dom.get_by_ref(r) else { continue };
                    if i.name == n {
                        found.push(r);
                        break;
                    }
                    queue.extend(i.children());
                }
            }
            self.game.doc.selection = found;
        }
        if let Ok(p) = std::env::var("RUSH_PANEL") {
            self.mobile_ui.open_drawer = MobileDrawer::ALL.into_iter().find(|d| d.title().eq_ignore_ascii_case(&p));
            match p.as_str() {
                "Screens" => self.rush_open_screens(),
                "Check" => {
                    self.rush_check_now();
                    self.rush.shell.show(ShellSheet::Check(false));
                }
                "MCP" => self.mcp.panel_open = true,
                "Ready" => self.rush.shell.show(ShellSheet::Scripts(None)),
                "Add" => self.rush.shell.show(ShellSheet::Add),
                _ => {}
            }
        }
    }

    /// Everything the shell draws over the scene.
    pub fn rush_shell(&mut self, ctx: &Context, screen: Rect, ins: [f32; 4], portrait: bool) {
        let pro = self.rush.mode == EditorMode::Pro;
        let shown = !self.mobile_ui.hud_hidden;
        let slide = if portrait { 0.0 } else { self.mobile_ui.drawer_slide() };
        let left = screen.left() + ins[0].max(8.0);
        let top = screen.top() + ins[1].max(6.0);
        let bottom = screen.bottom() - ins[3].max(8.0);
        let edge = screen.right() - ins[2].max(8.0);
        let rail = pro && !portrait;
        let rail_r = Rect::from_min_max(pos2(edge - RAIL + 6.0, top), pos2(edge, bottom));
        let right = if rail { rail_r.left() - 8.0 } else { edge };
        let right = right - (self.mobile_ui.landscape_drawer_width(screen.width()) + 8.0) * slide;
        let wide_bottom = self.mobile_ui.open_drawer.is_some_and(MobileDrawer::is_wide_bottom_in_landscape);

        let k = presence(ctx, "top", shown);
        self.rush_top_bar(ctx, Rect::from_min_max(pos2(left, top), pos2(right, top + 46.0)), portrait, k);

        if rail {
            self.mobile_ui.widget_rects.insert("drawers".into(), rail_r);
            self.rush_nav(ctx, rail_r, true, presence(ctx, "nav", shown));
        } else if pro {
            let r = Rect::from_min_max(pos2(left, bottom - NAV), pos2(edge, bottom));
            self.mobile_ui.widget_rects.insert("drawers".into(), r);
            self.rush_nav(ctx, r, false, presence(ctx, "nav", shown));
        }
        let mut floor = if portrait && pro { bottom - NAV - 8.0 } else { bottom };
        if pro {
            let h = PRO_TOOLS.len() as f32 * 44.0 + 10.0;
            let y0 = top + TOP;
            // An open panel takes the lower half: the tools move up beside the game, or
            // give way when even that is too little. (They covered the panel's name.)
            let open = self.mobile_ui.open_drawer.filter(|_| portrait);
            let floor = match open {
                Some(d) => {
                    let part = if d.is_wide_bottom_in_landscape() { 0.48 } else { 0.44 };
                    floor + 2.0 - (screen.height() * part).clamp(160.0, 440.0) - 8.0
                }
                None => floor,
            };
            let crowded = open.is_some() && (floor - y0 < h || self.mobile_ui.scripts_fullscreen || self.mobile_ui.wide_drawer_fullscreen || crate::android_bridge::ime_height_for(ctx) > 0.0);
            let room = (floor - y0).max(h);
            let y = if portrait { y0 + ((room - h) * 0.30).max(0.0) } else { y0 + ((room - h) * 0.5).max(0.0) };
            let y = motion::spring(ctx, Id::new("rush_palette_y"), y, Spring::MOVE);
            let r = Rect::from_min_size(pos2(left, y), vec2(54.0, h.min(bottom - y0)));
            let covered = wide_bottom || crowded;
            self.rush_palette(ctx, r, presence(ctx, "palette", shown && !covered));
        } else {
            let n = EASY.len() as f32;
            let w = ((right - left) / n).min(84.0) * n;
            let r = Rect::from_center_size(pos2((left + right) * 0.5, bottom - DOCK * 0.5), vec2(w, DOCK));
            self.mobile_ui.widget_rects.insert("drawers".into(), r);
            self.rush_dock(ctx, r, presence(ctx, "dock", shown));
            floor = r.top() - 8.0;
        }

        // Quick actions for the selection.
        let sel = !self.game.doc.selection.is_empty();
        let painting = self.rush.shell.paint && self.has_selected_parts();
        let covered = portrait && self.mobile_ui.open_drawer.is_some() || wide_bottom;
        // Beside the paint panel when there is room for both, else out of its way.
        let sl = left + if pro && !portrait { 60.0 } else { 0.0 };
        let room = right - 324.0 - sl;
        let k = presence(ctx, "sel", shown && sel && !covered && !(painting && (portrait || room < 360.0)) && self.plugins.active_plugin().is_none());
        if k > 0.004 {
            let aside = motion::spring(ctx, Id::new("rush_sel_aside"), if painting && !portrait { 324.0 } else { 0.0 }, Spring::MOVE);
            self.rush_selection_bar(ctx, sl, right - aside, floor, k);
        }
        let paint_r = if portrait {
            Rect::from_min_max(pos2(left, floor - 306.0), pos2(edge, floor))
        } else {
            Rect::from_min_max(pos2(right - 316.0, top + if rail { 0.0 } else { TOP }), pos2(right, floor.min(bottom)))
        };
        let k = presence(ctx, "paint", shown && painting && !covered);
        self.rush_paint_panel(ctx, paint_r, k, if portrait { vec2(0.0, 40.0) } else { vec2(40.0, 0.0) });
        if self.game.doc.selection.is_empty() {
            self.rush.shell.paint = false;
        }

        // The way back when everything is hidden.
        let k = presence(ctx, "unhide", !shown);
        let r = Rect::from_center_size(pos2(screen.center().x, bottom - 24.0), vec2(154.0, 44.0));
        if bar(ctx, "unhide", r, 22, k, vec2(0.0, 30.0), |ui, r| {
            let resp = ui.interact(r, Id::new("rush_unhide"), Sense::click());
            kit::paint_pressable(ui, r, &resp, "Show controls", |ui, r, _| {
                ti::paint(ui.painter(), Rect::from_center_size(pos2(r.left() + 24.0, r.center().y), Vec2::splat(18.0)), "eye", t::text());
                kit::text(ui.painter(), pos2(r.left() + 40.0, r.center().y), Align2::LEFT_CENTER, "Show controls", t::TYPE_BODY, W::Semibold, t::text());
            });
            resp.clicked()
        }) == Some(true)
        {
            haptic(HapticKind::Tick);
            self.mobile_ui.hud_hidden = false;
        }
        self.rush_shell_sheet(ctx);
    }

    // ── Top bar ──────────────────────────────────────────────────────────────

    fn rush_top_bar(&mut self, ctx: &Context, r: Rect, portrait: bool, k: f32) {
        let playing = self.game.is_playing();
        let easy = self.rush.mode == EditorMode::Easy;
        let up = vec2(0.0, -30.0);
        // Undo, redo and Play never give way; the name takes what is left.
        let play_w = if easy { 104.0 } else { 92.0 };
        let mid_w = if playing { 0.0 } else { 88.0 + play_w + 10.0 };
        let more_w = 46.0;
        let w = r.width();
        let name_max = (w - mid_w - more_w - 16.0).max(46.0);
        let name = self.rush_project_name();
        let cloud = self.game.doc.cloud.is_some();
        let dirty = self.game.doc.dirty();
        let (status, sc) = if dirty {
            (if self.game.doc.path.is_none() && !cloud { "Not saved yet" } else { "Edited" }, t::warning())
        } else if cloud {
            ("Roblox place", t::text_dim())
        } else {
            ("Saved", t::text_dim())
        };
        let ng = kit::galley(&ctx.debug_painter(), if name.is_empty() { "Untitled" } else { &name }, t::TYPE_BODY, W::Semibold, t::text(), (name_max - 62.0).max(20.0), 1);
        let name_w = if name_max < 96.0 { 46.0 } else { (ng.size().x.max(58.0) + 64.0).min(name_max) };
        let nr = Rect::from_min_size(r.min, vec2(name_w, 46.0));
        let mut go = 0;
        bar(ctx, "name", nr, 23, k, up, |ui, r| {
            if icon_cell(ui, Rect::from_min_size(r.min, vec2(46.0, 46.0)), "home", "chevron-left", "Home", false, true) {
                go = 1;
            }
            if name_w > 60.0 {
                let a = Rect::from_min_max(pos2(r.left() + 42.0, r.top()), r.max);
                let resp = ui.interact(a, Id::new("rush_project_name"), Sense::click());
                kit::paint_pressable(ui, a, &resp, "Project", |ui, a, _| {
                    let p = ui.painter();
                    p.galley(pos2(a.left() + 2.0, a.center().y + 2.0 - ng.size().y), ng, t::text());
                    kit::text(p, pos2(a.left() + 2.0, a.center().y + 10.5), Align2::LEFT_CENTER, status, 11.0, W::Medium, sc);
                });
                if resp.clicked() {
                    go = 2;
                }
            }
        });
        let more = Rect::from_min_size(pos2(r.right() - 46.0, r.top()), Vec2::splat(46.0));
        // Landscape Pro keeps More on its rail; the corner is for sharing.
        let (micon, mname) = if easy { ("dots", "More") } else { ("share-3", "Export and publish") };
        bar(ctx, "more", more, 23, k, up, |ui, r| {
            if icon_cell(ui, r, "corner", micon, mname, false, true) {
                go = if easy { 2 } else { 3 };
            }
        });
        let free = Rect::from_min_max(pos2(nr.right() + 8.0, r.top()), pos2(more.left() - 8.0, r.top() + 46.0));
        if playing {
            // The server view keeps the editor: Stop and the view switch sit here.
            let mut acts = crate::mobile_ui::LivePlayPillActions::default();
            let sz = vec2(150.0, 46.0);
            let c = if free.width() > sz.x + 40.0 { r.center().x.clamp(free.left() + sz.x * 0.5, free.right() - sz.x * 0.5) } else { free.center().x };
            bar(ctx, "play", Rect::from_center_size(pos2(c, r.top() + 23.0), sz), 23, k, up, |ui, r| {
                let mut c = ui.new_child(egui::UiBuilder::new().max_rect(r.shrink2(vec2(6.0, 4.0))).layout(egui::Layout::left_to_right(egui::Align::Center)));
                acts = self.draw_live_play_pill_controls(&mut c, portrait, 1.0, false, "rush_play_picker");
            });
            self.apply_live_play_pill_actions(acts);
        } else {
            let c = if portrait { free.right() - mid_w * 0.5 } else { r.center().x.clamp(free.left() + mid_w * 0.5, (free.right() - mid_w * 0.5).max(free.left() + mid_w * 0.5)) };
            let mr = Rect::from_center_size(pos2(c, r.top() + 23.0), vec2(mid_w, 46.0));
            let (undo, redo) = (self.action_state("undo").0, self.action_state("redo").0);
            bar(ctx, "play", mr, 23, k, up, |ui, r| {
                if icon_cell(ui, Rect::from_min_size(r.min + vec2(3.0, 1.0), vec2(42.0, 44.0)), "undo", "arrow-back-up", "Undo", false, undo) {
                    go = 4;
                }
                if icon_cell(ui, Rect::from_min_size(r.min + vec2(45.0, 1.0), vec2(42.0, 44.0)), "redo", "arrow-forward-up", "Redo", false, redo) {
                    go = 5;
                }
                let p = Rect::from_min_size(pos2(r.right() - play_w - 4.0, r.top() + 4.0), vec2(play_w, 38.0));
                let resp = ui.interact(p.expand2(vec2(2.0, 4.0)), Id::new("rush_play"), Sense::click());
                self.ui_rects.insert("play", p);
                kit::paint_pressable(ui, p, &resp, "Play", |ui, p, k| {
                    ui.painter().rect_filled(p, t::radius(19), kit::pressed_fill(t::accent(), k));
                    let g = kit::galley(ui.painter(), "Play", t::TYPE_BODY + 0.5, W::Bold, t::on_accent(), 80.0, 1);
                    let tw = 20.0 + g.size().x;
                    let x = p.center().x - tw * 0.5;
                    ti::paint(ui.painter(), Rect::from_center_size(pos2(x + 7.0, p.center().y), Vec2::splat(16.0)), "player-play-filled", t::on_accent());
                    ui.painter().galley(pos2(x + 20.0, p.center().y - g.size().y * 0.5), g, t::on_accent());
                });
                if resp.clicked() {
                    go = 6;
                }
            });
        }
        match go {
            1 => {
                haptic(HapticKind::Tick);
                self.rush_go_home();
            }
            2 => {
                haptic(HapticKind::Tick);
                self.rush.shell.show(ShellSheet::More);
            }
            3 => {
                haptic(HapticKind::Tick);
                ctx.data_mut(|d| d.insert_temp(Id::new("rush_more_share"), true));
                self.rush.shell.show(ShellSheet::More);
            }
            4 => self.execute_mobile_action(ctx, A::Undo),
            5 => self.execute_mobile_action(ctx, A::Redo),
            6 => self.rush_play(ctx),
            _ => {}
        }
    }

    // ── Pro ──────────────────────────────────────────────────────────────────

    fn rush_palette(&mut self, ctx: &Context, r: Rect, k: f32) {
        let ch = ((r.height() - 10.0) / PRO_TOOLS.len() as f32).min(44.0);
        let on: Vec<bool> = PRO_TOOLS.iter().map(|j| self.rush_tool_on(j.act)).collect();
        let hit = bar(ctx, "palette", r, 20, k, vec2(-60.0, 0.0), |ui, r| {
            let mut hit = None;
            for (i, j) in PRO_TOOLS.iter().enumerate() {
                let c = Rect::from_min_size(pos2(r.left() + 5.0, r.top() + 5.0 + ch * i as f32), vec2(44.0, ch));
                if i == 4 {
                    ui.painter().line_segment([pos2(r.left() + 14.0, c.top()), pos2(r.right() - 14.0, c.top())], Stroke::new(0.75, t::text().gamma_multiply(0.16)));
                }
                if icon_cell(ui, c, j.name, j.icon, j.name, on[i], true) {
                    hit = Some(j.act);
                }
            }
            hit
        });
        if let Some(Some(a)) = hit {
            self.rush_do(ctx, a);
        }
    }

    fn rush_nav(&mut self, ctx: &Context, r: Rect, tall: bool, k: f32) {
        let more = self.rush.shell.sheet_open && self.rush.shell.sheet == Some(ShellSheet::More);
        let open = self.mobile_ui.open_drawer;
        let sel = PRO_NAV.iter().position(|(_, _, a)| a.is_some_and(|a| self.rush_tool_on(a)));
        // A panel from More keeps More lit, so the bar never lies about where you are.
        let sel = if more { 5 } else { sel.unwrap_or(if open.is_some() { 5 } else { 0 }) };
        let n = PRO_NAV.len() as f32;
        let hit = bar(ctx, "nav", r, if tall { 24 } else { 28 }, k, if tall { vec2(90.0, 0.0) } else { vec2(0.0, 90.0) }, |ui, r| {
            let cell = |i: usize| {
                let i = i as f32;
                if tall {
                    let h = (r.height() - 10.0) / n;
                    Rect::from_min_size(pos2(r.left() + 5.0, r.top() + 5.0 + h * i), vec2(r.width() - 10.0, h))
                } else {
                    let w = (r.width() - 12.0) / n;
                    Rect::from_min_size(pos2(r.left() + 6.0 + w * i, r.top() + 6.0), vec2(w, r.height() - 12.0))
                }
            };
            highlight(ui, "nav", cell(sel).shrink(1.0), if tall { 18 } else { 21 });
            let mut hit = None;
            for (i, (icon, name, _)) in PRO_NAV.iter().enumerate() {
                if word_cell(ui, cell(i), name, icon, name, i == sel, 10.5) {
                    hit = Some(i);
                }
            }
            hit
        });
        match hit.flatten() {
            Some(0) => {
                haptic(HapticKind::Tick);
                if let Some(a) = open.map(super::drawer_action) {
                    self.execute_mobile_action(ctx, a);
                }
            }
            Some(5) => {
                haptic(HapticKind::Tick);
                self.rush.shell.show(ShellSheet::More);
            }
            Some(i) => {
                if let Some(a) = PRO_NAV[i].2 {
                    self.rush_do(ctx, a);
                }
            }
            None => {}
        }
    }

    // ── Easy ─────────────────────────────────────────────────────────────────

    fn rush_dock(&mut self, ctx: &Context, r: Rect, k: f32) {
        let on: Vec<bool> = EASY.iter().map(|j| self.rush_tool_on(j.act)).collect();
        let n = EASY.len() as f32;
        let hit = bar(ctx, "dock", r, 28, k, vec2(0.0, 100.0), |ui, r| {
            let w = (r.width() - 10.0) / n;
            let mut hit = None;
            for (i, j) in EASY.iter().enumerate() {
                let c = Rect::from_min_size(pos2(r.left() + 5.0 + w * i as f32, r.top() + 5.0), vec2(w, r.height() - 10.0));
                let resp = ui.interact(c, Id::new(("rush_easy", i)), Sense::click());
                let add = i == 0;
                let on = on[i];
                kit::paint_pressable(ui, c, &resp, j.name, |ui, c, k| {
                    let p = ui.painter();
                    let d = Rect::from_center_size(pos2(c.center().x, c.top() + 24.0), vec2((c.width() - 8.0).min(52.0), 40.0));
                    let fill = if add || on { t::accent() } else { t::text().gamma_multiply(0.09) };
                    p.rect_filled(d, t::radius(15), kit::pressed_fill(fill, k));
                    let ink = if add || on { t::on_accent() } else { t::text() };
                    ti::paint(p, Rect::from_center_size(d.center(), Vec2::splat(23.0)), j.icon, ink);
                    kit::text_in(p, pos2(c.center().x, c.bottom() - 9.0), Align2::CENTER_CENTER, j.name, kit::fit_size(p, j.name, 11.5, W::Semibold, c.width() + 1.0), if on || add { W::Semibold } else { W::Medium }, t::text(), c.width() + 6.0);
                });
                if resp.clicked() {
                    hit = Some(j.act);
                }
            }
            hit
        });
        if let Some(Some(a)) = hit {
            self.rush_do(ctx, a);
        }
    }

    // ── Selection ────────────────────────────────────────────────────────────

    fn rush_selection_name(&self) -> String {
        let s = &self.game.doc.selection;
        match s.len() {
            0 => String::new(),
            1 => self.game.doc.dom.get_by_ref(s[0]).map(|i| i.name.clone()).unwrap_or_default(),
            n => format!("{n} selected"),
        }
    }

    fn rush_selection_bar(&mut self, ctx: &Context, left: f32, right: f32, floor: f32, k: f32) {
        let parts = self.has_selected_parts();
        let name = self.rush_selection_name();
        let mut hit = None;
        let color = self.selected_parts().first().and_then(|r| match self.game.doc.prop(*r, "Color") {
            Some(Variant::Color3uint8(c)) => Some(Color32::from_rgb(c.r, c.g, c.b)),
            _ => None,
        });
        if self.rush.mode == EditorMode::Easy {
            // Words, because this is where beginners decide things.
            let acts = [("copy", "Copy", A::Duplicate), ("trash", "Delete", A::Delete), ("check", "Done", A::ToolSelect)];
            let bw = 84.0;
            let room = right - left;
            let ng = kit::galley(&ctx.debug_painter(), &name, t::TYPE_BODY, W::Semibold, t::text(), (room - bw * 3.0 - 40.0).clamp(30.0, 170.0), 1);
            let nw = ng.size().x + 26.0;
            let w = nw + bw * 3.0 + 8.0;
            let r = Rect::from_center_size(pos2((left + right) * 0.5, floor - 25.0), vec2(w.min(room), 50.0));
            bar(ctx, "sel", r, 25, k, vec2(0.0, 24.0), |ui, r| {
                ui.painter().galley(pos2(r.left() + 18.0, r.center().y - ng.size().y * 0.5), ng, t::text());
                for (i, (icon, word, a)) in acts.into_iter().enumerate() {
                    let c = Rect::from_min_size(pos2(r.right() - 4.0 - bw * (3 - i) as f32, r.top() + 3.0), vec2(bw, 44.0));
                    let resp = ui.interact(c, Id::new(("rush_sel", word)), Sense::click());
                    let ink = if a == A::Delete { t::danger() } else if a == A::ToolSelect { t::accent_ink() } else { t::text() };
                    kit::paint_pressable(ui, c, &resp, word, |ui, c, k| {
                        if k > 0.01 {
                            ui.painter().rect_filled(c.shrink(2.0), t::radius(18), t::text().gamma_multiply(0.10 * k.min(1.0)));
                        }
                        let g = kit::galley(ui.painter(), word, t::TYPE_BODY - 0.5, W::Semibold, ink, 60.0, 1);
                        let x = c.center().x - (g.size().x + 21.0) * 0.5;
                        ti::paint(ui.painter(), Rect::from_center_size(pos2(x + 8.0, c.center().y), Vec2::splat(17.0)), icon, ink);
                        ui.painter().galley(pos2(x + 21.0, c.center().y - g.size().y * 0.5), g, ink);
                    });
                    if resp.clicked() {
                        hit = Some(a);
                    }
                }
            });
        } else {
            let anchored = self.action_state("anchor").1 == Some(true);
            let ungroup = self.selection_should_ungroup();
            let mut acts: Vec<(&str, &str, A, bool)> = Vec::new();
            if parts {
                acts.push(("palette", "Colour and material", A::PartColor, self.rush.shell.paint));
                acts.push(("anchor", if anchored { "Anchored" } else { "Anchor" }, A::Anchor, anchored));
            }
            acts.push(("copy", "Duplicate", A::Duplicate, false));
            acts.push((if ungroup { "folder-minus" } else { "folder-plus" }, if ungroup { "Ungroup" } else { "Group" }, A::Group, false));
            acts.push(("bolt", "Behaviors", A::DrawerBehaviors, false));
            acts.push(("focus-2", "Focus", A::Focus, false));
            acts.push(("trash", "Delete", A::Delete, false));
            let n = acts.len() as f32;
            let cw = ((right - left - 12.0) / n).min(46.0);
            let r = Rect::from_center_size(pos2((left + right) * 0.5, floor - 25.0), vec2(cw * n + 12.0, 50.0));
            bar(ctx, "sel", r, 25, k, vec2(0.0, 24.0), |ui, r| {
                for (i, (icon, word, a, on)) in acts.iter().enumerate() {
                    let c = Rect::from_min_size(pos2(r.left() + 6.0 + cw * i as f32, r.top() + 3.0), vec2(cw, 44.0));
                    let resp = ui.interact(c, Id::new(("rush_sel", *word)), Sense::click());
                    kit::paint_pressable(ui, c, &resp, word, |ui, c, k| {
                        let p = ui.painter();
                        if *on || k > 0.01 {
                            p.rect_filled(c.shrink2(vec2(2.0, 3.0)), t::radius(14), t::text().gamma_multiply(if *on { 0.14 } else { 0.10 * k.min(1.0) }));
                        }
                        let ink = if *a == A::Delete { t::danger() } else if *on { t::accent_ink() } else { t::text() };
                        if let (A::PartColor, Some(c0)) = (a, color) {
                            // The part's own colour is the button.
                            p.circle_filled(c.center(), 12.0, c0);
                            p.circle_stroke(c.center(), 12.0, Stroke::new(1.5, t::text().gamma_multiply(0.55)));
                        } else {
                            ti::paint(p, Rect::from_center_size(c.center(), Vec2::splat(21.0)), icon, ink);
                        }
                    });
                    if resp.clicked() {
                        hit = Some(*a);
                    }
                }
            });
        }
        match hit {
            Some(A::ToolSelect) => {
                haptic(HapticKind::Tick);
                self.rush.shell.paint = false;
                self.select(Vec::new());
                self.execute_mobile_action(ctx, A::ToolSelect);
            }
            Some(A::Delete) => {
                self.execute_mobile_action(ctx, A::Delete);
                self.show_mobile_toast("trash", format!("Deleted {name}. Undo brings it back."), ActionToastTone::Neutral);
            }
            Some(a) => self.rush_do(ctx, a),
            None => {}
        }
    }

    // ── Paint ────────────────────────────────────────────────────────────────

    fn rush_set_parts(&mut self, label: &str, prop: &str, v: Variant, merge: bool) {
        let edits: Vec<(Ref, _, _)> = self.selected_parts().into_iter().map(|r| (r, ustr(prop), v.clone())).collect();
        self.game.doc.set_props(label, edits, merge.then(|| format!("rush_paint_{prop}")));
    }

    /// Colour, material and see-through, live on the selection.
    fn rush_paint_panel(&mut self, ctx: &Context, r: Rect, k: f32, from: Vec2) {
        if k < 0.004 {
            return;
        }
        let parts = self.selected_parts();
        let first = parts.first().copied();
        let now = first.and_then(|r| match self.game.doc.prop(r, "Color") {
            Some(Variant::Color3uint8(c)) => Some([c.r, c.g, c.b]),
            _ => None,
        });
        let mut clear = first
            .and_then(|r| match self.game.doc.prop(r, "Transparency") {
                Some(Variant::Float32(v)) => Some(v),
                _ => None,
            })
            .unwrap_or(0.0);
        let mat = self.selected_parts_material();
        let v2022 = rustudio_render::scene::use_2022_materials(&self.game.doc);
        let (mut color, mut material, mut dialog, mut close, mut glassy) = (None, None, false, false, None);
        let shift = if motion::reduced() { Vec2::ZERO } else { from * (1.0 - k) };
        let r = r.translate(shift);
        egui::Area::new(Id::new("rush_paint")).order(Order::Middle).fixed_pos(r.min).constrain(false).interactable(k > 0.5).show(ctx, |ui| {
            if !egui::containers::fit::windows_up(ctx) {
                ctx.move_to_top(ui.layer_id());
            }
            ui.multiply_opacity(k.clamp(0.0, 1.0));
            ui.allocate_rect(r, Sense::click_and_drag());
            kit::glass(ui.painter(), r, 26, Glass::Thick);
            kit::text(ui.painter(), pos2(r.left() + 18.0, r.top() + 27.0), Align2::LEFT_CENTER, "Paint", t::TYPE_HEADING + 1.0, W::Bold, t::text());
            let mut top = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(pos2(r.right() - 52.0, r.top() + 5.0), Vec2::splat(44.0))));
            close = kit::icon_button(&mut top, 30.0, "x", "Close").clicked();
            let inner = Rect::from_min_max(r.min + vec2(16.0, 52.0), r.max - vec2(16.0, 6.0));
            let mut c = ui.new_child(egui::UiBuilder::new().max_rect(inner));
            c.set_clip_rect(Rect::from_min_max(pos2(r.left(), inner.top()), r.max));
            c.style_mut().spacing.scroll = egui::style::ScrollStyle::floating();
            egui::ScrollArea::vertical().id_salt("rush_paint_body").auto_shrink([false, false]).scroll_source(egui::scroll_area::ScrollSource::ALL).show(&mut c, |ui| {
                let w = ui.available_width();
                // Colours: 10 across on a phone held upright, 7 in the side panel.
                let cols = if w > 340.0 { 10 } else { 7 };
                let cw = w / cols as f32;
                let rows = (COLORS.len() + 1).div_ceil(cols);
                let (g, _) = ui.allocate_exact_size(vec2(w, rows as f32 * (cw.min(44.0) + 2.0)), Sense::hover());
                let ch = cw.min(44.0) + 2.0;
                for i in 0..=COLORS.len() {
                    let cell = Rect::from_min_size(g.min + vec2((i % cols) as f32 * cw, (i / cols) as f32 * ch), vec2(cw, ch));
                    let resp = ui.interact(cell, Id::new(("rush_color", i)), Sense::click());
                    let rad = (cw.min(ch) * 0.5 - 4.0).min(16.0);
                    if let Some(&[cr, cg, cb]) = COLORS.get(i) {
                        let on = now == Some([cr, cg, cb]);
                        kit::paint_pressable(ui, cell, &resp, &format!("Colour {}", i + 1), |ui, c, _| {
                            ui.painter().circle_filled(c.center(), rad, Color32::from_rgb(cr, cg, cb));
                            ui.painter().circle_stroke(c.center(), rad, Stroke::new(0.75, t::text().gamma_multiply(0.25)));
                            if on {
                                ui.painter().circle_stroke(c.center(), rad + 3.0, Stroke::new(2.0, t::accent_ink()));
                            }
                        });
                        if resp.clicked() {
                            color = Some([cr, cg, cb]);
                        }
                    } else {
                        kit::paint_pressable(ui, cell, &resp, "Any colour", |ui, c, _| {
                            ui.painter().circle_filled(c.center(), rad, t::text().gamma_multiply(0.12));
                            ti::paint(ui.painter(), Rect::from_center_size(c.center(), Vec2::splat(rad * 1.15)), "color-picker", t::text());
                        });
                        dialog = resp.clicked();
                    }
                }
                ui.add_space(12.0);
                kit::label(ui, "Material", t::TYPE_LABEL, W::Semibold, t::text_dim());
                ui.add_space(6.0);
                let mats = crate::ribbon_quick::part_materials();
                egui::ScrollArea::horizontal().id_salt("rush_materials").scroll_source(egui::scroll_area::ScrollSource::ALL).scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        for (name, n) in &mats {
                            let words = crate::ribbon_quick::display_name(name).replace("Smooth Plastic", "Smooth");
                            let on = mat == Some(*n);
                            let resp = kit::pressable(ui, vec2(66.0, 84.0), &words, |ui, r, _| {
                                let q = Rect::from_min_size(r.min, Vec2::splat(66.0)).shrink(2.0);
                                let p = ui.painter();
                                match crate::ribbon_quick::thumb(ctx, *n, v2022) {
                                    Some(tex) => {
                                        p.add(egui::epaint::RectShape::filled(q, t::radius(14), Color32::WHITE).with_texture(tex.id(), Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0))));
                                    }
                                    None => {
                                        // Its picture isn't here yet: a colour that says what it is.
                                        let [a, b, c] = material_tint(name);
                                        p.rect_filled(q, t::radius(14), Color32::from_rgb(a, b, c));
                                    }
                                }
                                if on {
                                    p.rect_stroke(q.expand(1.0), t::radius(15), Stroke::new(2.5, t::accent_ink()), StrokeKind::Outside);
                                }
                                kit::text_in(p, pos2(r.center().x, r.bottom() - 8.0), Align2::CENTER_CENTER, &words, 10.5, if on { W::Semibold } else { W::Medium }, t::text(), 70.0);
                            });
                            if resp.clicked() {
                                material = Some((words, *n));
                            }
                        }
                    });
                });
                ui.add_space(10.0);
                kit::label(ui, "See-through", t::TYPE_LABEL, W::Semibold, t::text_dim());
                if kit::slider(ui, Id::new("rush_clear"), &mut clear, 0.0, 1.0, 0.05, w).changed() {
                    glassy = Some(clear);
                }
                ui.add_space(14.0);
            });
        });
        if let Some([a, b, c]) = color {
            haptic(HapticKind::Tick);
            self.rush_set_parts("Set Color", "Color", Variant::Color3uint8(Color3uint8::new(a, b, c)), false);
        }
        if let Some((_, n)) = material {
            haptic(HapticKind::Tick);
            self.rush_set_parts("Set Material", "Material", Variant::Enum(rbx_dom_weak::types::Enum::from_u32(n)), false);
        }
        if let Some(v) = glassy {
            self.rush_set_parts("Set Transparency", "Transparency", Variant::Float32(v), true);
        }
        if dialog {
            haptic(HapticKind::Tick);
            self.open_color_dialog("Color", now.unwrap_or([163, 162, 165]));
        }
        if close {
            haptic(HapticKind::Tick);
            self.rush.shell.paint = false;
        }
    }

    // ── Sheets ───────────────────────────────────────────────────────────────

    fn rush_shell_sheet(&mut self, ctx: &Context) {
        let Some(sheet) = self.rush.shell.sheet.clone() else { return };
        let mut open = self.rush.shell.sheet_open;
        let mut next = None;
        let name = self.rush_project_name();
        let (title, tall): (&str, f32) = match &sheet {
            ShellSheet::Add => ("Add", 0.80),
            ShellSheet::More => (if name.is_empty() { "Untitled" } else { &name }, 0.86),
            ShellSheet::Rename(..) => ("Rename", 0.62),
            ShellSheet::Versions => ("Earlier versions", 0.70),
            ShellSheet::GettingReady => ("Getting Play ready", 0.62),
            ShellSheet::Check(false) => ("Game check", 0.80),
            ShellSheet::Check(true) => ("Before you publish", 0.80),
            ShellSheet::Scripts(_) => ("Ready-made scripts", 0.86),
        };
        let shown = kit::sheet(ctx, kit::Sheet { id: "shell", title, tall }, &mut open, |ui, open| {
            if sheet == ShellSheet::Add {
                self.rush_add_tabs(ui);
                ui.add_space(10.0);
            }
            let one = if let ShellSheet::Scripts(Some(i)) = &sheet { i + 1 } else { 0 };
            egui::ScrollArea::vertical().id_salt(("rush_shell_sheet", title.len(), self.rush.shell.add_tab, one)).auto_shrink([false, false]).scroll_source(egui::scroll_area::ScrollSource::ALL).show(ui, |ui| {
                ui.style_mut().spacing.scroll = egui::style::ScrollStyle::floating();
                ui.add_space(4.0);
                match &sheet {
                    ShellSheet::Add => self.rush_sheet_add(ui, open, &mut next),
                    ShellSheet::More => self.rush_sheet_more(ui, open, &mut next),
                    ShellSheet::Rename(s, e) => self.rush_sheet_rename_open(ui, s, e.as_deref(), open, &mut next),
                    ShellSheet::Versions => self.rush_sheet_versions(ui, open),
                    ShellSheet::GettingReady => self.rush_sheet_getting_ready(ui, open),
                    ShellSheet::Check(publish) => self.rush_sheet_check(ui, open, *publish),
                    ShellSheet::Scripts(one) => self.rush_sheet_scripts(ui, *one, open, &mut next),
                }
                ui.add_space(crate::android_bridge::safe_insets_for(ui.ctx())[3] + 24.0);
            });
        });
        self.rush.shell.sheet_open = open;
        if next.is_some() {
            self.rush.shell.sheet = next;
        }
        if shown.is_none() && !open {
            self.rush.shell.sheet = None;
            ctx.data_mut(|d| d.remove::<bool>(Id::new("rush_more_share")));
        }
    }

    /// Waits for Roblox's character, camera and joystick, then starts Play.
    fn rush_sheet_getting_ready(&mut self, ui: &mut Ui, open: &mut bool) {
        use rustudio_core::studio_content::{self as content, InstallState};
        let ctx = ui.ctx().clone();
        let w = ui.available_width();
        if rustudio_core::default_scripts::studio_dir().is_some() && *open {
            *open = false;
            self.rush_play(&ctx);
            return;
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(300));
        let state = content::install_state();
        let failed = matches!(state, InstallState::Failed(_));
        kit::label(ui, "Play uses Roblox's own character, camera and joystick. RushStudio downloads them from Roblox once, about 60 MB.", t::TYPE_BODY, W::Regular, t::text_dim());
        ui.add_space(20.0);
        let (r, _) = ui.allocate_exact_size(vec2(w, 74.0), Sense::hover());
        let to = if let InstallState::Working(k) = state { k.max(0.03) } else { 0.03 };
        let k = motion::spring(&ctx, Id::new("rush_ready_bar"), to, Spring::MOVE);
        let p = ui.painter();
        p.rect_filled(r, t::radius(18), t::surface());
        let word = if failed { "The download stopped. Check your internet." } else { "Downloading. Your game starts by itself." };
        kit::text_in(p, pos2(r.left() + 18.0, r.top() + 27.0), Align2::LEFT_CENTER, word, t::TYPE_BODY, W::Semibold, if failed { t::danger() } else { t::text() }, w - 36.0);
        let line = Rect::from_min_size(pos2(r.left() + 18.0, r.bottom() - 24.0), vec2(w - 36.0, 6.0));
        p.rect_filled(line, t::radius(3), t::border());
        p.rect_filled(Rect::from_min_size(line.min, vec2(line.width() * k.clamp(0.0, 1.0), 6.0)), t::radius(3), if failed { t::danger() } else { t::accent() });
        ui.add_space(20.0);
        if failed {
            if kit::button(ui, w, Some("refresh"), "Try again", Kind::Primary).clicked() {
                content::retry_now();
            }
            ui.add_space(12.0);
        }
        if kit::button(ui, w, None, "Play without them", Kind::Quiet).clicked() {
            self.rush.shell.play_bare = true;
            *open = false;
            self.rush_play(&ctx);
        }
        ui.add_space(8.0);
        kit::label(ui, "Without them there is no camera or joystick, so you can only watch your game run.", t::TYPE_LABEL, W::Regular, t::text_dim());
    }

    fn rush_add_tabs(&mut self, ui: &mut Ui) {
        let pro = self.rush.mode == EditorMode::Pro;
        let names: &[&str] = if pro { &["Shapes", "Game", "Fight", "People", "Robux", "Scenery", "Objects"] } else { &["Game", "Fight", "People", "Robux", "Scenery", "Shapes"] };
        let w = ui.available_width();
        let sel = self.rush.shell.add_tab.min(names.len() - 1);
        if let Some(i) = kit::segmented(ui, Id::new("rush_add_tab"), names, sel, w, 42.0) {
            self.rush.shell.add_tab = i;
        }
    }

    fn rush_sheet_add(&mut self, ui: &mut Ui, open: &mut bool, next: &mut Option<ShellSheet>) {
        let ctx = ui.ctx().clone();
        let pro = self.rush.mode == EditorMode::Pro;
        let tab = self.rush.shell.add_tab;
        let kind = match (pro, tab) {
            (true, 0) | (false, 5) => 0,
            (true, 1) | (false, 0) => 1,
            (true, 5) | (false, 4) => 2,
            (true, 2) | (false, 1) => 4,
            (true, 3) | (false, 2) => 5,
            (true, 4) | (false, 3) => 6,
            _ => 3,
        };
        let w = ui.available_width();
        let cols = ((w / 118.0) as usize).clamp(3, 5);
        let gap = 10.0;
        let cw = (w - gap * (cols as f32 - 1.0)) / cols as f32;
        let mut picture_grid = |ui: &mut Ui, items: &[(&'static str, &'static str)]| -> Option<usize> {
            let mut hit = None;
            for (row, chunk) in items.chunks(cols).enumerate() {
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = gap;
                    for (i, (id, name)) in chunk.iter().enumerate() {
                        let pic = piece_picture(&ctx, id);
                        let resp = kit::pressable(ui, vec2(cw, cw * 0.86 + 28.0), name, |ui, r, k| {
                            let p = ui.painter();
                            let q = Rect::from_min_size(r.min, vec2(cw, cw * 0.86));
                            match pic {
                                Some(tex) => {
                                    p.add(egui::epaint::RectShape::filled(q, t::radius(18), kit::pressed_fill(Color32::WHITE, k)).with_texture(tex, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0))));
                                }
                                None => {
                                    p.rect_filled(q, t::radius(18), t::elevated());
                                }
                            }
                            kit::text_in(p, pos2(r.center().x, r.bottom() - 13.0), Align2::CENTER_CENTER, name, t::TYPE_LABEL, W::Medium, t::text(), cw);
                        });
                        if resp.clicked() {
                            hit = Some(row * cols + i);
                        }
                    }
                });
                ui.add_space(gap);
            }
            hit
        };
        match kind {
            0 => {
                let items: Vec<_> = SHAPES.iter().map(|s| (s.0, s.1)).collect();
                if let Some(i) = picture_grid(ui, &items) {
                    haptic(HapticKind::Click);
                    *open = false;
                    let (_, name, act) = SHAPES[i];
                    if act == "insert_spawn" {
                        let parent = self.game.doc.workspace().unwrap_or_else(|| self.game.doc.dom.root_ref());
                        self.insert_class("SpawnLocation", parent);
                    } else {
                        self.ui_action(&ctx, act);
                    }
                    self.rush_added(&ctx, name);
                }
            }
            1 | 2 | 4 | 5 | 6 => {
                let group = match kind {
                    1 => PieceGroup::Gameplay,
                    2 => PieceGroup::Scenery,
                    4 => PieceGroup::Fight,
                    6 => PieceGroup::Robux,
                    _ => PieceGroup::People,
                };
                let list: Vec<_> = worlds::PIECES.iter().filter(|p| p.group == group).collect();
                let items: Vec<_> = list.iter().map(|p| (p.id, p.name)).collect();
                if kind != 2 {
                    let words = match kind {
                        1 => "These already work. Drop one in and press Play.",
                        6 => "Players pay Robux, and Roblox pays you. In Play everything is free to try.",
                        4 => "Drop in enemies and a weapon, and you have a fighting game. Tap one, then Behaviors, to change it.",
                        _ => "Characters talk and give quests, and pets follow whoever adopts them. Tap one, then Behaviors, to change what it says.",
                    };
                    kit::label(ui, words, t::TYPE_BODY, W::Regular, t::text_dim());
                    ui.add_space(12.0);
                }
                if let Some(i) = picture_grid(ui, &items) {
                    haptic(HapticKind::Click);
                    *open = false;
                    self.rush_add_piece(&ctx, list[i]);
                }
                if kind == 1 {
                    ui.add_space(14.0);
                    kit::label(ui, "Rounds", t::TYPE_HEADING, W::Semibold, t::text());
                    ui.add_space(4.0);
                    kit::label(ui, "A lobby, a timer, a winner, and it starts again. Add the lobby and an arena, and it's a game.", t::TYPE_BODY, W::Regular, t::text_dim());
                    ui.add_space(12.0);
                    let list: Vec<_> = worlds::PIECES.iter().filter(|p| p.group == PieceGroup::Rounds).collect();
                    let items: Vec<_> = list.iter().map(|p| (p.id, p.name)).collect();
                    if let Some(i) = picture_grid(ui, &items) {
                        haptic(HapticKind::Click);
                        *open = false;
                        self.rush_add_piece(&ctx, list[i]);
                    }
                }
                if kind == 6 {
                    ui.add_space(10.0);
                    super::robux::help(ui);
                }
            }
            _ => {
                let mut hit = None;
                kit::group(ui, "", "", |ui| {
                    if kit::row(ui, Some(("code", t::success())), "Ready-made scripts", "Double jump, rounds, teams, save scores and more", Trail::Chevron, true).clicked() {
                        *next = Some(ShellSheet::Scripts(None));
                    }
                });
                kit::group(ui, "", "Scripts and lights go inside whatever is selected.", |ui| {
                    for (i, (_, name, icon)) in OBJECTS.iter().enumerate() {
                        if kit::row(ui, Some((icon, t::accent())), name, "", Trail::None, i + 1 == OBJECTS.len()).clicked() {
                            hit = Some(i);
                        }
                    }
                });
                if let Some(i) = hit {
                    *open = false;
                    self.rush_add_object(OBJECTS[i].0);
                    self.show_mobile_toast("plus", format!("Added {}", OBJECTS[i].1), ActionToastTone::Success);
                }
            }
        }
    }

    fn rush_added(&mut self, ctx: &Context, name: &str) {
        if self.rush.mode == EditorMode::Easy {
            self.execute_mobile_action(ctx, A::ToolMove);
            self.show_mobile_toast("arrows-move", format!("{name} added. Drag an arrow to move it."), ActionToastTone::Success);
        } else {
            self.show_mobile_toast("plus", format!("Added {name}"), ActionToastTone::Success);
        }
    }

    fn rush_add_piece(&mut self, ctx: &Context, piece: &'static worlds::Piece) {
        let at = self.spawn_point(piece.size.into());
        self.rush.shell.pieces += 1;
        let tag = (self.game.doc.dom.descendants().count() as u32).wrapping_mul(7).wrapping_add(self.rush.shell.pieces) % 10_000;
        let Some(b) = worlds::build_piece(piece.id, [at.x, at.y - piece.size[1] * 0.5, at.z], tag) else { return };
        let parent = self.game.doc.workspace().unwrap_or_else(|| self.game.doc.dom.root_ref());
        let r = self.game.doc.insert(parent, b);
        self.select_created(vec![r]);
        self.rush_added(ctx, piece.name);
    }

    fn rush_add_object(&mut self, class: &str) {
        let doc = &self.game.doc;
        let service = |name: &str| doc.dom.root().children().iter().copied().find(|&c| doc.class_of(c).as_deref() == Some(name));
        let sel = doc.selection.first().copied();
        let parent = match class {
            "ScreenGui" => service("StarterGui"),
            "Script" => sel.or_else(|| service("ServerScriptService")),
            "LocalScript" => sel.or_else(|| service("StarterPlayer").and_then(|s| doc.find_child(s, "StarterPlayerScripts")).or_else(|| service("StarterPlayer"))),
            "ModuleScript" | "RemoteEvent" => sel.or_else(|| service("ReplicatedStorage")),
            "SpawnLocation" | "Model" | "Folder" => doc.workspace(),
            _ => sel.or_else(|| doc.workspace()),
        }
        .or_else(|| doc.workspace())
        .unwrap_or_else(|| doc.dom.root_ref());
        self.insert_class(class, parent);
    }

    fn rush_sheet_more(&mut self, ui: &mut Ui, open: &mut bool, next: &mut Option<ShellSheet>) {
        let ctx = ui.ctx().clone();
        let w = ui.available_width();
        let blue = t::accent();
        let pro = self.rush.mode == EditorMode::Pro;
        let library = self.rush_in_library();
        let share_only = ctx.data(|d| d.get_temp::<bool>(Id::new("rush_more_share")).unwrap_or(false));
        let playing = self.game.is_playing();

        if !share_only {
            if let Some(i) = kit::segmented(ui, Id::new("rush_more_mode"), &["Easy", "Pro"], usize::from(pro), w, 44.0) {
                self.rush_set_mode(if i == 0 { EditorMode::Easy } else { EditorMode::Pro });
                self.rush.shell.add_tab = 0;
            }
            ui.add_space(8.0);
            kit::label(ui, self.rush.mode.blurb(), t::TYPE_LABEL, W::Regular, t::text_dim());
            ui.add_space(18.0);
        }
        if !share_only {
            ui.add_enabled_ui(!playing, |ui| {
                kit::group(ui, "", "", |ui| {
                    if kit::row(ui, Some(("device-mobile", t::success())), "Screens", "Menus, buttons, health bars and counters", Trail::Chevron, true).clicked() {
                        *open = false;
                        self.rush_open_screens();
                    }
                });
            });
        }
        kit::group(ui, "Project", "", |ui| {
            let dirty = self.game.doc.dirty() || self.game.doc.path.is_none();
            ui.add_enabled_ui(!playing, |ui| {
                if kit::row(ui, Some(("device-floppy", blue)), "Save", if dirty { "" } else { "Everything is saved" }, Trail::None, false).clicked() {
                    *open = false;
                    self.ui_action(&ctx, "save");
                }
            });
            if library && !share_only {
                if kit::row(ui, Some(("pencil", blue)), "Rename", "", Trail::Chevron, false).clicked() {
                    *next = Some(ShellSheet::Rename(self.rush_project_name(), None));
                }
                if kit::row(ui, Some(("history", blue)), "Earlier versions", "", Trail::Chevron, false).clicked() {
                    *next = Some(ShellSheet::Versions);
                }
            }
            if library && super::share::any() && kit::row(ui, Some(("share-3", blue)), "Share by link", "A friend opens it and makes their own version", Trail::None, false).clicked() {
                *open = false;
                if !playing {
                    self.rush_save(true);
                }
                if let Some(file) = self.game.doc.path.clone() {
                    self.rush_share(&file);
                }
            }
            if kit::row(ui, Some(("file-export", blue)), "Export a copy", "A .rbxl file for Roblox Studio", Trail::None, false).clicked() {
                *open = false;
                self.rush_export_open(&ctx);
            }
            if kit::row(ui, Some(("checklist", blue)), "Check your game", "Finds broken things before players do", Trail::Chevron, false).clicked() {
                self.rush_check_now();
                *next = Some(ShellSheet::Check(false));
            }
            let signed = self.game.account.signed_in();
            if kit::row(ui, Some(("upload", blue)), "Publish to Roblox", if signed { "" } else { "Needs your Roblox sign-in" }, Trail::None, true).clicked() {
                // Something broken comes up first. It never stops them.
                if signed && !playing && self.rush_check_now() {
                    *next = Some(ShellSheet::Check(true));
                    return;
                }
                *open = false;
                if signed {
                    self.ui_action(&ctx, "publish");
                } else {
                    self.game.account.open = true;
                }
            }
        });
        if share_only {
            return;
        }
        if pro {
            kit::label(ui, "Panels", t::TYPE_LABEL, W::Semibold, t::text_dim());
            ui.add_space(8.0);
            let cols = ((w / 88.0) as usize).clamp(4, 6);
            let cw = (w - 8.0 * (cols as f32 - 1.0)) / cols as f32;
            for chunk in PRO_PANELS.chunks(cols) {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    for (d, a) in chunk {
                        let on = self.mobile_ui.open_drawer == Some(*d);
                        let word = panel_word(*d);
                        let resp = kit::pressable(ui, vec2(cw, 72.0), word, |ui, r, k| {
                            let p = ui.painter();
                            p.rect_filled(r, t::radius(18), kit::pressed_fill(if on { t::accent() } else { t::surface() }, k));
                            let ink = if on { t::on_accent() } else { t::text() };
                            ti::paint(p, Rect::from_center_size(pos2(r.center().x, r.top() + 26.0), Vec2::splat(23.0)), d.icon(), ink);
                            kit::text_in(p, pos2(r.center().x, r.bottom() - 17.0), Align2::CENTER_CENTER, word, 11.5, W::Medium, ink, cw - 4.0);
                        });
                        if resp.clicked() {
                            *open = false;
                            self.rush.shell.paint = false;
                            self.execute_mobile_action(&ctx, *a);
                        }
                    }
                });
                ui.add_space(8.0);
            }
            ui.add_space(18.0);
        }
        kit::group(ui, "Building", if pro { "" } else { "Snapping keeps things lined up." }, |ui| {
            let snap = self.game.snap_move;
            let step = format!("{} studs", self.game.move_inc);
            if kit::row(ui, None, "Snap to steps", if snap { &step } else { "" }, Trail::Switch(snap), false).clicked() {
                self.game.snap_move = !snap;
                self.game.snap_rotate = !snap;
                self.ui.layout_dirty = true;
            }
            if snap {
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.add_space(14.0);
                    let steps = [0.1f32, 0.5, 1.0, 2.0, 4.0];
                    let sel = (0..steps.len()).min_by(|a, b| (steps[*a] - self.game.move_inc).abs().total_cmp(&(steps[*b] - self.game.move_inc).abs())).unwrap_or(2);
                    let sw = ui.available_width() - 14.0;
                    if let Some(i) = kit::segmented(ui, Id::new("rush_step"), &["0.1", "0.5", "1", "2", "4"], sel, sw, 38.0) {
                        self.game.move_inc = steps[i];
                        self.ui.layout_dirty = true;
                    }
                });
                ui.add_space(12.0);
            }
            if kit::row(ui, None, "Grid", "", Trail::Switch(self.show_grid), !pro).clicked() {
                self.show_grid = !self.show_grid;
                self.ui.layout_dirty = true;
            }
            if pro {
                if kit::row(ui, None, "Move along the part's own axes", "", Trail::Switch(self.game.local_space), false).clicked() {
                    self.game.local_space = !self.game.local_space;
                    self.ui.layout_dirty = true;
                }
                if kit::row(ui, None, "Collisions while dragging", "", Trail::Switch(self.collisions), false).clicked() {
                    self.collisions = !self.collisions;
                }
                if kit::row(ui, None, "Camera stick", "", Trail::Switch(self.mobile_ui.show_fly_pad), true).clicked() {
                    self.mobile_ui.show_fly_pad = !self.mobile_ui.show_fly_pad;
                    self.ui.layout_dirty = true;
                }
            }
        });
        kit::group(ui, "", "", |ui| {
            if pro {
                if kit::row(ui, Some(("adjustments", t::text_dim())), "Game settings", "", Trail::Chevron, false).clicked() {
                    *open = false;
                    self.ui_action(&ctx, "experience_settings");
                }
                if kit::row(ui, Some(("device-mobile", t::text_dim())), "Try another screen size", "", Trail::Chevron, false).clicked() {
                    *open = false;
                    self.execute_mobile_action(&ctx, A::DeviceSimulator);
                }
                if kit::row(ui, Some(("tools", t::text_dim())), "Every other option", "View, rigs, plugins, team", Trail::Chevron, false).clicked() {
                    *open = false;
                    self.mobile_ui.menu_open = true;
                }
            }
            if kit::row(ui, Some(("eye-off", t::text_dim())), "Hide the controls", "", Trail::None, false).clicked() {
                *open = false;
                self.mobile_ui.open_drawer = None;
                self.rush.shell.paint = false;
                self.mobile_ui.hud_hidden = true;
            }
            if super::contact::problem_url().is_some() && kit::row(ui, Some(("message-report", t::text_dim())), "Report a problem", "", Trail::Chevron, false).clicked() {
                *open = false;
                self.rush.settings.show(super::settings::Cat::Help);
                self.rush.shell.settings = true;
            }
            if kit::row(ui, Some(("settings", t::text_dim())), "Settings", "", Trail::Chevron, true).clicked() {
                *open = false;
                self.rush.shell.settings = true;
            }
        });
    }

    /// Exports what is open now: saves first, so the file is what you see.
    fn rush_export_open(&mut self, ctx: &Context) {
        if self.rush_in_library() {
            self.rush_save(true);
            if let Some(f) = self.game.doc.path.clone() {
                self.rush_export(&f);
            }
        } else {
            self.ui_action(ctx, "save_as");
        }
    }

    fn rush_sheet_rename_open(&mut self, ui: &mut Ui, text: &str, err: Option<&str>, open: &mut bool, next: &mut Option<ShellSheet>) {
        let mut s = text.to_string();
        let r = kit::text_field(ui, "rush_rename_open", "Project name", &mut s);
        let enter = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        let mut err = if s == text { err.map(str::to_owned) } else { None };
        if let Some(e) = &err {
            ui.add_space(8.0);
            kit::label(ui, e, t::TYPE_LABEL, W::Medium, t::danger());
        }
        ui.add_space(16.0);
        let w = ui.available_width();
        if kit::button(ui, w, None, "Save name", Kind::Primary).clicked() || enter {
            let file = self.game.doc.path.clone().unwrap_or_default();
            match self.rush_rename_project(&file, &s) {
                Ok(_) => {
                    haptic(HapticKind::Click);
                    *open = false;
                }
                Err(e) => err = Some(e),
            }
        }
        if *open {
            *next = Some(ShellSheet::Rename(s, err));
        }
    }

    fn rush_sheet_versions(&mut self, ui: &mut Ui, open: &mut bool) {
        let Some(file) = self.game.doc.path.clone() else { return };
        let list = library::backups(&library::root(), &file);
        kit::label(ui, if list.is_empty() { "None yet. One is kept each time you save." } else { "Restoring one keeps today's version in this list too." }, t::TYPE_BODY, W::Regular, t::text_dim());
        ui.add_space(14.0);
        if list.is_empty() {
            return;
        }
        let mut pick = None;
        kit::group(ui, "", "", |ui| {
            for (i, b) in list.iter().enumerate() {
                if kit::row(ui, Some(("history", t::accent())), &library::when(b.at, std::time::SystemTime::now()), &library::size_text(b.size), Trail::Value("Restore"), i + 1 == list.len()).clicked() {
                    pick = Some(b.clone());
                }
            }
        });
        if let Some(b) = pick {
            haptic(HapticKind::Click);
            *open = false;
            self.rush_restore_backup(&file, &b);
        }
    }

    /// Settings, over the editor. Returns true while it covers the scene.
    pub fn rush_editor_settings(&mut self, ui: &mut Ui, ctx: &Context) -> bool {
        if !self.rush.shell.settings {
            return false;
        }
        let ins = crate::android_bridge::safe_insets_for(ctx);
        let screen = ctx.content_rect();
        let wide = screen.width() >= 680.0;
        egui::CentralPanel::default().frame(egui::Frame::NONE.fill(t::bg())).show(ui, |ui| {
            let full = ui.max_rect();
            let r = Rect::from_min_max(pos2(full.left() + ins[0], full.top()), pos2(full.right() - ins[2], full.bottom()));
            let mut c = ui.new_child(egui::UiBuilder::new().max_rect(r));
            c.set_clip_rect(r);
            self.rush_settings_page(&mut c, ins[1].max(8.0), ins[3] + 24.0, if wide { 24.0 } else { 20.0 }, wide);
        });
        let done = Rect::from_min_size(pos2(screen.right() - ins[2] - 92.0, screen.top() + ins[1].max(8.0) + 4.0), vec2(80.0, 40.0));
        egui::Area::new(Id::new("rush_settings_done")).order(Order::Foreground).fixed_pos(done.min).show(ctx, |ui| {
            if kit::button_h(ui, done.size(), None, "Done", Kind::Tinted).clicked() {
                haptic(HapticKind::Tick);
                self.rush.shell.settings = false;
                self.rush.settings.leave();
            }
        });
        true
    }

    /// Android back inside the shell. Returns whether it did something.
    pub fn rush_shell_back(&mut self) -> bool {
        if !self.rush.shell.settings && self.rush_screens_back() {
            return true;
        }
        if self.rush.shell.settings {
            if !self.rush.settings.back() {
                self.rush.shell.settings = false;
            }
            return true;
        }
        if self.rush.shell.sheet_open {
            self.rush.shell.sheet_open = false;
            return true;
        }
        if self.rush.shell.paint && self.has_selected_parts() {
            self.rush.shell.paint = false;
            return true;
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_icon_and_picture_exists() {
        let mut icons: Vec<&str> = EASY.iter().chain(&PRO_TOOLS).map(|j| j.icon).collect();
        icons.extend(PRO_NAV.iter().map(|n| n.0));
        icons.extend(PRO_PANELS.iter().map(|p| p.0.icon()));
        icons.extend(OBJECTS.iter().map(|o| o.2));
        icons.extend(["chevron-left", "share-3", "dots", "arrow-back-up", "arrow-forward-up", "player-play-filled", "eye", "eye-off", "copy", "trash", "check", "anchor", "folder-plus", "folder-minus", "focus-2", "color-picker", "device-floppy", "pencil", "history", "file-export", "upload", "adjustments", "device-mobile", "tools", "settings", "hand-finger"]);
        for i in icons {
            assert!(ti::has(i), "{i}");
        }
        // Every icon named at a call in the product screens.
        let calls = [r#"icon_button(ui, "#, r#"icon_button(&mut "#, r#"ti::paint("#, "Some((\"", "Some(\"", "kit::empty(ui, \"", "kit::tile("];
        for src in [include_str!("shell.rs"), include_str!("settings.rs"), include_str!("behaviors_ui.rs"), include_str!("academy.rs"), include_str!("kit.rs"), include_str!("screens.rs"), include_str!("../start_page/rush_home.rs")] {
            let src = src.split("#[cfg(test)]").next().unwrap();
            for line in src.lines().filter(|l| calls.iter().any(|c| l.contains(c)) && !l.contains("Some(\"1") && !l.contains("Some(\"0")) {
                // The first quoted word after the call is the icon.
                let at = calls.iter().filter_map(|c| line.find(c)).min().unwrap();
                if let Some(name) = line[at..].split('"').nth(1) {
                    if !name.is_empty() && name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-') {
                        assert!(ti::has(name), "{name} in: {line}");
                    }
                }
            }
        }
        for b in crate::rush::behaviors::all() {
            assert!(ti::has(b.icon), "{}", b.icon);
        }
        for id in worlds::PIECES.iter().map(|p| p.id).chain(SHAPES.iter().map(|s| s.0)) {
            assert!(piece_jpg(id).is_some_and(|b| image::load_from_memory(b).is_ok()), "{id}");
        }
    }

    #[test]
    fn easy_names_use_plain_words() {
        let words: Vec<&str> = EASY.iter().map(|j| j.name).collect();
        assert_eq!(words, ["Add", "Move", "Turn", "Size", "Paint", "Behaviors", "Things"]);
        assert!(words.iter().all(|w| !w.contains(' ') && w.len() <= 9), "they fit under an icon");
    }

    #[test]
    fn every_panel_is_reachable_in_pro() {
        let nav: Vec<A> = PRO_NAV.iter().filter_map(|n| n.2).collect();
        for a in A::ALL.iter().filter(|a| format!("{a:?}").starts_with("Drawer")) {
            assert!(nav.contains(a) || PRO_PANELS.iter().any(|p| p.1 == *a), "{a:?}");
        }
    }
}
