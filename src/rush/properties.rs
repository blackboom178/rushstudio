//! Properties for fingers.
//!
//! Every property the desktop panel edits, as rows a thumb can hit: switches,
//! swatches, a list sheet for choices, a slider under ranged numbers, and one
//! box per axis for vectors. Names stay Roblox's own. What a row reads and
//! writes is the desktop panel's: the same values, the same edits, one undo
//! step each. (A child of `crate::properties`, so it can share those.)

use egui::{pos2, vec2, Align2, Color32, CornerRadius, Id, Rect, Response, Sense, Stroke, StrokeKind, Ui, Vec2};
use rbx_dom_weak::types::{Enum, FontStyle, FontWeight, Ref, UDim, Variant};
use rustudio_core::doc;
use rustudio_core::math::Xform;
use rustudio_engine::{theme, ti};

use super::*;
use crate::android_bridge::{haptic, HapticKind};
use crate::rush::kit::{self, W};
use crate::rush::tokens as t;

const ROW: f32 = 50.0;
const BOX: f32 = 42.0;
const PAD: f32 = 14.0;

/// A choice being made in a list sheet.
pub struct Pick {
    key: String,
    title: String,
    items: Vec<String>,
    cur: Option<usize>,
    open: bool,
    filter: String,
}

struct RowCtx {
    last_line: Option<egui::layers::ShapeIdx>,
}

