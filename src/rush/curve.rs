//! `NumberSequence` for fingers: a sheet with the curve on top and a slider
//! and a number for each value of the chosen point. (A child of
//! `crate::number_sequence_editor`: same graph, same live changes, one undo
//! step per drag.)

use egui::{pos2, vec2, Align2, Color32, Id, Rect, Sense, Ui, Vec2};
use rbx_dom_weak::types::{Ref, Variant};

use super::{EditorAction, EditorOutput, NumberSequenceEditor, Palette, MAX_KEYPOINTS};
use crate::android_bridge::{haptic, HapticKind};
use crate::properties::fmt_num;
use crate::rush::kit::{self, Kind, W};
use crate::rush::terrain::field;
use crate::rush::tokens as t;

type Old = Vec<(Ref, Option<Variant>)>;

/// A step that feels smooth on a slider and still reads as a round number.
fn step(span: f32) -> f32 {
    10f32.powf((span.max(1e-3) / 100.0).log10().floor()).max(1e-3)
}

impl NumberSequenceEditor {
    fn touch_palette() -> Palette {
        Palette {
            graph_bg: t::elevated(),
            graph_border: Color32::TRANSPARENT,
            grid_minor: t::border().gamma_multiply(0.35),
            grid_major: t::border().gamma_multiply(0.8),
            zero_line: t::text_dim().gamma_multiply(0.7),
            curve: t::text(),
            node_fill: t::bg(),
            node_stroke: t::text(),
            node_selected: t::accent(),
            text: t::text(),
            text_dim: t::text_dim(),
            accent: t::accent(),
            ..Palette::current()
        }
    }

