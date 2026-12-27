//! The RushStudio component kit: type, press feedback, glass, sheets, lists
//! and switches. Screens are assembled from these so the same thing always
//! looks and behaves the same.
//!
//! - Feedback starts on touch-down, before the tap is even decided.
//! - Everything animates with [`motion`] springs, from where it is now.
//! - Floating chrome is a real blurred material over the content behind it;
//!   content surfaces are solid.

use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::Arc;

use egui::{
    emath::TSTransform, pos2, text::LayoutJob, vec2, Align2, Color32, Context, CornerRadius, FontFamily, FontId, Galley, Id, LayerId,
    Painter, Pos2, Rect, Response, Sense, Shape, Stroke, StrokeKind, TextFormat, TextureId, Ui, Vec2,
};
use rustudio_engine::{theme, ti};

use super::motion::{self, Moving, Spring};
use super::tokens as t;
use crate::android_bridge::{haptic, HapticKind};

// ── Type ─────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum W {
    Regular,
    Medium,
    Semibold,
    Bold,
}

fn family(w: W) -> FontFamily {
    match w {
        W::Regular => FontFamily::Proportional,
        W::Medium => FontFamily::Name("medium".into()),
        W::Semibold => FontFamily::Name("semibold".into()),
        W::Bold => FontFamily::Name("bold".into()),
    }
}

pub fn font(size: f32, w: W) -> FontId {
    FontId::new(size, family(w))
}

/// Letter-spacing for a size: large type is tightened, small type opened up.
pub fn tracking(size: f32) -> f32 {
    let em = if size >= 30.0 {
        -0.022
    } else if size >= 20.0 {
        -0.014
    } else if size >= 16.0 {
        -0.007
    } else if size >= 13.0 {
        0.0
    } else {
        0.012
    };
    em * size
}

/// Line height for a size: tight for headings, looser for reading text.
pub fn leading(size: f32) -> f32 {
    let k = if size >= 28.0 {
        1.1
    } else if size >= 19.0 {
        1.18
    } else if size >= 16.0 {
        1.26
    } else {
        1.36
    };
    (size * k).round()
}

fn job(s: &str, size: f32, w: W, color: Color32, wrap: f32, rows: usize) -> LayoutJob {
    let mut j = LayoutJob::default();
    j.append(
        s,
        0.0,
        TextFormat {
            font_id: font(size, w),
            color,
            extra_letter_spacing: tracking(size),
            line_height: Some(leading(size)),
            ..Default::default()
        },
    );
    j.wrap.max_width = wrap;
    j.wrap.max_rows = rows;
    j
}

/// Lays out text in the kit's type; `rows` past the limit end in "…".
pub fn galley(p: &Painter, s: &str, size: f32, w: W, color: Color32, wrap: f32, rows: usize) -> Arc<Galley> {
    p.layout_job(job(s, size, w, color, wrap, rows))
}

/// Several centred lines; place the result at its middle, not its left edge.
/// `size`, or as much smaller as it takes for `s` to fit in `room` (to a point).
pub fn fit_size(p: &Painter, s: &str, size: f32, w: W, room: f32) -> f32 {
    let wide = |size: f32| galley(p, s, size, w, Color32::WHITE, f32::INFINITY, 1).size().x;
    let whole = wide(size);
    if whole <= room {
        return size;
    }
    // (Letters don't shrink evenly, so the first guess can still be a little wide.)
    let least = size * 0.72;
    let mut now = (size * room / whole - 0.1).max(least);
    while now > least && wide(now) > room - 0.5 {
        now = (now - 0.4).max(least);
    }
    now
}

pub fn galley_centred(p: &Painter, s: &str, size: f32, w: W, color: Color32, wrap: f32, rows: usize) -> Arc<Galley> {
    let mut j = job(s, size, w, color, wrap, rows);
    j.halign = egui::Align::Center;
    p.layout_job(j)
}

/// One line of text at a point.
pub fn text(p: &Painter, pos: Pos2, align: Align2, s: &str, size: f32, w: W, color: Color32) -> Rect {
    text_in(p, pos, align, s, size, w, color, f32::INFINITY)
}

/// One line of text at a point, cut with "…" at `max_w`.
#[allow(clippy::too_many_arguments)]
pub fn text_in(p: &Painter, pos: Pos2, align: Align2, s: &str, size: f32, w: W, color: Color32, max_w: f32) -> Rect {
    let g = galley(p, s, size, w, color, max_w, 1);
    let r = align.anchor_size(pos, g.size());
    p.galley(r.min, g, color);
    r
}

/// A wrapped text block that takes part in layout.
pub fn label(ui: &mut Ui, s: &str, size: f32, w: W, color: Color32) -> Response {
    let wrap = ui.available_width();
    ui.add(egui::Label::new(job(s, size, w, color, wrap, usize::MAX)).selectable(false))
}

// ── Accessibility preferences ────────────────────────────────────────────────

const GLASS_KEY: &str = "rush_reduce_transparency";
const CONTRAST_KEY: &str = "rush_more_contrast";
static LOOK: AtomicU8 = AtomicU8::new(0);
const READ: u8 = 1;
const SOLID: u8 = 2;
const CONTRAST: u8 = 4;

fn look() -> u8 {
    let v = LOOK.load(Ordering::Relaxed);
    if v & READ != 0 {
        return v;
    }
    let on = |k: &str| rustudio_core::rustudio_settings::saved_value(k).and_then(|v| v.as_bool()).unwrap_or(false);
    let v = READ | if on(GLASS_KEY) { SOLID } else { 0 } | if on(CONTRAST_KEY) { CONTRAST } else { 0 };
    LOOK.store(v, Ordering::Relaxed);
    v
}

pub fn reduce_transparency() -> bool {
    look() & SOLID != 0
}
pub fn more_contrast() -> bool {
    look() & CONTRAST != 0
}
pub fn set_reduce_transparency(on: bool) {
    rustudio_core::rustudio_settings::set(GLASS_KEY, on.then_some(serde_json::Value::Bool(true)));
    LOOK.store(0, Ordering::Relaxed);
}
pub fn set_more_contrast(on: bool) {
    rustudio_core::rustudio_settings::set(CONTRAST_KEY, on.then_some(serde_json::Value::Bool(true)));
    LOOK.store(0, Ordering::Relaxed);
}

/// Hairline around content surfaces: only drawn when contrast is asked for.
fn edge() -> Stroke {
    if more_contrast() {
        Stroke::new(1.0, t::text_dim())
    } else {
        Stroke::NONE
    }
}

// ── Glass ────────────────────────────────────────────────────────────────────

/// How heavy a material is. Bigger surfaces are thicker.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Glass {
    /// Buttons and small pills over the viewport.
    Thin,
    /// Toolbars, tab bars.
    Bar,
    /// Sheets and menus.
    Thick,
}

fn glass_tint(g: Glass) -> Color32 {
    let dark = theme::is_dark();
    let a = match g {
        Glass::Thin => 0.52,
        Glass::Bar => 0.62,
        Glass::Thick => 0.80,
    };
    let c = if dark { Color32::from_rgb(24, 26, 31) } else { Color32::from_rgb(250, 250, 252) };
    c.gamma_multiply(a)
}

fn scene(ctx: &Context) -> Option<egui_wgpu::RenderState> {
    ctx.data(|d| d.get_temp::<egui_wgpu::RenderState>(Id::new("rush_render_state")))
}

/// Gives the kit the GPU state the blur needs. Call once at start-up.
pub fn install(ctx: &Context, rs: Option<&egui_wgpu::RenderState>) {
    if let Some(rs) = rs {
        ctx.data_mut(|d| d.insert_temp(Id::new("rush_render_state"), rs.clone()));
    }
}

fn blur_texture(ctx: &Context, g: Glass) -> Option<TextureId> {
    if reduce_transparency() || rustudio_core::rustudio_settings::performance_value("detail") == "low" {
        return None;
    }
    let rs = scene(ctx)?;
    // OpenGL drivers can lose the whole frame in the backdrop pass (seen on
    // Android's GLES): phones without Vulkan get solid bars instead.
    if rs.adapter.get_info().backend == eframe::egui_wgpu::wgpu::Backend::Gl {
        return None;
    }
    Some(rustudio_render::ui_blur::chrome_marker(&rs, if g == Glass::Thin { 1 } else { 2 }))
}

