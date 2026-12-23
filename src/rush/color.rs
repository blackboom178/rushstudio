//! Colour for fingers: one sheet with a big square, a hue bar, ready colours
//! and the numbers. (A child of `crate::color_editors`: same dialog state,
//! same live changes, one undo step when it closes.)

use egui::{pos2, vec2, Align2, Color32, CornerRadius, Id, Rect, Sense, Stroke, StrokeKind, Ui, Vec2};
use rustudio_engine::ti;

use super::{hsv_to_rgb, poll_screen_pick, popup_cells, rgb_of, BrickPick, BrickPopup, ColorDialog, DialogOut};
use crate::android_bridge::{haptic, HapticKind};
use crate::rush::kit::{self, Kind, W};
use crate::rush::motion::{self, Spring};
use crate::rush::shell::COLORS;
use crate::rush::terrain::field;
use crate::rush::tokens as t;
use rbx_dom_weak::types::BrickColor;

const UV: Rect = Rect { min: pos2(0.0, 0.0), max: pos2(1.0, 1.0) };

fn c32(c: [u8; 3]) -> Color32 {
    Color32::from_rgb(c[0], c[1], c[2])
}

fn knob(ui: &Ui, at: egui::Pos2, r: f32, c: Color32) {
    let p = ui.painter();
    p.add(egui::Shadow { offset: [0, 2], blur: 7, spread: 0, color: Color32::from_black_alpha(110) }.as_shape(Rect::from_center_size(at, Vec2::splat(r * 2.0)), CornerRadius::same(255)));
    p.circle_filled(at, r, Color32::WHITE);
    p.circle_filled(at, r - 3.0, c);
}

/// Round colours to tap. Returns the one tapped.
fn dots(ui: &mut Ui, id: &str, all: &[[u8; 3]], cur: [u8; 3]) -> Option<usize> {
    let w = ui.available_width();
    let cols = ((w + 8.0) / 44.0).floor().max(5.0);
    let step = w / cols;
    let (full, _) = ui.allocate_exact_size(vec2(w, (all.len() as f32 / cols).ceil() * 42.0), Sense::hover());
    let mut out = None;
    for (i, c) in all.iter().enumerate() {
        let at = full.min + vec2(((i as f32 % cols).floor() + 0.5) * step, ((i as f32 / cols).floor() + 0.5) * 42.0);
        let r = Rect::from_center_size(at, vec2(step, 42.0));
        let resp = ui.interact(r, ui.id().with((id, i)), Sense::click());
        let on = *c == cur;
        kit::paint_pressable(ui, r, &resp, &format!("Colour {}, {}, {}", c[0], c[1], c[2]), |ui, r, _| {
            let p = ui.painter();
            if on {
                p.circle_stroke(r.center(), 18.0, Stroke::new(2.5, t::accent_ink()));
            }
            p.circle_filled(r.center(), 14.0, c32(*c));
            p.circle_stroke(r.center(), 14.0, Stroke::new(1.0, t::text().gamma_multiply(0.22)));
        });
        if resp.clicked() {
            haptic(HapticKind::Tick);
            out = Some(i);
        }
    }
    out
}

