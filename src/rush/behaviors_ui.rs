//! The Rush Behaviors panel (mobile drawer and desktop window body).
//!
//! Select a part → see its quick properties in plain words, its attached
//! behaviors, and the library of behaviors to add. Every change goes through
//! the document's undo stack.

use egui::{RichText, Vec2};
use rbx_dom_weak::types::{Attributes, Ref, Variant};
use rbx_dom_weak::ustr;

use super::behaviors::{self, Behavior, Category, ParamKind, PartTweak, Value, Values};
use super::tokens as t;
use super::EditorMode;
use crate::app::Editor;

#[derive(Default)]
pub struct BehaviorsPanel {
    category: Option<Category>,
    /// Behavior being configured: (behavior, values, existing script or None for "add").
    editing: Option<(&'static Behavior, Values, Option<Ref>)>,
    /// Script whose removal awaits confirmation.
    confirm_remove: Option<Ref>,
    /// Script whose modified code would be replaced by a regenerate.
    confirm_regen: Option<Ref>,
}

enum Cmd {
    Add(&'static Behavior, Values),
    Save(Ref, &'static Behavior, Values),
    Remove(Ref),
    Regenerate(Ref, &'static Behavior),
    OpenCode(Ref),
    SetProp(&'static str, Variant, &'static str),
    InsertPart,
    /// A library card was tapped with no part selected.
    NeedPart,
}

impl Editor {
    /// The part the panel acts on: the selected BasePart, or the part that a
    /// selected Rush Behavior script belongs to.
    fn rush_target_part(&self) -> Option<Ref> {
        let doc = &self.game.doc;
        if doc.selection.len() != 1 {
            return None;
        }
        let r = doc.selection[0];
        let inst = doc.dom.get_by_ref(r)?;
        if rustudio_core::doc::is_a(&inst.class, "BasePart") {
            return Some(r);
        }
        if inst.class == "Script" {
            let parent = inst.parent();
            if doc.dom.get_by_ref(parent).is_some_and(|p| rustudio_core::doc::is_a(&p.class, "BasePart")) {
                return Some(parent);
            }
        }
        None
    }

    fn rush_attached(&self, part: Ref) -> Vec<(Ref, &'static Behavior, Attributes, bool)> {
        let doc = &self.game.doc;
        let Some(inst) = doc.dom.get_by_ref(part) else { return Vec::new() };
        inst.children()
            .iter()
            .filter_map(|&c| {
                let ci = doc.dom.get_by_ref(c)?;
                if ci.class != "Script" {
                    return None;
                }
                let Some(Variant::Attributes(a)) = ci.properties.get(&ustr("Attributes")) else { return None };
                let b = behaviors::kind_of(a)?;
                let src = match ci.properties.get(&ustr("Source")) {
                    Some(Variant::String(s)) => s.as_str(),
                    _ => "",
                };
                Some((c, b, a.clone(), behaviors::is_modified(src, a)))
            })
            .collect()
    }

    fn rush_prop_bool(&self, r: Ref, name: &str, default: bool) -> bool {
        match self.game.doc.dom.get_by_ref(r).and_then(|i| i.properties.get(&ustr(name))) {
            Some(Variant::Bool(b)) => *b,
            _ => default,
        }
    }

    fn rush_prop_f32(&self, r: Ref, name: &str, default: f32) -> f32 {
        match self.game.doc.dom.get_by_ref(r).and_then(|i| i.properties.get(&ustr(name))) {
            Some(Variant::Float32(f)) => *f,
            Some(Variant::Float64(f)) => *f as f32,
            _ => default,
        }
    }

    pub fn rush_behaviors_ui(&mut self, ui: &mut egui::Ui) {
        let mut cmds: Vec<Cmd> = Vec::new();
        egui::ScrollArea::vertical().id_salt("rush_behaviors_scroll").auto_shrink([false, false]).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = t::SPACE_SM;
            let Some(part) = self.rush_target_part() else {
                let tight = ui.available_height() < 420.0;
                ui.add_space(if tight { t::SPACE_SM } else { t::SPACE_LG });
                ui.vertical_centered(|ui| {
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(if tight { 30.0 } else { 44.0 }), egui::Sense::hover());
                    rustudio_engine::ti::paint(ui.painter(), r, "bolt", t::accent());
                    ui.label(RichText::new("Give a part a job").size(t::TYPE_HEADING).strong().color(t::text()));
                    ui.label(RichText::new("Select one part to make it a checkpoint, a coin, a moving platform, lava and more. No code needed.").size(t::TYPE_LABEL).color(t::text_dim()));
                    ui.add_space(t::SPACE_SM);
                    if ui.add(t::primary_button("Insert a Part").min_size(Vec2::new(160.0, t::TOUCH_COMPACT))).clicked() {
                        cmds.push(Cmd::InsertPart);
                    }
                });
                ui.add_space(t::SPACE_LG);
                t::heading(ui, "What you can add");
                let avail = ui.available_width();
                let cols = if avail >= 420.0 { 2 } else { 1 };
                let cw = ((avail - t::SPACE_SM * (cols as f32 - 1.0)) / cols as f32).floor();
                for row in behaviors::all().chunks(cols) {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = t::SPACE_SM;
                        for b in row {
                            if behavior_card(ui, cw, b).clicked() {
                                cmds.push(Cmd::NeedPart);
                            }
                        }
                    });
                }
                return;
            };
            let part_name = self.game.doc.dom.get_by_ref(part).map(|i| i.name.clone()).unwrap_or_default();

            // ── Configure sheet (add or edit) ──────────────────────────────
            if let Some((b, mut values, existing)) = self.rush.behaviors.editing.take() {
                let mut keep = true;
                if ui.add(egui::Button::new(RichText::new("‹ Back").size(t::TYPE_BODY).color(t::accent())).frame(false).min_size(Vec2::new(0.0, t::TOUCH_COMPACT))).clicked() {
                    keep = false;
                }
                ui.horizontal(|ui| {
                    icon_tile(ui, 40.0, b.icon, category_color(b.category));
                    ui.vertical(|ui| {
                        ui.label(RichText::new(b.name).size(t::TYPE_TITLE).strong().color(t::text()));
                        ui.label(RichText::new(b.category.label()).size(t::TYPE_CAPTION).color(category_color(b.category)));
                    });
                });
                ui.label(RichText::new(b.summary).size(t::TYPE_LABEL).color(t::text_dim()));
                ui.add_space(t::SPACE_SM);
                if b.params.is_empty() {
                    t::caption(ui, "Nothing to set up: it just works.");
                }
                for p in b.params {
                    param_editor(ui, p, &mut values);
                }
                ui.add_space(t::SPACE_SM);
                let label = match existing {
                    Some(_) => "Save settings".to_string(),
                    None => format!("Add to {part_name}"),
                };
                if ui.add_sized([ui.available_width(), t::TOUCH_MIN], t::primary_button(&label)).clicked() {
                    let v = b.sanitize(&values);
                    match existing {
                        Some(r) => cmds.push(Cmd::Save(r, b, v)),
                        None => cmds.push(Cmd::Add(b, v)),
                    }
                }
                if keep {
                    self.rush.behaviors.editing = Some((b, values, existing));
                }
                return;
            }

            // ── Header ─────────────────────────────────────────────────────
            ui.horizontal(|ui| {
                crate::icons::class_icon(ui, "Part", 18.0);
                ui.label(RichText::new(&part_name).size(t::TYPE_HEADING).strong().color(t::text()));
            });

            // ── Quick changes in plain words ───────────────────────────────
            let anchored = self.rush_prop_bool(part, "Anchored", false);
            let solid = self.rush_prop_bool(part, "CanCollide", true);
            let transparency = self.rush_prop_f32(part, "Transparency", 0.0);
            t::card_frame().show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new("Quick changes").size(t::TYPE_LABEL).strong().color(t::text_dim()));
                if toggle_row(ui, "Stay in place", "Doesn't fall or get pushed (Anchored).", anchored) {
                    cmds.push(Cmd::SetProp("Anchored", Variant::Bool(!anchored), "Stay in place"));
                }
                if toggle_row(ui, "Solid", "Players can stand on it and bump into it (CanCollide).", solid) {
                    cmds.push(Cmd::SetProp("CanCollide", Variant::Bool(!solid), "Make solid"));
                }
                ui.horizontal(|ui| {
                    ui.label(RichText::new("See-through").size(t::TYPE_BODY).color(t::text()));
                    let mut v = transparency;
                    let resp = ui.add(egui::Slider::new(&mut v, 0.0..=1.0).show_value(false));
                    if resp.drag_stopped() || (resp.changed() && !resp.dragged()) {
                        cmds.push(Cmd::SetProp("Transparency", Variant::Float32((v * 20.0).round() / 20.0), "Transparency"));
                    }
                });
            });

            // ── Attached behaviors ─────────────────────────────────────────
            let attached = self.rush_attached(part);
            if !attached.is_empty() {
                t::heading(ui, "On this part");
                for (sr, b, attrs, modified) in &attached {
                    t::card_frame().show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            icon_tile(ui, 32.0, b.icon, category_color(b.category));
                            ui.label(RichText::new(b.name).size(t::TYPE_BODY).strong().color(t::text()));
                            if *modified {
                                ui.label(RichText::new("code edited").size(t::TYPE_CAPTION).color(t::warning()))
                                    .on_hover_text("Its Luau was changed by hand. RushStudio keeps your edits.");
                            }
                        });
                        ui.horizontal_wrapped(|ui| {
                            if ui.add(t::secondary_button("Settings")).clicked() {
                                self.rush.behaviors.editing = Some((b, b.read(attrs), Some(*sr)));
                            }
                            if self.rush.mode == EditorMode::Pro && ui.add(t::secondary_button("Code")).clicked() {
                                cmds.push(Cmd::OpenCode(*sr));
                            }
                            if behaviors::is_outdated(attrs) && ui.add(t::secondary_button("Update code")).clicked() {
                                if *modified {
                                    self.rush.behaviors.confirm_regen = Some(*sr);
                                } else {
                                    cmds.push(Cmd::Regenerate(*sr, b));
                                }
                            }
                            if ui.add(t::secondary_button("Remove")).clicked() {
                                self.rush.behaviors.confirm_remove = Some(*sr);
                            }
                        });
                        if self.rush.behaviors.confirm_remove == Some(*sr) {
                            ui.label(RichText::new(format!("Remove {} from {part_name}? (Undo can bring it back.)", b.name)).size(t::TYPE_LABEL).color(t::text()));
                            ui.horizontal(|ui| {
                                if ui.add(t::danger_button("Remove")).clicked() {
                                    cmds.push(Cmd::Remove(*sr));
                                }
                                if ui.add(t::secondary_button("Keep")).clicked() {
                                    self.rush.behaviors.confirm_remove = None;
                                }
                            });
                        }
                        if self.rush.behaviors.confirm_regen == Some(*sr) {
                            ui.label(RichText::new("This replaces your hand-edited code with the new template. Settings are kept.").size(t::TYPE_LABEL).color(t::warning()));
                            ui.horizontal(|ui| {
                                if ui.add(t::danger_button("Replace my code")).clicked() {
                                    cmds.push(Cmd::Regenerate(*sr, b));
                                }
                                if ui.add(t::secondary_button("Cancel")).clicked() {
                                    self.rush.behaviors.confirm_regen = None;
                                }
                            });
                        }
                    });
                }
            }

            // ── Library ────────────────────────────────────────────────────
            t::heading(ui, "Add a behavior");
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
                let all = self.rush.behaviors.category.is_none();
                if category_chip(ui, "All", all) {
                    self.rush.behaviors.category = None;
                }
                for c in Category::ALL {
                    if category_chip(ui, c.label(), self.rush.behaviors.category == Some(c)) {
                        self.rush.behaviors.category = Some(c);
                    }
                }
            });
            let filter = self.rush.behaviors.category;
            let list: Vec<&'static Behavior> = behaviors::all().iter().filter(|b| filter.is_none_or(|c| c == b.category)).collect();
            let avail = ui.available_width();
            let cols = if avail >= 420.0 { 2 } else { 1 };
            let gap = t::SPACE_SM;
            let cw = ((avail - gap * (cols as f32 - 1.0)) / cols as f32).floor();
            for row in list.chunks(cols) {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = gap;
                    for b in row {
                        if behavior_card(ui, cw, b).clicked() {
                            crate::android_bridge::haptic(crate::android_bridge::HapticKind::Tick);
                            self.rush.behaviors.editing = Some((b, b.defaults(), None));
                        }
                    }
                });
            }
        });

        for c in cmds {
            self.rush_behaviors_apply(c);
        }
    }

    fn rush_behaviors_apply(&mut self, c: Cmd) {
        if let Cmd::InsertPart = c {
            self.insert_part(rustudio_render::render::MeshKind::Block);
            return;
        }
        if let Cmd::NeedPart = c {
            self.show_mobile_toast("hand-click", "Select a part first", crate::mobile_ui::ActionToastTone::Neutral);
            return;
        }
        let Some(part) = self.rush_target_part() else { return };
        match c {
            Cmd::InsertPart | Cmd::NeedPart => {}
            Cmd::Add(b, v) => {
                self.game.doc.insert(part, b.script(&v));
                let tweaks: Vec<(Ref, rbx_dom_weak::Ustr, Variant)> = b
                    .part_tweaks
                    .iter()
                    .map(|tw| match tw {
                        PartTweak::Anchored(x) => (part, ustr("Anchored"), Variant::Bool(*x)),
                        PartTweak::CanCollide(x) => (part, ustr("CanCollide"), Variant::Bool(*x)),
                    })
                    .collect();
                if !tweaks.is_empty() {
                    self.game.doc.set_props(&format!("{} setup", b.name), tweaks, None);
                }
                self.rush.behaviors.editing = None;
                self.show_mobile_toast("bolt", format!("{} added", b.name), crate::mobile_ui::ActionToastTone::Neutral);
                self.info(format!("Rush Behavior: added {} (a Script under the part; press Play to try it)", b.name));
            }
            Cmd::Save(r, b, v) => {
                let mut attrs = match self.game.doc.dom.get_by_ref(r).and_then(|i| i.properties.get(&ustr("Attributes"))) {
                    Some(Variant::Attributes(a)) => a.clone(),
                    _ => Attributes::new(),
                };
                // Only this behavior's own keys change; anything else the
                // user stored on the script is kept.
                for (k, val) in &v {
                    attrs.insert((*k).to_string(), match val {
                        Value::Num(n) => Variant::Float64(*n),
                        Value::Bool(x) => Variant::Bool(*x),
                        Value::Text(s) => Variant::String(s.clone()),
                    });
                }
                self.game.doc.set_props(&format!("{} settings", b.name), vec![(r, ustr("Attributes"), Variant::Attributes(attrs))], None);
                self.rush.behaviors.editing = None;
                self.show_mobile_toast("check", "Settings saved", crate::mobile_ui::ActionToastTone::Neutral);
            }
            Cmd::Remove(r) => {
                self.game.doc.remove(&[r]);
                self.rush.behaviors.confirm_remove = None;
                // Keep the part selected (remove prunes a selected script).
                self.game.doc.selection = vec![part];
            }
            Cmd::Regenerate(r, b) => {
                let values = match self.game.doc.dom.get_by_ref(r).and_then(|i| i.properties.get(&ustr("Attributes"))) {
                    Some(Variant::Attributes(a)) => b.read(a),
                    _ => b.defaults(),
                };
                let src = b.source();
                let attrs = b.attributes(&values, &src);
                self.game.doc.set_props(
                    &format!("Update {} code", b.name),
                    vec![(r, ustr("Source"), Variant::String(src)), (r, ustr("Attributes"), Variant::Attributes(attrs))],
                    None,
                );
                self.rush.behaviors.confirm_regen = None;
            }
            Cmd::OpenCode(r) => {
                self.open_script.push(r);
                self.mobile_ui.open_drawer = Some(crate::mobile_ui::MobileDrawer::Scripts);
            }
            Cmd::SetProp(name, v, label) => {
                self.game.doc.set_props(label, vec![(part, ustr(name), v)], None);
            }
        }
    }
}