/// Paints a material: soft shadow, blurred backdrop, tint and a lit top edge.
pub fn glass(p: &Painter, r: Rect, radius: u8, g: Glass) {
    glass_faded(p, r, radius, g, 1.0);
}

pub fn glass_faded(p: &Painter, r: Rect, radius: u8, g: Glass, a: f32) {
    if a <= 0.01 || !r.is_positive() {
        return;
    }
    let cr = CornerRadius::same(radius);
    let dark = theme::is_dark();
    let (off, blur, sh) = match g {
        Glass::Thin => (2, 10, if dark { 70 } else { 26 }),
        Glass::Bar => (4, 20, if dark { 90 } else { 34 }),
        Glass::Thick => (10, 40, if dark { 130 } else { 48 }),
    };
    p.add(egui::Shadow { offset: [0, off], blur, spread: 0, color: Color32::from_black_alpha(sh).gamma_multiply(a) }.as_shape(r, cr));
    match blur_texture(p.ctx(), g) {
        Some(tex) => {
            let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
            p.add(egui::epaint::RectShape::filled(r, cr, Color32::WHITE.gamma_multiply(a)).with_texture(tex, uv));
            p.rect_filled(r, cr, glass_tint(g).gamma_multiply(a));
        }
        None => {
            let c = if dark { Color32::from_rgb(30, 33, 39) } else { Color32::from_rgb(252, 252, 253) };
            
            p.rect_filled(r, cr, c.gamma_multiply(a));
        }
    }
    // Light catching the top edge; a full outline when contrast is raised.
    if more_contrast() {
        p.rect_stroke(r, cr, Stroke::new(1.0, t::text_dim().gamma_multiply(a)), StrokeKind::Inside);
    } else {
        let lit = if dark { Color32::from_white_alpha(30) } else { Color32::from_white_alpha(200) };
        p.rect_stroke(r, cr, Stroke::new(0.75, lit.gamma_multiply(a)), StrokeKind::Inside);
    }
}

/// Fades content out where it runs under floating chrome (no hard divider).
pub fn scroll_edge(p: &Painter, r: Rect, top: bool, color: Color32) {
    let mut m = egui::Mesh::default();
    let clear = color.gamma_multiply(0.0);
    let (a, b) = if top { (color, clear) } else { (clear, color) };
    for (pos, c) in [(r.left_top(), a), (r.right_top(), a), (r.right_bottom(), b), (r.left_bottom(), b)] {
        m.colored_vertex(pos, c);
    }
    m.add_triangle(0, 1, 2);
    m.add_triangle(0, 2, 3);
    p.add(Shape::mesh(m));
}

// ── Press feedback ───────────────────────────────────────────────────────────

const TOUCH: &str = "rush_touch_down";
const NO_SCROLL: &str = "rush_no_scroll";

/// A finger that is down but not yet a tap or a scroll. The touch-scroll
/// recogniser holds the press event back until it knows; the highlight must
/// not wait for that. Set once per frame from the app's raw input hook.
pub fn set_touch_down(ctx: &Context, pos: Option<Pos2>) {
    ctx.data_mut(|d| d.insert_temp(Id::new(TOUCH), pos));
}

/// Marks a region whose drags belong to a gesture (sheet handles, sliders),
/// not to scrolling. Lasts for one frame.
pub fn claim_drag(ctx: &Context, r: Rect) {
    ctx.data_mut(|d| d.get_temp_mut_or_default::<Vec<Rect>>(Id::new(NO_SCROLL)).push(r));
}

pub fn drag_claimed(ctx: &Context, pos: Pos2) -> bool {
    ctx.data(|d| d.get_temp::<Vec<Rect>>(Id::new(NO_SCROLL))).is_some_and(|v| v.iter().any(|r| r.contains(pos)))
}

/// Clears last frame's gesture regions. Call before drawing.
pub fn begin_frame(ctx: &Context) {
    ctx.data_mut(|d| d.insert_temp::<Vec<Rect>>(Id::new(NO_SCROLL), Vec::new()));
}

fn touch_in(ui: &Ui, r: Rect) -> bool {
    let Some(pos) = ui.ctx().data(|d| d.get_temp::<Option<Pos2>>(Id::new(TOUCH))).flatten() else { return false };
    r.contains(pos) && ui.clip_rect().contains(pos) && ui.ctx().layer_id_at(pos).is_none_or(|l| l == ui.layer_id())
}

/// How far a control is pressed, 0..1. Goes down at once, springs back.
pub fn press(ui: &Ui, resp: &Response) -> f32 {
    let ctx = ui.ctx();
    let dragging = ctx.input(|i| i.pointer.is_decidedly_dragging());
    let down = ui.is_enabled() && ((resp.is_pointer_button_down_on() && !dragging) || touch_in(ui, resp.rect));
    let id = resp.id.with("press");
    if resp.clicked() && motion::now(ctx, id).is_none_or(|m| m.x < 0.5) {
        // A tap so quick that down and up came in one frame still dips.
        motion::hand_off(ctx, id, 0.75, 0.0);
    }
    motion::spring_from(ctx, id, 0.0, if down { 1.0 } else { 0.0 }, if down { Spring::PRESS } else { Spring::RELEASE }).clamp(-0.2, 1.1)
}

/// Runs `draw`, then scales everything it painted about `about`.
pub fn scaled<R>(ui: &mut Ui, about: Pos2, k: f32, draw: impl FnOnce(&mut Ui) -> R) -> R {
    let layer = ui.layer_id();
    let ctx = ui.ctx().clone();
    let start = ctx.graphics_mut(|g| g.entry(layer).next_idx());
    let out = draw(ui);
    if (k - 1.0).abs() > 0.0005 {
        let tr = TSTransform::from_translation(about.to_vec2()) * TSTransform::from_scaling(k) * TSTransform::from_translation(-about.to_vec2());
        ctx.graphics_mut(|g| {
            let list = g.entry(layer);
            let end = list.next_idx();
            list.transform_range(start, end, tr);
        });
    }
    out
}

/// A custom-drawn control. `draw` gets its rect and how far it is pressed;
/// the whole thing shrinks a little under the finger.
pub fn pressable(ui: &mut Ui, size: Vec2, name: &str, draw: impl FnOnce(&mut Ui, Rect, f32)) -> Response {
    let (r, resp) = ui.allocate_exact_size(size, Sense::click());
    paint_pressable(ui, r, &resp, name, draw);
    resp
}

pub fn paint_pressable(ui: &mut Ui, r: Rect, resp: &Response, name: &str, draw: impl FnOnce(&mut Ui, Rect, f32)) {
    let enabled = ui.is_enabled();
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, name));
    if !ui.is_rect_visible(r.expand(24.0)) {
        return;
    }
    let k = press(ui, resp);
    // Small controls shrink by 4%, large cards by about 5 points.
    let depth = (5.0 / r.width().max(1.0)).clamp(0.012, 0.045);
    scaled(ui, r.center(), 1.0 - depth * k, |ui| draw(ui, r, k));
    if resp.hovered() && enabled {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
}

/// Darkens (or lightens) a fill under the finger.
pub fn pressed_fill(c: Color32, k: f32) -> Color32 {
    let k = k.clamp(0.0, 1.0) * 0.14;
    let to = if theme::is_dark() { 255.0 } else { 0.0 };
    let m = |v: u8| (v as f32 + (to - v as f32) * k).round() as u8;
    Color32::from_rgba_premultiplied(m(c.r()), m(c.g()), m(c.b()), c.a())
}

// ── Buttons ──────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Primary,
    Quiet,
    Tinted,
    Danger,
}

pub fn button(ui: &mut Ui, w: f32, icon: Option<&str>, name: &str, kind: Kind) -> Response {
    button_h(ui, vec2(w, 50.0), icon, name, kind)
}