impl Editor {
    pub(super) fn touch_properties(&mut self, ui: &mut Ui) {
        let sel = self.game.doc.selection.clone();
        let Some(&first) = sel.first() else {
            self.hud.property_rows = 0;
            return;
        };
        let Some(class) = self.game.doc.class_of(first).map(|c| c.to_string()) else { return };
        if self.props.active_for != Some(first) {
            self.props.active_for = Some(first);
            self.props.active_row = None;
            self.props.editing = None;
            self.props.select_all_pending = false;
        }
        self.props.drawn.clear();
        self.ui_rects.insert("props.panel", ui.max_rect());
        let cats = self.props_rows_for(&sel, first, &class);
        let filter = self.props.filter.trim().to_lowercase();
        let mut edits: Vec<Edit> = Vec::new();
        ui.style_mut().spacing.scroll = egui::style::ScrollStyle { bar_width: 3.0, ..egui::style::ScrollStyle::floating() };
        egui::ScrollArea::vertical().auto_shrink([false, false]).scroll_source(egui::scroll_area::ScrollSource::ALL).id_salt("props_scroll").show(ui, |ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            self.touch_subject(ui, &sel, first, &class);
            ui.add_space(10.0);
            let mut f = std::mem::take(&mut self.props.filter);
            let resp = kit::search(ui, PROPS_FILTER_ID, "Find a property", &mut f);
            self.props.filter = f;
            if resp.has_focus() || resp.clicked() {
                ensure_ime_output(ui.ctx(), resp.rect, ui.clip_rect());
            }
            ui.add_space(6.0);
            let mut any = false;
            for cat in &cats {
                let rows: Vec<&Row> = cat
                    .rows
                    .iter()
                    .filter(|r| {
                        filter.is_empty()
                            || match r {
                                Row::Prop(n, _) => {
                                    n.to_lowercase().contains(&filter)
                                        // A CFrame shows as these two rows.
                                        || (n == "CFrame" && ["position", "orientation"].iter().any(|p| p.contains(&filter)))
                                        || (n == "AudioContent" && matches!(class.as_str(), "Sound" | "AudioPlayer") && "preview".contains(&filter))
                                }
                                Row::Frame(l, _) => l.to_lowercase().contains(&filter),
                            }
                    })
                    .collect();
                if rows.is_empty() {
                    continue;
                }
                any = true;
                let folded = filter.is_empty() && self.category_folded(cat);
                if kit::fold_head(ui, &cat.name, !folded, None).0 {
                    self.toggle_category(cat);
                }
                if folded {
                    continue;
                }
                kit::card(ui, |ui| {
                    let mut c = RowCtx { last_line: None };
                    for r in rows {
                        match r {
                            Row::Prop(name, ro) => self.touch_prop(ui, &mut c, &sel, first, &class, name, *ro, &mut edits),
                            Row::Frame(label, f) => self.touch_frame(ui, &mut c, &sel, first, label, *f, &mut edits),
                        }
                    }
                    if let Some(l) = c.last_line {
                        ui.painter().set(l, egui::Shape::Noop);
                    }
                });
            }
            if !any && !filter.is_empty() {
                ui.add_space(18.0);
                kit::note(ui, &format!("No property here is called “{}”.", self.props.filter.trim()));
            }
            if filter.is_empty() || "tags".contains(&filter) {
                self.touch_tags(ui, first, &mut edits);
            }
            if filter.is_empty() || "attributes".contains(&filter) {
                self.touch_attributes(ui, first);
            }
            if self.ui.addon_host.has_properties_sections_for(&class) {
                let name = self.game.doc.dom.get_by_ref(first).map(|i| i.name.clone()).unwrap_or_default();
                let ids: Vec<String> = sel.iter().map(|&r| crate::addons::doc_bridge::ref_id(r)).collect();
                ui.add_space(8.0);
                ui.spacing_mut().item_spacing = vec2(6.0, 4.0);
                self.ui.addon_host.render_properties_sections(ui, &crate::addons::doc_bridge::ref_id(first), &class, &name, &ids);
            }
            ui.add_space(20.0);
        });
        self.hud.property_rows = self.props.drawn.len();
        let ctx = ui.ctx().clone();
        self.touch_pick_sheet(&ctx);
        self.color_editors_ui(&ctx, &mut edits);
        self.apply_prop_edits(&sel, first, edits);
        self.apply_addon_doc_commands();
    }

    /// What is selected: its icon, name and class.
    fn touch_subject(&mut self, ui: &mut Ui, sel: &[Ref], first: Ref, class: &str) {
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 46.0), Sense::hover());
        let p = ui.painter();
        let ic = Rect::from_center_size(pos2(r.left() + 24.0, r.center().y), Vec2::splat(40.0));
        p.rect_filled(ic, CornerRadius::same(12), t::elevated());
        crate::icons::paint_class_icon(p, Rect::from_center_size(ic.center(), Vec2::splat(22.0)), class);
        let name = self.game.doc.dom.get_by_ref(first).map(|i| i.name.clone()).unwrap_or_default();
        let (title, sub) = if sel.len() > 1 {
            let same = sel.iter().all(|&r| self.game.doc.class_of(r).is_some_and(|c| c == class));
            (format!("{} selected", sel.len()), if same { class.to_string() } else { "Different kinds: shared properties only".into() })
        } else {
            (name, class.to_string())
        };
        let x = ic.right() + 12.0;
        let w = r.right() - x - 8.0;
        kit::text_in(p, pos2(x, r.center().y - 9.0), Align2::LEFT_CENTER, &title, t::TYPE_HEADING, W::Semibold, t::text(), w);
        kit::text_in(p, pos2(x, r.center().y + 11.0), Align2::LEFT_CENTER, &sub, t::TYPE_LABEL, W::Regular, t::text_dim(), w);
    }

    /// A row's place, with a stable id so typing in one never shifts another.
    fn touch_row(&mut self, ui: &mut Ui, c: &mut RowCtx, key: &str, h: f32, lead: f32) -> (Rect, Response) {
        let id = ui.id().with(("prop_row", key));
        let (_, r) = ui.allocate_space(vec2(ui.available_width(), h));
        let resp = ui.interact(r, id, Sense::click());
        self.props.row_rects.insert(key.to_string(), r);
        let y = r.bottom();
        c.last_line = Some(ui.painter().line_segment([pos2(r.left() + PAD + lead, y), pos2(r.right(), y)], Stroke::new(0.75, t::border())));
        (r, resp)
    }

    fn lit(ui: &Ui, r: Rect, resp: &Response) {
        let k = kit::press(ui, resp);
        if k > 0.01 {
            ui.painter().rect_filled(r.shrink2(vec2(4.0, 3.0)), t::radius(10), t::text().gamma_multiply(0.07 * k.clamp(0.0, 1.0)));
        }
    }

    fn row_name(ui: &Ui, r: Rect, name: &str, changed: bool, ro: bool, max_w: f32) {
        let ink = if ro { t::text_dim() } else { t::text() };
        kit::text_in(ui.painter(), pos2(r.left() + PAD, r.center().y), Align2::LEFT_CENTER, name, t::TYPE_BODY, if changed { W::Semibold } else { W::Regular }, ink, max_w);
    }

    /// Text that turns into a box when tapped. `at` is where it sits; right
    /// aligned until it is being typed in.
    #[allow(clippy::too_many_arguments)]
    fn touch_text(&mut self, ui: &mut Ui, key: &str, at: Rect, shown: &str, start: &str, ro: bool, clicked: bool, boxed: Option<&str>) -> Option<String> {
        let editing = self.props.editing.as_ref().is_some_and(|(k, _)| k == key);
        let b = if editing || boxed.is_some() { Rect::from_center_size(at.center(), vec2(at.width(), BOX.min(at.height()))) } else { at };
        if editing || boxed.is_some() {
            ui.painter().rect_filled(b, t::radius(11), t::elevated());
        }
        if editing {
            ui.painter().rect_stroke(b, t::radius(11), Stroke::new(1.5, t::accent_ink()), StrokeKind::Inside);
        }
        let mut lead = 10.0;
        if let Some(l) = boxed.filter(|l| !l.is_empty()) {
            let g = kit::text(ui.painter(), pos2(b.left() + 10.0, b.center().y), Align2::LEFT_CENTER, l, t::TYPE_LABEL, W::Bold, kit::axis_ink(l));
            lead = 10.0 + g.width() + 6.0;
        }
        let inner = Rect::from_min_max(pos2(b.left() + lead, b.top()), pos2(b.right() - 8.0, b.bottom()));
        if !editing {
            let ink = if ro { t::text_dim() } else if boxed.is_some() { t::text() } else { t::text_dim() };
            let p = ui.painter();
            if boxed.is_some() {
                kit::text_in(p, pos2(inner.left(), b.center().y), Align2::LEFT_CENTER, shown, t::TYPE_BODY, W::Medium, ink, inner.width());
            } else {
                kit::text_in(p, pos2(at.right(), at.center().y), Align2::RIGHT_CENTER, shown, t::TYPE_BODY, W::Regular, ink, at.width());
            }
        }
        let width = ui.available_width();
        let x0 = ui.cursor().min.x;
        let mut p = Painter { ui, width, x0 };
        text_cell_on(&mut self.props, self.game.frame_no, &mut p, key, if editing { inner } else { Rect::NOTHING }, start, ro, clicked)
    }

    /// A name over a line of boxes, one per number. Returns (index, typed).
    #[allow(clippy::too_many_arguments)]
    fn touch_boxes(&mut self, ui: &mut Ui, c: &mut RowCtx, name: &str, shown_name: &str, changed: bool, keys: &[(String, &str, String)], ro: bool, cols: usize) -> Option<(usize, String)> {
        let lines = keys.len().div_ceil(cols.max(1));
        let h = 34.0 + lines as f32 * (BOX + 6.0) + 6.0;
        let (r, _) = self.touch_row(ui, c, name, h, 0.0);
        if !ui.is_rect_visible(r) && !self.props.editing.as_ref().is_some_and(|(k, _)| keys.iter().any(|x| &x.0 == k)) {
            return None;
        }
        let head = Rect::from_min_size(r.min, vec2(r.width(), 34.0));
        Self::row_name(ui, head.translate(vec2(0.0, 2.0)), shown_name, changed, ro, r.width() - PAD * 2.0);
        let gap = 7.0;
        let w = (r.width() - PAD * 2.0 - gap * (cols as f32 - 1.0)) / cols as f32;
        let mut out = None;
        for (i, (key, label, val)) in keys.iter().enumerate() {
            let at = Rect::from_min_size(pos2(r.left() + PAD + (i % cols) as f32 * (w + gap), r.top() + 34.0 + (i / cols) as f32 * (BOX + 6.0)), vec2(w, BOX));
            let resp = ui.interact(at, ui.id().with(("prop_box", key.as_str())), if ro { Sense::hover() } else { Sense::click() });
            self.props.row_rects.insert(key.clone(), at);
            if let Some(typed) = self.touch_text(ui, key, at, val, val, ro, resp.clicked(), Some(label)) {
                out = Some((i, typed));
            }
        }
        out
    }

    /// Opens the list sheet for `key`.
    fn touch_choose(&mut self, key: &str, title: &str, items: Vec<String>, cur: Option<usize>) {
        haptic(HapticKind::Tick);
        self.props.editing = None;
        self.props.touch_pick = Some(Pick { key: key.into(), title: title.into(), items, cur, open: true, filter: String::new() });
    }

    /// The choice made for `key`, once.
    fn touch_chosen(&mut self, key: &str) -> Option<usize> {
        if self.props.touch_picked.as_ref().is_some_and(|(k, _)| k == key) {
            return self.props.touch_picked.take().map(|(_, i)| i);
        }
        None
    }

    fn touch_pick_sheet(&mut self, ctx: &egui::Context) {
        let Some(mut pick) = self.props.touch_pick.take() else { return };
        self.props.enum_popup_open = pick.open;
        let tall = if pick.items.len() > 7 { 0.72 } else { 0.2 + 0.075 * pick.items.len() as f32 };
        let mut chosen = None;
        let title = pick.title.clone();
        let mut open = pick.open;
        let drawn = kit::sheet(ctx, kit::Sheet { id: "prop_pick", title: &title, tall }, &mut open, |ui, open| {
            if pick.items.len() > 12 {
                kit::search(ui, "prop_pick_find", "Search", &mut pick.filter);
                ui.add_space(8.0);
            }
            let f = pick.filter.trim().to_lowercase();
            let shown: Vec<usize> = (0..pick.items.len()).filter(|&i| f.is_empty() || pick.items[i].to_lowercase().contains(&f)).collect();
            egui::ScrollArea::vertical().auto_shrink([false, false]).id_salt(("prop_pick", &pick.key)).show(ui, |ui| {
                kit::card(ui, |ui| {
                    for (n, &i) in shown.iter().enumerate() {
                        let on = pick.cur == Some(i);
                        let resp = kit::row(ui, None, &pick.items[i], "", kit::Trail::Check(on), n + 1 == shown.len());
                        if on && f.is_empty() && ui.data(|d| d.get_temp::<String>(Id::new("prop_pick_shown"))).as_deref() != Some(pick.key.as_str()) {
                            resp.scroll_to_me(Some(egui::Align::Center));
                            ui.data_mut(|d| d.insert_temp(Id::new("prop_pick_shown"), pick.key.clone()));
                        }
                        if resp.clicked() {
                            chosen = Some(i);
                            *open = false;
                        }
                    }
                });
                ui.add_space(24.0);
            });
        });
        pick.open = open;
        if let Some(i) = chosen {
            pick.cur = Some(i);
            self.props.touch_picked = Some((pick.key.clone(), i));
            ctx.request_repaint();
        }
        if drawn.is_some() || open {
            self.props.touch_pick = Some(pick);
        } else {
            ctx.data_mut(|d| d.remove::<String>(Id::new("prop_pick_shown")));
        }
    }

    /// A name with a value that opens a list.
    #[allow(clippy::too_many_arguments)]
    fn touch_choice(&mut self, ui: &mut Ui, r: Rect, resp: &Response, key: &str, name: &str, value: &str, changed: bool, ro: bool, items: impl FnOnce() -> (Vec<String>, Option<usize>)) {
        if !ro {
            Self::lit(ui, r, resp);
        }
        let half = r.width() * 0.5;
        Self::row_name(ui, r, name, changed, ro, half - PAD);
        let p = ui.painter();
        let end = r.right() - PAD;
        if !ro {
            ti::paint(p, Rect::from_center_size(pos2(end - 7.0, r.center().y), Vec2::splat(16.0)), "selector", t::text_dim());
        }
        kit::text_in(p, pos2(end - if ro { 0.0 } else { 20.0 }, r.center().y), Align2::RIGHT_CENTER, value, t::TYPE_BODY, W::Regular, t::text_dim(), half - 26.0);
        if resp.clicked() && !ro {
            let (items, cur) = items();
            self.touch_choose(key, name, items, cur);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn touch_prop(&mut self, ui: &mut Ui, c: &mut RowCtx, sel: &[Ref], first: Ref, class: &str, name: &str, ro_api: bool, edits: &mut Vec<Edit>) {
        self.props.drawn.push(name.to_string());
        let root = self.game.doc.dom.root_ref();
        let parent_is_root = self.game.doc.dom.get_by_ref(first).is_some_and(|i| i.parent() == root);
        let ro = ro_api || matches!(name, "ClassName" | "UniqueId" | "IsInSandbox") || (name == "Parent" && parent_is_root);
        let Some(value) = self.prop_value(first, class, name) else {
            let (r, _) = self.touch_row(ui, c, name, ROW, 0.0);
            Self::row_name(ui, r, name, false, true, r.width() - PAD * 2.0);
            return;
        };
        // Rows out of sight keep their place and cost nothing more.
        let top = ui.cursor().min.y;
        let clip = ui.clip_rect();
        let away = top > clip.bottom() + 240.0 || top + 240.0 < clip.top();
        let mixed = !away && self.is_prop_mixed(sel, Some(&value), name);
        let changed = !away && (mixed || is_non_default(class, name, &value, ro));
        let doc_text = |s: &Self| if mixed { "Mixed".to_string() } else { value_text(&s.game.doc, &value) };
        match &value {
            Variant::Bool(b) => {
                let (r, resp) = self.touch_row(ui, c, name, ROW, 0.0);
                let phys = name == "CustomPhysicalProperties" || name == "CurrentPhysicalProperties";
                Self::row_name(ui, r, name, changed, ro, r.width() - kit::SWITCH.x - PAD * 3.0 - if mixed { 60.0 } else { 0.0 });
                let sw = Rect::from_min_size(pos2(r.right() - PAD - kit::SWITCH.x, r.center().y - kit::SWITCH.y * 0.5), kit::SWITCH);
                if mixed {
                    kit::text(ui.painter(), pos2(sw.left() - 10.0, r.center().y), Align2::RIGHT_CENTER, "Mixed", t::TYPE_LABEL, W::Regular, t::text_dim());
                }
                if !(ro && phys) {
                    let k = kit::press(ui, &resp);
                    if ro {
                        kit::text(ui.painter(), pos2(r.right() - PAD, r.center().y), Align2::RIGHT_CENTER, if *b { "On" } else { "Off" }, t::TYPE_BODY, W::Regular, t::text_dim());
                    } else {
                        kit::paint_switch(ui, sw, resp.id, *b && !mixed, k);
                    }
                }
                let nm = name.to_string();
                resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, !ro, *b, &nm));
                if resp.clicked() && !ro {
                    haptic(HapticKind::Tick);
                    edits.push(Edit::Prop(name.to_string(), Variant::Bool(if mixed { true } else { !*b })));
                }
                if (name == "CustomPhysicalProperties" && *b) || name == "CurrentPhysicalProperties" {
                    self.touch_physics(ui, c, sel, name, ro || name == "CurrentPhysicalProperties", edits);
                }
            }
            Variant::Color3(_) | Variant::Color3uint8(_) | Variant::BrickColor(_) => {
                let (r, resp) = self.touch_row(ui, c, name, ROW, 0.0);
                let (rgb, label) = match &value {
                    Variant::Color3(c) => ([(c.r * 255.0).round() as u8, (c.g * 255.0).round() as u8, (c.b * 255.0).round() as u8], None),
                    Variant::Color3uint8(c) => ([c.r, c.g, c.b], None),
                    Variant::BrickColor(b) => (rustudio_render::scene::brick_rgb(*b), Some(b.to_string())),
                    _ => return,
                };
                if !ro {
                    Self::lit(ui, r, &resp);
                }
                Self::row_name(ui, r, name, changed, ro, r.width() * 0.45);
                let sw = Rect::from_center_size(pos2(r.right() - PAD - 17.0, r.center().y), vec2(34.0, 28.0));
                kit::swatch(ui.painter(), sw, Color32::from_rgb(rgb[0], rgb[1], rgb[2]));
                let brick = matches!(value, Variant::BrickColor(_));
                let words = if mixed { "Mixed".to_string() } else { label.or_else(|| brick_name(rgb).filter(|_| name == "Color")).unwrap_or_else(|| format!("{}, {}, {}", rgb[0], rgb[1], rgb[2])) };
                kit::text_in(ui.painter(), pos2(sw.left() - 10.0, r.center().y), Align2::RIGHT_CENTER, &words, t::TYPE_BODY, W::Regular, t::text_dim(), r.width() * 0.5 - 60.0);
                self.ui_rects.insert(if brick { "props.brickcolor" } else { "props.color" }, r);
                if resp.clicked() && !ro {
                    haptic(HapticKind::Tick);
                    if brick {
                        self.props.brick_popup = Some(crate::color_editors::BrickPopup { prop: name.to_string(), origin: r.left_bottom(), opened_frame: self.game.frame_no, hovered: None });
                    } else {
                        self.open_color_dialog(name, rgb);
                    }
                }
            }
            Variant::ColorSequence(seq) => {
                let (r, resp) = self.touch_row(ui, c, name, ROW, 0.0);
                if !ro {
                    Self::lit(ui, r, &resp);
                }
                Self::row_name(ui, r, name, changed, ro, r.width() * 0.45);
                let sw = Rect::from_min_max(pos2(r.right() - PAD - (r.width() * 0.4).min(170.0), r.center().y - 14.0), pos2(r.right() - PAD, r.center().y + 14.0));
                kit::gradient(ui.painter(), sw, &seq.keypoints.iter().map(|k| (k.time, Color32::from_rgb((k.color.r * 255.0) as u8, (k.color.g * 255.0) as u8, (k.color.b * 255.0) as u8))).collect::<Vec<_>>());
                if resp.clicked() && !ro {
                    haptic(HapticKind::Tick);
                    self.open_color_sequence_editor(sel, name);
                }
            }
            Variant::NumberSequence(_) => {
                let (r, resp) = self.touch_row(ui, c, name, ROW, 0.0);
                let btn = Rect::from_center_size(pos2(r.right() - PAD - 18.0, r.center().y), vec2(40.0, 36.0));
                let bresp = ui.interact(btn, ui.id().with(("prop_curve", name)), if ro { Sense::hover() } else { Sense::click() });
                Self::row_name(ui, r, name, changed, ro, r.width() * 0.5);
                if !ro {
                    let k = kit::press(ui, &bresp);
                    ui.painter().rect_filled(btn, t::radius(11), kit::pressed_fill(t::elevated(), k));
                    ti::paint(ui.painter(), Rect::from_center_size(btn.center(), Vec2::splat(19.0)), "chart-line", t::accent_ink());
                }
                let shown = match doc_text(self) {
                    s if s.starts_with('<') => "Curve".to_string(),
                    s => s,
                };
                let at = Rect::from_min_max(pos2(r.center().x, r.top()), pos2(btn.left() - 8.0, r.bottom()));
                let start = if mixed { String::new() } else { value_text(&self.game.doc, &value) };
                // One number can be typed here. A curve has its own sheet.
                let curve = shown == "Curve";
                if bresp.clicked() || (curve && resp.clicked() && !ro) {
                    haptic(HapticKind::Tick);
                    self.open_number_sequence_editor(sel, name);
                }
                if let Some(typed) = self.touch_text(ui, name, at, &shown, &start, ro, resp.clicked() && !ro && !curve, None) {
                    if let Some(Variant::NumberSequence(mut ns)) = parse_like(&value, &typed) {
                        let bounds = crate::number_sequence_editor::NumberSequenceBounds::for_property(class, name);
                        for kp in &mut ns.keypoints {
                            kp.value = bounds.clamp_value(kp.value);
                            kp.envelope = bounds.clamp_envelope(kp.value, kp.envelope);
                        }
                        edits.push(Edit::Prop(name.to_string(), Variant::NumberSequence(ns)));
                    }
                }
            }
            Variant::Enum(_) | Variant::EnumItem(_) => {
                let (r, resp) = self.touch_row(ui, c, name, ROW, 0.0);
                if away && !self.props.touch_picked.as_ref().is_some_and(|(k, _)| k == name) {
                    return;
                }
                let (ty, cur) = match &value {
                    Variant::Enum(e) => (enum_type_of(class, name), e.to_u32()),
                    Variant::EnumItem(e) => (Some(e.ty.clone()), e.value),
                    _ => return,
                };
                let items: Vec<(String, u32)> = ty
                    .as_deref()
                    .and_then(|t| doc::db().enums.get(t))
                    .map(|e| {
                        let mut v: Vec<(String, u32)> = e.items.iter().map(|(k, v)| (k.to_string(), *v)).collect();
                        v.sort_by_key(|(_, n)| *n);
                        v
                    })
                    .unwrap_or_default();
                let at = items.iter().position(|(_, n)| *n == cur).filter(|_| !mixed);
                let shown = if mixed { "Mixed".to_string() } else { at.map(|i| items[i].0.clone()).unwrap_or_else(|| cur.to_string()) };
                self.touch_choice(ui, r, &resp, name, name, &shown, changed, ro, || (items.iter().map(|(k, _)| k.clone()).collect(), at));
                if let Some(&(_, n)) = self.touch_chosen(name).and_then(|i| items.get(i)) {
                    if mixed || n != cur {
                        edits.push(Edit::Prop(name.to_string(), Variant::Enum(Enum::from_u32(n))));
                    }
                }
            }
            Variant::Vector3(v3) => {
                let v = [v3.x, v3.y, v3.z];
                let mixed_at = |s: &Self, i: usize| mixed && s.any_sel_other(sel, name, |o| !matches!(o, Some(Variant::Vector3(o)) if ([o.x, o.y, o.z][i] - v[i]).abs() <= 1e-5));
                let keys: Vec<_> = ["X", "Y", "Z"].iter().enumerate().map(|(i, a)| (format!("{name}.{a}"), *a, if mixed_at(self, i) { String::new() } else { fmt_num(v[i] as f64) })).collect();
                if let Some((i, typed)) = self.touch_boxes(ui, c, name, name, changed, &keys, ro, 3) {
                    if let Some(n) = whole(&typed).and_then(parse_v3) {
                        edits.push(Edit::Prop(name.to_string(), Variant::Vector3(rustudio_core::math::rv3(n))));
                    } else if let Some(x) = finite(&typed) {
                        edits.push(Edit::SubProp(name.to_string(), SubEdit::Vec3(i, x)));
                    }
                }
            }
            Variant::Vector2(v2) => {
                let v = [v2.x, v2.y];
                let mixed_at = |s: &Self, i: usize| mixed && s.any_sel_other(sel, name, |o| !matches!(o, Some(Variant::Vector2(o)) if ([o.x, o.y][i] - v[i]).abs() <= 1e-5));
                let keys: Vec<_> = ["X", "Y"].iter().enumerate().map(|(i, a)| (format!("{name}.{a}"), *a, if mixed_at(self, i) { String::new() } else { fmt_num(v[i] as f64) })).collect();
                if let Some((i, typed)) = self.touch_boxes(ui, c, name, name, changed, &keys, ro, 2) {
                    if let Some(nv) = whole(&typed).and_then(|w| parse_like(&value, w)) {
                        edits.push(Edit::Prop(name.to_string(), nv));
                    } else if let Some(x) = finite(&typed) {
                        edits.push(Edit::SubProp(name.to_string(), SubEdit::Vec2(i, x)));
                    }
                }
            }
            Variant::UDim2(u) => {
                let u = *u;
                let (mx, my) = if mixed { (self.udim_mixed(sel, name, u.x, Some(false)), self.udim_mixed(sel, name, u.y, Some(true))) } else { Default::default() };
                let f = |m: bool, s: String| if m { String::new() } else { s };
                let keys = [
                    (format!("{name}.X.Scale"), "X scale", f(mx.0, fmt_num(u.x.scale as f64))),
                    (format!("{name}.X.Offset"), "X offset", f(mx.1, u.x.offset.to_string())),
                    (format!("{name}.Y.Scale"), "Y scale", f(my.0, fmt_num(u.y.scale as f64))),
                    (format!("{name}.Y.Offset"), "Y offset", f(my.1, u.y.offset.to_string())),
                ];
                if let Some((i, typed)) = self.touch_boxes(ui, c, name, name, changed, &keys, ro, 2) {
                    if let Some(nv) = whole(&typed).and_then(|w| parse_like(&value, w)) {
                        edits.push(Edit::Prop(name.to_string(), nv));
                    } else if let Some(x) = finite(&typed) {
                        let o = x.round() as i32;
                        let e = [SubEdit::UDim2XScale(x), SubEdit::UDim2XOffset(o), SubEdit::UDim2YScale(x), SubEdit::UDim2YOffset(o)].into_iter().nth(i);
                        if let Some(e) = e {
                            edits.push(Edit::SubProp(name.to_string(), e));
                        }
                    }
                }
            }
            Variant::UDim(u) => {
                let u: UDim = *u;
                let m = if mixed { self.udim_mixed(sel, name, u, None) } else { Default::default() };
                let keys = [
                    (format!("{name}.Scale"), "Scale", if m.0 { String::new() } else { fmt_num(u.scale as f64) }),
                    (format!("{name}.Offset"), "Offset", if m.1 { String::new() } else { u.offset.to_string() }),
                ];
                if let Some((i, typed)) = self.touch_boxes(ui, c, name, name, changed, &keys, ro, 2) {
                    if let Some(nv) = whole(&typed).and_then(|w| parse_like(&value, w)) {
                        edits.push(Edit::Prop(name.to_string(), nv));
                    } else if let Some(x) = finite(&typed) {
                        edits.push(Edit::SubProp(name.to_string(), if i == 0 { SubEdit::UDimScale(x) } else { SubEdit::UDimOffset(x.round() as i32) }));
                    }
                }
            }
            Variant::Rect(rc) => {
                let v = [rc.min.x, rc.min.y, rc.max.x, rc.max.y];
                let mixed_at = |s: &Self, i: usize| mixed && s.any_sel_other(sel, name, |o| !matches!(o, Some(Variant::Rect(o)) if ([o.min.x, o.min.y, o.max.x, o.max.y][i] - v[i]).abs() <= 1e-5));
                let keys: Vec<_> = ["X0", "Y0", "X1", "Y1"].iter().enumerate().map(|(i, a)| (format!("{name}.{a}"), *a, if mixed_at(self, i) { String::new() } else { fmt_num(v[i] as f64) })).collect();
                if let Some((i, typed)) = self.touch_boxes(ui, c, name, name, changed, &keys, ro, 2) {
                    if let Some(nv) = whole(&typed).and_then(|w| parse_like(&value, w)) {
                        edits.push(Edit::Prop(name.to_string(), nv));
                    } else if let Some(x) = finite(&typed) {
                        edits.push(Edit::SubProp(name.to_string(), SubEdit::RectComp(i, x)));
                    }
                }
                if name == "SliceCenter" && !ro {
                    let (r, resp) = self.touch_row(ui, c, "SliceCenter.editor", ROW, 0.0);
                    Self::action_row(ui, r, &resp, "frame", "Open the slice editor");
                    if resp.clicked() && self.action_state("nine_slice_editor").1 != Some(true) {
                        self.trigger_capability("nine_slice_editor");
                    }
                }
            }
            Variant::NumberRange(nr) => {
                let v = [nr.min, nr.max];
                let mixed_at = |s: &Self, i: usize| mixed && s.any_sel_other(sel, name, |o| !matches!(o, Some(Variant::NumberRange(o)) if ([o.min, o.max][i] - v[i]).abs() <= 1e-5));
                let keys: Vec<_> = ["Min", "Max"].iter().enumerate().map(|(i, a)| (format!("{name}.{a}"), *a, if mixed_at(self, i) { String::new() } else { fmt_num(v[i] as f64) })).collect();
                if let Some((i, typed)) = self.touch_boxes(ui, c, name, name, changed, &keys, ro, 2) {
                    if let Some(nv) = whole(&typed).and_then(|w| parse_like(&value, w)) {
                        edits.push(Edit::Prop(name.to_string(), nv));
                    } else if let Some(x) = finite(&typed) {
                        edits.push(Edit::SubProp(name.to_string(), if i == 0 { SubEdit::RangeMin(x) } else { SubEdit::RangeMax(x) }));
                    }
                }
            }
            Variant::CFrame(cf) => {
                let xf = Xform::from_cframe(cf);
                let others: Vec<Xform> = if mixed { sel.iter().skip(1).filter_map(|&r| cf_of(self.prop_value(r, &self.game.doc.class_of(r)?, name))).collect() } else { Vec::new() };
                for (is_pos, part, comp) in [(true, "Position", xf.pos), (false, "Orientation", xf.orientation_deg())] {
                    let keys = axis_keys(&format!("{name}.{part}"), comp, &others, is_pos);
                    let title = if name == "CFrame" { part.to_string() } else { format!("{name} {}", part.to_lowercase()) };
                    if let Some((i, typed)) = self.touch_boxes(ui, c, &format!("{name}.{part}"), &title, false, &keys, ro, 3) {
                        let e = if let Some(n) = whole(&typed).and_then(parse_v3) {
                            Some(if is_pos { SubEdit::CFramePos(n) } else { SubEdit::CFrameOri(n) })
                        } else {
                            finite(&typed).map(|x| if is_pos { SubEdit::CFramePosAxis(i, x) } else { SubEdit::CFrameOriAxis(i, x) })
                        };
                        edits.extend(e.map(|e| Edit::SubProp(name.to_string(), e)));
                    }
                }
            }
            Variant::Font(f) => {
                let f = f.clone();
                let differ = |s: &Self, g: &dyn Fn(&rbx_dom_weak::types::Font) -> bool| mixed && s.any_sel_other(sel, name, |o| !matches!(o, Some(Variant::Font(o)) if g(o)));
                let fam_mixed = differ(self, &|o| o.family == f.family);
                let cur = font_display_name(&f.family);
                let (r, resp) = self.touch_row(ui, c, name, ROW, 0.0);
                let families = studio_font_families();
                let at = families.iter().position(|x| *x == cur).filter(|_| !fam_mixed);
                self.touch_choice(ui, r, &resp, name, name, if fam_mixed { "Mixed" } else { &cur }, changed, ro, || (families.clone(), at));
                if let Some(fam) = self.touch_chosen(name).and_then(|i| families.get(i)) {
                    let uri = format!("rbxasset://fonts/families/{fam}.json");
                    if fam_mixed || uri != f.family {
                        edits.push(Edit::SubProp(name.to_string(), SubEdit::FontFamily(uri)));
                    }
                }
                const WEIGHTS: [(&str, FontWeight); 9] = [
                    ("Thin", FontWeight::Thin), ("ExtraLight", FontWeight::ExtraLight), ("Light", FontWeight::Light),
                    ("Regular", FontWeight::Regular), ("Medium", FontWeight::Medium), ("SemiBold", FontWeight::SemiBold),
                    ("Bold", FontWeight::Bold), ("ExtraBold", FontWeight::ExtraBold), ("Heavy", FontWeight::Heavy),
                ];
                let w_mixed = differ(self, &|o| o.weight == f.weight);
                let at = WEIGHTS.iter().position(|(_, w)| *w == f.weight);
                let key = format!("{name}.Weight");
                let (r, resp) = self.touch_row(ui, c, &key, ROW, 0.0);
                self.touch_choice(ui, r, &resp, &key, "Weight", if w_mixed { "Mixed" } else { at.map_or("Regular", |i| WEIGHTS[i].0) }, false, ro, || (WEIGHTS.iter().map(|w| w.0.to_string()).collect(), at.filter(|_| !w_mixed)));
                if let Some((_, w)) = self.touch_chosen(&key).and_then(|i| WEIGHTS.get(i)) {
                    edits.push(Edit::SubProp(name.to_string(), SubEdit::FontWeight(*w)));
                }
                let s_mixed = differ(self, &|o| o.style == f.style);
                let key = format!("{name}.Style");
                let (r, resp) = self.touch_row(ui, c, &key, ROW, 0.0);
                let italic = f.style == FontStyle::Italic;
                Self::row_name(ui, r, "Italic", false, ro, r.width() * 0.5);
                let sw = Rect::from_min_size(pos2(r.right() - PAD - kit::SWITCH.x, r.center().y - kit::SWITCH.y * 0.5), kit::SWITCH);
                kit::paint_switch(ui, sw, resp.id, italic && !s_mixed, kit::press(ui, &resp));
                if resp.clicked() && !ro {
                    haptic(HapticKind::Tick);
                    edits.push(Edit::SubProp(name.to_string(), SubEdit::FontStyle(if italic && !s_mixed { FontStyle::Normal } else { FontStyle::Italic })));
                }
            }
            Variant::Tags(_) | Variant::Attributes(_) => {}
            Variant::Ref(cur) => {
                let (r, resp) = self.touch_row(ui, c, name, ROW, 0.0);
                self.touch_ref(ui, r, &resp, sel, class, name, *cur, &value, mixed, changed, ro, edits);
            }
            Variant::String(cur)
                if !ro
                    && ((name == "MaterialVariant" && doc::is_a(class, "BasePart"))
                        || (class == "MaterialService" && name.ends_with("Name") && doc::enum_item_value("Material", name.strip_suffix("Name").unwrap_or("")).is_some())) =>
            {
                let (r, resp) = self.touch_row(ui, c, name, ROW, 0.0);
                self.touch_material_variant(ui, r, &resp, first, class, name, cur, mixed, changed, edits);
            }
            other if !ro && number_of(other).is_some() && crate::prop_slider::spec_for(class, name).is_some() => {
                self.touch_slider(ui, c, class, name, other, mixed, changed, edits);
            }
            other => {
                let (r, resp) = self.touch_row(ui, c, name, ROW, 0.0);
                let editable = !ro
                    && matches!(
                        other,
                        Variant::String(_) | Variant::Int32(_) | Variant::Int64(_) | Variant::Float32(_) | Variant::Float64(_) | Variant::Vector2int16(_) | Variant::Vector3int16(_) | Variant::ContentId(_) | Variant::Content(_)
                    );
                let shown = doc_text(self);
                let start = match other {
                    _ if mixed => String::new(),
                    Variant::String(s) => s.clone(),
                    _ => shown.clone(),
                };
                let editing = self.props.editing.as_ref().is_some_and(|(k, _)| k == name);
                if editable && !editing {
                    Self::lit(ui, r, &resp);
                }
                let words = matches!(other, Variant::String(_) | Variant::ContentId(_) | Variant::Content(_));
                let split = if words { 0.4 } else { 0.55 };
                Self::row_name(ui, r, name, changed, ro, r.width() * split - PAD);
                let at = Rect::from_min_max(pos2(r.left() + r.width() * split + 4.0, r.top()), pos2(r.right() - PAD, r.bottom()));
                let shown = if shown.is_empty() && editable { "None".to_string() } else { shown.replace('\n', " ") };
                if let Some(typed) = self.touch_text(ui, name, at, &shown, &start, ro, resp.clicked() && editable, None) {
                    if let Some(nv) = parse_like(other, &typed) {
                        edits.push(Edit::Prop(name.to_string(), nv));
                    }
                }
            }
        }
        if name == "AudioContent" && matches!(class, "Sound" | "AudioPlayer") && sel.len() == 1 {
            self.touch_audio(ui, c, first);
        }
    }

    fn action_row(ui: &mut Ui, r: Rect, resp: &Response, icon: &str, words: &str) {
        Self::lit(ui, r, resp);
        ti::paint(ui.painter(), Rect::from_center_size(pos2(r.left() + PAD + 9.0, r.center().y), Vec2::splat(19.0)), icon, t::accent_ink());
        kit::text_in(ui.painter(), pos2(r.left() + PAD + 28.0, r.center().y), Align2::LEFT_CENTER, words, t::TYPE_BODY, W::Medium, t::accent_ink(), r.width() - 60.0);
    }

    /// A ranged number: its value to type, and a slider the width of the row.
    #[allow(clippy::too_many_arguments)]
    fn touch_slider(&mut self, ui: &mut Ui, c: &mut RowCtx, class: &str, name: &str, value: &Variant, mixed: bool, changed: bool, edits: &mut Vec<Edit>) {
        use crate::prop_slider as ps;
        let Some(spec) = ps::spec_for(class, name) else { return };
        let (r, _) = self.touch_row(ui, c, name, 88.0, 0.0);
        let editing = self.props.editing.as_ref().is_some_and(|(k, _)| k == name);
        if !ui.is_rect_visible(r) && !editing && self.props.slider_drag.is_none() {
            return;
        }
        let cur = number_of(value).unwrap_or(0.0);
        let head = Rect::from_min_size(r.min, vec2(r.width(), 48.0));
        Self::row_name(ui, head, name, changed, false, r.width() * 0.6);
        let at = Rect::from_min_max(pos2(r.right() - PAD - 84.0, head.top() + 5.0), pos2(r.right() - PAD, head.bottom() - 5.0));
        let tap = ui.interact(at, ui.id().with(("prop_num", name)), Sense::click());
        let shown = if mixed { "Mixed".to_string() } else { fmt_num(cur) };
        let start = if mixed { String::new() } else { fmt_num(cur) };
        if let Some(typed) = self.touch_text(ui, name, at, &shown, &start, false, tap.clicked(), Some("")) {
            if let Some(nv) = parse_like(value, &typed) {
                edits.push(Edit::Prop(name.to_string(), nv));
            }
        }
        let bar = Rect::from_min_max(pos2(r.left() + PAD - 2.0, head.bottom() - 6.0), pos2(r.right() - PAD + 2.0, r.bottom() - 4.0));
        self.ui_rects.insert("props.slider", bar);
        let sresp = ui.interact(bar, ui.id().with(("slider", name)), Sense::click_and_drag());
        kit::claim_drag(ui.ctx(), bar);
        kit::paint_slider(ui, bar, &sresp, spec.fraction(cur));
        let place = |x: f32| ((x - bar.left() - 14.0) / (bar.width() - 28.0).max(1.0)).clamp(0.0, 1.0) as f64;
        self.slider_drag_edits(name, value, spec, &sresp, place, edits);
    }

    fn touch_physics(&mut self, ui: &mut Ui, c: &mut RowCtx, sel: &[Ref], name: &str, ro: bool, edits: &mut Vec<Edit>) {
        const FIELDS: [(&str, f32, f32); 6] = [("Density", 0.01, 100.0), ("Friction", 0.0, 2.0), ("Elasticity", 0.0, 1.0), ("FrictionWeight", 0.0, 100.0), ("ElasticityWeight", 0.0, 100.0), ("AcousticAbsorption", 0.0, 1.0)];
        let vals: Vec<[f32; 6]> = sel.iter().copied().filter(|r| self.game.doc.class_of(*r).is_some_and(|c| doc::is_a(&c, "BasePart"))).map(|r| part_phys_array(&self.game.doc, r)).collect();
        for (i, (label, lo, hi)) in FIELDS.iter().enumerate() {
            let key = format!("{name}.{label}");
            let (r, resp) = self.touch_row(ui, c, &key, ROW, 16.0);
            Self::row_name(ui, r.translate(vec2(16.0, 0.0)), label, false, ro, r.width() * 0.6);
            let v = vals.first().map_or(0.0, |a| a[i]);
            let mixed = vals.iter().skip(1).any(|a| (a[i] - v).abs() > 1e-4);
            let at = Rect::from_min_max(pos2(r.right() - PAD - 100.0, r.top()), pos2(r.right() - PAD, r.bottom()));
            let num = fmt_num(v as f64);
            if let Some(typed) = self.touch_text(ui, &key, at, if mixed { "Mixed" } else { &num }, if mixed { "" } else { &num }, ro, resp.clicked() && !ro, None) {
                if let Some(x) = finite(&typed) {
                    edits.push(Edit::CustomPhysField(i, x.clamp(*lo, *hi)));
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn touch_ref(&mut self, ui: &mut Ui, r: Rect, resp: &Response, sel: &[Ref], class: &str, name: &str, cur: Ref, value: &Variant, mixed: bool, changed: bool, ro: bool, edits: &mut Vec<Edit>) {
        let picking = self.props.ref_pick.as_ref().is_some_and(|p| p.prop == name);
        let expected = expected_ref_class(class, name);
        let mut drop = None;
        if !ro {
            if let Some(payload) = resp.dnd_hover_payload::<crate::explorer::DragRefs>() {
                let ok = payload.0.len() == 1 && self.ref_value_accepts(name, sel, &expected, payload.0[0]);
                drop = Some(ok);
            }
            if let Some(d) = resp.dnd_release_payload::<crate::explorer::DragRefs>() {
                if d.0.len() == 1 && self.ref_value_accepts(name, sel, &expected, d.0[0]) {
                    self.props.ref_pick = None;
                    edits.push(Edit::Prop(name.to_string(), Variant::Ref(d.0[0])));
                } else {
                    self.warn(format!("{name} needs one {expected}"));
                }
            }
        }
        if picking || drop.is_some() {
            let ink = if drop == Some(false) { t::danger() } else { t::accent_ink() };
            ui.painter().rect_filled(r.shrink2(vec2(4.0, 3.0)), t::radius(10), ink.gamma_multiply(0.14));
        } else if !ro {
            Self::lit(ui, r, resp);
        }
        Self::row_name(ui, r, name, changed, ro, r.width() * 0.45);
        let clearable = !ro && name != "Parent" && (mixed || cur.is_some());
        let mut end = r.right() - PAD;
        let mut cleared = false;
        if clearable {
            let x = Rect::from_center_size(pos2(end - 8.0, r.center().y), Vec2::splat(40.0));
            let xr = ui.interact(x, ui.id().with(("ref_clear", name)), Sense::click());
            let k = kit::press(ui, &xr);
            ui.painter().circle_filled(x.center(), 11.0, kit::pressed_fill(t::elevated(), k));
            ti::paint(ui.painter(), Rect::from_center_size(x.center(), Vec2::splat(13.0)), "x", t::text_dim());
            cleared = xr.clicked();
            end = x.center().x - 18.0;
        }
        let words = if picking {
            format!("Tap a {expected}")
        } else if mixed {
            "Mixed".into()
        } else if cur.is_none() {
            "None".into()
        } else {
            value_text(&self.game.doc, value)
        };
        kit::text_in(ui.painter(), pos2(end, r.center().y), Align2::RIGHT_CENTER, &words, t::TYPE_BODY, W::Regular, if picking { t::accent_ink() } else { t::text_dim() }, end - r.center().x);
        if cleared {
            haptic(HapticKind::Tick);
            self.props.ref_pick = None;
            edits.push(Edit::Prop(name.to_string(), Variant::Ref(Ref::none())));
        } else if resp.clicked() && !ro {
            haptic(HapticKind::Tick);
            self.props.ref_pick = (!picking).then(|| RefPick { prop: name.to_string(), targets: sel.to_vec(), expected_class: expected });
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn touch_material_variant(&mut self, ui: &mut Ui, r: Rect, resp: &Response, first: Ref, class: &str, name: &str, cur: &str, mixed: bool, changed: bool, edits: &mut Vec<Edit>) {
        let part = name == "MaterialVariant" && doc::is_a(class, "BasePart");
        let base: u32 = if part {
            match self.game.doc.prop(first, "Material") {
                Some(Variant::Enum(e)) => e.to_u32(),
                Some(Variant::EnumItem(e)) => e.value,
                _ => 256,
            }
        } else {
            doc::enum_item_value("Material", name.strip_suffix("Name").unwrap_or("")).unwrap_or(256)
        };
        // The part's own material first, then the others (which switch it).
        let mut all: Vec<(String, u32)> = material_variants_in_service(&self.game.doc);
        all.retain(|(_, m)| part || *m == base);
        all.sort_by_key(|(_, m)| *m != base);
        let labels = |all: &[(String, u32)]| -> Vec<String> {
            std::iter::once("None".to_string())
                .chain(all.iter().map(|(n, m)| if *m == base { n.clone() } else { format!("{n} ({})", doc::enum_item_name("Material", *m).unwrap_or_else(|| m.to_string())) }))
                .collect()
        };
        let at = if mixed { None } else if cur.is_empty() { Some(0) } else { all.iter().position(|(n, _)| n == cur).map(|i| i + 1) };
        let shown = if mixed { "Mixed" } else if cur.is_empty() { "None" } else { cur };
        self.touch_choice(ui, r, resp, name, name, shown, changed, false, || (labels(&all), at));
        if let Some(i) = self.touch_chosen(name) {
            let pick = i.checked_sub(1).and_then(|i| all.get(i));
            if let Some((_, m)) = pick.filter(|(_, m)| *m != base) {
                edits.push(Edit::Prop("Material".to_string(), Variant::Enum(Enum::from_u32(*m))));
            }
            edits.push(Edit::Prop(name.to_string(), Variant::String(pick.map(|(n, _)| n.clone()).unwrap_or_default())));
        }
    }

    fn touch_audio(&mut self, ui: &mut Ui, c: &mut RowCtx, r: Ref) {
        let (row, _) = self.touch_row(ui, c, "Preview", ROW + 6.0, 0.0);
        self.props.drawn.push("Preview".to_string());
        let edit = self.game.play.is_none();
        let (playing, at, len) = self.game.edit_audio.preview_state(r);
        let btn = Rect::from_center_size(pos2(row.left() + PAD + 19.0, row.center().y), Vec2::splat(38.0));
        let b = ui.interact(btn, ui.id().with(("audio_preview_btn", r)), if edit { Sense::click() } else { Sense::hover() });
        let on = edit && len > 0.0;
        ui.painter().circle_filled(btn.center(), 19.0, if on { t::accent() } else { t::elevated() });
        ti::paint(ui.painter(), Rect::from_center_size(btn.center(), Vec2::splat(18.0)), if playing { "player-pause-filled" } else { "player-play-filled" }, if on { t::on_accent() } else { t::text_dim() });
        if b.clicked() {
            haptic(HapticKind::Tick);
            self.game.edit_audio_preview_toggle(r);
        }
        let bar = Rect::from_min_max(pos2(btn.right() + 8.0, row.top() + 6.0), pos2(row.right() - PAD - 44.0, row.bottom() - 6.0));
        let s = ui.interact(bar, ui.id().with(("audio_preview_slider", r)), if on { Sense::click_and_drag() } else { Sense::hover() });
        kit::claim_drag(ui.ctx(), bar);
        kit::paint_slider(ui, bar, &s, if len > 0.0 { (at / len).clamp(0.0, 1.0) as f64 } else { 0.0 });
        self.ui_rects.insert("props.audio_preview_btn", btn);
        self.ui_rects.insert("props.audio_preview_slider", bar);
        if on && (s.clicked() || s.dragged()) {
            if let Some(q) = s.interact_pointer_pos() {
                self.game.edit_audio_preview_seek(r, ((q.x - bar.left() - 14.0) / (bar.width() - 28.0)).clamp(0.0, 1.0) as f64 * len);
            }
        }
        kit::text(ui.painter(), pos2(row.right() - PAD, row.center().y), Align2::RIGHT_CENTER, &format!("{:.0}:{:02.0}", (at / 60.0).floor(), (at % 60.0).floor()), t::TYPE_LABEL, W::Medium, t::text_dim());
        if playing {
            ui.ctx().request_repaint();
        }
    }

    /// CFrame, Origin and Pivot rows: a place and a turn.
    #[allow(clippy::too_many_arguments)]
    fn touch_frame(&mut self, ui: &mut Ui, c: &mut RowCtx, sel: &[Ref], first: Ref, label: &str, f: Frame, edits: &mut Vec<Edit>) {
        self.props.drawn.push(label.to_string());
        // The first one is where the thing is; the rest wait behind a tap.
        let main = matches!(f, Frame::PartCFrame | Frame::ModelOrigin | Frame::CameraCFrame | Frame::AttachmentCFrame);
        if !main {
            let key = format!("unfold:{label}");
            let open = self.props.open_rows.contains(&key);
            let (r, resp) = self.touch_row(ui, c, label, ROW, 0.0);
            Self::lit(ui, r, &resp);
            Self::row_name(ui, r, label, false, false, r.width() - 60.0);
            kit::chevron(ui, pos2(r.right() - PAD - 8.0, r.center().y), resp.id, open);
            if resp.clicked() {
                haptic(HapticKind::Tick);
                if !self.props.open_rows.remove(&key) {
                    self.props.open_rows.insert(key);
                }
            }
            if !open {
                return;
            }
        }
        let xf = self.frame_value(first, f).unwrap_or(Xform { pos: Vec3::ZERO, rot: Mat3::IDENTITY });
        let others: Vec<Xform> = sel.iter().skip(1).filter_map(|&r| self.frame_value(r, f)).collect();
        for (is_pos, part, v) in [(true, "Position", xf.pos), (false, "Orientation", xf.orientation_deg())] {
            let key = format!("{label}.{part}");
            let keys = axis_keys(&key, v, &others, is_pos);
            if let Some((i, typed)) = self.touch_boxes(ui, c, &key, part, false, &keys, false, 3) {
                if let Some(n) = whole(&typed).and_then(parse_v3) {
                    edits.push(if is_pos { Edit::Frame(f, Some(n), None) } else { Edit::Frame(f, None, Some(n)) });
                } else if let Some(x) = finite(&typed) {
                    edits.push(Edit::FrameAxis(f, is_pos, i, x));
                }
            }
        }
    }

    fn touch_tags(&mut self, ui: &mut Ui, first: Ref, edits: &mut Vec<Edit>) {
        let tags: Vec<String> = match self.game.doc.prop(first, "Tags") {
            Some(Variant::Tags(t)) => t.iter().map(|s| s.to_string()).collect(),
            _ => Vec::new(),
        };
        let (_, plus) = kit::fold_head(ui, "Tags", true, Some("Add a tag"));
        if plus {
            haptic(HapticKind::Tick);
            self.props.editing = Some(("tag:new".into(), String::new()));
            self.props.edit_initial = Some(String::new());
            self.props.edit_open_frame = self.game.frame_no;
            ui.ctx().memory_mut(|m| m.request_focus(Id::new(("prop_edit", "tag:new"))));
            ensure_ime_output(ui.ctx(), ui.max_rect(), ui.clip_rect());
            crate::android_bridge::show_keyboard_now();
        }
        let typing = self.props.editing.as_ref().is_some_and(|(k, _)| k == "tag:new");
        kit::card(ui, |ui| {
            let mut c = RowCtx { last_line: None };
            if typing {
                let (r, _) = self.touch_row(ui, &mut c, "tag:new", ROW + 4.0, 0.0);
                let at = r.shrink2(vec2(PAD - 4.0, 5.0));
                if let Some(typed) = self.touch_text(ui, "tag:new", at, "", "", false, false, Some("")) {
                    if !typed.trim().is_empty() {
                        edits.push(Edit::AddTag(typed.trim().to_string()));
                    }
                }
            } else if tags.is_empty() {
                let (r, _) = self.touch_row(ui, &mut c, "tags:none", ROW, 0.0);
                Self::row_name(ui, r, "No tags", false, true, r.width());
            }
            for tag in tags {
                let (r, _) = self.touch_row(ui, &mut c, &format!("tag:{tag}"), ROW, 0.0);
                ti::paint(ui.painter(), Rect::from_center_size(pos2(r.left() + PAD + 8.0, r.center().y), Vec2::splat(17.0)), "tag", t::accent_ink());
                Self::row_name(ui, r.translate(vec2(26.0, 0.0)), &tag, false, false, r.width() - 100.0);
                let x = Rect::from_center_size(pos2(r.right() - PAD - 8.0, r.center().y), Vec2::splat(44.0));
                let xr = ui.interact(x, ui.id().with(("tag_remove", tag.as_str())), Sense::click());
                ui.painter().circle_filled(x.center(), 11.0, kit::pressed_fill(t::elevated(), kit::press(ui, &xr)));
                ti::paint(ui.painter(), Rect::from_center_size(x.center(), Vec2::splat(13.0)), "x", t::text_dim());
                if xr.clicked() {
                    haptic(HapticKind::Tick);
                    edits.push(Edit::RemoveTag(tag));
                }
            }
            if let Some(l) = c.last_line {
                ui.painter().set(l, egui::Shape::Noop);
            }
        });
    }

    fn touch_attributes(&mut self, ui: &mut Ui, first: Ref) {
        let mut attrs: Vec<(String, String)> = match self.game.doc.prop(first, "Attributes") {
            Some(Variant::Attributes(a)) => a.iter().filter(|(k, _)| !k.starts_with("RBX_")).map(|(k, v)| (k.clone(), value_text(&self.game.doc, v))).collect(),
            _ => Vec::new(),
        };
        attrs.sort();
        kit::fold_head(ui, "Attributes", true, None);
        kit::card(ui, |ui| {
            let mut c = RowCtx { last_line: None };
            if attrs.is_empty() {
                let (r, _) = self.touch_row(ui, &mut c, "attrs:none", ROW, 0.0);
                Self::row_name(ui, r, "No attributes", false, true, r.width());
            }
            for (k, v) in attrs {
                let (r, _) = self.touch_row(ui, &mut c, &format!("attr:{k}"), ROW, 0.0);
                Self::row_name(ui, r, &k, false, false, r.width() * 0.5);
                kit::text_in(ui.painter(), pos2(r.right() - PAD, r.center().y), Align2::RIGHT_CENTER, &v, t::TYPE_BODY, W::Regular, t::text_dim(), r.width() * 0.5 - PAD * 2.0);
            }
            if let Some(l) = c.last_line {
                ui.painter().set(l, egui::Shape::Noop);
            }
        });
    }
}

/// "1, 2, 3" typed into one box sets them all.
fn whole(s: &str) -> Option<&str> {
    s.contains(',').then_some(s)
}

fn finite(s: &str) -> Option<f32> {
    s.trim().parse::<f32>().ok().filter(|x| x.is_finite())
}

fn axis_keys(base: &str, v: Vec3, others: &[Xform], is_pos: bool) -> Vec<(String, &'static str, String)> {
    ["X", "Y", "Z"]
        .into_iter()
        .enumerate()
        .map(|(i, a)| {
            let mixed = others.iter().any(|o| ((if is_pos { o.pos } else { o.orientation_deg() })[i] - v[i]).abs() > 1e-4);
            (format!("{base}.{a}"), a, if mixed { String::new() } else { fmt_num(v[i] as f64) })
        })
        .collect()
}

