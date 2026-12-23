//! The RushStudio home hero: the first thing on the start page. It holds
//! brand, the main "create" actions, the offline Rush templates and the
//! mode switch. It returns actions instead of running them so the start page
//! keeps its single dispatch point.

use std::path::PathBuf;

use egui::{RichText, Sense, Vec2};

use super::tokens as t;
use super::{EditorMode, RushTemplate};
use crate::app::Editor;

#[derive(Debug, Clone, PartialEq)]
pub enum HomeAction {
    NewFromTemplate(RushTemplate),
    OpenAcademy,
    ShowOnboarding,
    SetMode(EditorMode),
    OpenYouTube,
    About,
}

/// What the hero asks the start page to do.
#[derive(Debug, Clone, PartialEq)]
pub enum HeroOut {
    Rush(HomeAction),
    /// Open a file picker (`None`) or a known file.
    OpenFile(Option<PathBuf>),
    OpenFolder,
    /// Show the start page's Templates tab (Roblox's templates).
    BrowseTemplates,
}

impl Editor {
    /// Draws the hero into `ui` (full width) and returns what was tapped.
    pub fn rush_home_hero(&mut self, ui: &mut egui::Ui, compact: bool) -> Vec<HeroOut> {
        let mut out = Vec::new();
        let w = ui.available_width();

        // Landscape phones are short: put brand and mode on one row and keep
        // the template cards on the first screen.
        let short = ui.ctx().content_rect().height() < 560.0 && w >= 560.0;

        // ── Brand header ──────────────────────────────────────────────────
        let pad = if short { t::SPACE_MD } else { t::SPACE_LG };
        t::card_frame().fill(t::surface()).inner_margin(egui::Margin::same(pad as i8)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            let head_h = if short { 44.0 } else if compact { 48.0 } else { 56.0 };
            ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), head_h), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                crate::icons::logo(ui, if short { 38.0 } else if compact { 42.0 } else { 50.0 });
                ui.add_space(t::SPACE_MD);
                ui.vertical(|ui| {
                    let size = if short || compact { t::TYPE_TITLE } else { t::TYPE_DISPLAY };
                    ui.label(RichText::new(rustudio_core::branding::TAGLINE).size(size).strong().color(t::text()));
                    ui.label(RichText::new(format!("{} by {}", rustudio_core::branding::PRODUCT_NAME, rustudio_core::branding::BRAND)).size(t::TYPE_LABEL).color(t::text_dim()));
                });
                if short {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if let Some(m) = mode_segment(ui, self.rush.mode, 196.0) {
                            out.push(HeroOut::Rush(HomeAction::SetMode(m)));
                        }
                    });
                }
            });
            ui.add_space(if short { t::SPACE_SM } else { t::SPACE_MD });

            // Main actions: one primary, three secondary.
            let gap = t::SPACE_SM;
            let continue_path = self.ui.recent.first().cloned();
            let cols = if w < 420.0 { 2 } else { 4 };
            let bw = ((ui.available_width() - gap * (cols as f32 - 1.0)) / cols as f32).floor();
            let th = if short { t::TOUCH_MIN } else { t::TOUCH_MIN + 8.0 };
            let mut tiles: Vec<(&str, &str, HeroOut, bool)> = vec![
                ("plus", "Create New Game", HeroOut::Rush(HomeAction::NewFromTemplate(RushTemplate::Baseplate)), true),
                ("folder-open", "Open Project", HeroOut::OpenFile(None), false),
                ("file-import", "Import .rbxl", HeroOut::OpenFile(None), false),
            ];
            match continue_path {
                Some(p) => tiles.push(("history", "Continue Last", HeroOut::OpenFile(Some(p)), false)),
                None => tiles.push(("school", "Rush Academy", HeroOut::Rush(HomeAction::OpenAcademy), false)),
            }
            let rows = tiles.len().div_ceil(cols);
            for (ri, row) in tiles.chunks(cols).enumerate() {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = gap;
                    for (icon, label, action, primary) in row {
                        if action_tile(ui, Vec2::new(bw, th), icon, label, *primary).clicked() {
                            crate::android_bridge::haptic(crate::android_bridge::HapticKind::Tick);
                            out.push(action.clone());
                        }
                    }
                });
                if ri + 1 < rows {
                    ui.add_space(gap);
                }
            }

            if !short {
                ui.add_space(t::SPACE_MD);
                let seg_w = if compact { 150.0 } else { 180.0 };
                ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), 44.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    let text_w = (ui.available_width() - seg_w - t::SPACE_MD).max(80.0);
                    ui.allocate_ui_with_layout(Vec2::new(text_w, 44.0), egui::Layout::top_down(egui::Align::Min), |ui| {
                        ui.set_max_width(text_w);
                        ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
                        ui.label(RichText::new("Editing mode").size(t::TYPE_LABEL).strong().color(t::text()));
                        ui.label(RichText::new(self.rush.mode.blurb()).size(t::TYPE_CAPTION).color(t::text_dim()));
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if let Some(m) = mode_segment(ui, self.rush.mode, seg_w) {
                            out.push(HeroOut::Rush(HomeAction::SetMode(m)));
                        }
                    });
                });
            }
        });

        ui.add_space(t::SPACE_LG);
        out.extend(self.rush_template_section(ui));

        // ── Learn strip ───────────────────────────────────────────────────
        ui.add_space(t::SPACE_XS);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = t::SPACE_SM;
            for (icon, label, a) in [
                ("school", "Rush Academy", HomeAction::OpenAcademy),
                ("brand-youtube", "Rushverse on YouTube", HomeAction::OpenYouTube),
                ("info-circle", "About", HomeAction::About),
            ] {
                if chip(ui, icon, label).clicked() {
                    out.push(HeroOut::Rush(a));
                }
            }
        });
        ui.add_space(t::SPACE_LG);
        out
    }

    /// The offline RushStudio templates as a card grid.
    pub fn rush_template_section(&mut self, ui: &mut egui::Ui) -> Vec<HeroOut> {
        let mut out = Vec::new();
        let w = ui.available_width();
        ui.horizontal(|ui| {
            t::heading(ui, "Start from a template");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.add(egui::Button::new(RichText::new("Roblox templates ›").size(t::TYPE_LABEL).color(t::accent())).frame(false).min_size(Vec2::new(0.0, 36.0))).clicked() {
                    out.push(HeroOut::BrowseTemplates);
                }
            });
        });
        t::caption(ui, "Playable games, offline. Every template is real parts and scripts you can change.");
        ui.add_space(t::SPACE_SM);
        // Three templates: never leave one orphaned on a row of two.
        let cols = if w >= 600.0 { 3 } else { 1 };
        let gap = t::SPACE_MD;
        let cw = ((w - gap * (cols as f32 - 1.0)) / cols as f32).floor();
        for row in RushTemplate::ALL.chunks(cols) {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for tpl in row {
                    if template_card(ui, cw, *tpl) {
                        out.push(HeroOut::Rush(HomeAction::NewFromTemplate(*tpl)));
                    }
                }
            });
            ui.add_space(gap);
        }
        out
    }
}