pub fn button_h(ui: &mut Ui, size: Vec2, icon: Option<&str>, name: &str, kind: Kind) -> Response {
    pressable(ui, size, name, |ui, r, k| {
        let (fill, ink) = match kind {
            Kind::Primary => (t::accent(), t::on_accent()),
            Kind::Quiet => (t::elevated(), t::text()),
            Kind::Tinted => (t::accent_wash(), t::accent_ink()),
            Kind::Danger => (t::danger().gamma_multiply(if theme::is_dark() { 0.18 } else { 0.12 }), t::danger()),
        };
        let p = ui.painter();
        let cr = CornerRadius::same((r.height() * 0.3).min(16.0) as u8);
        p.rect_filled(r, cr, pressed_fill(fill, k));
        p.rect_stroke(r, cr, edge(), StrokeKind::Inside);
        let size = if r.height() >= 46.0 { t::TYPE_HEADING - 0.5 } else { t::TYPE_BODY };
        let pad = 14.0;
        let isz = size + 3.0;
        let lead = if icon.is_some() { isz + 8.0 } else { 0.0 };
        let g = galley(p, name, size, W::Semibold, ink, (r.width() - lead - pad * 2.0).max(16.0), 1);
        let x = r.center().x - (g.size().x + lead) * 0.5;
        if let Some(i) = icon {
            ti::paint(p, Rect::from_center_size(pos2(x + isz * 0.5, r.center().y), Vec2::splat(isz)), i, ink);
        }
        p.galley(pos2(x + lead, r.center().y - g.size().y * 0.5), g, ink);
    })
}

/// A text-only button in the accent colour.
pub fn link(ui: &mut Ui, name: &str) -> Response {
    let g = galley(ui.painter(), name, t::TYPE_BODY, W::Medium, t::accent_ink(), f32::INFINITY, 1);
    pressable(ui, vec2(g.size().x + 8.0, t::TOUCH_COMPACT), name, |ui, r, k| {
        ui.painter().galley(r.center() - g.size() * 0.5, g.clone(), t::accent_ink().gamma_multiply(1.0 - 0.4 * k.clamp(0.0, 1.0)));
    })
}

/// A round icon button on content.
pub fn icon_button(ui: &mut Ui, d: f32, icon: &str, name: &str) -> Response {
    pressable(ui, Vec2::splat(d.max(t::TOUCH_COMPACT)), name, |ui, r, k| {
        let c = Rect::from_center_size(r.center(), Vec2::splat(d));
        ui.painter().circle_filled(c.center(), d * 0.5, pressed_fill(t::elevated(), k));
        ti::paint(ui.painter(), c.shrink(d * 0.27), icon, t::text());
    })
}

/// Rounded icon tile (settings rows, behaviors).
pub fn tile(p: &Painter, r: Rect, icon: &str, color: Color32) {
    p.rect_filled(r, CornerRadius::same((r.width() * 0.27) as u8), color);
    ti::paint(p, r.shrink(r.width() * 0.2), icon, Color32::WHITE);
}

// ── Switch, segmented control, slider ────────────────────────────────────────

pub const SWITCH: Vec2 = vec2(50.0, 30.0);

/// Paints a switch whose knob springs across (and stretches while pressed).
pub fn paint_switch(ui: &Ui, r: Rect, id: Id, on: bool, k: f32) {
    let x = motion::spring(ui.ctx(), id.with("knob"), if on { 1.0 } else { 0.0 }, Spring::UI);
    let c = motion::fade(ui.ctx(), id, on);
    let p = ui.painter();
    let off = t::border();
    let on_c = t::accent();
    let mix = |a: u8, b: u8| motion::lerp(a as f32, b as f32, c).round() as u8;
    let track = Color32::from_rgb(mix(off.r(), on_c.r()), mix(off.g(), on_c.g()), mix(off.b(), on_c.b()));
    p.rect_filled(r, CornerRadius::same(255), track);
    p.rect_stroke(r, CornerRadius::same(255), edge(), StrokeKind::Inside);
    let d = r.height() - 5.0;
    let wide = d + 5.0 * k.clamp(0.0, 1.0);
    let left = r.left() + 2.5 + (r.width() - 5.0 - wide) * x.clamp(-0.04, 1.04);
    let knob = Rect::from_min_size(pos2(left, r.top() + 2.5), vec2(wide, d));
    p.add(egui::Shadow { offset: [0, 1], blur: 4, spread: 0, color: Color32::from_black_alpha(70) }.as_shape(knob, CornerRadius::same(255)));
    p.rect_filled(knob, CornerRadius::same(255), Color32::WHITE);
}

/// Segmented control. The thumb follows a finger that slides across it.
pub fn segmented(ui: &mut Ui, id: Id, labels: &[&str], sel: usize, w: f32, h: f32) -> Option<usize> {
    let (r, resp) = ui.allocate_exact_size(vec2(w, h), Sense::click_and_drag());
    segmented_at(ui, id, r, &resp, labels, sel, t::elevated())
}

pub fn segmented_at(ui: &mut Ui, id: Id, r: Rect, resp: &Response, labels: &[&str], sel: usize, track: Color32) -> Option<usize> {
    let n = labels.len().max(1);
    let ctx = ui.ctx().clone();
    claim_drag(&ctx, r);
    let seg = (r.width() - 6.0) / n as f32;
    let at = |x: f32| (((x - r.left() - 3.0) / seg).floor().max(0.0) as usize).min(n - 1);
    let hold = resp.interact_pointer_pos().filter(|_| resp.dragged() || resp.is_pointer_button_down_on());
    let hot = hold.map(|p| at(p.x));
    let target = hot.unwrap_or(sel) as f32;
    let x = motion::spring(&ctx, id.with("thumb"), target, Spring::UI);
    let k = motion::spring(&ctx, id.with("hold"), if hold.is_some() { 1.0 } else { 0.0 }, Spring::PRESS);
    let radius = (r.height() * 0.32) as u8;
    let p = ui.painter();
    p.rect_filled(r, CornerRadius::same(radius), track);
    p.rect_stroke(r, CornerRadius::same(radius), edge(), StrokeKind::Inside);
    let thumb = Rect::from_min_size(pos2(r.left() + 3.0 + x * seg, r.top() + 3.0), vec2(seg, r.height() - 6.0)).shrink(1.2 * k);
    let fill = if theme::is_dark() { Color32::from_rgb(76, 81, 92) } else { Color32::WHITE };
    p.add(egui::Shadow { offset: [0, 1], blur: 5, spread: 0, color: Color32::from_black_alpha(if theme::is_dark() { 80 } else { 36 }) }.as_shape(thumb, CornerRadius::same(radius.saturating_sub(2))));
    p.rect_filled(thumb, CornerRadius::same(radius.saturating_sub(2)), fill);
    // On a narrow phone every word gets a little smaller before one is cut.
    let widest = labels.iter().map(|l| galley(p, l, t::TYPE_LABEL + 0.5, W::Semibold, Color32::WHITE, 4000.0, 1).size().x).fold(1.0, f32::max);
    let size = (t::TYPE_LABEL + 0.5) * ((seg - 6.0) / widest).clamp(0.82, 1.0);
    for (i, l) in labels.iter().enumerate() {
        let c = pos2(r.left() + 3.0 + (i as f32 + 0.5) * seg, r.center().y);
        let near = 1.0 - (x - i as f32).abs().clamp(0.0, 1.0);
        let col = if near > 0.5 { t::text() } else { t::text_dim() };
        text_in(p, c, Align2::CENTER_CENTER, l, size, if near > 0.5 { W::Semibold } else { W::Medium }, col, seg - 6.0);
    }
    let names = labels.join(", ");
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::RadioGroup, true, names.clone()));
    // Crossing into another segment ticks under the finger; letting go commits.
    if let Some(h) = hot {
        let last = ctx.data(|d| d.get_temp::<usize>(id.with("hot")));
        if last.is_some_and(|l| l != h) {
            haptic(HapticKind::Tick);
        }
        ctx.data_mut(|d| d.insert_temp(id.with("hot"), h));
        None
    } else {
        ctx.data_mut(|d| d.remove::<usize>(id.with("hot")));
        let up = (resp.clicked() || resp.drag_stopped()).then(|| resp.interact_pointer_pos().or(ctx.pointer_latest_pos())).flatten();
        up.map(|p| at(p.x)).filter(|&i| i != sel).inspect(|_| haptic(HapticKind::Tick))
    }
}

