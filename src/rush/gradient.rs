//! `ColorSequence` for fingers: a sheet with the gradient on top, a big colour
//! square for the chosen stop, and its numbers. (A child of
//! `crate::color_sequence_editor`: same stops, same live changes, one undo
//! step per drag.)

use egui::{pos2, vec2, Align2, Color32, Id, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, Vec2};
use rbx_dom_weak::types::{Ref, Variant};

use super::{color3_to_c32, color3_to_u8, hsv_to_color3, ColorSequenceEditor, DragKind, DragState, EditorAction, EditorOutput, MAX_KEYPOINTS};
use crate::android_bridge::{haptic, HapticKind};
use crate::rush::kit::{self, Kind, W};
use crate::rush::motion::{self, Spring};
use crate::rush::terrain::field;
use crate::rush::tokens as t;

type Old = Vec<(Ref, Option<Variant>)>;

const UV: Rect = Rect { min: pos2(0.0, 0.0), max: pos2(1.0, 1.0) };

/// The square of strengths and brightnesses for one hue, kept while it is
/// the hue in use.
fn square(ctx: &egui::Context, hue: f32) -> egui::TextureId {
    let key = hue.round() as i32;
    let id = Id::new("rush_grad_square");
    if let Some((k, h)) = ctx.data(|d| d.get_temp::<(i32, egui::TextureHandle)>(id)) {
        if k == key {
            return h.id();
        }
    }
    const N: usize = 24;
    let px = (0..N * N)
        .map(|i| color3_to_c32(hsv_to_color3(key as f32, (i % N) as f32 / (N - 1) as f32, 1.0 - (i / N) as f32 / (N - 1) as f32)))
        .collect();
    let h = ctx.load_texture("rush_grad_square", egui::ColorImage::new([N, N], px), egui::TextureOptions::LINEAR);
    let out = h.id();
    ctx.data_mut(|d| d.insert_temp(id, (key, h)));
    out
}

fn rainbow(ctx: &egui::Context) -> egui::TextureId {
    let id = Id::new("rush_grad_hue");
    if let Some(h) = ctx.data(|d| d.get_temp::<egui::TextureHandle>(id)) {
        return h.id();
    }
    let px = (0..64).map(|i| color3_to_c32(hsv_to_color3(i as f32 / 63.0 * 359.9, 1.0, 1.0))).collect();
    let h = ctx.load_texture("rush_grad_hue", egui::ColorImage::new([64, 1], px), egui::TextureOptions::LINEAR);
    let out = h.id();
    ctx.data_mut(|d| d.insert_temp(id, h));
    out
}

fn knob(ui: &Ui, at: Pos2, r: f32, c: Color32, on: bool) {
    let p = ui.painter();
    p.add(egui::Shadow { offset: [0, 2], blur: 7, spread: 0, color: Color32::from_black_alpha(110) }.as_shape(Rect::from_center_size(at, Vec2::splat(r * 2.0)), t::radius(255)));
    p.circle_filled(at, r, if on { t::accent() } else { Color32::WHITE });
    if on {
        p.circle_filled(at, r - 2.5, Color32::WHITE);
    }
    p.circle_filled(at, r - if on { 5.0 } else { 3.0 }, c);
}

impl ColorSequenceEditor {
    /// Runs `f` with the finger's place while it is down on `resp` (or for a
    /// quick tap), as one live drag that becomes a single undo step.
    fn hold(&mut self, resp: &egui::Response, kind: DragKind, originals: &mut impl FnMut() -> Old, action: &mut EditorAction, f: impl FnOnce(&mut Self, Pos2) -> bool) {
        let Some(at) = resp.interact_pointer_pos().filter(|_| resp.is_pointer_button_down_on() || resp.clicked()) else { return };
        if self.drag.is_none() {
            self.drag = Some(DragState { kind, originals: originals(), changed: false });
        }
        if f(self, at) {
            if let Some(d) = self.drag.as_mut() {
                d.changed = true;
            }
            *action = EditorAction::Live(self.sequence());
        }
    }