/// Easy | Pro segmented control. Returns the newly picked mode.
fn mode_segment(ui: &mut egui::Ui, current: EditorMode, w: f32) -> Option<EditorMode> {
    let (r, _) = ui.allocate_exact_size(Vec2::new(w, 38.0), Sense::hover());
    let p = ui.painter().clone();
    p.rect_filled(r, t::radius(t::RADIUS_PILL), t::elevated());
    p.rect_stroke(r, t::radius(t::RADIUS_PILL), t::hairline(), egui::StrokeKind::Inside);
    let mut picked = None;
    for (i, m) in [EditorMode::Easy, EditorMode::Pro].into_iter().enumerate() {
        let half = egui::Rect::from_min_size(egui::pos2(r.left() + i as f32 * r.width() * 0.5, r.top()), Vec2::new(r.width() * 0.5, r.height()));
        let resp = ui.interact(half, ui.id().with(("rush_mode_seg", i)), Sense::click());
        let sel = current == m;
        if sel {
            p.rect_filled(half.shrink(3.0), t::radius(t::RADIUS_PILL), t::accent());
        } else if resp.hovered() {
            p.rect_filled(half.shrink(3.0), t::radius(t::RADIUS_PILL), t::border());
        }
        let label = if m == EditorMode::Easy { "Easy" } else { "Pro" };
        p.text(half.center(), egui::Align2::CENTER_CENTER, label, egui::FontId::proportional(t::TYPE_LABEL + 0.5), if sel { t::on_accent() } else { t::text() });
        if resp.on_hover_text(m.blurb()).clicked() && !sel {
            crate::android_bridge::haptic(crate::android_bridge::HapticKind::Tick);
            picked = Some(m);
        }
    }
    picked
}

