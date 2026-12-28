//! The Rush Behaviors panel (mobile drawer and desktop window body).
//!
//! Select a part → see its quick properties in plain words, its attached
//! behaviors, and the library of behaviors to add. Every change goes through
//! the document's undo stack.

use egui::Vec2;
use rbx_dom_weak::types::{Attributes, Ref, Variant};
use rbx_dom_weak::ustr;

use super::behaviors::{self, Behavior, Category, ParamKind, PartTweak, Value, Values};
use super::kit::{self, W};
use super::tokens as t;
use super::EditorMode;
use crate::app::Editor;

#[derive(Default)]
pub struct BehaviorsPanel {
    /// Behavior being configured: (behavior, values, existing script or None for "add").
    editing: Option<(&'static Behavior, Values, Option<Ref>)>,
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
    Select(Ref),
    /// A library card was tapped with no part selected.
    NeedPart,
    /// What the character around this part does ("" = nothing).
    Animate(Ref, &'static str),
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
        // A ready-made piece: straight to its one part with a job.
        let mut jobs = self.rush_parts_inside().into_iter().filter(|p| p.2.is_some());
        match (jobs.next(), jobs.next()) {
            (Some(p), None) => Some(p.0),
            _ => None,
        }
    }

    /// The parts of the selected group and what each does: those with a job
    /// first, then nearest the top.
    fn rush_parts_inside(&self) -> Vec<(Ref, String, Option<&'static Behavior>)> {
        let doc = &self.game.doc;
        let [top] = doc.selection[..] else { return Vec::new() };
        let mut out = Vec::new();
        let mut queue = std::collections::VecDeque::from([top]);
        while let Some(r) = queue.pop_front() {
            let Some(inst) = doc.dom.get_by_ref(r) else { continue };
            let part = rustudio_core::doc::is_a(&inst.class, "BasePart");
            if part {
                out.push((r, inst.name.clone(), self.rush_attached(r).first().map(|a| a.1)));
                if out.len() == 60 {
                    break;
                }
            }
            // A figure standing on a part is only for show.
            queue.extend(inst.children().iter().copied().filter(|&c| !part || doc.class_of(c).as_deref() != Some("Model")));
        }
        out.sort_by_key(|p| p.2.is_none());
        out.truncate(24);
        out
    }

    /// The part with a job that this one is a detail of.
    fn rush_piece_around(&self, part: Ref) -> Option<(Ref, String, &'static Behavior)> {
        let dom = &self.game.doc.dom;
        let mut up = dom.get_by_ref(part)?.parent();
        while let Some(i) = dom.get_by_ref(up) {
            if rustudio_core::doc::is_a(&i.class, "BasePart") {
                if let Some(a) = self.rush_attached(up).first() {
                    return Some((up, i.name.clone(), a.1));
                }
            }
            up = i.parent();
        }
        None
    }

    /// The part that moves the selected character: the root of a rig, or the
    /// body of a character made of blocks. None when it isn't a character.
    fn rush_character(&self) -> Option<Ref> {
        let doc = &self.game.doc;
        let [mut at] = doc.selection[..] else { return None };
        loop {
            let i = doc.dom.get_by_ref(at)?;
            if i.class == "Model" {
                let child = |name: &str| i.children().iter().copied().find(|&c| doc.dom.get_by_ref(c).is_some_and(|c| c.name == name && rustudio_core::doc::is_a(&c.class, "BasePart")));
                if doc.find_child(at, "Humanoid").is_some() {
                    return child("HumanoidRootPart").or_else(|| child("Torso")).or_else(|| child("Body"));
                }
                // Ours: a body with a head, two arms and two legs of loose blocks around it.
                let blocks = i.children().iter().filter(|&&c| doc.dom.get_by_ref(c).is_some_and(|c| c.class == "Part" && c.name == "Look")).count();
                if blocks >= 8 {
                    return child("Body");
                }
            }
            at = i.parent();
        }
    }

    /// "What does it do?" for a character: one tap, no code.
    fn rush_animation_group(&self, ui: &mut egui::Ui, cmds: &mut Vec<Cmd>) {
        let Some(root) = self.rush_character() else { return };
        let on = self.rush_attached(root).into_iter().find(|a| a.1.id == "character_animation");
        let now = on.as_ref().and_then(|a| match a.1.read(&a.2).get("Animation") {
            Some(Value::Text(s)) => Some(s.clone()),
            _ => None,
        });
        kit::group(ui, "Animation", "It moves when you press Play. No upload to Roblox needed.", |ui| {
            for (name, icon) in [("Wave", "hand-stop"), ("Dance", "music"), ("Sit", "armchair"), ("Attack", "sword")] {
                if kit::row(ui, Some((icon, category_color(Category::People))), name, "", kit::Trail::Check(now.as_deref() == Some(name)), false).clicked() {
                    cmds.push(Cmd::Animate(root, name));
                }
            }
            if kit::row(ui, Some(("ban", t::text_dim())), "None", "", kit::Trail::Check(now.is_none()), on.is_none()).clicked() {
                cmds.push(Cmd::Animate(root, ""));
            }
            if on.is_some() && kit::row(ui, Some(("adjustments", t::accent())), "When and how fast", "", kit::Trail::Chevron, true).clicked() {
                cmds.push(Cmd::Select(root));
            }
        });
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
            ui.spacing_mut().item_spacing.y = 0.0;
            // Room for the scroll bar and the panel's round corners.
            let w = (ui.available_width() - 6.0).max(200.0);
            ui.set_max_width(w);
            ui.add_space(6.0);
            let Some(part) = self.rush_target_part() else {
                // A group is selected: offer the parts inside it.
                self.rush_animation_group(ui, &mut cmds);
                let inside = self.rush_parts_inside();
                if !inside.is_empty() {
                    let n = inside.len();
                    kit::group(ui, "Which part?", "You picked a group. A behavior goes on one part of it.", |ui| {
                        for (i, (r, name, job)) in inside.into_iter().enumerate() {
                            let (icon, sub) = job.map_or((("cube", t::accent()), ""), |b| ((b.icon, category_color(b.category)), b.name));
                            if kit::row(ui, Some(icon), &name, sub, kit::Trail::Chevron, i + 1 == n).clicked() {
                                cmds.push(Cmd::Select(r));
                            }
                        }
                    });
                    return;
                }
                kit::empty(ui, "bolt", "Give a part a job", "Tap one part to make it a checkpoint, a coin, a lift, lava and more. No code needed.");
                ui.add_space(12.0);
                if kit::button(ui, w, Some("plus"), "Add a block", kit::Kind::Primary).clicked() {
                    cmds.push(Cmd::InsertPart);
                }
                ui.add_space(28.0);
                for c in Category::ALL {
                    behavior_group(ui, c, |_| cmds.push(Cmd::NeedPart));
                }
                return;
            };
            let part_name = self.game.doc.dom.get_by_ref(part).map(|i| i.name.clone()).unwrap_or_default();

            // ── Setting one up ─────────────────────────────────────────────
            if let Some((b, mut values, existing)) = self.rush.behaviors.editing.take() {
                let mut keep = true;
                ui.horizontal(|ui| {
                    if kit::icon_button(ui, 34.0, "chevron-left", "Back").clicked() {
                        keep = false;
                    }
                    ui.add_space(4.0);
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(44.0), egui::Sense::hover());
                    kit::tile(ui.painter(), r.shrink(1.0), b.icon, category_color(b.category));
                    ui.add_space(10.0);
                    let tw = ui.available_width();
                    let (r, _) = ui.allocate_exact_size(Vec2::new(tw, 44.0), egui::Sense::hover());
                    kit::text_in(ui.painter(), r.left_center() - Vec2::new(0.0, 9.0), egui::Align2::LEFT_CENTER, b.name, t::TYPE_HEADING, W::Semibold, t::text(), tw);
                    kit::text_in(ui.painter(), r.left_center() + Vec2::new(0.0, 11.0), egui::Align2::LEFT_CENTER, &format!("on {part_name}"), t::TYPE_LABEL, W::Regular, t::text_dim(), tw);
                });
                ui.add_space(12.0);
                indented(ui, |ui| {
                    kit::label(ui, b.summary, t::TYPE_BODY, W::Regular, t::text_dim());
                });
                ui.add_space(20.0);
                if b.params.is_empty() {
                    kit::group(ui, "", "Nothing to set up. It just works.", |ui| {
                        kit::row(ui, Some(("check", t::success())), "Ready to add", "", kit::Trail::None, true);
                    });
                }
                for p in b.params {
                    param_editor(ui, p, &mut values);
                }
                if b.category == Category::Robux {
                    super::robux::help(ui);
                }
                let label = match existing {
                    Some(_) => "Save changes".to_string(),
                    None => format!("Add to {part_name}"),
                };
                if kit::button(ui, w, None, &label, kit::Kind::Primary).clicked() {
                    let v = b.sanitize(&values);
                    match existing {
                        Some(r) => cmds.push(Cmd::Save(r, b, v)),
                        None => cmds.push(Cmd::Add(b, v)),
                    }
                }
                if b.id == "save_progress" {
                    let file = self.game.doc.path.clone().filter(|f| super::library::has_test_saves(f));
                    if let Some(f) = file.filter(|_| self.game.play.is_none()) {
                        ui.add_space(12.0);
                        if kit::button(ui, w, Some("refresh"), "Start over in Play", kit::Kind::Quiet).clicked() && super::library::forget_test_saves(&f) {
                            self.show_mobile_toast("check", "Your test progress is cleared", crate::mobile_ui::ActionToastTone::Neutral);
                        }
                    }
                }
                if let Some(sr) = existing {
                    ui.add_space(12.0);
                    let attrs = self.rush_attached(part).into_iter().find(|x| x.0 == sr);
                    if let Some((_, _, attrs, modified)) = attrs {
                        if self.rush.mode == EditorMode::Pro {
                            if kit::button(ui, w, Some("code"), if modified { "Open code (edited by you)" } else { "Open code" }, kit::Kind::Quiet).clicked() {
                                cmds.push(Cmd::OpenCode(sr));
                                keep = false;
                            }
                            ui.add_space(12.0);
                        }
                        if behaviors::is_outdated(&attrs) {
                            // Hand-edited code is only replaced after a second tap.
                            let sure = self.rush.behaviors.confirm_regen == Some(sr);
                            let name = if sure { "Replace my edited code" } else { "Update to the newest version" };
                            if kit::button(ui, w, Some("refresh"), name, if sure { kit::Kind::Danger } else { kit::Kind::Quiet }).clicked() {
                                if modified && !sure {
                                    self.rush.behaviors.confirm_regen = Some(sr);
                                } else {
                                    cmds.push(Cmd::Regenerate(sr, b));
                                }
                            }
                            ui.add_space(12.0);
                        }
                    }
                    if kit::button(ui, w, Some("trash"), "Remove", kit::Kind::Danger).clicked() {
                        cmds.push(Cmd::Remove(sr));
                        keep = false;
                    }
                }
                ui.add_space(24.0);
                if keep {
                    self.rush.behaviors.editing = Some((b, values, existing));
                }
                return;
            }

            self.rush_animation_group(ui, &mut cmds);

            // ── On this part ───────────────────────────────────────────────
            let attached = self.rush_attached(part);
            if !attached.is_empty() {
                kit::group(ui, &format!("On {part_name}"), "", |ui| {
                    let n = attached.len();
                    for (i, (sr, b, attrs, modified)) in attached.iter().enumerate() {
                        let sub = if *modified { "Code edited by you" } else { b.summary };
                        if kit::row(ui, Some((b.icon, category_color(b.category))), b.name, sub, kit::Trail::Chevron, i + 1 == n).clicked() {
                            self.rush.behaviors.confirm_regen = None;
                            self.rush.behaviors.editing = Some((b, b.read(attrs), Some(*sr)));
                        }
                    }
                });
            }

            // A finger often lands on a detail of a piece: lead to its job.
            if attached.is_empty() {
                if let Some((r, name, b)) = self.rush_piece_around(part) {
                    kit::group(ui, "Part of a piece", "", |ui| {
                        if kit::row(ui, Some((b.icon, category_color(b.category))), b.name, &format!("Open the settings of {name}"), kit::Trail::Chevron, true).clicked() {
                            cmds.push(Cmd::Select(r));
                        }
                    });
                }
            }

            // ── Quick changes in plain words ───────────────────────────────
            let anchored = self.rush_prop_bool(part, "Anchored", false);
            let solid = self.rush_prop_bool(part, "CanCollide", true);
            let transparency = self.rush_prop_f32(part, "Transparency", 0.0);
            kit::group(ui, if attached.is_empty() { &part_name } else { "Basics" }, "", |ui| {
                if kit::row(ui, Some(("anchor", t::accent())), "Stays in place", "It won't fall or get pushed", kit::Trail::Switch(anchored), false).clicked() {
                    cmds.push(Cmd::SetProp("Anchored", Variant::Bool(!anchored), "Stay in place"));
                }
                if kit::row(ui, Some(("cube", t::success())), "Solid", "Players can stand on it", kit::Trail::Switch(solid), false).clicked() {
                    cmds.push(Cmd::SetProp("CanCollide", Variant::Bool(!solid), "Make solid"));
                }
                kit::row(ui, Some(("eye", t::warning())), "See-through", "", kit::Trail::None, true);
                ui.horizontal(|ui| {
                    ui.add_space(56.0);
                    let id = egui::Id::new(("rush_see_through", part));
                    let mut v = ui.data(|d| d.get_temp::<f32>(id)).unwrap_or(transparency);
                    let resp = kit::slider(ui, id, &mut v, 0.0, 1.0, 0.05, w - 72.0);
                    if resp.dragged() {
                        ui.data_mut(|d| d.insert_temp(id, v));
                    } else {
                        ui.data_mut(|d| d.remove::<f32>(id));
                        if resp.drag_stopped() || resp.clicked() {
                            cmds.push(Cmd::SetProp("Transparency", Variant::Float32(v), "Transparency"));
                        }
                    }
                });
                ui.add_space(6.0);
            });

            // ── Library ────────────────────────────────────────────────────
            for c in Category::ALL {
                behavior_group(ui, c, |b| self.rush.behaviors.editing = Some((b, b.defaults(), None)));
            }
        });

        for c in cmds {
            self.rush_behaviors_apply(c);
        }
    }

    fn rush_animate(&mut self, root: Ref, name: &'static str) {
        let keep = self.game.doc.selection.clone();
        let on = self.rush_attached(root).into_iter().find(|a| a.1.id == "character_animation");
        let b = behaviors::by_id("character_animation").expect("built in");
        match (on, name) {
            (None, "") => return,
            (Some((r, ..)), "") => {
                self.game.doc.remove(&[r]);
            }
            (Some((r, _, mut attrs, _)), _) => {
                attrs.insert("Animation".into(), Variant::String(name.into()));
                self.game.doc.set_props("Animation", vec![(r, ustr("Attributes"), Variant::Attributes(attrs))], None);
            }
            (None, _) => {
                let mut v = b.defaults();
                v.insert("Animation", Value::Text(name.into()));
                self.game.doc.insert(root, b.script(&v));
                self.game.doc.set_props("Animation setup", vec![(root, ustr("Anchored"), Variant::Bool(true))], None);
            }
        }
        self.game.doc.selection = keep;
        let said = if name.is_empty() { "No animation".to_string() } else { format!("{name}: press Play to see it") };
        self.show_mobile_toast("man", said, crate::mobile_ui::ActionToastTone::Neutral);
    }

    fn rush_behaviors_apply(&mut self, c: Cmd) {
        if let Cmd::InsertPart = c {
            self.insert_part(rustudio_render::render::MeshKind::Block);
            return;
        }
        if let Cmd::Select(r) = c {
            self.game.doc.selection = vec![r];
            return;
        }
        if let Cmd::NeedPart = c {
            self.show_mobile_toast("hand-click", "Select a part first", crate::mobile_ui::ActionToastTone::Neutral);
            return;
        }
        if let Cmd::Animate(root, name) = c {
            self.rush_animate(root, name);
            return;
        }
        let Some(part) = self.rush_target_part() else { return };
        match c {
            Cmd::InsertPart | Cmd::NeedPart | Cmd::Select(_) | Cmd::Animate(..) => {}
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
                if let Some(screen) = b.screen_script() {
                    let old = self.game.doc.find_child(r, "LocalScript");
                    self.game.doc.remove(old.as_slice());
                    self.game.doc.insert(r, screen);
                    self.game.doc.selection = vec![part];
                }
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

/// Category accent, used for icon tiles only.
fn category_color(c: Category) -> egui::Color32 {
    match c {
        Category::Combat => egui::Color32::from_rgb(214, 64, 92),
        Category::People => egui::Color32::from_rgb(20, 158, 132),
        Category::Sound => egui::Color32::from_rgb(236, 92, 160),
        Category::Hazards => t::danger(),
        Category::Movement => egui::Color32::from_rgb(38, 160, 220),
        Category::Progress => t::success(),
        Category::Interaction => egui::Color32::from_rgb(150, 110, 235),
        Category::Economy => egui::Color32::from_rgb(226, 150, 22),
        Category::Robux => egui::Color32::from_rgb(24, 164, 96),
    }
}

fn indented(ui: &mut egui::Ui, body: impl FnOnce(&mut egui::Ui)) {
    ui.horizontal(|ui| {
        ui.add_space(16.0);
        ui.vertical(|ui| {
            ui.set_width((ui.available_width() - 16.0).max(80.0));
            body(ui);
        });
    });
}

/// One category of the library as a list.
fn behavior_group(ui: &mut egui::Ui, c: Category, mut pick: impl FnMut(&'static Behavior)) {
    let list: Vec<&'static Behavior> = behaviors::all().iter().filter(|b| b.category == c).collect();
    if list.is_empty() {
        return;
    }
    kit::group(ui, c.label(), "", |ui| {
        let n = list.len();
        for (i, b) in list.into_iter().enumerate() {
            if kit::row(ui, Some((b.icon, category_color(c))), b.name, b.summary, kit::Trail::Chevron, i + 1 == n).clicked() {
                pick(b);
            }
        }
    });
}

fn param_editor(ui: &mut egui::Ui, p: &behaviors::ParamSpec, values: &mut Values) {
    let w = ui.available_width();
    if p.kind == ParamKind::Bool {
        let on = matches!(values.get(p.key), Some(Value::Bool(true)));
        kit::group(ui, "", p.help, |ui| {
            if kit::row(ui, None, p.label, "", kit::Trail::Switch(on), true).clicked() {
                values.insert(p.key, Value::Bool(!on));
            }
        });
        return;
    }
    kit::group(ui, p.label, p.help, |ui| match p.kind {
        ParamKind::Number { min, max, step, unit } => {
            let old = match values.get(p.key) {
                Some(Value::Num(n)) => *n,
                _ => min,
            };
            let mut v = old;
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.add_space(10.0);
                let mut f = v as f32;
                if kit::slider(ui, egui::Id::new(("rush_param", p.key)), &mut f, min as f32, max as f32, step as f32, (w - 112.0).max(90.0)).changed() {
                    v = ((f as f64) / step).round() * step;
                }
                ui.add_space(6.0);
                ui.style_mut().override_font_id = Some(kit::font(t::TYPE_BODY, W::Semibold));
                ui.add_sized([80.0, 36.0], egui::DragValue::new(&mut v).range(min..=max).speed(step).max_decimals(2).suffix(if unit.is_empty() { String::new() } else { format!(" {unit}") }));
            });
            ui.add_space(4.0);
            if v != old {
                values.insert(p.key, Value::Num(v));
            }
        }
        ParamKind::Bool => {}
        ParamKind::Text => {
            let mut s = match values.get(p.key) {
                Some(Value::Text(s)) => s.clone(),
                _ => String::new(),
            };
            // Room for a sentence where one is expected.
            let long = ["Hello", "QuestText", "Thanks"].contains(&p.key) || p.key.starts_with("Answer") || p.key.starts_with("Choice");
            let id = format!("rush_param_{}", p.key);
            if if long { kit::text_area(ui, &id, "", &mut s, 2, 160) } else { kit::text_field(ui, &id, "", &mut s) }.changed() {
                values.insert(p.key, Value::Text(s));
            }
        }
        ParamKind::Choice(opts) => {
            let cur = match values.get(p.key) {
                Some(Value::Text(s)) => s.clone(),
                _ => String::new(),
            };
            for (i, o) in opts.iter().enumerate() {
                if kit::row(ui, None, o, "", kit::Trail::Check(cur == *o), i + 1 == opts.len()).clicked() {
                    values.insert(p.key, Value::Text((*o).to_string()));
                }
            }
        }
    });
}