pub(super) fn dialog(ctx: &egui::Context, d: &mut ColorDialog, custom: &mut [Option<[u8; 3]>; 16]) -> DialogOut {
    let mut out = DialogOut::None;
    if let Some(rgb) = poll_screen_pick(ctx, d) {
        out = DialogOut::Changed(rgb);
    }
    // Picking from the scene: the sheet steps aside and the next tap is it.
    if d.picking || d.pick_at.is_some() {
        let screen = ctx.content_rect();
        egui::Area::new(Id::new("rush_color_pick")).order(egui::Order::Foreground).fixed_pos(screen.min).show(ctx, |ui| {
            let (r, resp) = ui.allocate_exact_size(screen.size(), Sense::click());
            if d.pick_at.is_none() {
                let top = pos2(r.center().x, r.top() + crate::android_bridge::safe_insets_for(ctx)[1] + 92.0);
                let g = kit::galley(ui.painter(), "Tap a colour in the scene", t::TYPE_BODY, W::Semibold, t::text(), 300.0, 1);
                let pill = Rect::from_center_size(top, g.size() + vec2(36.0, 22.0));
                kit::glass(ui.painter(), pill, 20, kit::Glass::Bar);
                ui.painter().galley(pill.center() - g.size() * 0.5, g, t::text());
            }
            if let Some(q) = resp.interact_pointer_pos().filter(|_| resp.clicked()) {
                haptic(HapticKind::Click);
                d.pick_at = Some(q);
                d.picking = false;
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default()));
            }
        });
        return out;
    }
    let sv = d.sv_square_texture(ctx);
    let hue = d.hue_strip_texture(ctx);
    let key = Id::new(("rush_color_open", d.opened_frame));
    let mut open = ctx.data(|m| m.get_temp::<bool>(key)).unwrap_or(true);
    let before = d.rgb;
    let mut change = |d: &mut ColorDialog, f: &dyn Fn(&mut ColorDialog)| f(d);
    let drawn = kit::sheet(ctx, kit::Sheet { id: "color", title: "Color", tall: 0.74 }, &mut open, |ui, open| {
        let side = ui.ctx().content_rect().width() > ui.ctx().content_rect().height();
        egui::ScrollArea::vertical().id_salt("rush_color").auto_shrink([false, false]).show(ui, |ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            let w = ui.available_width();
            // Before and after, side by side.
            let (r, _) = ui.allocate_exact_size(vec2(w, 40.0), Sense::hover());
            let mid = r.center().x;
            let p = ui.painter();
            p.rect_filled(Rect::from_min_max(r.min, pos2(mid, r.bottom())), CornerRadius { nw: 13, sw: 13, ne: 0, se: 0 }, c32(d.initial_rgb));
            p.rect_filled(Rect::from_min_max(pos2(mid, r.top()), r.max), CornerRadius { nw: 0, sw: 0, ne: 13, se: 13 }, c32(d.rgb));
            p.rect_stroke(r, t::radius(13), Stroke::new(1.0, t::text().gamma_multiply(0.2)), StrokeKind::Inside);
            for (x, s, c) in [(r.left() + r.width() * 0.25, "Before", d.initial_rgb), (r.left() + r.width() * 0.75, "Now", d.rgb)] {
                kit::text(p, pos2(x, r.center().y), Align2::CENTER_CENTER, s, t::TYPE_LABEL, W::Semibold, rustudio_engine::theme::text_on(c32(c)));
            }
            ui.add_space(12.0);

            // How strong and how bright.
            let (r, resp) = ui.allocate_exact_size(vec2(w, if side { 130.0 } else { 178.0 }), Sense::click_and_drag());
            kit::claim_drag(ui.ctx(), r);
            ui.painter().add(egui::epaint::RectShape::filled(r, t::radius(16), Color32::WHITE).with_texture(sv, UV));
            ui.painter().rect_stroke(r, t::radius(16), Stroke::new(1.0, t::text().gamma_multiply(0.16)), StrokeKind::Inside);
            let field_r = r.shrink(14.0);
            if let Some(q) = resp.interact_pointer_pos().filter(|_| resp.is_pointer_button_down_on() || resp.clicked()) {
                let s = ((q.x - field_r.left()) / field_r.width()).clamp(0.0, 1.0) * 255.0;
                let v = (1.0 - (q.y - field_r.top()) / field_r.height()).clamp(0.0, 1.0) * 255.0;
                change(d, &|d| d.set_hsv(d.hsv.0, s.round() as i32, v.round() as i32));
            }
            let k = motion::spring(ui.ctx(), resp.id, if resp.is_pointer_button_down_on() { 1.0 } else { 0.0 }, Spring::PRESS);
            let at = pos2(field_r.left() + d.hsv.1 as f32 / 255.0 * field_r.width(), field_r.bottom() - d.hsv.2 as f32 / 255.0 * field_r.height());
            knob(ui, at, 13.0 + 3.0 * k, c32(d.rgb));
            ui.add_space(8.0);

            // Which colour.
            let (r, resp) = ui.allocate_exact_size(vec2(w, 40.0), Sense::click_and_drag());
            kit::claim_drag(ui.ctx(), r);
            let bar = Rect::from_center_size(r.center(), vec2(w, 18.0));
            ui.painter().add(egui::epaint::RectShape::filled(bar, t::radius(9), Color32::WHITE).with_texture(hue, UV));
            let (x0, x1) = (r.left() + 14.0, r.right() - 14.0);
            if let Some(q) = resp.interact_pointer_pos().filter(|_| resp.is_pointer_button_down_on() || resp.clicked()) {
                let h = ((q.x - x0) / (x1 - x0)).clamp(0.0, 1.0) * 359.0;
                change(d, &|d| d.set_hsv(h.round() as i32, d.hsv.1, d.hsv.2));
            }
            let k = motion::spring(ui.ctx(), resp.id, if resp.is_pointer_button_down_on() { 1.0 } else { 0.0 }, Spring::PRESS);
            knob(ui, pos2(x0 + d.hsv.0 as f32 / 359.0 * (x1 - x0), r.center().y), 13.0 + 3.0 * k, c32(hsv_to_rgb(d.hsv.0, 255, 255)));
            ui.add_space(8.0);

            if let Some(i) = dots(ui, "ready", &COLORS, d.rgb) {
                change(d, &|d| d.set_rgb(COLORS[i]));
            }
            let mine: Vec<[u8; 3]> = custom.iter().flatten().copied().collect();
            if !mine.is_empty() {
                ui.add_space(6.0);
                kit::label(ui, "Yours", t::TYPE_LABEL, W::Semibold, t::text_dim());
                if let Some(i) = dots(ui, "mine", &mine, d.rgb) {
                    change(d, &|d| d.set_rgb(mine[i]));
                }
            }
            ui.add_space(10.0);

            // The numbers.
            ui.horizontal(|ui| {
                let one = (w - 24.0) / 4.4;
                for (i, l) in ["R", "G", "B"].iter().enumerate() {
                    let rgb = d.rgb;
                    field(ui, Id::new(("rush_color_num", i)), one, l, rgb[i].to_string(), |s| {
                        s.parse::<f32>().is_ok_and(|v| {
                            let mut c = rgb;
                            c[i] = v.clamp(0.0, 255.0).round() as u8;
                            d.set_rgb(c);
                            true
                        })
                    });
                    ui.add_space(8.0);
                }
                let shown = format!("{:02X}{:02X}{:02X}", d.rgb[0], d.rgb[1], d.rgb[2]);
                let rest = ui.available_width();
                field(ui, Id::new("rush_color_hex"), rest, "#", shown, |s| {
                    let s = s.trim_start_matches('#');
                    let v = if s.len() == 6 { u32::from_str_radix(s, 16).ok() } else { None };
                    v.is_some_and(|v| {
                        d.set_rgb([(v >> 16) as u8, (v >> 8) as u8, v as u8]);
                        true
                    })
                });
            });
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                let half = (w - 10.0) * 0.5;
                if kit::button_h(ui, vec2(half, 46.0), Some("color-picker"), "From the scene", Kind::Quiet).clicked() {
                    haptic(HapticKind::Tick);
                    d.picking = true;
                }
                ui.add_space(10.0);
                let saved = mine.contains(&d.rgb) || COLORS.contains(&d.rgb);
                if ui.add_enabled_ui(!saved, |ui| kit::button_h(ui, vec2(half, 46.0), Some("plus"), "Save colour", Kind::Quiet)).inner.clicked() {
                    haptic(HapticKind::Tick);
                    // The oldest makes room for the newest.
                    let at = custom.iter().position(Option::is_none).unwrap_or(15);
                    if custom.iter().all(Option::is_some) {
                        custom.rotate_left(1);
                    }
                    custom[at] = Some(d.rgb);
                }
            });
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                let half = (w - 10.0) * 0.5;
                if ui.add_enabled_ui(d.rgb != d.initial_rgb, |ui| kit::button(ui, half, None, "Put it back", Kind::Quiet)).inner.clicked() {
                    haptic(HapticKind::Tick);
                    let c = d.initial_rgb;
                    d.set_rgb(c);
                }
                ui.add_space(10.0);
                if kit::button(ui, half, None, "Done", Kind::Primary).clicked() {
                    haptic(HapticKind::Click);
                    *open = false;
                }
            });
            ui.add_space(26.0);
        });
    });
    ctx.data_mut(|m| m.insert_temp(key, open));
    if d.rgb != before {
        out = DialogOut::Changed(d.rgb);
    }
    if drawn.is_none() && !open {
        ctx.data_mut(|m| m.remove::<bool>(key));
        out = DialogOut::Ok;
    }
    out
}