/// A slider that keeps the grab offset, so the knob never jumps to the finger.
pub fn slider(ui: &mut Ui, id: Id, v: &mut f32, min: f32, max: f32, step: f32, w: f32) -> Response {
    let (r, mut resp) = ui.allocate_exact_size(vec2(w, t::TOUCH_COMPACT), Sense::click_and_drag());
    let ctx = ui.ctx().clone();
    claim_drag(&ctx, r);
    let span = (r.width() - 28.0).max(1.0);
    let frac = ((*v - min) / (max - min).max(1e-6)).clamp(0.0, 1.0);
    let knob_x = r.left() + 14.0 + span * frac;
    let old = *v;
    if resp.drag_started() {
        if let Some(p) = resp.interact_pointer_pos() {
            let off = if (p.x - knob_x).abs() < 26.0 { p.x - knob_x } else { 0.0 };
            ctx.data_mut(|d| d.insert_temp(id.with("grab"), off));
        }
    }
    if resp.dragged() || resp.clicked() {
        if let Some(p) = resp.interact_pointer_pos() {
            let off = if resp.dragged() { ctx.data(|d| d.get_temp::<f32>(id.with("grab"))).unwrap_or(0.0) } else { 0.0 };
            let raw = min + ((p.x - off - r.left() - 14.0) / span).clamp(0.0, 1.0) * (max - min);
            *v = if step > 0.0 { (raw / step).round() * step } else { raw }.clamp(min, max);
        }
    }
    if (*v - old).abs() > 1e-6 {
        resp.mark_changed();
        if (*v - min).abs() < 1e-6 || (*v - max).abs() < 1e-6 {
            haptic(HapticKind::Tick);
        }
    }
    let k = press(ui, &resp);
    let x = r.left() + 14.0 + span * ((*v - min) / (max - min).max(1e-6)).clamp(0.0, 1.0);
    let p = ui.painter();
    let line = Rect::from_min_max(pos2(r.left() + 2.0, r.center().y - 2.5), pos2(r.right() - 2.0, r.center().y + 2.5));
    p.rect_filled(line, CornerRadius::same(3), t::border());
    p.rect_filled(Rect::from_min_max(line.min, pos2(x, line.max.y)), CornerRadius::same(3), t::accent());
    let c = pos2(x, r.center().y);
    let kr = 13.0 + 1.5 * k;
    p.add(egui::Shadow { offset: [0, 2], blur: 6, spread: 0, color: Color32::from_black_alpha(80) }.as_shape(Rect::from_center_size(c, Vec2::splat(kr * 2.0)), CornerRadius::same(255)));
    p.circle_filled(c, kr, Color32::WHITE);
    resp
}

/// The look of [`slider`], for sliders that keep their own drag.
pub fn paint_slider(ui: &Ui, r: Rect, resp: &Response, frac: f64) {
    let k = press(ui, resp);
    let x = r.left() + 14.0 + (r.width() - 28.0).max(1.0) * (frac as f32).clamp(0.0, 1.0);
    let p = ui.painter();
    let line = Rect::from_min_max(pos2(r.left() + 2.0, r.center().y - 2.5), pos2(r.right() - 2.0, r.center().y + 2.5));
    p.rect_filled(line, CornerRadius::same(3), t::border());
    p.rect_filled(Rect::from_min_max(line.min, pos2(x, line.max.y)), CornerRadius::same(3), t::accent());
    let c = pos2(x, r.center().y);
    let kr = 12.0 + 1.5 * k;
    p.add(egui::Shadow { offset: [0, 2], blur: 6, spread: 0, color: Color32::from_black_alpha(80) }.as_shape(Rect::from_center_size(c, Vec2::splat(kr * 2.0)), CornerRadius::same(255)));
    p.circle_filled(c, kr, Color32::WHITE);
}

// ── Panels ───────────────────────────────────────────────────────────────────

/// Panels are drawn for fingers (the phone interface), not a mouse.
pub fn touch() -> bool {
    rustudio_core::rustudio_settings::mobile_ui()
}

/// The least width or height of something laid out for a computer: on a phone
/// it gives way, down to what the smallest one has.
pub fn floor(v: f32) -> f32 {
    if touch() { v.min(200.0) } else { v }
}

/// The frame of a dialog from Rustudio: on a phone, the one all the others have.
pub fn dialog_frame(computer: egui::Frame) -> egui::Frame {
    if !touch() {
        return computer;
    }
    egui::Frame::new()
        .fill(t::bg())
        .stroke(Stroke::new(0.75, t::border()))
        .corner_radius(t::radius(26))
        .shadow(egui::Shadow { offset: [0, 8], blur: 44, spread: 0, color: Color32::from_black_alpha(120) })
        .inner_margin(egui::Margin::same(20))
}

/// Gives the plain widgets inside a panel (buttons, boxes, menus, ticks) the
/// app's shapes, sizes and type, so panels that come from Rustudio belong.
pub fn panel_style(ui: &mut Ui) {
    touch_style(ui.style_mut());
}

/// Every window that comes from Rustudio gets the sheet's look on a phone:
/// its shape and type, a title on the left, a close button for a finger, and
/// controls of a size to tap.
/// Whether the screen is a phone's on its side.
pub fn low(ctx: &Context) -> bool {
    touch() && ctx.content_rect().height() < 480.0
}

pub fn style_windows(ctx: &Context, on: bool) {
    if on {
        let mut edges = crate::android_bridge::safe_insets_for(ctx);
        edges[3] = edges[3].max(crate::android_bridge::ime_height_for(ctx));
        egui::containers::fit::set_window_edges(edges);
    }
    #[cfg(test)]
    let on_ = on && std::env::var_os("RUSH_NO_FIT").is_none();
    #[cfg(not(test))]
    let on_ = on;
    egui::containers::fit::set_fit_windows(on_);
    let id = Id::new("rush_window_style");
    // Sideways there is little height: what frames the content gives it some.
    let short = low(ctx);
    let now = (on, short, t::bg(), t::accent());
    if ctx.data(|d| d.get_temp::<(bool, bool, Color32, Color32)>(id)) == Some(now) {
        return;
    }
    ctx.data_mut(|d| d.insert_temp(id, now));
    egui::containers::menu::set_touch_menus(on);
    egui::containers::window::set_touch_windows(ctx, on.then(|| {
        let mut s = (*ctx.global_style()).clone();
        touch_style(&mut s);
        s.text_styles.insert(egui::TextStyle::Heading, font(t::TYPE_TITLE, W::Bold));
        s.spacing.window_margin = if short { egui::Margin::symmetric(16, 8) } else { egui::Margin::same(16) };
        let v = &mut s.visuals;
        v.window_corner_radius = t::radius(24);
        v.window_fill = t::bg();
        v.window_stroke = Stroke::new(0.75, t::border());
        v.window_shadow = egui::Shadow { offset: [0, 8], blur: 44, spread: 0, color: Color32::from_black_alpha(120) };
        std::sync::Arc::new(s)
    }));
}

