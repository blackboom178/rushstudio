//! Rush Academy: short step-by-step lessons inside the editor.
//!
//! Lesson steps either *check themselves* against live editor state (a part
//! was inserted, Play was pressed, the place was saved…) or are ticked by the
//! learner. The active lesson shows a small "coach" card over the editor so
//! the learner can follow along without leaving the viewport. Progress is
//! saved locally (`rush_academy` in the settings file).

use std::collections::BTreeMap;

use egui::{Align2, RichText, Vec2};
use serde_json::Value;

use super::tokens as t;
use crate::app::{Editor, Tool};

const KEY: &str = "rush_academy";

/// How a step is completed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Check {
    /// The learner taps "Done".
    Manual,
    /// The editor has a place open (Start Page closed).
    ProjectOpen,
    /// Something is selected.
    Selected,
    /// More Parts exist than when the lesson started.
    PartInserted,
    /// The Move tool is active.
    MoveTool,
    /// The Scale tool is active.
    ScaleTool,
    /// The Properties panel is open.
    PropertiesOpen,
    /// A Rush Behavior script exists in the place.
    BehaviorAdded,
    /// Play mode is running.
    Playing,
    /// The place has been saved to a file and has no unsaved changes.
    Saved,
    /// A script is open in the script editor.
    ScriptOpen,
}

pub struct Step {
    pub text: &'static str,
    pub hint: &'static str,
    pub check: Check,
}

pub struct Lesson {
    pub id: &'static str,
    pub title: &'static str,
    pub summary: &'static str,
    pub minutes: u8,
    pub steps: &'static [Step],
}

const fn s(text: &'static str, hint: &'static str, check: Check) -> Step {
    Step { text, hint, check }
}

