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

        // ── Brand header ──────────────────────────────────────────────────
        t::card_frame().fill(t::surface()).inner_margin(egui::Margin::same(t::SPACE_LG as i8)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                crate::icons::logo(ui, if compact { 40.0 } else { 48.0 });
                ui.add_space(t::SPACE_MD);
                ui.vertical(|ui| {
                    ui.label(RichText::new(rustudio_core::branding::TAGLINE).size(if compact { t::TYPE_TITLE } else { t::TYPE_DISPLAY }).strong().color(t::text()));
                    ui.label(RichText::new(format!("{} by {}", rustudio_core::branding::PRODUCT_NAME, rustudio_core::branding::BRAND)).size(t::TYPE_LABEL).color(t::text_dim()));
                });
            });
            ui.add_space(t::SPACE_MD);

            // Main actions: one primary, three secondary.
            let gap = t::SPACE_SM;
            let continue_path = self.ui.recent.first().cloned();
            let cols = if w < 420.0 { 2 } else { 4 };
            let bw = ((ui.available_width() - gap * (cols as f32 - 1.0)) / cols as f32).floor();
            let mut tiles: Vec<(&str, &str, HeroOut, bool)> = vec![
                ("plus", "Create New Game", HeroOut::Rush(HomeAction::NewFromTemplate(RushTemplate::Baseplate)), true),
                ("folder-open", "Open Project", HeroOut::OpenFile(None), false),
                ("file-import", "Import .rbxl", HeroOut::OpenFile(None), false),
            ];
            match continue_path {
                Some(p) => tiles.push(("history", "Continue Last", HeroOut::OpenFile(Some(p)), false)),
                None => tiles.push(("school", "Rush Academy", HeroOut::Rush(HomeAction::OpenAcademy), false)),
            }
            for row in tiles.chunks(cols) {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = gap;
                    for (icon, label, action, primary) in row {
                        if action_tile(ui, Vec2::new(bw, t::TOUCH_MIN + 8.0), icon, label, *primary).clicked() {
                            crate::android_bridge::haptic(crate::android_bridge::HapticKind::Tick);
                            out.push(action.clone());
                        }
                    }
                });
                ui.add_space(gap);
            }

            // Mode switch.
            ui.add_space(t::SPACE_XS);
            ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), 36.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                ui.label(RichText::new("Editing mode").size(t::TYPE_LABEL).color(t::text_dim()));
                ui.add_space(t::SPACE_SM);
                for m in [EditorMode::Easy, EditorMode::Pro] {
                    let sel = self.rush.mode == m;
                    let b = egui::Button::new(RichText::new(m.label()).size(t::TYPE_LABEL).strong().color(if sel { t::on_accent() } else { t::text() }))
                        .fill(if sel { t::accent() } else { t::elevated() })
                        .stroke(if sel { egui::Stroke::NONE } else { t::hairline() })
                        .corner_radius(t::radius(t::RADIUS_PILL))
                        .min_size(Vec2::new(0.0, 36.0));
                    if ui.add(b).on_hover_text(m.blurb()).clicked() && !sel {
                        out.push(HeroOut::Rush(HomeAction::SetMode(m)));
                    }
                }
            });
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
        let cols = if w >= 700.0 { 3 } else if w >= 430.0 { 2 } else { 1 };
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
    let mut create = false;
    ui.allocate_ui_with_layout(Vec2::new(w, 0.0), egui::Layout::top_down(egui::Align::Min), |ui| {
        ui.set_width(w);
        t::card_frame().show(ui, |ui| {
            ui.set_width(w - t::SPACE_MD * 2.0);
            // Artwork band: an abstract preview drawn in the brand palette.
            let (art, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 84.0), Sense::hover());
            paint_preview(ui.painter(), art, tpl);
            ui.add_space(t::SPACE_SM);
            ui.horizontal(|ui| {
                ui.label(RichText::new(tpl.name()).size(t::TYPE_BODY).strong().color(t::text()));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(RichText::new(tpl.difficulty().label()).size(t::TYPE_CAPTION).color(t::text_dim()));
                });
            });
            ui.label(RichText::new(tpl.description()).size(t::TYPE_LABEL).color(t::text_dim()));
            ui.add_space(t::SPACE_XS);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
                for m in tpl.mechanics() {
                    egui::Frame::new()
                        .fill(t::accent_wash())
                        .corner_radius(t::radius(t::RADIUS_PILL))
                        .inner_margin(egui::Margin::symmetric(8, 2))
                        .show(ui, |ui| {
                            ui.label(RichText::new(*m).size(t::TYPE_CAPTION).color(t::text()));
                        });
                }
            });
            ui.add_space(t::SPACE_SM);
            let label = if tpl == RushTemplate::Baseplate { "Create empty game" } else { "Create this game" };
            if ui.add_sized([ui.available_width(), t::TOUCH_COMPACT], t::primary_button(label)).clicked() {
                create = true;
            }
        });
    });
    create
}

/// Small schematic illustration of each template (no external assets).
fn paint_preview(p: &egui::Painter, r: egui::Rect, tpl: RushTemplate) {
    use egui::{pos2, Color32, Rect};
    p.rect_filled(r, t::radius(t::RADIUS_SM), t::bg());
    let ground = Rect::from_min_max(pos2(r.left(), r.bottom() - 14.0), r.max);
    p.rect_filled(ground, egui::CornerRadius { nw: 0, ne: 0, sw: t::RADIUS_SM, se: t::RADIUS_SM }, t::elevated());
    let accent = t::accent();
    match tpl {
        RushTemplate::Baseplate => {
            let pad = Rect::from_center_size(pos2(r.center().x, ground.top() - 3.0), Vec2::new(40.0, 6.0));
            p.rect_filled(pad, 2, accent);
            let grid = t::border();
            let mut x = r.left() + 8.0;
            while x < r.right() {
                p.line_segment([pos2(x, ground.top()), pos2(x, ground.bottom())], egui::Stroke::new(1.0, grid));
                x += 12.0;
            }
        }
        RushTemplate::Obby => {
            let lava = Rect::from_min_max(pos2(r.left() + 30.0, ground.top()), pos2(r.right(), ground.top() + 5.0));
            p.rect_filled(lava, 0, t::danger());
            let steps = [(0.18, 0.62), (0.34, 0.52), (0.50, 0.58), (0.66, 0.44), (0.84, 0.30)];
            for (i, (fx, fy)) in steps.iter().enumerate() {
                let c = pos2(r.left() + r.width() * fx, r.top() + r.height() * fy);
                let col = if i == steps.len() - 1 { Color32::from_rgb(250, 204, 21) } else if i == 2 { t::success() } else { accent };
                p.rect_filled(Rect::from_center_size(c, Vec2::new(22.0, 6.0)), 2, col);
            }
        }
        RushTemplate::Simulator => {
            for i in 0..7 {
                for j in 0..2 {
                    let c = pos2(r.left() + 18.0 + i as f32 * ((r.width() - 36.0) / 6.0), r.top() + 26.0 + j as f32 * 22.0);
                    p.circle_filled(c, 5.0, Color32::from_rgb(250, 204, 21));
                }
            }
            for (k, col) in [accent, Color32::from_rgb(56, 189, 248), t::success()].into_iter().enumerate() {
                let c = pos2(r.left() + r.width() * (0.3 + k as f32 * 0.2), ground.top() - 2.0);
                p.rect_filled(Rect::from_center_size(c, Vec2::new(18.0, 4.0)), 1, col);
            }
        }
    }
}