fn touch_style(s: &mut egui::Style) {
    s.text_styles.insert(egui::TextStyle::Body, font(t::TYPE_BODY, W::Regular));
    s.text_styles.insert(egui::TextStyle::Button, font(t::TYPE_BODY, W::Medium));
    s.text_styles.insert(egui::TextStyle::Small, font(t::TYPE_LABEL, W::Regular));
    s.text_styles.insert(egui::TextStyle::Heading, font(t::TYPE_HEADING, W::Semibold));
    let sp = &mut s.spacing;
    sp.interact_size = vec2(44.0, 40.0);
    sp.button_padding = vec2(14.0, 8.0);
    sp.item_spacing = vec2(8.0, 8.0);
    sp.icon_width = 22.0;
    sp.icon_width_inner = 13.0;
    sp.icon_spacing = 9.0;
    sp.combo_height = 320.0;
    sp.slider_width = 160.0;
    sp.slider_rail_height = 5.0;
    sp.menu_margin = egui::Margin::same(8);
    sp.scroll = egui::style::ScrollStyle { bar_width: 3.0, ..egui::style::ScrollStyle::floating() };
    let v = &mut s.visuals;
    v.menu_corner_radius = t::radius(16);
    v.window_corner_radius = t::radius(18);
    v.text_edit_bg_color = Some(t::elevated());
    v.selection.bg_fill = t::accent();
    v.selection.stroke = Stroke::new(1.0, t::on_accent());
    v.slider_trailing_fill = true;
    for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
        w.corner_radius = t::radius(11);
        w.bg_fill = t::elevated();
        w.weak_bg_fill = t::elevated();
        w.bg_stroke = Stroke::NONE;
        w.expansion = 0.0;
        w.fg_stroke.color = t::text();
    }
    v.widgets.active.weak_bg_fill = pressed_fill(t::elevated(), 1.0);
    v.widgets.active.bg_fill = pressed_fill(t::elevated(), 1.0);
    v.widgets.noninteractive.bg_stroke = Stroke::new(0.75, t::border());
    v.widgets.noninteractive.corner_radius = t::radius(11);
}

/// A search box: a glass, the words, and a cross once there are some.
pub fn search(ui: &mut Ui, id: &str, hint: &str, s: &mut String) -> Response {
    let (r, back) = ui.allocate_exact_size(vec2(ui.available_width(), 42.0), Sense::click());
    let fid = Id::new(id);
    let lit = motion::fade(ui.ctx(), fid.with("lit"), ui.ctx().memory(|m| m.has_focus(fid)));
    let p = ui.painter();
    p.rect_filled(r, t::radius(13), t::elevated());
    if lit > 0.0 {
        p.rect_stroke(r, t::radius(13), Stroke::new(1.5, t::accent_ink().gamma_multiply(lit)), StrokeKind::Inside);
    }
    ti::paint(p, Rect::from_center_size(pos2(r.left() + 21.0, r.center().y), Vec2::splat(17.0)), "search", t::text_dim());
    let clear = !s.is_empty();
    let inner = Rect::from_min_max(pos2(r.left() + 38.0, r.top()), pos2(r.right() - if clear { 42.0 } else { 12.0 }, r.bottom()));
    let mut c = ui.new_child(egui::UiBuilder::new().id_salt(id).max_rect(inner).layout(egui::Layout::left_to_right(egui::Align::Center)));
    c.set_clip_rect(inner.intersect(ui.clip_rect()));
    let resp = c.add_sized(
        inner.size(),
        egui::TextEdit::singleline(s)
            .id(fid)
            .font(font(t::TYPE_BODY, W::Regular))
            .hint_text(egui::RichText::new(hint).font(font(t::TYPE_BODY, W::Regular)).color(t::text_dim()))
            .frame(egui::Frame::NONE)
            .margin(egui::Margin::ZERO)
            .vertical_align(egui::Align::Center),
    );
    if clear {
        let x = Rect::from_center_size(pos2(r.right() - 21.0, r.center().y), Vec2::splat(42.0));
        let xr = ui.interact(x, fid.with("clear"), Sense::click());
        paint_pressable(ui, x, &xr, "Clear search", |ui, r, k| {
            ui.painter().circle_filled(r.center(), 10.0, pressed_fill(t::text_dim().gamma_multiply(0.45), k));
            ti::paint(ui.painter(), Rect::from_center_size(r.center(), Vec2::splat(12.0)), "x", t::elevated());
        });
        if xr.clicked() {
            haptic(HapticKind::Tick);
            s.clear();
            resp.request_focus();
        }
    }
    if back.clicked() || resp.clicked() || resp.gained_focus() {
        resp.request_focus();
        crate::android_bridge::show_keyboard_now();
    }
    resp
}

/// A small arrow that turns as its section opens.
pub fn chevron(ui: &Ui, c: Pos2, id: Id, open: bool) {
    let a = motion::spring(ui.ctx(), id.with("chev"), if open { 1.0 } else { 0.0 }, Spring::UI) * std::f32::consts::FRAC_PI_2;
    let rot = egui::emath::Rot2::from_angle(a);
    let pts = [vec2(-2.4, -4.6), vec2(2.4, 0.0), vec2(-2.4, 4.6)].map(|v| c + rot * v).to_vec();
    ui.painter().add(Shape::line(pts, Stroke::new(1.8, t::text_dim())));
}

/// A section's heading. Tap to fold; an optional plus at its end. Returns
/// (fold tapped, plus tapped).
pub fn fold_head(ui: &mut Ui, title: &str, open: bool, plus: Option<&str>) -> (bool, bool) {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 46.0), Sense::click());
    let fixed = plus.is_some() || title == "Attributes";
    let y = r.bottom() - 17.0;
    text(ui.painter(), pos2(r.left() + 4.0, y), Align2::LEFT_CENTER, title, t::TYPE_HEADING, W::Semibold, if open { t::text() } else { t::text().gamma_multiply(0.8 - 0.1 * press(ui, &resp)) });
    let nm = title.to_string();
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::CollapsingHeader, true, &nm));
    let end = pos2(r.right() - 14.0, y);
    if let Some(name) = plus {
        let pr = Rect::from_center_size(end - vec2(2.0, 0.0), Vec2::splat(t::TOUCH_COMPACT));
        let x = ui.interact(pr, resp.id.with("plus"), Sense::click());
        paint_pressable(ui, pr, &x, name, |ui, r, k| {
            ui.painter().circle_filled(r.center(), 14.0, pressed_fill(t::elevated(), k));
            ti::paint(ui.painter(), Rect::from_center_size(r.center(), Vec2::splat(16.0)), "plus", t::accent_ink());
        });
        return (false, x.clicked());
    }
    if !fixed {
        chevron(ui, end, resp.id, open);
        if resp.clicked() {
            haptic(HapticKind::Tick);
        }
    }
    (resp.clicked() && !fixed, false)
}

/// Rows on one rounded surface.
pub fn card<R>(ui: &mut Ui, rows: impl FnOnce(&mut Ui) -> R) -> R {
    let bg = ui.painter().add(Shape::Noop);
    let w = ui.available_width();
    let out = ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        ui.set_width(w);
        rows(ui)
    });
    ui.painter().set(bg, egui::epaint::RectShape::new(out.response.rect, t::radius(16), t::surface(), edge(), StrokeKind::Inside));
    out.inner
}

/// A quiet centred sentence.
pub fn note(ui: &mut Ui, s: &str) {
    let w = ui.available_width();
    let g = galley_centred(ui.painter(), s, t::TYPE_BODY, W::Regular, t::text_dim(), (w - 40.0).max(80.0), 4);
    let (r, _) = ui.allocate_exact_size(vec2(w, g.size().y + 12.0), Sense::hover());
    ui.painter().galley(pos2(r.center().x, r.top() + 6.0), g, t::text_dim());
}

/// X red, Y green, Z blue, as on the handles in the scene.
pub fn axis_ink(a: &str) -> Color32 {
    let dark = theme::is_dark();
    match a.as_bytes().first() {
        Some(b'X') => if dark { Color32::from_rgb(255, 107, 107) } else { Color32::from_rgb(200, 40, 48) },
        Some(b'Y') => if dark { Color32::from_rgb(92, 214, 122) } else { Color32::from_rgb(20, 128, 60) },
        Some(b'Z') => if dark { Color32::from_rgb(110, 160, 255) } else { Color32::from_rgb(36, 88, 220) },
        _ => t::text_dim(),
    }
}

/// A colour, with an edge so white and black both show.
pub fn swatch(p: &Painter, r: Rect, c: Color32) {
    p.rect_filled(r, t::radius(9), c);
    p.rect_stroke(r, t::radius(9), Stroke::new(1.0, t::text().gamma_multiply(0.22)), StrokeKind::Inside);
}