pub static LESSONS: &[Lesson] = &[
    Lesson {
        id: "first_game",
        title: "Create your first game",
        summary: "Open a project, add a part, move it, test it and save.",
        minutes: 5,
        steps: &[
            s("Create or open a project", "Home → Create New Game, or pick a template.", Check::ProjectOpen),
            s("Select something", "Tap any part in the 3D view.", Check::Selected),
            s("Add a part", "Tap Insert (top right) → Part.", Check::PartInserted),
            s("Pick the Move tool", "Tools bar → the four-arrow icon, then drag a handle.", Check::MoveTool),
            s("Pick the Scale tool", "Tools bar → Scale, then drag a handle to resize.", Check::ScaleTool),
            s("Open Properties", "Panels dock → Properties. Try changing Color.", Check::PropertiesOpen),
            s("Test your game", "Tap Play. Tap Stop to get back to editing.", Check::Playing),
            s("Save it", "Menu → Save. Your project stays on this device.", Check::Saved),
        ],
    },
    Lesson {
        id: "viewport",
        title: "Get around the viewport",
        summary: "Orbit, pan, zoom and focus with touch.",
        minutes: 2,
        steps: &[
            s("Orbit", "Drag one finger on empty space to look around.", Check::Manual),
            s("Pan", "Drag with two fingers to slide the camera.", Check::Manual),
            s("Zoom", "Pinch in and out.", Check::Manual),
            s("Focus", "Double-tap a part to fly the camera to it.", Check::Manual),
            s("Quick actions", "Long-press a part for Duplicate, Delete, Anchor and more.", Check::Manual),
        ],
    },
    Lesson {
        id: "obby",
        title: "Make an Obby",
        summary: "Platforms, a kill brick, checkpoints and a finish line.",
        minutes: 8,
        steps: &[
            s("Start from the Classic Obby template", "Home → Templates → Classic Obby, or build from a Baseplate.", Check::ProjectOpen),
            s("Add a platform", "Insert → Part. Scale it flat and wide.", Check::PartInserted),
            s("Make it a checkpoint", "Select it → Behaviors → Checkpoint → Add.", Check::BehaviorAdded),
            s("Add a kill brick", "New part → Behaviors → Damage Block, turn on Instant elimination.", Check::Manual),
            s("Add a finish", "New part → Behaviors → Win Zone.", Check::Manual),
            s("Play your course", "Tap Play and try to reach the end.", Check::Playing),
        ],
    },
    Lesson {
        id: "behaviors",
        title: "Gameplay without code",
        summary: "Use Rush Behaviors and see the Luau they create.",
        minutes: 4,
        steps: &[
            s("Select a part", "Tap a part in the 3D view.", Check::Selected),
            s("Add a behavior", "Panels dock → Behaviors → choose one → Add.", Check::BehaviorAdded),
            s("Tune it", "Tap Settings on the attached behavior and change a value.", Check::Manual),
            s("Read the code (Pro Mode)", "Switch to Pro Mode, then tap Code on the behavior.", Check::ScriptOpen),
        ],
    },
    Lesson {
        id: "collectibles",
        title: "Coins and a leaderboard",
        summary: "Collectibles that add to a stat everyone can see.",
        minutes: 4,
        steps: &[
            s("Insert a small part for the coin", "Insert → Part, then scale it down.", Check::PartInserted),
            s("Add Collectible Coin", "Behaviors → Collectible Coin. The Stat setting names the leaderboard column.", Check::BehaviorAdded),
            s("Duplicate it a few times", "Long-press → Duplicate, then move each copy.", Check::Manual),
            s("Collect them in Play", "Watch the leaderboard count up.", Check::Playing),
        ],
    },
    Lesson {
        id: "simulator",
        title: "Make a Simulator",
        summary: "Collect → upgrade → collect faster.",
        minutes: 6,
        steps: &[
            s("Open the Coin Simulator template", "Home → Templates → Coin Simulator.", Check::ProjectOpen),
            s("Look at an Upgrade Pad", "Select a pad → Behaviors → Settings to see cost and amount.", Check::Selected),
            s("Change a price", "Lower the cost and save the settings.", Check::Manual),
            s("Play the loop", "Collect 10 coins and buy a multiplier.", Check::Playing),
        ],
    },
    Lesson {
        id: "scripts",
        title: "Your first script",
        summary: "Write a few lines of Luau that run when you press Play.",
        minutes: 5,
        steps: &[
            s("Switch to Pro Mode", "Settings or Home → Pro Mode.", Check::Manual),
            s("Insert a Script", "Select a part → Insert → Script.", Check::Manual),
            s("Open it", "Explorer → tap the Script.", Check::ScriptOpen),
            s("Write: print(\"Hello from RushStudio!\")", "Use the symbol bar above the keyboard for brackets and quotes.", Check::Manual),
            s("Run it", "Tap Play and open Output to see your message.", Check::Playing),
        ],
    },
    Lesson {
        id: "publishing",
        title: "Save, export and publish",
        summary: "Keep your work safe and get it onto Roblox.",
        minutes: 3,
        steps: &[
            s("Save a local copy", "Menu → Save As. Choose .rbxl.", Check::Saved),
            s("Sign in (optional)", "Account → Sign in with your browser. RushStudio never asks for your password.", Check::Manual),
            s("Publish", "Menu → Publish to Roblox. Or open the .rbxl in Roblox Studio on a computer.", Check::Manual),
        ],
    },
    Lesson {
        id: "performance",
        title: "Keep it smooth",
        summary: "Settings that help on budget phones.",
        minutes: 2,
        steps: &[
            s("Lower graphics quality", "Settings → Performance → a lower preset.", Check::Manual),
            s("Use fewer, bigger parts", "One big part beats ten small ones for speed.", Check::Manual),
            s("Anchor what doesn't move", "Anchored parts cost almost nothing in physics.", Check::Manual),
        ],
    },
];

#[derive(Default)]
pub struct AcademyState {
    pub open: bool,
    /// Lesson shown in the Academy sheet.
    pub viewing: Option<usize>,
    /// Lesson followed by the coach card.
    pub active: Option<usize>,
    /// Part count when the active lesson started (for `PartInserted`).
    part_baseline: Option<usize>,
    loaded: bool,
    done: BTreeMap<String, Vec<usize>>,
    project_created: bool,
    coach_collapsed: bool,
}

impl AcademyState {
    fn load(&mut self) {
        if self.loaded {
            return;
        }
        self.loaded = true;
        if let Some(Value::Object(m)) = rustudio_core::rustudio_settings::saved_value(KEY) {
            for (k, v) in m {
                if let Some(arr) = v.as_array() {
                    self.done.insert(k, arr.iter().filter_map(|x| x.as_u64().map(|n| n as usize)).collect());
                }
            }
        }
    }

    fn save(&self) {
        let m: serde_json::Map<String, Value> =
            self.done.iter().map(|(k, v)| (k.clone(), Value::Array(v.iter().map(|n| Value::from(*n as u64)).collect()))).collect();
        rustudio_core::rustudio_settings::set(KEY, Some(Value::Object(m)));
        rustudio_core::rustudio_settings::flush();
    }

    pub fn is_done(&mut self, lesson: usize, step: usize) -> bool {
        self.load();
        self.done.get(LESSONS[lesson].id).is_some_and(|v| v.contains(&step))
    }