/// Category accent: hazards red, movement sky, progress green, interaction
/// amber, economy gold. Used for icon tiles only, never for text on fills.
fn category_color(c: Category) -> egui::Color32 {
    match c {
        Category::Hazards => t::danger(),
        Category::Movement => egui::Color32::from_rgb(56, 189, 248),
        Category::Progress => t::success(),
        Category::Interaction => egui::Color32::from_rgb(245, 158, 11),
        Category::Economy => egui::Color32::from_rgb(250, 204, 21),
    }
}

/// A rounded tile with a tinted wash and the icon in the category color.
fn icon_tile(ui: &mut egui::Ui, size: f32, icon: &str, color: egui::Color32) {
    let (r, _) = ui.allocate_exact_size(Vec2::splat(size), egui::Sense::hover());
    ui.painter().rect_filled(r, t::radius(t::RADIUS_MD), color.gamma_multiply(0.16));
    rustudio_engine::ti::paint(ui.painter(), r.shrink(size * 0.24), icon, color);
}

/// Library card: fixed height so a two-column grid lines up; the summary is
/// cut to two lines.
fn behavior_card(ui: &mut egui::Ui, w: f32, b: &Behavior) -> egui::Response {
    let h = 72.0;
    let (r, resp) = ui.allocate_exact_size(Vec2::new(w, h), egui::Sense::click());
    let p = ui.painter();
    let pressed = resp.is_pointer_button_down_on();
    p.rect_filled(r, t::radius(t::RADIUS_MD), if pressed || resp.hovered() { t::border().gamma_multiply(0.6) } else { t::elevated() });
    p.rect_stroke(r, t::radius(t::RADIUS_MD), t::hairline(), egui::StrokeKind::Inside);
    let color = category_color(b.category);
    let tile = egui::Rect::from_min_size(egui::pos2(r.left() + 10.0, r.center().y - 18.0), Vec2::splat(36.0));
    p.rect_filled(tile, t::radius(t::RADIUS_MD), color.gamma_multiply(0.16));
    rustudio_engine::ti::paint(p, tile.shrink(9.0), b.icon, color);
    let tx = tile.right() + 10.0;
    let tw = (r.right() - tx - 10.0).max(40.0);
    let name = p.layout_no_wrap(b.name.to_string(), egui::FontId::proportional(t::TYPE_BODY), t::text());
    let mut job = egui::text::LayoutJob::simple(b.summary.to_string(), egui::FontId::proportional(t::TYPE_CAPTION), t::text_dim(), tw);
    job.wrap.max_rows = 2;
    let sum = p.layout_job(job);
    let total = name.size().y + 2.0 + sum.size().y;
    let top = r.center().y - total * 0.5;
    p.galley(egui::pos2(tx, top), name.clone(), t::text());
    p.galley(egui::pos2(tx, top + name.size().y + 2.0), sum, t::text_dim());
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn toggle_row(ui: &mut egui::Ui, label: &str, help: &str, on: bool) -> bool {
    let mut clicked = false;
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(RichText::new(label).size(t::TYPE_BODY).color(t::text()));
            ui.label(RichText::new(help).size(t::TYPE_CAPTION).color(t::text_dim()));
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let (r, resp) = ui.allocate_exact_size(Vec2::new(52.0, t::TOUCH_COMPACT), egui::Sense::click());
            let track = egui::Rect::from_center_size(r.center(), Vec2::new(44.0, 24.0));
            ui.painter().rect_filled(track, t::radius(12), if on { t::accent() } else { t::border() });
            let knob_x = if on { track.right() - 12.0 } else { track.left() + 12.0 };
            ui.painter().circle_filled(egui::pos2(knob_x, track.center().y), 9.0, egui::Color32::WHITE);
            if resp.clicked() {
                clicked = true;
            }
        });
    });
    clicked
}

