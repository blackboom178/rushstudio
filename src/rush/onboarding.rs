//! First-run introduction: four short cards, skippable at any point, shown
//! once (the flag is saved locally) and reopenable from Settings or Rush
//! Academy ("Replay introduction").

use egui::{Align2, RichText, Vec2};
use serde_json::Value;

use super::tokens as t;
use super::{EditorMode, RushTemplate};
use crate::app::Editor;

const DONE_KEY: &str = "rush_onboarding_done";
const PAGES: usize = 4;

#[derive(Default)]
pub struct OnboardingState {
    pub visible: bool,
    pub page: usize,
}

impl OnboardingState {
    pub fn open(&mut self) {
        self.visible = true;
        self.page = 0;
    }
}

/// Whether the introduction should open on this launch. `RUSTUDIO_RUSH_ONBOARDING=1`
/// forces it (screenshots), `=0` suppresses it.
pub fn should_show() -> bool {
    match std::env::var("RUSTUDIO_RUSH_ONBOARDING").ok().as_deref() {
        Some("1") => return true,
        Some("0") => return false,
        _ => {}
    }
    !done()
}

pub fn done() -> bool {
    rustudio_core::rustudio_settings::saved_value(DONE_KEY).and_then(|v| v.as_bool()).unwrap_or(false)
}

fn mark_done() {
    rustudio_core::rustudio_settings::set(DONE_KEY, Some(Value::Bool(true)));
    rustudio_core::rustudio_settings::flush();
}

struct Page {
    icon: &'static str,
    title: &'static str,
    body: &'static str,
}

const CONTENT: [Page; PAGES] = [
    Page {
        icon: "device-gamepad-2",
        title: "Make games on your phone",
        body: "RushStudio builds Roblox-compatible places right here: worlds, gameplay and scripts. No computer needed for everyday editing.",
    },
    Page {
        icon: "hand-click",
        title: "Build with your fingers",
        body: "Tap to select · drag to look around · two fingers to pan · pinch to zoom · long-press for quick actions. Move, Scale and Rotate handles are sized for thumbs.",
    },
    Page {
        icon: "school",
        title: "Easy or Pro: your call",
        body: "Easy Mode keeps things simple with ready-made behaviors. Pro Mode opens every tool: Luau scripting, terrain, animation, plugins. Switch any time; your project never changes.",
    },
    Page {
        icon: "rocket",
        title: "Start your first game",
        body: "Pick a template to jump in, or start from an empty baseplate. Rush Academy walks you through the basics step by step.",
    },
];