    fn mark(&mut self, lesson: usize, step: usize) {
        self.load();
        let e = self.done.entry(LESSONS[lesson].id.to_string()).or_default();
        if !e.contains(&step) {
            e.push(step);
            e.sort_unstable();
            self.save();
        }
    }

    fn reset(&mut self, lesson: usize) {
        self.load();
        self.done.remove(LESSONS[lesson].id);
        self.save();
    }

    pub fn progress(&mut self, lesson: usize) -> (usize, usize) {
        let total = LESSONS[lesson].steps.len();
        let n = (0..total).filter(|&i| self.is_done(lesson, i)).count();
        (n, total)
    }

    pub fn note_project_created(&mut self) {
        self.project_created = true;
    }

    /// Shows a lesson's card in the editor, from its first open step.
    pub fn follow(&mut self, lesson: usize) {
        self.active = Some(lesson);
        self.part_baseline = None;
        self.coach_collapsed = false;
    }

    pub fn restart(&mut self, lesson: usize) {
        self.reset(lesson);
    }

    pub fn tick_step(&mut self, lesson: usize, step: usize) {
        self.mark(lesson, step);
    }

    pub fn start_first_game_lesson(&mut self) {
        self.active = Some(0);
        self.part_baseline = None;
        self.coach_collapsed = false;
    }

    fn first_open_step(&mut self, lesson: usize) -> Option<usize> {
        (0..LESSONS[lesson].steps.len()).find(|&i| !self.is_done(lesson, i))
    }
}

impl Editor {
    fn rush_part_count(&self) -> usize {
        self.game.doc.dom.descendants().filter(|i| rustudio_core::doc::is_a(&i.class, "BasePart")).count()
    }

    fn rush_check(&mut self, check: Check) -> bool {
        match check {
            Check::Manual => false,
            Check::ProjectOpen => !self.start.visible,
            Check::Selected => !self.start.visible && !self.game.doc.selection.is_empty(),
            Check::PartInserted => {
                if self.start.visible {
                    return false;
                }
                let n = self.rush_part_count();
                match self.rush.academy.part_baseline {
                    Some(b) => n > b,
                    None => {
                        self.rush.academy.part_baseline = Some(n);
                        false
                    }
                }
            }
            Check::MoveTool => !self.start.visible && self.tool == Tool::Move,
            Check::ScaleTool => !self.start.visible && self.tool == Tool::Scale,
            Check::PropertiesOpen => self.mobile_ui.open_drawer == Some(crate::mobile_ui::MobileDrawer::Properties),
            Check::BehaviorAdded => self.game.doc.dom.descendants().any(|i| {
                i.class == "Script"
                    && matches!(i.properties.get(&rbx_dom_weak::ustr("Attributes")), Some(rbx_dom_weak::types::Variant::Attributes(a)) if super::behaviors::kind_of(a).is_some())
            }),
            Check::Playing => self.game.is_playing(),
            Check::Saved => !self.start.visible && self.game.doc.path.is_some() && !self.game.doc.dirty(),
            Check::ScriptOpen => self.mobile_ui.open_drawer == Some(crate::mobile_ui::MobileDrawer::Scripts) || !self.open_script.is_empty(),
        }
    }

    /// Ticks auto-checked steps of the active lesson, in order.
    fn rush_academy_tick(&mut self) {
        let Some(l) = self.rush.academy.active else { return };
        let Some(i) = self.rush.academy.first_open_step(l) else { return };
        let check = LESSONS[l].steps[i].check;
        if check != Check::Manual && self.rush_check(check) {
            self.rush.academy.mark(l, i);
            crate::android_bridge::haptic(crate::android_bridge::HapticKind::Click);
            if check == Check::PartInserted {
                self.rush.academy.part_baseline = None;
            }
        }
    }