fn category_chip(ui: &mut egui::Ui, label: &str, selected: bool) -> bool {
    let b = egui::Button::new(RichText::new(label).size(t::TYPE_LABEL).color(if selected { t::on_accent() } else { t::text() }))
        .fill(if selected { t::accent() } else { t::elevated() })
        .stroke(if selected { egui::Stroke::NONE } else { t::hairline() })
        .corner_radius(t::radius(t::RADIUS_PILL))
        .min_size(Vec2::new(0.0, 34.0));
    ui.add(b).clicked()
}

fn param_editor(ui: &mut egui::Ui, p: &behaviors::ParamSpec, values: &mut Values) {
    ui.label(RichText::new(p.label).size(t::TYPE_BODY).color(t::text()));
    match p.kind {
        ParamKind::Number { min, max, step, unit } => {
            let mut v = match values.get(p.key) {
                Some(Value::Num(n)) => *n,
                _ => min,
            };
            ui.horizontal(|ui| {
                let slider_w = (ui.available_width() - 96.0).max(80.0);
                ui.spacing_mut().slider_width = slider_w;
                let changed = ui.add(egui::Slider::new(&mut v, min..=max).step_by(step).show_value(false)).changed();
                let dv = ui.add(egui::DragValue::new(&mut v).range(min..=max).speed(step).suffix(if unit.is_empty() { String::new() } else { format!(" {unit}") }));
                if changed || dv.changed() {
                    values.insert(p.key, Value::Num(v));
                }
            });
        }
        ParamKind::Bool => {
            let on = matches!(values.get(p.key), Some(Value::Bool(true)));
            if toggle_row(ui, if on { "On" } else { "Off" }, "", on) {
                values.insert(p.key, Value::Bool(!on));
            }
        }
        ParamKind::Text => {
            let mut s = match values.get(p.key) {
                Some(Value::Text(s)) => s.clone(),
                _ => String::new(),
            };
            if ui.add_sized([ui.available_width(), 36.0], egui::TextEdit::singleline(&mut s).id(egui::Id::new(("rush_param", p.key)))).changed() {
                values.insert(p.key, Value::Text(s));
            }
        }
        ParamKind::Choice(opts) => {
            let cur = match values.get(p.key) {
                Some(Value::Text(s)) => s.clone(),
                _ => String::new(),
            };
            ui.horizontal_wrapped(|ui| {
                for o in opts {
                    if category_chip(ui, o, cur == *o) {
                        values.insert(p.key, Value::Text((*o).to_string()));
                    }
                }
            });
        }
    }
    if !p.help.is_empty() {
        ui.label(RichText::new(p.help).size(t::TYPE_CAPTION).color(t::text_dim()));
    }
    ui.add_space(t::SPACE_XS);
}
