//! The Terrain panel's controls for fingers. `terrain_ui` hands over to these
//! on phones; the panel itself (which rows, in which order) is shared.

use egui::{pos2, vec2, Align2, Color32, Id, Rect, Sense, Stroke, StrokeKind, Ui, Vec2};
use rustudio_engine::{theme, ti};

use super::kit::{self, Kind, W};
use super::motion;
use super::tokens as t;
use crate::android_bridge::{haptic, HapticKind};
use crate::terrain_ui::{Seg, TileIcon};

pub fn tabs(ui: &mut Ui, names: &[&str], current: &mut usize) -> bool {
    let w = ui.available_width();
    let id = ui.id().with("te_tabs");
    let hit = kit::segmented(ui, id, names, *current, w, 42.0);
    ui.add_space(12.0);
    if let Some(i) = hit {
        *current = i;
    }
    hit.is_some()
}

pub fn tiles<T: Copy + PartialEq>(ui: &mut Ui, items: &[(T, &str, TileIcon)], current: Option<T>) -> Option<T> {
    let mut out = None;
    let gap = 8.0;
    let w = ui.available_width();
    let cols = ((w + gap) / 88.0).floor().clamp(3.0, 6.0);
    let size = vec2((w - gap * (cols - 1.0)) / cols, 74.0);
    let (full, _) = ui.allocate_exact_size(vec2(w, (items.len() as f32 / cols).ceil() * (size.y + gap) - gap), Sense::hover());
    for (i, (v, name, icon)) in items.iter().enumerate() {
        let r = Rect::from_min_size(full.min + vec2((i as f32 % cols).floor() * (size.x + gap), (i as f32 / cols).floor() * (size.y + gap)), size);
        let resp = ui.interact(r, ui.id().with(("te_tile", *name)), Sense::click());
        let on = current == Some(*v);
        let a = motion::fade(ui.ctx(), resp.id, on);
        kit::paint_pressable(ui, r, &resp, name, |ui, r, k| {
            let p = ui.painter();
            p.rect_filled(r, t::radius(16), kit::pressed_fill(t::surface(), k));
            p.rect_filled(r, t::radius(16), t::accent().gamma_multiply(a));
            let ink = if on { t::on_accent() } else { t::text() };
            let ic = Rect::from_center_size(pos2(r.center().x, r.top() + 27.0), Vec2::splat(26.0));
            ti::paint(p, ic, icon.icon, ink);
            if let Some((m, c)) = icon.mark {
                ti::paint(p, Rect::from_center_size(ic.right_top() + vec2(0.0, 3.0), Vec2::splat(13.0)), m, if on { ink } else { c });
            }
            kit::text_in(p, pos2(r.center().x, r.bottom() - 15.0), Align2::CENTER_CENTER, name, t::TYPE_LABEL, if on { W::Semibold } else { W::Medium }, ink, r.width() - 6.0);
        });
        if resp.clicked() {
            haptic(HapticKind::Tick);
            out = Some(*v);
        }
    }
    ui.add_space(4.0);
    out
}

pub fn section(ui: &mut Ui, title: &str) -> bool {
    let id = ui.id().with(("te_section", title));
    let mut open = ui.data_mut(|d| *d.get_persisted_mut_or_insert_with(id, || true));
    if kit::fold_head(ui, title, open, None).0 {
        open = !open;
        ui.data_mut(|d| d.insert_persisted(id, open));
    }
    open
}

/// A name over its control.
pub fn row<R>(ui: &mut Ui, label: &str, add: impl FnOnce(&mut Ui) -> R) -> R {
    caption(ui, label.trim());
    let out = ui
        .push_id(("te_row", label), |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                ui.set_width(ui.available_width());
                add(ui)
            })
            .inner
        })
        .inner;
    ui.add_space(12.0);
    out
}

/// A name with a switch.
pub fn check_row(ui: &mut Ui, label: &str, value: &mut bool) -> bool {
    let hit = ui.push_id(("te_check", label), |ui| kit::row(ui, None, label, "", kit::Trail::Switch(*value), true).clicked()).inner;
    if hit {
        *value = !*value;
    }
    hit
}

pub fn caption(ui: &mut Ui, label: &str) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), Sense::hover());
    kit::text(ui.painter(), pos2(r.left() + 4.0, r.center().y - 1.0), Align2::LEFT_CENTER, label, t::TYPE_LABEL, W::Medium, t::text_dim());
}