/// Colours blended along a strip; `stops` run 0..1.
pub fn gradient(p: &Painter, r: Rect, stops: &[(f32, Color32)]) {
    let mut m = egui::Mesh::default();
    for w in stops.windows(2) {
        let i = m.vertices.len() as u32;
        for (at, c) in w {
            let x = r.left() + at.clamp(0.0, 1.0) * r.width();
            m.colored_vertex(pos2(x, r.top()), *c);
            m.colored_vertex(pos2(x, r.bottom()), *c);
        }
        m.add_triangle(i, i + 1, i + 2);
        m.add_triangle(i + 1, i + 2, i + 3);
    }
    if m.is_empty() {
        p.rect_filled(r, 0, stops.first().map_or(t::elevated(), |s| s.1));
    } else {
        p.add(Shape::mesh(m));
    }
    p.rect_stroke(r, 0, Stroke::new(1.0, t::text().gamma_multiply(0.22)), StrokeKind::Inside);
}

// ── Grouped lists ────────────────────────────────────────────────────────────

pub enum Trail<'a> {
    None,
    Chevron,
    Value(&'a str),
    Switch(bool),
    Check(bool),
}

/// An inset group of rows with an optional heading and footnote.
pub fn group(ui: &mut Ui, head: &str, foot: &str, rows: impl FnOnce(&mut Ui)) {
    if !head.is_empty() {
        ui.horizontal(|ui| {
            ui.add_space(16.0);
            label(ui, head, t::TYPE_LABEL, W::Semibold, t::text_dim());
        });
        ui.add_space(6.0);
    }
    let bg = ui.painter().add(Shape::Noop);
    let w = ui.available_width();
    let r = ui
        .scope(|ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            ui.set_width(w);
            rows(ui);
        })
        .response
        .rect;
    let cr = t::radius(16);
    ui.painter().set(bg, egui::epaint::RectShape::new(r, cr, t::surface(), edge(), StrokeKind::Inside));
    if !foot.is_empty() {
        ui.add_space(7.0);
        ui.horizontal(|ui| {
            ui.add_space(16.0);
            ui.vertical(|ui| {
                ui.set_width((w - 32.0).max(80.0));
                label(ui, foot, t::TYPE_CAPTION, W::Regular, t::text_dim());
            });
        });
    }
    ui.add_space(26.0);
}

/// One row of a group. Returns its response; the whole row is the target.
pub fn row(ui: &mut Ui, icon: Option<(&str, Color32)>, title: &str, sub: &str, trail: Trail, last: bool) -> Response {
    let w = ui.available_width();
    let lead = if icon.is_some() { 58.0 } else { 16.0 };
    let trail_w = match trail {
        Trail::None => 0.0,
        Trail::Chevron | Trail::Check(_) => 24.0,
        Trail::Value(v) => galley(ui.painter(), v, t::TYPE_BODY, W::Regular, t::text_dim(), w * 0.45, 1).size().x + 22.0,
        Trail::Switch(_) => SWITCH.x,
    };
    let tw = (w - lead - trail_w - 28.0).max(60.0);
    let g = galley(ui.painter(), title, t::TYPE_BODY + 0.5, W::Medium, t::text(), tw, 2);
    let s = (!sub.is_empty()).then(|| galley(ui.painter(), sub, t::TYPE_LABEL, W::Regular, t::text_dim(), tw, 3));
    let body = g.size().y + s.as_ref().map_or(0.0, |s| s.size().y + 1.0);
    let h = (body + 20.0).max(52.0);
    let (r, resp) = ui.allocate_exact_size(vec2(w, h), Sense::click());
    let kind = if let Trail::Switch(on) = trail { Some(on) } else { None };
    let en = ui.is_enabled();
    let nm = title.to_string();
    resp.widget_info(|| match kind {
        Some(on) => egui::WidgetInfo::selected(egui::WidgetType::Checkbox, en, on, &nm),
        None => egui::WidgetInfo::labeled(egui::WidgetType::Button, en, &nm),
    });
    if !ui.is_rect_visible(r) {
        return resp;
    }
    let k = press(ui, &resp);
    let p = ui.painter();
    if k > 0.01 && kind.is_none() {
        // Rows light up in place instead of shrinking: they are part of a list.
        p.rect_filled(r.shrink2(vec2(4.0, 3.0)), t::radius(12), t::text().gamma_multiply(0.07 * k.clamp(0.0, 1.0)));
    }
    if let Some((i, c)) = icon {
        tile(p, Rect::from_center_size(pos2(r.left() + 16.0 + 15.0, r.center().y), Vec2::splat(30.0)), i, c);
    }
    let top = r.center().y - body * 0.5;
    let gy = g.size().y;
    p.galley(pos2(r.left() + lead, top), g, t::text());
    if let Some(s) = s {
        p.galley(pos2(r.left() + lead, top + gy + 1.0), s, t::text_dim());
    }
    let end = r.right() - 14.0;
    let chev = |x: f32| ti::paint(p, Rect::from_center_size(pos2(x, r.center().y), Vec2::splat(17.0)), "chevron-right", t::text_dim().gamma_multiply(0.7));
    match trail {
        Trail::None => {}
        Trail::Chevron => chev(end - 6.0),
        Trail::Value(v) => {
            chev(end - 6.0);
            text_in(p, pos2(end - 18.0, r.center().y), Align2::RIGHT_CENTER, v, t::TYPE_BODY, W::Regular, t::text_dim(), w * 0.45);
        }
        Trail::Check(on) => {
            if on {
                ti::paint(p, Rect::from_center_size(pos2(end - 8.0, r.center().y), Vec2::splat(20.0)), "check", t::accent_ink());
            }
        }
        Trail::Switch(on) => {
            let sr = Rect::from_min_size(pos2(end - SWITCH.x, r.center().y - SWITCH.y * 0.5), SWITCH);
            paint_switch(ui, sr, resp.id, on, k);
        }
    }
    if !last {
        let y = r.bottom();
        p.line_segment([pos2(r.left() + lead, y), pos2(r.right(), y)], Stroke::new(0.75, t::border()));
    }
    if resp.clicked() {
        haptic(HapticKind::Tick);
    }
    resp
}

/// A one-line text box with a lit edge while it is being typed in.
pub fn text_field(ui: &mut Ui, id: &str, hint: &str, s: &mut String) -> egui::Response {
    let w = ui.available_width();
    let fid = Id::new(id);
    let focused = ui.ctx().memory(|m| m.has_focus(fid));
    let edge = motion::fade(ui.ctx(), fid, focused);
    egui::Frame::new()
        .fill(t::surface())
        .stroke(Stroke::new(1.5, if edge > 0.0 { t::accent_ink().gamma_multiply(edge) } else { Color32::TRANSPARENT }))
        .corner_radius(t::radius(14))
        .inner_margin(egui::Margin::symmetric(16, 0))
        .show(ui, |ui| {
            ui.set_width(w - 35.0); // margins and edge
            ui.set_height(50.0);
            ui.centered_and_justified(|ui| {
                ui.add(
                    egui::TextEdit::singleline(s)
                        .id(fid)
                        .font(font(t::TYPE_HEADING - 0.5, W::Medium))
                        .hint_text(egui::RichText::new(hint).color(t::text_dim()))
                        .frame(egui::Frame::NONE)
                        .vertical_align(egui::Align::Center)
                        .char_limit(60),
                )
            })
            .inner
        })
        .inner
}

/// Room for a few sentences, with the same lit edge as [`text_field`].
pub fn text_area(ui: &mut Ui, id: &str, hint: &str, s: &mut String, rows: usize, most: usize) -> egui::Response {
    let w = ui.available_width();
    let fid = Id::new(id);
    let edge = motion::fade(ui.ctx(), fid, ui.ctx().memory(|m| m.has_focus(fid)));
    egui::Frame::new()
        .fill(t::surface())
        .stroke(Stroke::new(1.5, if edge > 0.0 { t::accent_ink().gamma_multiply(edge) } else { Color32::TRANSPARENT }))
        .corner_radius(t::radius(14))
        .inner_margin(egui::Margin::symmetric(16, 12))
        .show(ui, |ui| {
            ui.add(
                egui::TextEdit::multiline(s)
                    .id(fid)
                    .font(font(t::TYPE_BODY + 1.0, W::Regular))
                    .hint_text(egui::RichText::new(hint).color(t::text_dim()))
                    .frame(egui::Frame::NONE)
                    .desired_width(w - 35.0)
                    .desired_rows(rows)
                    .char_limit(most),
            )
        })
        .inner
}