    pub(super) fn touch_ui(&mut self, ctx: &egui::Context, mut originals: impl FnMut() -> Old) -> EditorOutput {
        let key = Id::new(("rush_gradient_open", self.opened_frame));
        let mut open = ctx.data(|m| m.get_temp::<bool>(key)).unwrap_or(true);
        let mut action = EditorAction::None;
        let title = self.prop.clone();
        let drawn = kit::sheet(ctx, kit::Sheet { id: "gradient", title: &title, tall: 0.78 }, &mut open, |ui, open| {
            let side = ctx.content_rect().width() > ctx.content_rect().height();
            egui::ScrollArea::vertical().id_salt("rush_gradient").auto_shrink([false, false]).show(ui, |ui| {
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                let w = ui.available_width();
                self.touch_track(ui, w, &mut originals, &mut action);

                let sel = self.selected.min(self.keypoints.len() - 1);
                ui.horizontal(|ui| {
                    let b = 46.0;
                    let (r, _) = ui.allocate_exact_size(vec2(w - b * 2.0 - 10.0, b), Sense::hover());
                    kit::text_in(ui.painter(), r.left_center(), Align2::LEFT_CENTER, &format!("Colour {} of {}", sel + 1, self.keypoints.len()), t::TYPE_BODY, W::Semibold, t::text(), r.width());
                    let add = ui.add_enabled_ui(self.keypoints.len() < MAX_KEYPOINTS, |ui| kit::icon_button(ui, b, "plus", "Add a colour")).inner;
                    if add.clicked() {
                        haptic(HapticKind::Tick);
                        let next = if sel + 1 < self.keypoints.len() { sel + 1 } else { sel };
                        let prev = if next == sel { sel - 1 } else { sel };
                        let mid = (self.keypoints[prev].time + self.keypoints[next].time) * 0.5;
                        if self.insert_stop(mid).is_some() {
                            action = EditorAction::CommitDiscrete(self.sequence());
                        }
                    }
                    ui.add_space(10.0);
                    let del = ui.add_enabled_ui(self.can_delete_selected(), |ui| kit::icon_button(ui, b, "trash", "Delete this colour")).inner;
                    if del.clicked() && self.delete_selected() {
                        haptic(HapticKind::Click);
                        action = EditorAction::CommitDiscrete(self.sequence());
                    }
                });
                ui.add_space(8.0);

                // How strong and how bright.
                let (r, resp) = ui.allocate_exact_size(vec2(w, if side { 120.0 } else { 168.0 }), Sense::click_and_drag());
                kit::claim_drag(ui.ctx(), r);
                ui.painter().add(egui::epaint::RectShape::filled(r, t::radius(16), Color32::WHITE).with_texture(square(ui.ctx(), self.hsv.0), UV));
                ui.painter().rect_stroke(r, t::radius(16), Stroke::new(1.0, t::text().gamma_multiply(0.16)), StrokeKind::Inside);
                let f = r.shrink(14.0);
                self.hold(&resp, DragKind::SvSquare, &mut originals, &mut action, |s, q| {
                    s.set_selected_hsv(s.hsv.0, ((q.x - f.left()) / f.width()).clamp(0.0, 1.0), (1.0 - (q.y - f.top()) / f.height()).clamp(0.0, 1.0))
                });
                let k = motion::spring(ui.ctx(), resp.id, if resp.is_pointer_button_down_on() { 1.0 } else { 0.0 }, Spring::PRESS);
                let now = color3_to_c32(self.keypoints[self.selected.min(self.keypoints.len() - 1)].color);
                knob(ui, pos2(f.left() + self.hsv.1 * f.width(), f.bottom() - self.hsv.2 * f.height()), 13.0 + 3.0 * k, now, false);
                ui.add_space(8.0);

                // Which colour.
                let (r, resp) = ui.allocate_exact_size(vec2(w, 40.0), Sense::click_and_drag());
                kit::claim_drag(ui.ctx(), r);
                ui.painter().add(egui::epaint::RectShape::filled(Rect::from_center_size(r.center(), vec2(w, 18.0)), t::radius(9), Color32::WHITE).with_texture(rainbow(ui.ctx()), UV));
                let (x0, x1) = (r.left() + 14.0, r.right() - 14.0);
                self.hold(&resp, DragKind::HueBar, &mut originals, &mut action, |s, q| {
                    s.set_selected_hsv(((q.x - x0) / (x1 - x0)).clamp(0.0, 1.0) * 359.0, s.hsv.1, s.hsv.2)
                });
                let k = motion::spring(ui.ctx(), resp.id, if resp.is_pointer_button_down_on() { 1.0 } else { 0.0 }, Spring::PRESS);
                knob(ui, pos2(x0 + self.hsv.0 / 359.0 * (x1 - x0), r.center().y), 13.0 + 3.0 * k, color3_to_c32(hsv_to_color3(self.hsv.0, 1.0, 1.0)), false);
                ui.add_space(10.0);

                self.touch_numbers(ui, w, &mut action);
                ui.add_space(14.0);
                ui.horizontal(|ui| {
                    let half = (w - 10.0) * 0.5;
                    if kit::button(ui, half, None, "Reset", Kind::Quiet).clicked() {
                        haptic(HapticKind::Tick);
                        self.reset();
                        action = EditorAction::CommitDiscrete(self.sequence());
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
        // The finger is up: what it did becomes one undo step.
        if !ctx.input(|i| i.pointer.primary_down()) {
            if let Some(d) = self.drag.take().filter(|d| d.changed) {
                action = EditorAction::CommitDrag { originals: d.originals, sequence: self.sequence() };
            }
        }
        ctx.data_mut(|m| m.insert_temp(key, open));
        let gone = drawn.is_none() && !open;
        if gone {
            ctx.data_mut(|m| m.remove::<bool>(key));
        }
        EditorOutput { open: !gone, action }
    }

    /// The gradient with a round pin for every colour. Drag a pin, or tap the
    /// strip to put a new one there.
    fn touch_track(&mut self, ui: &mut Ui, w: f32, originals: &mut impl FnMut() -> Old, action: &mut EditorAction) {
        let (r, resp) = ui.allocate_exact_size(vec2(w, 86.0), Sense::click_and_drag());
        kit::claim_drag(ui.ctx(), r);
        let bar = Rect::from_min_size(r.min + vec2(16.0, 0.0), vec2(w - 32.0, 40.0));
        let pin = |time: f32| pos2(bar.left() + time * bar.width(), bar.bottom() + 24.0);
        let grab = resp.id.with("grab");
        if self.drag.is_none() {
            if let Some(q) = resp.interact_pointer_pos().filter(|_| resp.is_pointer_button_down_on() || resp.clicked()) {
                let near = (0..self.keypoints.len())
                    .map(|i| (i, (q.x - pin(self.keypoints[i].time).x).abs()))
                    .filter(|(_, d)| *d <= 22.0 && q.y > bar.bottom())
                    // Two pins on one spot: the chosen one stays chosen.
                    .min_by(|a, b| (a.1 - if a.0 == self.selected { 1.0 } else { 0.0 }).total_cmp(&(b.1 - if b.0 == self.selected { 1.0 } else { 0.0 })))
                    .map(|(i, _)| i);
                let old = originals();
                let mut changed = false;
                match near {
                    Some(i) => self.select_stop(i),
                    None => changed = self.insert_stop((q.x - bar.left()) / bar.width()).is_some(),
                }
                haptic(HapticKind::Tick);
                let off = q.x - pin(self.keypoints[self.selected].time).x;
                ui.data_mut(|d| d.insert_temp(grab, off));
                self.drag = Some(DragState { kind: DragKind::Stop(self.selected), originals: old, changed });
                if changed {
                    *action = EditorAction::Live(self.sequence());
                }
            }
        } else if let Some(DragKind::Stop(i)) = self.drag.as_ref().map(|d| d.kind) {
            let off = ui.data(|d| d.get_temp::<f32>(grab)).unwrap_or(0.0);
            self.hold(&resp, DragKind::Stop(i), originals, action, |s, q| s.move_stop(i, (q.x - off - bar.left()) / bar.width()));
        }
        let stops: Vec<_> = self.keypoints.iter().map(|k| (k.time, color3_to_c32(k.color))).collect();
        kit::gradient(ui.painter(), bar, &stops);
        let held = motion::spring(ui.ctx(), resp.id, if resp.is_pointer_button_down_on() { 1.0 } else { 0.0 }, Spring::PRESS);
        for pass in [false, true] {
            for (i, (at, c)) in stops.iter().enumerate().filter(|(i, _)| (*i == self.selected) == pass) {
                let q = pin(*at);
                ui.painter().line_segment([pos2(q.x, bar.bottom()), q], Stroke::new(2.0, if pass { t::accent() } else { t::border() }));
                knob(ui, q, if i == self.selected { 14.0 + 2.0 * held } else { 11.0 }, *c, pass);
            }
        }
    }

    fn touch_numbers(&mut self, ui: &mut Ui, w: f32, action: &mut EditorAction) {
        let sel = self.selected.min(self.keypoints.len() - 1);
        let rgb = color3_to_u8(self.keypoints[sel].color);
        let mut done = false;
        ui.horizontal(|ui| {
            let one = (w - 24.0) / 4.4;
            for (i, l) in ["R", "G", "B"].iter().enumerate() {
                done |= field(ui, Id::new(("rush_grad_num", i)), one, l, rgb[i].to_string(), |s| {
                    s.parse::<f32>().is_ok_and(|v| {
                        let mut c = rgb;
                        c[i] = v.clamp(0.0, 255.0).round() as u8;
                        self.set_selected_rgb(c)
                    })
                });
                ui.add_space(8.0);
            }
            let rest = ui.available_width();
            done |= field(ui, Id::new("rush_grad_hex"), rest, "#", format!("{:02X}{:02X}{:02X}", rgb[0], rgb[1], rgb[2]), |s| {
                crate::color_editors::parse_hex(s).is_some_and(|c| self.set_selected_rgb(c))
            });
        });
        ui.add_space(8.0);
        // The first and last colour sit at the ends and stay there.
        if self.is_endpoint(sel) {
            let (r, _) = ui.allocate_exact_size(vec2(w, 42.0), Sense::hover());
            let s = if sel == 0 { "Time 0. The first colour stays at the start." } else { "Time 1. The last colour stays at the end." };
            kit::text_in(ui.painter(), r.left_center(), Align2::LEFT_CENTER, s, t::TYPE_LABEL, W::Regular, t::text_dim(), r.width());
        } else {
            let at = crate::properties::fmt_num(self.keypoints[sel].time as f64);
            done |= field(ui, Id::new("rush_grad_time"), w, "Time", at, |s| s.parse::<f32>().is_ok_and(|v| self.set_stop_time(sel, v)));
        }
        if done {
            *action = EditorAction::CommitDiscrete(self.sequence());
        }
    }
}