pub fn segmented<T: Copy + PartialEq>(ui: &mut Ui, value: &mut T, opts: &[(T, Seg)]) -> bool {
    let icons = opts.iter().any(|(_, s)| matches!(s, Seg::Icon(_)));
    let w = ui.available_width();
    let sel = opts.iter().position(|(v, _)| v == value).unwrap_or(0);
    let (r, resp) = ui.allocate_exact_size(vec2(w, if icons { 54.0 } else { 42.0 }), Sense::click_and_drag());
    let labels: Vec<&str> = opts.iter().map(|(_, s)| if let Seg::Text(t) = s { *t } else { "" }).collect();
    let hit = kit::segmented_at(ui, resp.id, r, &resp, &labels, sel, t::elevated());
    let seg = (r.width() - 6.0) / opts.len().max(1) as f32;
    for (i, (_, s)) in opts.iter().enumerate() {
        if let Seg::Icon(ic) = s {
            let c = pos2(r.left() + 3.0 + (i as f32 + 0.5) * seg, r.center().y);
            ti::paint(ui.painter(), Rect::from_center_size(c, Vec2::splat(28.0)), ic, if i == sel { t::text() } else { t::text_dim() });
        }
    }
    if let Some(i) = hit {
        *value = opts[i].0;
    }
    hit.is_some()
}

/// A number to type into, in its own box. `show` and `read` are its text
/// forms; `lead` a letter in front.
pub fn field(ui: &mut Ui, id: Id, w: f32, lead: &str, show: String, read: impl FnOnce(&str) -> bool) -> bool {
    let (r, resp) = ui.allocate_exact_size(vec2(w, 42.0), Sense::click());
    let mut editing: Option<String> = ui.data(|d| d.get_temp(id));
    let opened = resp.clicked() && editing.is_none();
    if opened {
        editing = Some(show.clone());
    }
    let p = ui.painter();
    p.rect_filled(r, t::radius(11), t::elevated());
    if editing.is_some() {
        p.rect_stroke(r, t::radius(11), Stroke::new(1.5, t::accent_ink()), StrokeKind::Inside);
    }
    let mut x = r.left() + 11.0;
    if !lead.is_empty() {
        let ink = kit::axis_ink(lead);
        x = kit::text(p, pos2(x, r.center().y), Align2::LEFT_CENTER, lead, t::TYPE_LABEL, W::Bold, ink).right() + 6.0;
    }
    let inner = Rect::from_min_max(pos2(x, r.top()), pos2(r.right() - 6.0, r.bottom()));
    let Some(mut text) = editing else {
        kit::text_in(p, pos2(x, r.center().y), Align2::LEFT_CENTER, &show, t::TYPE_BODY, W::Medium, t::text(), inner.width());
        return false;
    };
    let mut c = ui.new_child(egui::UiBuilder::new().id_salt(id).max_rect(inner));
    let out = c.add_sized(inner.size(), egui::TextEdit::singleline(&mut text).frame(egui::Frame::NONE).font(kit::font(t::TYPE_BODY, W::Medium)).margin(egui::Margin::ZERO).vertical_align(egui::Align::Center));
    if opened {
        out.request_focus();
        crate::android_bridge::show_keyboard_now();
    }
    if out.lost_focus() {
        ui.data_mut(|d| d.remove::<String>(id));
        return read(text.trim());
    }
    ui.data_mut(|d| d.insert_temp(id, text));
    false
}

fn plain(v: f32, decimals: usize) -> String {
    let s = format!("{v:.decimals$}");
    if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s }
}

pub fn number(ui: &mut Ui, id: Id, value: &mut f32, w: f32, range: (f32, f32), decimals: usize, lead: &str) -> bool {
    let show = plain(*value, decimals);
    field(ui, id, w, lead, show, |s| match s.parse::<f32>() {
        Ok(v) if v.is_finite() => {
            let v = v.clamp(range.0, range.1);
            let changed = v != *value;
            *value = v;
            changed
        }
        _ => false,
    })
}

pub fn slider(ui: &mut Ui, id: &str, value: &mut f32, range: (f32, f32), step: f32, decimals: usize) -> bool {
    let w = ui.available_width();
    let sid = ui.id().with(("te_slide", id));
    let mut changed = kit::slider(ui, sid, value, range.0, range.1, step, w - 74.0).changed();
    ui.add_space(8.0);
    let nid = ui.id().with(("te_num", id));
    changed |= number(ui, nid, value, 66.0, range, decimals, "");
    changed
}

/// A named switch in a list (the biomes).
pub fn check(ui: &mut Ui, value: &mut bool, name: &str) -> bool {
    check_row(ui, name, value)
}