/// What an empty place could hold, and how to fill it.
pub fn empty(ui: &mut Ui, icon: &str, title: &str, body: &str) {
    let w = ui.available_width();
    let g = galley_centred(ui.painter(), body, t::TYPE_BODY, W::Regular, t::text_dim(), (w - 64.0).min(360.0), 4);
    let (r, _) = ui.allocate_exact_size(vec2(w, 132.0 + g.size().y), Sense::hover());
    let p = ui.painter();
    p.rect_filled(r, t::radius(20), t::surface());
    tile(p, Rect::from_center_size(pos2(r.center().x, r.top() + 44.0), Vec2::splat(46.0)), icon, t::accent());
    text(p, pos2(r.center().x, r.top() + 88.0), Align2::CENTER_CENTER, title, t::TYPE_HEADING, W::Semibold, t::text());
    p.galley(pos2(r.center().x, r.top() + 106.0), g, t::text_dim());
}

// ── Sheets ───────────────────────────────────────────────────────────────────

/// A modal sheet. Portrait: rises from the bottom and can be flicked away.
/// Landscape: a card in from the right edge, dismissed to the right.
pub struct Sheet<'a> {
    pub id: &'a str,
    pub title: &'a str,
    /// Height as a share of the screen (portrait).
    pub tall: f32,
}

/// Shows `body` while `*open` or while it is still leaving. Returns the
/// body's value when it was drawn.
pub fn sheet<R>(ctx: &Context, s: Sheet, open: &mut bool, body: impl FnOnce(&mut Ui, &mut bool) -> R) -> Option<R> {
    let id = Id::new(("rush_sheet", s.id));
    let screen = ctx.content_rect();
    let ins = crate::android_bridge::safe_insets_for(ctx);
    let ime = crate::android_bridge::ime_height_for(ctx);
    let side = screen.width() > screen.height() && screen.height() < 620.0;
    let wide = !side && screen.width() >= 700.0;
    // 0 = fully shown, `travel` = off-screen, along the sheet's own axis.
    let size = if side {
        vec2((screen.width() * 0.52).clamp(320.0, 460.0), screen.height() - ins[1].max(8.0) - ins[3].max(8.0) - ime)
    } else {
        let w = if wide { 560.0 } else { screen.width() };
        vec2(w, ((screen.height() - ins[1] - 24.0) * s.tall).min(screen.height() - ins[1] - 24.0 - ime * 0.5))
    };
    let travel = if side { size.x + 24.0 + ins[2] } else { size.y + 24.0 };
    let off_id = id.with("off");
    let grab_id = id.with("grab");
    let was = motion::now(ctx, off_id);
    if !*open && was.is_none_or(|m| m.x >= travel - 1.0 && m.v >= 0.0) {
        ctx.data_mut(|d| d.remove::<(Moving, u64)>(off_id.with("rush_spring")));
        return None;
    }
    let grabbed = ctx.data(|d| d.get_temp::<f32>(grab_id));
    let off = match grabbed {
        Some(_) => was.map_or(0.0, |m| m.x),
        None => motion::spring_from(ctx, off_id, travel, if *open { 0.0 } else { travel }, Spring::SHEET),
    };
    let shown = 1.0 - (off / travel).clamp(0.0, 1.0);

    // Dimming: this is a task that needs attention.
    egui::Area::new(id.with("scrim")).order(egui::Order::Foreground).fixed_pos(screen.min).interactable(*open).show(ctx, |ui| {
        let (r, resp) = ui.allocate_exact_size(screen.size(), Sense::click_and_drag());
        ui.painter().rect_filled(r, 0, Color32::from_black_alpha((if theme::is_dark() { 150.0 } else { 90.0 } * shown) as u8));
        if resp.clicked() {
            *open = false;
        }
    });

    let rest = if side {
        pos2(screen.right() - ins[2].max(8.0) - size.x, screen.top() + ins[1].max(8.0))
    } else {
        pos2(screen.center().x - size.x * 0.5, screen.bottom() - size.y - if wide { 24.0 } else { 0.0 } - ime)
    };
    // Reduced motion: no travel, just a cross-fade.
    let still = motion::reduced();
    let fade = if still { motion::fade(ctx, id, *open) } else { 1.0 };
    let shift = if still { 0.0 } else { off };
    let pos = rest + if side { vec2(shift, 0.0) } else { vec2(0.0, shift) };
    let mut out = None;
    egui::Area::new(id).order(egui::Order::Foreground).fixed_pos(pos).constrain(false).interactable(true).sense(Sense::click()).show(ctx, |ui| {
        ctx.move_to_top(ui.layer_id());
        ui.multiply_opacity(fade);
        // Drawn a little past the bottom so a springy arrival shows no gap.
        let r = Rect::from_min_size(pos, size);
        let back = if side || wide { r } else { Rect::from_min_max(r.min, pos2(r.right(), r.bottom() + 60.0)) };
        let cr = if side || wide { CornerRadius::same(26) } else { CornerRadius { nw: 26, ne: 26, sw: 0, se: 0 } };
        ui.painter().add(egui::Shadow { offset: [0, 8], blur: 44, spread: 0, color: Color32::from_black_alpha(120) }.as_shape(back, cr));
        ui.painter().rect_filled(back, cr, t::bg());
        ui.painter().rect_stroke(back, cr, Stroke::new(0.75, t::border()), StrokeKind::Inside);

        // Header: grabber, title, close. The whole header is the handle.
        let head = Rect::from_min_size(r.min, vec2(r.width(), 60.0));
        claim_drag(ctx, head);
        let h = ui.interact(head, id.with("head"), Sense::click_and_drag());
        if !side {
            let g = Rect::from_center_size(pos2(r.center().x, r.top() + 8.0), vec2(38.0, 5.0));
            ui.painter().rect_filled(g, CornerRadius::same(3), t::text_dim().gamma_multiply(0.45));
        }
        text_in(ui.painter(), pos2(r.left() + 20.0, r.top() + 36.0), Align2::LEFT_CENTER, s.title, t::TYPE_TITLE, W::Bold, t::text(), r.width() - 90.0);
        let xr = Rect::from_center_size(pos2(r.right() - 34.0, r.top() + 34.0), Vec2::splat(t::TOUCH_COMPACT));
        let x = ui.interact(xr, id.with("close"), Sense::click());
        paint_pressable(ui, xr, &x, "Close", |ui, r, k| {
            ui.painter().circle_filled(r.center(), 15.0, pressed_fill(t::elevated(), k));
            ti::paint(ui.painter(), Rect::from_center_size(r.center(), Vec2::splat(16.0)), "x", t::text());
        });
        if x.clicked() {
            haptic(HapticKind::Tick);
            *open = false;
        }

        // 1:1 drag from where it was caught, even mid-flight.
        let axis = |p: Pos2| if side { p.x } else { p.y };
        if h.drag_started() {
            if let Some(p) = h.interact_pointer_pos() {
                ctx.data_mut(|d| d.insert_temp(grab_id, axis(p) - off));
            }
        }
        if h.dragged() {
            if let (Some(p), Some(g)) = (h.interact_pointer_pos(), ctx.data(|d| d.get_temp::<f32>(grab_id))) {
                let raw = axis(p) - g;
                let x = if raw < 0.0 { motion::rubber_band(raw, size.y) } else { raw };
                motion::hand_off(ctx, off_id, x, 0.0);
            }
        }
        if h.drag_stopped() {
            ctx.data_mut(|d| d.remove::<f32>(grab_id));
            let v = ctx.input(|i| i.pointer.velocity());
            let v = if side { v.x } else { v.y };
            motion::hand_off(ctx, off_id, off, v);
            // Decide from where the throw is heading, not where it was let go.
            *open = motion::nearest(off + motion::project_with(v, 0.99), &[0.0, travel]) == 0.0;
            if !*open {
                haptic(HapticKind::Tick);
            }
        }

        let inner = Rect::from_min_max(pos2(r.left() + 16.0, head.bottom() + 2.0), pos2(r.right() - 16.0, r.bottom()));
        let mut c = ui.new_child(egui::UiBuilder::new().max_rect(inner));
        c.set_clip_rect(Rect::from_min_max(pos2(r.left(), head.bottom()), r.max));
        out = Some(body(&mut c, open));
        // The area must cover what it draws: egui asks it "is the finger over
        // you?" before it scrolls anything inside.
        ui.expand_to_include_rect(back);
    });
    out
}