impl Editor {
    pub(crate) fn rush_onboarding_ui(&mut self, ctx: &egui::Context) {
        if !self.rush.onboarding.visible {
            return;
        }
        let screen = ctx.content_rect();
        let w = (screen.width() - 32.0).clamp(280.0, 460.0);
        let page = self.rush.onboarding.page.min(PAGES - 1);
        let p = &CONTENT[page];

        // Dim the app behind the card.
        egui::Area::new(egui::Id::new("rush_onboarding_scrim"))
            .order(egui::Order::Foreground)
            .fixed_pos(screen.min)
            .show(ctx, |ui| {
                let (r, _) = ui.allocate_exact_size(screen.size(), egui::Sense::click());
                ui.painter().rect_filled(r, 0, egui::Color32::from_black_alpha(170));
            });

        let mut close = false;
        let mut finish_with: Option<RushTemplate> = None;
        egui::Window::new("rush_onboarding")
            .title_bar(false)
            .resizable(false)
            .collapsible(false)
            .order(egui::Order::Tooltip)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .fixed_size([w, 0.0])
            .frame(
                egui::Frame::new()
                    .fill(t::surface())
                    .stroke(t::hairline())
                    .corner_radius(t::radius(t::RADIUS_LG))
                    .inner_margin(egui::Margin::same(t::SPACE_XL as i8)),
            )
            .show(ctx, |ui| {
                ui.set_width(w - t::SPACE_XL * 2.0);
                ui.horizontal(|ui| {
                    crate::icons::logo(ui, 28.0);
                    ui.add_space(t::SPACE_SM);
                    ui.label(RichText::new(rustudio_core::branding::PRODUCT_NAME).size(t::TYPE_HEADING).strong().color(t::text()));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add(egui::Button::new(RichText::new("Skip").size(t::TYPE_BODY).color(t::text_dim())).frame(false).min_size(Vec2::splat(t::TOUCH_COMPACT))).clicked() {
                            close = true;
                        }
                    });
                });
                ui.add_space(t::SPACE_LG);
                let (ir, _) = ui.allocate_exact_size(Vec2::splat(56.0), egui::Sense::hover());
                ui.painter().rect_filled(ir, t::radius(t::RADIUS_LG), t::accent_wash());
                rustudio_engine::ti::paint(ui.painter(), ir.shrink(14.0), p.icon, t::accent());
                ui.add_space(t::SPACE_MD);
                ui.label(RichText::new(p.title).size(t::TYPE_TITLE).strong().color(t::text()));
                ui.add_space(t::SPACE_SM);
                ui.label(RichText::new(p.body).size(t::TYPE_BODY).color(t::text_dim()));
                ui.add_space(t::SPACE_LG);

                if page == 2 {
                    for m in [EditorMode::Easy, EditorMode::Pro] {
                        let selected = self.rush.mode == m;
                        let resp = egui::Frame::new()
                            .fill(if selected { t::accent_wash() } else { t::elevated() })
                            .stroke(egui::Stroke::new(if selected { 1.5 } else { 1.0 }, if selected { t::accent() } else { t::border() }))
                            .corner_radius(t::radius(t::RADIUS_MD))
                            .inner_margin(egui::Margin::same(t::SPACE_MD as i8))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.label(RichText::new(m.label()).size(t::TYPE_BODY).strong().color(t::text()));
                                ui.label(RichText::new(m.blurb()).size(t::TYPE_LABEL).color(t::text_dim()));
                            })
                            .response
                            .interact(egui::Sense::click());
                        if resp.clicked() {
                            self.rush_set_mode(m);
                        }
                        ui.add_space(t::SPACE_SM);
                    }
                }
                if page == PAGES - 1 {
                    for tpl in [RushTemplate::Obby, RushTemplate::Baseplate] {
                        let label = format!("Start: {}", tpl.name());
                        let b = if tpl == RushTemplate::Obby { t::primary_button(&label) } else { t::secondary_button(&label) };
                        if ui.add_sized([ui.available_width(), t::TOUCH_MIN], b).clicked() {
                            finish_with = Some(tpl);
                        }
                        ui.add_space(t::SPACE_SM);
                    }
                }

                // Page dots + navigation.
                ui.add_space(t::SPACE_SM);
                ui.horizontal(|ui| {
                    let (dots, _) = ui.allocate_exact_size(Vec2::new(PAGES as f32 * 14.0, 10.0), egui::Sense::hover());
                    for i in 0..PAGES {
                        let c = dots.left_center() + Vec2::new(5.0 + i as f32 * 14.0, 0.0);
                        let active = i == page;
                        ui.painter().circle_filled(c, if active { 4.0 } else { 3.0 }, if active { t::accent() } else { t::border() });
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if page + 1 < PAGES {
                            if ui.add(t::primary_button("Next").min_size(Vec2::new(96.0, t::TOUCH_COMPACT))).clicked() {
                                self.rush.onboarding.page += 1;
                            }
                        } else if ui.add(t::secondary_button("Explore on my own").min_size(Vec2::new(0.0, t::TOUCH_COMPACT))).clicked() {
                            close = true;
                        }
                        if page > 0 && ui.add(egui::Button::new(RichText::new("Back").size(t::TYPE_BODY).color(t::text_dim())).frame(false).min_size(Vec2::new(64.0, t::TOUCH_COMPACT))).clicked() {
                            self.rush.onboarding.page -= 1;
                        }
                    });
                });
            });

        if let Some(tpl) = finish_with {
            self.rush.onboarding.visible = false;
            mark_done();
            self.rush_new_from_template(tpl);
            self.rush.academy.start_first_game_lesson();
        } else if close {
            self.rush.onboarding.visible = false;
            mark_done();
        }
    }
}