fn action_tile(ui: &mut egui::Ui, size: Vec2, icon: &str, label: &str, primary: bool) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(size, Sense::click());
    let p = ui.painter();
    let pressed = resp.is_pointer_button_down_on();
    let fill = if primary { t::accent() } else { t::elevated() };
    let fill = if pressed { fill.gamma_multiply(0.85) } else { fill };
    p.rect_filled(r, t::radius(t::RADIUS_MD), fill);
    if !primary {
        p.rect_stroke(r, t::radius(t::RADIUS_MD), t::hairline(), egui::StrokeKind::Inside);
    }
    let fg = if primary { t::on_accent() } else { t::text() };
    let ir = egui::Rect::from_center_size(egui::pos2(r.left() + 22.0, r.center().y), Vec2::splat(18.0));
    rustudio_engine::ti::paint(p, ir, icon, fg);
    let galley = p.layout(label.to_string(), egui::FontId::proportional(t::TYPE_LABEL + 0.5), fg, (r.width() - 44.0).max(20.0));
    p.galley(egui::pos2(r.left() + 38.0, r.center().y - galley.size().y * 0.5), galley, fg);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn chip(ui: &mut egui::Ui, icon: &str, label: &str) -> egui::Response {
    let font = egui::FontId::proportional(t::TYPE_LABEL);
    let tw = ui.fonts_mut(|f| f.layout_no_wrap(label.to_string(), font.clone(), t::text()).size().x);
    let (r, resp) = ui.allocate_exact_size(Vec2::new(tw + 44.0, 38.0), Sense::click());
    let p = ui.painter();
    p.rect_filled(r, t::radius(t::RADIUS_PILL), if resp.hovered() { t::elevated() } else { t::surface() });
    p.rect_stroke(r, t::radius(t::RADIUS_PILL), t::hairline(), egui::StrokeKind::Inside);
    rustudio_engine::ti::paint(p, egui::Rect::from_center_size(egui::pos2(r.left() + 18.0, r.center().y), Vec2::splat(15.0)), icon, t::accent());
    p.text(egui::pos2(r.left() + 32.0, r.center().y), egui::Align2::LEFT_CENTER, label, font, t::text());
    resp
}