    pub(crate) fn rush_academy_ui(&mut self, ctx: &egui::Context) {
        self.rush_academy_tick();
        if !self.rush.academy.open {
            return;
        }
        let screen = ctx.content_rect();
        let w = (screen.width() - 24.0).clamp(300.0, 560.0);
        let h = (screen.height() - 48.0).clamp(320.0, 720.0);
        let mut open = true;
        let mut start_lesson: Option<usize> = None;
        let mut replay_intro = false;
        egui::Window::new("Rush Academy")
            .id(egui::Id::new("rush_academy"))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .fixed_size([w, h])
            .frame(
                egui::Frame::window(&ctx.global_style())
                    .fill(t::surface())
                    .stroke(t::hairline())
                    .corner_radius(t::radius(t::RADIUS_LG))
                    .inner_margin(egui::Margin::same(t::SPACE_LG as i8)),
            )
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    match self.rush.academy.viewing {
                        None => {
                            t::caption(ui, "Short, hands-on lessons. Steps tick themselves as you do them.");
                            ui.add_space(t::SPACE_SM);
                            for (li, lesson) in LESSONS.iter().enumerate() {
                                let (done, total) = self.rush.academy.progress(li);
                                let resp = t::card_frame()
                                    .show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        ui.horizontal(|ui| {
                                            ui.label(RichText::new(lesson.title).size(t::TYPE_BODY).strong().color(t::text()));
                                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                                let tag = if done == total { "Complete".to_string() } else { format!("{done}/{total} · {} min", lesson.minutes) };
                                                ui.label(RichText::new(tag).size(t::TYPE_CAPTION).color(if done == total { t::success() } else { t::text_dim() }));
                                            });
                                        });
                                        ui.label(RichText::new(lesson.summary).size(t::TYPE_LABEL).color(t::text_dim()));
                                        let frac = done as f32 / total.max(1) as f32;
                                        let (bar, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 4.0), egui::Sense::hover());
                                        ui.painter().rect_filled(bar, 2, t::border());
                                        let mut fill = bar;
                                        fill.set_width(bar.width() * frac);
                                        ui.painter().rect_filled(fill, 2, t::accent());
                                    })
                                    .response
                                    .interact(egui::Sense::click());
                                if resp.clicked() {
                                    self.rush.academy.viewing = Some(li);
                                }
                                ui.add_space(t::SPACE_SM);
                            }
                            ui.add_space(t::SPACE_SM);
                            ui.horizontal_wrapped(|ui| {
                                ui.hyperlink_to(
                                    RichText::new("More tutorials on the Rushverse YouTube channel").size(t::TYPE_LABEL),
                                    rustudio_core::branding::YOUTUBE_URL,
                                );
                            });
                            if ui.add(egui::Button::new(RichText::new("Replay introduction").size(t::TYPE_LABEL).color(t::text_dim())).frame(false)).clicked() {
                                replay_intro = true;
                            }
                        }
                        Some(li) => {
                            let lesson = &LESSONS[li];
                            if ui.add(egui::Button::new(RichText::new("‹ All lessons").size(t::TYPE_BODY).color(t::accent())).frame(false).min_size(Vec2::new(0.0, t::TOUCH_COMPACT))).clicked() {
                                self.rush.academy.viewing = None;
                            }
                            ui.label(RichText::new(lesson.title).size(t::TYPE_TITLE).strong().color(t::text()));
                            t::caption(ui, lesson.summary);
                            ui.add_space(t::SPACE_MD);
                            for (si, step) in lesson.steps.iter().enumerate() {
                                let done = self.rush.academy.is_done(li, si);
                                ui.horizontal(|ui| {
                                    let (r, _) = ui.allocate_exact_size(Vec2::splat(22.0), egui::Sense::hover());
                                    if done {
                                        ui.painter().circle_filled(r.center(), 10.0, t::success());
                                        rustudio_engine::ti::paint(ui.painter(), r.shrink(5.0), "check", egui::Color32::WHITE);
                                    } else {
                                        ui.painter().circle_stroke(r.center(), 9.5, egui::Stroke::new(1.5, t::border()));
                                        ui.painter().text(r.center(), Align2::CENTER_CENTER, format!("{}", si + 1), egui::FontId::proportional(11.0), t::text_dim());
                                    }
                                    ui.vertical(|ui| {
                                        ui.label(RichText::new(step.text).size(t::TYPE_BODY).color(if done { t::text_dim() } else { t::text() }));
                                        ui.label(RichText::new(step.hint).size(t::TYPE_CAPTION).color(t::text_dim()));
                                    });
                                    if !done && step.check == Check::Manual {
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            if ui.add(t::secondary_button("Done").min_size(Vec2::new(64.0, 36.0))).clicked() {
                                                self.rush.academy.mark(li, si);
                                            }
                                        });
                                    }
                                });
                                ui.add_space(t::SPACE_SM);
                            }
                            ui.add_space(t::SPACE_MD);
                            ui.horizontal(|ui| {
                                if ui.add(t::primary_button("Follow along in the editor")).clicked() {
                                    start_lesson = Some(li);
                                }
                                if ui.add(t::secondary_button("Reset")).clicked() {
                                    self.rush.academy.reset(li);
                                }
                            });
                        }
                    }
                });
            });
        if !open {
            self.rush.academy.open = false;
        }
        if let Some(li) = start_lesson {
            self.rush.academy.active = Some(li);
            self.rush.academy.part_baseline = None;
            self.rush.academy.coach_collapsed = false;
            self.rush.academy.open = false;
        }
        if replay_intro {
            self.rush.academy.open = false;
            self.rush.onboarding.open();
        }
    }

    /// The floating coach card for the active lesson (non-blocking).
    pub(crate) fn rush_coach_ui(&mut self, ctx: &egui::Context) {
        let Some(li) = self.rush.academy.active else { return };
        if self.rush.academy.open || self.rush.onboarding.visible {
            return;
        }
        let lesson = &LESSONS[li];
        let next = self.rush.academy.first_open_step(li);
        let (done, total) = self.rush.academy.progress(li);
        let screen = ctx.content_rect();
        let landscape = screen.width() > screen.height();
        let w = (screen.width() - 24.0).min(if landscape { 360.0 } else { 320.0 });
        let mut close = false;
        let mut mark: Option<usize> = None;
        egui::Area::new(egui::Id::new("rush_coach"))
            .order(egui::Order::Foreground)
            // Landscape: bottom centre (the joystick sits bottom-left and the
            // altitude pad / panels dock on the right). Portrait: under the
            // tools bar, clear of the bottom panels dock.
            .anchor(
                if landscape { Align2::CENTER_BOTTOM } else { Align2::CENTER_TOP },
                if landscape { Vec2::new(0.0, -14.0) } else { Vec2::new(0.0, 104.0) },
            )
            .show(ctx, |ui| {
                egui::Frame::new()
                    .fill(t::surface())
                    .stroke(egui::Stroke::new(1.0, t::accent().gamma_multiply(0.6)))
                    .corner_radius(t::radius(t::RADIUS_MD))
                    .inner_margin(egui::Margin::same(t::SPACE_MD as i8))
                    .show(ui, |ui| {
                        ui.set_width(w);
                        ui.horizontal(|ui| {
                            let (ir, _) = ui.allocate_exact_size(Vec2::splat(16.0), egui::Sense::hover());
                            rustudio_engine::ti::paint(ui.painter(), ir, "school", t::accent());
                            ui.label(RichText::new(format!("{} · {done}/{total}", lesson.title)).size(t::TYPE_LABEL).strong().color(t::text()));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.add(egui::Button::new(RichText::new("✕").color(t::text_dim())).frame(false).min_size(Vec2::splat(32.0))).clicked() {
                                    close = true;
                                }
                                let label = if self.rush.academy.coach_collapsed { "Show" } else { "Hide" };
                                if ui.add(egui::Button::new(RichText::new(label).size(t::TYPE_CAPTION).color(t::text_dim())).frame(false).min_size(Vec2::new(40.0, 32.0))).clicked() {
                                    self.rush.academy.coach_collapsed = !self.rush.academy.coach_collapsed;
                                }
                            });
                        });
                        if self.rush.academy.coach_collapsed {
                            return;
                        }
                        match next {
                            Some(si) => {
                                let step = &lesson.steps[si];
                                ui.label(RichText::new(step.text).size(t::TYPE_BODY).color(t::text()));
                                ui.label(RichText::new(step.hint).size(t::TYPE_CAPTION).color(t::text_dim()));
                                if step.check == Check::Manual {
                                    if ui.add(t::secondary_button("Done").min_size(Vec2::new(72.0, 36.0))).clicked() {
                                        mark = Some(si);
                                    }
                                } else {
                                    t::caption(ui, "This step ticks itself when you do it.");
                                }
                            }
                            None => {
                                ui.label(RichText::new("Lesson complete. Nice work!").size(t::TYPE_BODY).strong().color(t::success()));
                            }
                        }
                    });
            });
        if let Some(si) = mark {
            self.rush.academy.mark(li, si);
        }
        if close {
            self.rush.academy.active = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lessons_cover_the_spec_topics() {
        let ids: Vec<_> = LESSONS.iter().map(|l| l.id).collect();
        for needed in ["first_game", "viewport", "obby", "scripts", "collectibles", "simulator", "publishing", "performance"] {
            assert!(ids.contains(&needed), "missing lesson {needed}");
        }
        for l in LESSONS {
            assert!(!l.steps.is_empty());
        }
    }

    #[test]
    fn first_game_lesson_is_fully_auto_checked() {
        assert!(LESSONS[0].steps.iter().all(|s| s.check != Check::Manual));
    }
}