    pub(super) fn touch_ui(&mut self, ctx: &egui::Context, mut originals: impl FnMut() -> Old) -> EditorOutput {
        let key = Id::new(("rush_curve_open", self.opened_frame));
        let mut open = ctx.data(|m| m.get_temp::<bool>(key)).unwrap_or(true);
        let mut action = EditorAction::None;
        let title = self.prop.clone();
        let drawn = kit::sheet(ctx, kit::Sheet { id: "curve", title: &title, tall: 0.78 }, &mut open, |ui, open| {
            let side = ctx.content_rect().width() > ctx.content_rect().height();
            egui::ScrollArea::vertical().id_salt("rush_curve").auto_shrink([false, false]).show(ui, |ui| {
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                let w = ui.available_width();
                let (r, resp) = ui.allocate_exact_size(vec2(w, if side { 150.0 } else { 216.0 }), Sense::click_and_drag());
                kit::claim_drag(ui.ctx(), r);
                let plot = Rect::from_min_max(pos2(r.left() + 42.0, r.top() + 18.0), pos2(r.right() - 18.0, r.bottom() - 18.0));
                self.handle_graph_input(ui, r, plot, &resp, true, &mut originals, &mut action);
                self.paint_graph(ui, &Self::touch_palette(), r, plot, resp.hover_pos(), true, true);
                ui.add_space(8.0);

                let modes = ["Point", "Envelope"];
                if let Some(i) = kit::segmented(ui, Id::new("rush_curve_mode"), &modes, self.mobile_env_mode as usize, w, 40.0) {
                    self.mobile_env_mode = i == 1;
                }
                ui.add_space(6.0);
                let sel = self.selected.min(self.keypoints.len() - 1);
                ui.horizontal(|ui| {
                    let b = 46.0;
                    if ui.add_enabled_ui(sel > 0, |ui| kit::icon_button(ui, b, "chevron-left", "Point before")).inner.clicked() {
                        haptic(HapticKind::Tick);
                        self.selected = sel - 1;
                    }
                    let (r, _) = ui.allocate_exact_size(vec2(w - b * 4.0 - 20.0, b), Sense::hover());
                    kit::text_in(ui.painter(), r.center(), Align2::CENTER_CENTER, &format!("Point {} of {}", sel + 1, self.keypoints.len()), t::TYPE_BODY, W::Semibold, t::text(), r.width());
                    if ui.add_enabled_ui(sel + 1 < self.keypoints.len(), |ui| kit::icon_button(ui, b, "chevron-right", "Point after")).inner.clicked() {
                        haptic(HapticKind::Tick);
                        self.selected = sel + 1;
                    }
                    ui.add_space(10.0);
                    if ui.add_enabled_ui(self.keypoints.len() < MAX_KEYPOINTS, |ui| kit::icon_button(ui, b, "plus", "Add a point")).inner.clicked() && self.insert_midpoint_keypoint().is_some() {
                        haptic(HapticKind::Tick);
                        action = EditorAction::CommitDiscrete(self.sequence());
                    }
                    ui.add_space(10.0);
                    if ui.add_enabled_ui(self.can_delete_selected(), |ui| kit::icon_button(ui, b, "trash", "Delete this point")).inner.clicked() && self.delete_selected() {
                        haptic(HapticKind::Click);
                        action = EditorAction::CommitDiscrete(self.sequence());
                    }
                });
                ui.add_space(4.0);
                self.touch_rows(ui, w, &mut originals, &mut action);

                ui.add_space(10.0);
                kit::label(ui, "Graph from and to", t::TYPE_LABEL, W::Semibold, t::text_dim());
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    let half = (w - 10.0) * 0.5;
                    let (lo, hi) = (self.y_min, self.y_max);
                    field(ui, Id::new("rush_curve_lo"), half, "Min", fmt_num(lo as f64), |s| s.parse::<f32>().is_ok_and(|v| self.set_y_min(v)));
                    ui.add_space(10.0);
                    field(ui, Id::new("rush_curve_hi"), half, "Max", fmt_num(hi as f64), |s| s.parse::<f32>().is_ok_and(|v| self.set_y_max(v)));
                });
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
        // The finger is up: what a slider did becomes one undo step.
        if !ctx.input(|i| i.pointer.primary_down()) {
            if let Some((old, true)) = self.slider_drag.take() {
                action = EditorAction::CommitDrag { originals: old, sequence: self.sequence() };
            }
        }
        ctx.data_mut(|m| m.insert_temp(key, open));
        let gone = drawn.is_none() && !open;
        if gone {
            ctx.data_mut(|m| m.remove::<bool>(key));
        }
        EditorOutput { open: !gone, action }
    }

    /// Time, Value and Envelope of the chosen point.
    fn touch_rows(&mut self, ui: &mut Ui, w: f32, originals: &mut impl FnMut() -> Old, action: &mut EditorAction) {
        for row in 0..3 {
            let sel = self.selected.min(self.keypoints.len() - 1);
            let k = self.keypoints[sel];
            let (name, now, lo, hi) = match row {
                0 if self.is_endpoint(sel) => ("Time", k.time, 0.0, 1.0),
                0 => ("Time", k.time, self.keypoints[sel - 1].time, self.keypoints[sel + 1].time),
                1 => ("Value", k.value, self.y_min, self.y_max),
                _ => {
                    let most = match (self.bounds.hard_min, self.bounds.hard_max) {
                        (Some(lo), Some(hi)) => (hi - k.value).max(k.value - lo),
                        _ => self.y_max - self.y_min,
                    };
                    ("Envelope", k.envelope, 0.0, most.max(k.envelope).max(0.1))
                }
            };
            let set = |s: &mut Self, v: f32, grow: bool| match row {
                0 => s.set_keypoint_time(sel, v),
                1 => s.set_keypoint_value(sel, v),
                _ => s.set_keypoint_envelope(sel, v, grow),
            };
            // The first and last point sit at the ends and stay there.
            let still = row == 0 && self.is_endpoint(sel);
            ui.add_enabled_ui(!still, |ui| {
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(vec2(74.0, 48.0), Sense::hover());
                    kit::text_in(ui.painter(), r.left_center(), Align2::LEFT_CENTER, name, t::TYPE_BODY, W::Medium, if still { t::text_dim() } else { t::text() }, r.width());
                    let mut v = now;
                    let resp = kit::slider(ui, Id::new(("rush_curve_slide", row)), &mut v, lo, hi, step(hi - lo), w - 74.0 - 84.0);
                    if resp.changed() && !still {
                        if self.slider_drag.is_none() {
                            self.slider_drag = Some((originals(), false));
                        }
                        if set(self, v, false) {
                            if let Some(d) = self.slider_drag.as_mut() {
                                d.1 = true;
                            }
                            *action = EditorAction::Live(self.sequence());
                        }
                    }
                    ui.add_space(8.0);
                    if field(ui, Id::new(("rush_curve_num", row)), 76.0, "", fmt_num(now as f64), |s| s.parse::<f32>().is_ok_and(|v| set(self, v, true))) {
                        *action = EditorAction::CommitDiscrete(self.sequence());
                    }
                });
            });
        }
    }
}