/// A template card; returns true when "Create" was tapped.
fn template_card(ui: &mut egui::Ui, w: f32, tpl: RushTemplate) -> bool {
    // Laid out at an explicit width: in a horizontal row egui would let long
    // text widen the card past its slot.
    let inner_w = (w - t::SPACE_MD * 2.0 - 2.0).max(120.0);
    let mut create = false;
    ui.allocate_ui_with_layout(Vec2::new(w, 0.0), egui::Layout::top_down(egui::Align::Min), |ui| {
        ui.set_width(w);
        t::card_frame().show(ui, |ui| {
            ui.set_width(inner_w);
            let (art, _) = ui.allocate_exact_size(Vec2::new(inner_w, 96.0), Sense::hover());
            paint_preview(ui.painter(), art, tpl);
            ui.add_space(t::SPACE_SM);

            // Title + difficulty.
            let p = ui.painter().clone();
            let title = p.layout_no_wrap(tpl.name().to_string(), egui::FontId::proportional(t::TYPE_BODY + 0.5), t::text());
            let diff = p.layout_no_wrap(tpl.difficulty().label().to_string(), egui::FontId::proportional(t::TYPE_CAPTION), t::text_dim());
            let (row, _) = ui.allocate_exact_size(Vec2::new(inner_w, title.size().y), Sense::hover());
            p.galley(row.left_top(), title, t::text());
            p.galley(egui::pos2(row.right() - diff.size().x, row.center().y - diff.size().y * 0.5), diff, t::text_dim());

            // Description, wrapped at the card width.
            let desc = p.layout(tpl.description().to_string(), egui::FontId::proportional(t::TYPE_LABEL), t::text_dim(), inner_w);
            let (dr, _) = ui.allocate_exact_size(Vec2::new(inner_w, desc.size().y), Sense::hover());
            p.galley(dr.left_top(), desc, t::text_dim());
            ui.add_space(t::SPACE_SM);

            // Mechanics chips, flowed into rows.
            let font = egui::FontId::proportional(t::TYPE_CAPTION);
            let (chip_h, gap) = (20.0, 4.0);
            let mut chips = Vec::new();
            let (mut x, mut y) = (0.0f32, 0.0f32);
            for m in tpl.mechanics() {
                let g = p.layout_no_wrap((*m).to_string(), font.clone(), t::text());
                let cw = (g.size().x + 16.0).min(inner_w);
                if x > 0.0 && x + cw > inner_w {
                    x = 0.0;
                    y += chip_h + gap;
                }
                chips.push((x, y, cw, g));
                x += cw + gap;
            }
            let (cr, _) = ui.allocate_exact_size(Vec2::new(inner_w, y + chip_h), Sense::hover());
            for (cx, cy, cw, g) in chips {
                let r = egui::Rect::from_min_size(egui::pos2(cr.left() + cx, cr.top() + cy), Vec2::new(cw, chip_h));
                p.rect_filled(r, t::radius(t::RADIUS_PILL), t::accent_wash());
                p.galley(egui::pos2(r.left() + 8.0, r.center().y - g.size().y * 0.5), g, t::text());
            }

            ui.add_space(t::SPACE_MD);
            let label = if tpl == RushTemplate::Baseplate { "Create empty game" } else { "Create this game" };
            if ui.add_sized([inner_w, t::TOUCH_COMPACT], t::primary_button(label)).clicked() {
                create = true;
            }
        });
    });
    create
}

/// Multiplies a color's RGB (keeps alpha): shading for block faces.
fn shade(c: egui::Color32, f: f32) -> egui::Color32 {
    let m = |v: u8| ((v as f32 * f).round().clamp(0.0, 255.0)) as u8;
    egui::Color32::from_rgba_unmultiplied(m(c.r()), m(c.g()), m(c.b()), c.a())
}

/// A slab seen slightly from above: lit top face plus darker front face.
/// `base` is the front-bottom centre on the ground; sizes are in pixels.
fn slab(p: &egui::Painter, base: egui::Pos2, w: f32, front: f32, top: f32, color: egui::Color32) {
    use egui::{pos2, Rect};
    let front_r = Rect::from_min_max(pos2(base.x - w * 0.5, base.y - front), pos2(base.x + w * 0.5, base.y));
    // Top face recedes a little and narrows (perspective).
    let inset = w * 0.08;
    let top_pts = vec![
        pos2(front_r.left(), front_r.top()),
        pos2(front_r.right(), front_r.top()),
        pos2(front_r.right() - inset, front_r.top() - top),
        pos2(front_r.left() + inset, front_r.top() - top),
    ];
    p.add(egui::Shape::convex_polygon(top_pts, shade(color, 1.12), egui::Stroke::NONE));
    p.rect_filled(front_r, 1, shade(color, 0.72));
}