pub fn vec3(ui: &mut Ui, id: &str, v: &mut [f32; 3], range: (f32, f32)) -> bool {
    let mut changed = false;
    let w = (ui.available_width() - 14.0) / 3.0;
    for (k, axis) in ["X", "Y", "Z"].iter().enumerate() {
        if k > 0 {
            ui.add_space(7.0);
        }
        let fid = ui.id().with(("te_num", id, k));
        changed |= number(ui, fid, &mut v[k], w, range, 2, axis);
    }
    changed
}

pub fn seed_field(ui: &mut Ui, id: Id, value: &mut i64) -> bool {
    let w = ui.available_width();
    field(ui, id, w, "", value.to_string(), |s| match s.parse::<i64>() {
        Ok(v) => {
            let changed = v != *value;
            *value = v;
            changed
        }
        Err(_) => false,
    })
}

pub fn primary(ui: &mut Ui, text: &str, enabled: bool) -> bool {
    let w = ui.available_width();
    let kind = if text.contains("Clear") || text == "Evaporate" { Kind::Danger } else { Kind::Primary };
    let hit = ui.add_enabled_ui(enabled, |ui| kit::button(ui, w, None, text, kind).clicked()).inner;
    if hit {
        haptic(HapticKind::Click);
    }
    enabled && hit
}

pub fn image_box(ui: &mut Ui, name: Option<&str>, preview: Option<&egui::TextureHandle>) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 100.0), Sense::click());
    kit::paint_pressable(ui, r, &resp, "Choose a picture", |ui, r, k| {
        let p = ui.painter();
        p.rect_filled(r, t::radius(16), kit::pressed_fill(t::surface(), k));
        p.rect_stroke(r, t::radius(16), t::hairline(), StrokeKind::Inside);
        let pic = Rect::from_center_size(pos2(r.left() + 50.0, r.center().y), Vec2::splat(76.0));
        match preview {
            Some(tex) => {
                p.add(egui::epaint::RectShape::filled(pic, t::radius(12), Color32::WHITE).with_texture(tex.id(), Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0))));
            }
            None => kit::tile(p, Rect::from_center_size(pic.center(), Vec2::splat(44.0)), "photo-plus", t::accent()),
        }
        kit::text_in(p, pos2(r.left() + 102.0, r.center().y), Align2::LEFT_CENTER, name.unwrap_or("Choose a picture"), t::TYPE_BODY, W::Medium, t::text(), r.width() - 116.0);
    });
    resp
}

/// Materials as lit balls. `ball` paints one.
pub fn material_grid(ui: &mut Ui, id: &str, items: &[u8], current: u8, ball: impl Fn(&Ui, u8, Rect)) -> Option<u8> {
    let mut out = None;
    let gap = 6.0;
    let w = ui.available_width();
    let cols = ((w + gap) / 62.0).floor().clamp(5.0, 10.0);
    let cell = (w - gap * (cols - 1.0)) / cols;
    let (full, _) = ui.allocate_exact_size(vec2(w, (items.len() as f32 / cols).ceil() * (cell + gap)), Sense::hover());
    for (i, m) in items.iter().enumerate() {
        let r = Rect::from_min_size(full.min + vec2((i as f32 % cols).floor() * (cell + gap), (i as f32 / cols).floor() * (cell + gap)), Vec2::splat(cell));
        if !ui.is_rect_visible(r) {
            continue;
        }
        let resp = ui.interact(r, ui.id().with((id, i)), Sense::click());
        let on = *m == current;
        kit::paint_pressable(ui, r, &resp, rustudio_core::terrain::material_name(*m), |ui, r, k| {
            ui.painter().rect_filled(r, t::radius(14), kit::pressed_fill(t::surface(), k));
            ball(ui, *m, Rect::from_center_size(r.center(), Vec2::splat(cell * if on { 0.72 } else { 0.78 })));
            if on {
                ui.painter().rect_stroke(r, t::radius(14), Stroke::new(2.5, t::accent()), StrokeKind::Inside);
            }
        });
        if resp.clicked() {
            haptic(HapticKind::Tick);
            out = Some(*m);
        }
    }
    let (r, _) = ui.allocate_exact_size(vec2(w, 22.0), Sense::hover());
    kit::text(ui.painter(), r.center(), Align2::CENTER_CENTER, rustudio_core::terrain::material_name(current), t::TYPE_LABEL, W::Medium, t::text());
    let _ = theme::is_dark();
    out
}