// ── Questions ────────────────────────────────────────────────────────────────

/// A question in the middle of the screen, over everything else: a title, what
/// `body` says, and buttons under each other (side by side on a phone held
/// sideways, if their words fit). Returns the button that was pressed.
pub fn ask(ctx: &Context, id: &str, title: &str, body: impl FnOnce(&mut Ui), buttons: &[(&str, Kind)]) -> Option<usize> {
    let screen = ctx.content_rect();
    let low = screen.height() < 480.0 && screen.width() > 560.0;
    let w = if low { 500.0 } else { 380.0f32 }.min(screen.width() - 64.0);
    let frame = egui::Frame::new()
        .fill(t::bg())
        .stroke(Stroke::new(0.75, t::border()))
        .corner_radius(t::radius(26))
        .shadow(egui::Shadow { offset: [0, 8], blur: 44, spread: 0, color: Color32::from_black_alpha(120) })
        .inner_margin(egui::Margin::same(20));
    let mut picked = None;
    egui::Modal::new(Id::new(id)).frame(frame).backdrop_color(Color32::from_black_alpha(if theme::is_dark() { 150 } else { 90 })).show(ctx, |ui| {
        ui.set_width(w);
        touch_style(ui.style_mut());
        ui.spacing_mut().item_spacing.y = 0.0;
        let g = galley(ui.painter(), title, t::TYPE_TITLE, W::Bold, t::text(), w, 4);
        let (r, _) = ui.allocate_exact_size(vec2(w, g.size().y), Sense::hover());
        ui.painter().galley(r.min, g, t::text());
        ui.add_space(8.0);
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing.y = 8.0;
            ui.visuals_mut().override_text_color = Some(t::text_dim());
            body(ui);
        });
        ui.add_space(18.0);
        let gap = 10.0;
        let each = (w - gap * (buttons.len() as f32 - 1.0)) / buttons.len().max(1) as f32;
        let fits = low && buttons.iter().all(|(s, _)| galley(ui.painter(), s, t::TYPE_HEADING - 0.5, W::Semibold, t::text(), f32::INFINITY, 1).size().x + 30.0 <= each);
        let mut one = |ui: &mut Ui, w: f32, i: usize| {
            if button_h(ui, vec2(w, 48.0), None, buttons[i].0, buttons[i].1).clicked() {
                haptic(HapticKind::Tick);
                picked = Some(i);
            }
        };
        if fits {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for i in (0..buttons.len()).rev() {
                    one(ui, each, i);
                }
            });
        } else {
            for i in 0..buttons.len() {
                if i > 0 {
                    ui.add_space(gap);
                }
                one(ui, w, i);
            }
        }
    });
    picked
}

// ── Large-title pages ────────────────────────────────────────────────────────

/// A scrolling page with a large title that collapses into the bar.
pub fn page<R>(ui: &mut Ui, id: &str, title: &str, pad: f32, top: f32, bottom: f32, trailing: impl FnOnce(&mut Ui, Rect), body: impl FnOnce(&mut Ui) -> R) -> R {
    let full = ui.max_rect();
    let mut style = egui::style::ScrollStyle::floating();
    style.bar_width = 4.0;
    ui.style_mut().spacing.scroll = style;
    let bar_h = top + 48.0;
    let out = egui::ScrollArea::vertical()
        .id_salt(("rush_page", id))
        .auto_shrink([false, false])
        .scroll_source(egui::scroll_area::ScrollSource::ALL)
        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::VisibleWhenNeeded)
        .show(ui, |ui| {
            let w = (full.width() - pad * 2.0).max(200.0);
            ui.add_space(top + 48.0);
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                ui.add_space(pad);
                ui.vertical(|ui| {
                    ui.set_width(w);
                    ui.set_max_width(w);
                    label(ui, title, t::TYPE_DISPLAY + 1.0, W::Bold, t::text());
                    ui.add_space(12.0);
                    let r = body(ui);
                    ui.add_space(bottom);
                    r
                })
                .inner
            })
            .inner
        });
    let y = out.state.offset.y;
    // Content fades out under the bar, and the small title fades in, only
    // once something is actually underneath.
    let a = (y / 40.0).clamp(0.0, 1.0);
    let layer = LayerId::new(egui::Order::Middle, Id::new(("rush_page_bar", id)));
    let p = ui.ctx().layer_painter(layer);
    let bar = Rect::from_min_size(full.min, vec2(full.width(), bar_h));
    if a > 0.0 {
        // All of it: at less, bright titles and buttons showed through as smudges.
        let c = t::bg().gamma_multiply(a);
        p.rect_filled(Rect::from_min_max(bar.min, pos2(bar.right(), bar.bottom() - 4.0)), 0, c);
        scroll_edge(&p, Rect::from_min_max(pos2(bar.left(), bar.bottom() - 4.0), pos2(bar.right(), bar.bottom() + 14.0)), true, c);
    }
    let b = ((y - 34.0) / 22.0).clamp(0.0, 1.0);
    if b > 0.0 {
        text(&p, pos2(full.center().x, full.top() + top + 24.0), Align2::CENTER_CENTER, title, t::TYPE_HEADING, W::Semibold, t::text().gamma_multiply(b));
    }
    egui::Area::new(Id::new(("rush_page_trail", id))).order(egui::Order::Middle).fixed_pos(pos2(full.left(), full.top() + top)).constrain(false).show(ui.ctx(), |ui| {
        if egui::containers::fit::windows_up(ui.ctx()) {
            ui.ctx().move_to_bottom(ui.layer_id());
        } else {
            ui.ctx().move_to_top(ui.layer_id());
        }
        let r = Rect::from_min_size(pos2(full.left() + pad, full.top() + top), vec2(full.width() - pad * 2.0, 48.0));
        trailing(ui, r);
    });
    out.inner
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tracking_tightens_with_size() {
        assert!(tracking(34.0) < tracking(21.0) && tracking(21.0) < tracking(15.0));
        assert!(tracking(11.0) > 0.0, "small text is opened up");
        assert!(leading(34.0) / 34.0 < leading(15.0) / 15.0, "leading loosens as text shrinks");
    }

    #[test]
    fn gesture_regions_last_one_frame() {
        let ctx = Context::default();
        claim_drag(&ctx, Rect::from_min_size(pos2(0.0, 0.0), vec2(10.0, 10.0)));
        assert!(drag_claimed(&ctx, pos2(5.0, 5.0)) && !drag_claimed(&ctx, pos2(20.0, 5.0)));
        begin_frame(&ctx);
        assert!(!drag_claimed(&ctx, pos2(5.0, 5.0)));
    }

    /// egui scrolls only what is under the finger, and finds that by the
    /// area's rectangle: the whole sheet has to count, not just its widgets.
    #[test]
    fn the_whole_sheet_is_under_the_finger() {
        let ctx = Context::default();
        let mut fonts = rustudio_engine::ti::bundled_fonts();
        let plain = fonts.families[&FontFamily::Proportional].clone();
        for name in ["medium", "semibold", "bold"] {
            fonts.families.insert(FontFamily::Name(name.into()), plain.clone());
        }
        ctx.set_fonts(fonts);
        let mut open = true;
        for frame in 0..90 {
            let raw = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(400.0, 800.0))),
                time: Some(frame as f64 / 60.0),
                ..Default::default()
            };
            let _ = ctx.run_ui(raw, |ui| {
                sheet(ui.ctx(), Sheet { id: "t", title: "T", tall: 0.7 }, &mut open, |_, _| {});
            });
        }
        let sheet = Some(LayerId::new(egui::Order::Foreground, Id::new(("rush_sheet", "t"))));
        for p in [pos2(200.0, 300.0), pos2(20.0, 600.0), pos2(380.0, 780.0)] {
            assert_eq!(ctx.layer_id_at(p), sheet, "{p:?}");
        }
    }
}