/// Template preview: a tiny scene on a perspective grid, drawn from the
/// palette (no image assets).
fn paint_preview(p: &egui::Painter, r: egui::Rect, tpl: RushTemplate) {
    use egui::{pos2, Color32, Rect, Stroke};
    let p = p.with_clip_rect(r);
    let horizon = r.top() + r.height() * 0.38;
    // Sky and ground.
    p.rect_filled(r, t::radius(t::RADIUS_SM), t::elevated());
    let ground = Rect::from_min_max(pos2(r.left(), horizon), r.max);
    p.rect_filled(ground, egui::CornerRadius { nw: 0, ne: 0, sw: t::RADIUS_SM, se: t::RADIUS_SM }, t::bg());
    let grid = Stroke::new(1.0, t::border().gamma_multiply(0.8));
    let vp = pos2(r.center().x, horizon - r.height() * 0.6);
    let mut x = r.left() - r.width();
    while x <= r.right() + r.width() {
        // Lines from the bottom edge towards the vanishing point, cut at the horizon.
        let b = pos2(x, r.bottom());
        let tt = (horizon - b.y) / (vp.y - b.y);
        p.line_segment([b, pos2(b.x + (vp.x - b.x) * tt, horizon)], grid);
        x += r.width() / 7.0;
    }
    let mut k = 0.0f32;
    while k < 1.0 {
        let y = horizon + (r.bottom() - horizon) * k * k;
        p.line_segment([pos2(r.left(), y), pos2(r.right(), y)], grid);
        k += 0.2;
    }
    p.line_segment([pos2(r.left(), horizon), pos2(r.right(), horizon)], Stroke::new(1.0, t::border()));

    let accent = t::accent();
    let gold = Color32::from_rgb(250, 204, 21);
    let green = t::success();
    let sky = Color32::from_rgb(56, 189, 248);
    let w = r.width();
    let at = |fx: f32, fy: f32| pos2(r.left() + w * fx, horizon + (r.bottom() - horizon) * fy);
    match tpl {
        RushTemplate::Baseplate => {
            slab(&p, at(0.5, 0.82), w * 0.62, 5.0, 16.0, Color32::from_rgb(120, 124, 136));
            slab(&p, at(0.5, 0.56), w * 0.13, 3.0, 5.0, accent);
        }
        RushTemplate::Obby => {
            // Lava under the course.
            let lava = Rect::from_min_max(at(0.0, 0.62), at(1.0, 1.0));
            p.rect_filled(lava, 0, t::danger().gamma_multiply(0.55));
            let steps: [(f32, f32, f32, Color32); 6] = [
                (0.14, 0.92, 0.16, green),
                (0.32, 0.72, 0.13, accent),
                (0.48, 0.52, 0.11, accent),
                (0.62, 0.36, 0.10, Color32::from_rgb(245, 158, 11)),
                (0.75, 0.22, 0.09, green),
                (0.88, 0.10, 0.08, gold),
            ];
            for (i, (fx, fy, fw, c)) in steps.into_iter().enumerate() {
                let scale = 1.0 - fy * 0.45;
                let base = at(fx, fy) - egui::vec2(0.0, i as f32 * 3.0);
                slab(&p, base, w * fw, 5.0 * scale, 7.0 * scale, c);
            }
            for (fx, fy) in [(0.32, 0.72), (0.62, 0.36)] {
                let c = at(fx, fy) - egui::vec2(0.0, 22.0);
                p.circle_filled(c, 3.5, gold);
            }
        }
        RushTemplate::Simulator => {
            for row in 0..3 {
                let fy = 0.12 + row as f32 * 0.17;
                let scale = 0.6 + fy * 0.5;
                for col in 0..7 {
                    let c = at(0.14 + col as f32 * 0.12, fy) - egui::vec2(0.0, 6.0 * scale);
                    p.circle_filled(c, 3.2 * scale, gold);
                    p.circle_stroke(c, 3.2 * scale, Stroke::new(1.0, shade(gold, 0.7)));
                }
            }
            for (fx, c) in [(0.25, accent), (0.5, sky), (0.75, green)] {
                slab(&p, at(fx, 0.9), w * 0.18, 3.0, 9.0, c);
            }
        }
        _ => {}
    }
}