/// Roblox's named colours, as a sheet of swatches.
pub(super) fn bricks(ctx: &egui::Context, pop: &mut BrickPopup, current: Option<BrickColor>) -> BrickPick {
    let key = Id::new(("rush_brick_open", pop.opened_frame));
    let mut open = ctx.data(|m| m.get_temp::<bool>(key)).unwrap_or(true);
    let mut out = BrickPick::None;
    let done = Id::new("rush_brick_pick");
    let drawn = kit::sheet(ctx, kit::Sheet { id: "bricks", title: "BrickColor", tall: 0.74 }, &mut open, |ui, open| {
        egui::ScrollArea::vertical().id_salt("rush_bricks").auto_shrink([false, false]).show(ui, |ui| {
            let name = current.map(|b| b.to_string()).unwrap_or_default();
            kit::label(ui, &name, t::TYPE_BODY, W::Medium, t::text_dim());
            ui.add_space(8.0);
            let cells: Vec<u16> = popup_cells().into_iter().map(|(n, _)| n).collect();
            let w = ui.available_width();
            let cols = ((w + 6.0) / 46.0).floor().max(6.0);
            let cell = (w - 6.0 * (cols - 1.0)) / cols;
            let (full, _) = ui.allocate_exact_size(vec2(w, (cells.len() as f32 / cols).ceil() * (cell + 6.0)), Sense::hover());
            for (i, n) in cells.iter().enumerate() {
                let r = Rect::from_min_size(full.min + vec2((i as f32 % cols).floor(), (i as f32 / cols).floor()) * (cell + 6.0), Vec2::splat(cell));
                if !ui.is_rect_visible(r) {
                    continue;
                }
                let resp = ui.interact(r, ui.id().with(("brick", i)), Sense::click());
                let on = current.is_some_and(|b| b as u16 == *n);
                let word = BrickColor::from_number(*n).map(|b| b.to_string()).unwrap_or_default();
                kit::paint_pressable(ui, r, &resp, &word, |ui, r, _| {
                    ui.painter().rect_filled(r, t::radius(12), c32(rgb_of(*n)));
                    ui.painter().rect_stroke(r, t::radius(12), Stroke::new(1.0, t::text().gamma_multiply(0.2)), StrokeKind::Inside);
                    if on {
                        ti::paint(ui.painter(), Rect::from_center_size(r.center(), Vec2::splat(20.0)), "check", rustudio_engine::theme::text_on(c32(rgb_of(*n))));
                    }
                });
                if resp.clicked() {
                    haptic(HapticKind::Tick);
                    ui.data_mut(|m| m.insert_temp(done, *n));
                    *open = false;
                }
            }
            ui.add_space(8.0);
            if kit::button(ui, w, Some("palette"), "Any colour", Kind::Quiet).clicked() {
                out = BrickPick::MoreColors;
            }
            ui.add_space(26.0);
        });
    });
    ctx.data_mut(|m| m.insert_temp(key, open));
    if let Some(n) = ctx.data_mut(|m| m.remove_temp::<u16>(done)) {
        if let Some(b) = BrickColor::from_number(n) {
            return BrickPick::Picked(b);
        }
    }
    if drawn.is_none() && !open {
        ctx.data_mut(|m| m.remove::<bool>(key));
        return BrickPick::Close;
    }
    out
}
