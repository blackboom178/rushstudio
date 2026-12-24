//! First-run introduction: four pages, skippable at any point, shown
//! once (the flag is saved locally) and reopenable from Settings or Rush
//! Academy ("Replay introduction").

use egui::{pos2, vec2, Align2, Id, Rect, Sense, Vec2};
use serde_json::Value;

use super::kit::{self, W};
use super::motion::{self, Spring};
use super::tokens as t;
use super::{count, EditorMode, RushTemplate};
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

/// Title and body of each page.
const WORDS: [(&str, &str); PAGES] = [
    ("Make games on your phone", "Build worlds, add gameplay and press Play. Your games open in Roblox Studio too."),
    ("Build with your fingers", "Five moves are all you need."),
    ("Easy or Pro", "Same project, two ways to work. Switch whenever you like."),
    ("Pick your first game", "It opens ready to play. Then change anything."),
];

const GESTURES: [(&str, &str, &str); 5] = [
    ("hand-click", "Tap", "Select something"),
    ("rotate-360", "Drag", "Look around"),
    ("arrows-move", "Two fingers", "Slide the view"),
    ("zoom-in", "Pinch", "Go closer or further"),
    ("hand-finger", "Hold", "Copy, delete and more"),
];

const STARTS: [RushTemplate; 4] = [RushTemplate::Obby, RushTemplate::Tycoon, RushTemplate::Racing, RushTemplate::Baseplate];

fn page_id() -> Id {
    Id::new("rush_onboarding_page")
}

impl Editor {
    /// Full-screen pages that follow the finger, and can be caught mid-way.
    pub(crate) fn rush_onboarding_ui(&mut self, ctx: &egui::Context) {
        let show = motion::spring_from(ctx, Id::new("rush_onboarding_show"), 0.0, if self.rush.onboarding.visible { 1.0 } else { 0.0 }, Spring::MOVE);
        if show < 0.004 {
            // Next time it starts on its first page. (Only when it isn't there:
            // handing a spring over asks for another frame, and this runs on
            // every frame of the app.)
            if motion::now(ctx, page_id()).is_some_and(|m| m.x != 0.0 || m.v != 0.0) {
                motion::hand_off(ctx, page_id(), 0.0, 0.0);
            }
            return;
        }
        let screen = ctx.content_rect();
        let mut close = false;
        let mut start: Option<RushTemplate> = None;
        egui::Area::new(Id::new("rush_onboarding")).order(egui::Order::Foreground).fixed_pos(screen.min).constrain(false).interactable(self.rush.onboarding.visible).show(ctx, |ui| {
            ui.set_clip_rect(screen);
            ui.multiply_opacity(show.clamp(0.0, 1.0));
            let (_, bg) = ui.allocate_exact_size(screen.size(), Sense::click_and_drag());
            ui.painter().rect_filled(screen, 0, t::bg());
            let ins = crate::android_bridge::safe_insets_for(ctx);
            let safe = Rect::from_min_max(pos2(screen.left() + ins[0], screen.top() + ins[1].max(8.0)), pos2(screen.right() - ins[2], screen.bottom() - ins[3].max(12.0)));
            let wide = safe.width() > safe.height() * 1.15;

            // The pages sit side by side; `x` is where we are between them.
            let w = screen.width();
            let last = (PAGES - 1) as f32;
            let mut x = if bg.dragged() {
                motion::now(ctx, page_id()).map_or(self.rush.onboarding.page as f32, |m| m.x)
            } else {
                motion::spring_from(ctx, page_id(), 0.0, self.rush.onboarding.page as f32, Spring::MOVE)
            };
            if bg.dragged() {
                let v = -ctx.input(|i| i.pointer.velocity().x) / w;
                x -= bg.drag_delta().x / w * if (x < 0.0 && bg.drag_delta().x > 0.0) || (x > last && bg.drag_delta().x < 0.0) { 0.35 } else { 1.0 };
                motion::hand_off(ctx, page_id(), x, v);
            }
            if bg.drag_stopped() {
                let v = motion::now(ctx, page_id()).map_or(0.0, |m| m.v);
                let here = self.rush.onboarding.page as f32;
                let to = (x + motion::project(v * w) / w).round().clamp(here - 1.0, here + 1.0).clamp(0.0, last);
                if to as usize != self.rush.onboarding.page {
                    crate::android_bridge::haptic(crate::android_bridge::HapticKind::Tick);
                }
                self.rush.onboarding.page = to as usize;
            }

            let foot = if wide { 60.0 } else { 112.0 };
            // Said here, before anything is counted.
            let tell = count::must_tell();
            for page in 0..PAGES {
                let dx = (page as f32 - x) * w;
                if dx.abs() > w - 1.0 {
                    continue;
                }
                let area = Rect::from_min_max(pos2(safe.left(), safe.top() + if wide { 14.0 } else { 52.0 }), pos2(safe.right(), safe.bottom() - foot)).translate(vec2(dx, 0.0));
                let near = 1.0 - (page as f32 - x).abs().min(1.0);
                let mut u = ui.new_child(egui::UiBuilder::new().id_salt(("rush_onboarding_page", page)).max_rect(area));
                u.set_clip_rect(screen);
                u.multiply_opacity(near.powf(0.7));
                let (title, body) = WORDS[page];
                // Picture over words in portrait, beside them in landscape.
                let (art, words) = if wide {
                    let m = area.left() + area.width() * 0.52;
                    (Rect::from_min_max(area.min + vec2(24.0, 6.0), pos2(m, area.bottom() - 6.0)), Rect::from_min_max(pos2(m + 28.0, area.top()), pos2(area.right() - 28.0, area.bottom())))
                } else {
                    let h = if area.width() < 390.0 { 124.0 } else { 112.0 } + if tell && page + 1 == PAGES { 34.0 } else { 0.0 };
                    (Rect::from_min_max(area.min + vec2(20.0, 4.0), pos2(area.right() - 20.0, area.bottom() - h)), Rect::from_min_max(pos2(area.left() + 28.0, area.bottom() - h), pos2(area.right() - 28.0, area.bottom())))
                };
                let art = Rect::from_center_size(art.center(), vec2(art.width().min(460.0), art.height().min(if wide { 420.0 } else { 520.0 })));
                match page {
                    0 => hero(&u, art, page as f32 - x),
                    1 => gestures(&u, art),
                    2 => {
                        if let Some(m) = self.mode_cards(&mut u, art) {
                            self.rush_set_mode(m);
                        }
                    }
                    _ => {
                        if let Some(tpl) = starts(&mut u, art) {
                            start = Some(tpl);
                        }
                    }
                }
                let p = u.painter();
                let size = if wide { 27.0 } else { (29.0 * words.width() / 370.0).clamp(23.0, 29.0) };
                let ax = if wide { words.left() } else { words.center().x };
                let lay = if wide { kit::galley } else { kit::galley_centred };
                let tg = lay(p, title, size, W::Bold, t::text(), words.width(), 2);
                let bg = lay(p, body, t::TYPE_BODY + 1.0, W::Regular, t::text_dim(), words.width().min(380.0), 4);
                let note = (tell && page + 1 == PAGES).then(|| lay(p, count::SHORT, t::TYPE_CAPTION, W::Regular, t::text_dim(), words.width().min(340.0), 3));
                let total = tg.size().y + 8.0 + bg.size().y + note.as_ref().map_or(0.0, |n| n.size().y + 12.0);
                let top = if wide { words.center().y - total * 0.5 } else { words.top() + 16.0 };
                let (ty, by) = (tg.size().y, bg.size().y);
                for (g, y, c) in [(tg, top, t::text()), (bg, top + ty + 8.0, t::text_dim())] {
                    p.galley(pos2(ax, y), g, c);
                }
                if let Some(n) = note {
                    p.galley(pos2(ax, top + ty + by + 20.0), n, t::text_dim());
                }
            }

            // Skip.
            let sk = Rect::from_min_size(pos2(safe.right() - 84.0, safe.top()), vec2(72.0, 44.0));
            let mut u = ui.new_child(egui::UiBuilder::new().max_rect(sk).layout(egui::Layout::right_to_left(egui::Align::Center)));
            if self.rush.onboarding.page + 1 < PAGES && kit::link(&mut u, "Skip").clicked() {
                close = true;
            }

            // Dots stretch towards the page that is coming.
            let bw = if wide { 190.0 } else { (safe.width() - 40.0).min(420.0) };
            let by = safe.bottom() - 52.0;
            let dots = if wide { pos2(safe.left() + 24.0 + 40.0, by + 25.0) } else { pos2(safe.center().x, by - 24.0) };
            let widths: Vec<f32> = (0..PAGES).map(|i| 7.0 + 15.0 * (1.0 - (i as f32 - x).abs()).clamp(0.0, 1.0)).collect();
            let mut dx = dots.x - (widths.iter().sum::<f32>() + 7.0 * last) * 0.5;
            for wd in widths {
                let r = Rect::from_min_size(pos2(dx, dots.y - 3.5), vec2(wd, 7.0));
                let k = (wd - 7.0) / 15.0;
                ui.painter().rect_filled(r, t::radius(4), egui::Color32::from(egui::lerp(egui::Rgba::from(t::border())..=egui::Rgba::from(t::accent()), k)));
                dx += wd + 7.0;
            }
            let b = if wide { Rect::from_min_size(pos2(safe.right() - 28.0 - bw, by), vec2(bw, 50.0)) } else { Rect::from_min_size(pos2(safe.center().x - bw * 0.5, by), vec2(bw, 52.0)) };
            let mut u = ui.new_child(egui::UiBuilder::new().max_rect(b));
            let end = self.rush.onboarding.page + 1 == PAGES;
            if kit::button_h(&mut u, b.size(), None, if end { "Look around first" } else { "Continue" }, if end { kit::Kind::Quiet } else { kit::Kind::Primary }).clicked() {
                if end {
                    close = true;
                } else {
                    self.rush.onboarding.page += 1;
                }
            }
        });

        if (start.is_some() || close) && self.rush.onboarding.page + 1 == PAGES && count::must_tell() {
            count::told();
        }
        if let Some(tpl) = start {
            self.rush.onboarding.visible = false;
            mark_done();
            self.rush_create(tpl, tpl.name());
            if tpl == RushTemplate::Baseplate {
                self.rush.academy.start_first_game_lesson();
            }
        } else if close {
            self.rush.onboarding.visible = false;
            mark_done();
        }
    }

    /// Two real pictures of the editor; the chosen one is ringed.
    fn mode_cards(&self, ui: &mut egui::Ui, art: Rect) -> Option<EditorMode> {
        let mut out = None;
        let gap = 14.0;
        let h = (art.height() - gap) * 0.5;
        for (i, m) in [EditorMode::Easy, EditorMode::Pro].into_iter().enumerate() {
            let r = Rect::from_min_size(art.min + vec2(0.0, i as f32 * (h + gap)), vec2(art.width(), h));
            let resp = ui.interact(r, ui.id().with(("mode", i)), Sense::click());
            let on = self.rush.mode == m;
            let k = motion::spring(ui.ctx(), ui.id().with(("mode_on", i)), if on { 1.0 } else { 0.0 }, Spring::UI);
            kit::paint_pressable(ui, r, &resp, m.label(), |ui, r, _| {
                let p = ui.painter();
                p.rect_filled(r, t::radius(22), t::surface());
                let pic = Rect::from_min_max(r.min + Vec2::splat(6.0), pos2(r.right() - 6.0, r.bottom() - 56.0));
                crate::start_page::mode_art(p, pic, m);
                kit::text(p, pos2(r.left() + 18.0, r.bottom() - 38.0), Align2::LEFT_CENTER, m.label(), t::TYPE_HEADING, W::Semibold, t::text());
                kit::text_in(p, pos2(r.left() + 18.0, r.bottom() - 18.0), Align2::LEFT_CENTER, m.blurb(), t::TYPE_LABEL, W::Regular, t::text_dim(), r.width() - 70.0);
                let c = pos2(r.right() - 28.0, r.bottom() - 28.0);
                p.circle_stroke(c, 12.0, egui::Stroke::new(1.5, t::border()));
                if k > 0.01 {
                    p.circle_filled(c, 12.5 * k, t::accent());
                    rustudio_engine::ti::paint(p, Rect::from_center_size(c, Vec2::splat(16.0 * k)), "check", t::on_accent());
                    p.rect_stroke(r, t::radius(22), egui::Stroke::new(2.0 * k, t::accent()), egui::StrokeKind::Inside);
                }
            });
            if resp.clicked() {
                crate::android_bridge::haptic(crate::android_bridge::HapticKind::Tick);
                out = Some(m);
            }
        }
        out
    }
}

/// Real pictures of games made here, stacked in depth. The ones behind move
/// less than the front one while the page slides.
fn hero(ui: &egui::Ui, art: Rect, off: f32) {
    let p = ui.painter();
    let shot = |c: egui::Pos2, w: f32, tpl: RushTemplate, k: f32| {
        let r = Rect::from_center_size(c + vec2(off * 60.0 * k, 0.0), vec2(w, w * 0.7));
        p.add(egui::Shadow { offset: [0, 14], blur: 34, spread: 0, color: egui::Color32::from_black_alpha(110) }.as_shape(r, t::radius(22)));
        crate::start_page::picture(p, r, t::radius(22), crate::start_page::template_picture(ui.ctx(), tpl), 0.0);
        p.rect_stroke(r, t::radius(22), egui::Stroke::new(1.0, egui::Color32::from_white_alpha(40)), egui::StrokeKind::Inside);
    };
    let w = art.width().min(art.height() * 1.25) * 1.06;
    let c = art.center();
    shot(c + vec2(-w * 0.17, -w * 0.21), w * 0.62, RushTemplate::Racing, -0.5);
    shot(c + vec2(w * 0.19, -w * 0.10), w * 0.62, RushTemplate::OpenWorld, 0.3);
    shot(c + vec2(-w * 0.02, w * 0.14), w * 0.8, RushTemplate::Tycoon, 1.2);
    let l = Rect::from_center_size(c + vec2(w * 0.33 + off * 110.0, w * 0.36), Vec2::splat((w * 0.24).clamp(56.0, 92.0)));
    crate::icons::paint_logo(p, l);
}

fn gestures(ui: &egui::Ui, art: Rect) {
    let p = ui.painter();
    let n = GESTURES.len() as f32;
    let h = (art.height() / n).min(74.0);
    let top = art.center().y - h * n * 0.5;
    let card = Rect::from_min_size(pos2(art.left(), top), vec2(art.width(), h * n));
    p.rect_filled(card, t::radius(24), t::surface());
    let hues = [t::accent(), t::success(), t::warning(), egui::Color32::from_rgb(56, 178, 214), t::danger()];
    for (i, ((icon, title, what), c)) in GESTURES.into_iter().zip(hues).enumerate() {
        let r = Rect::from_min_size(pos2(card.left(), top + i as f32 * h), vec2(card.width(), h));
        kit::tile(p, Rect::from_center_size(pos2(r.left() + 38.0, r.center().y), Vec2::splat((h - 16.0).min(42.0))), icon, c);
        kit::text(p, pos2(r.left() + 74.0, r.center().y - 10.0), Align2::LEFT_CENTER, title, t::TYPE_HEADING, W::Semibold, t::text());
        kit::text(p, pos2(r.left() + 74.0, r.center().y + 11.0), Align2::LEFT_CENTER, what, t::TYPE_LABEL + 0.5, W::Regular, t::text_dim());
        if i > 0 {
            p.line_segment([pos2(r.left() + 74.0, r.top()), pos2(r.right(), r.top())], egui::Stroke::new(0.75, t::border()));
        }
    }
}

fn starts(ui: &mut egui::Ui, art: Rect) -> Option<RushTemplate> {
    let gap = 12.0;
    let size = vec2((art.width() - gap) * 0.5, ((art.height() - gap) * 0.5).min(art.width() * 0.5));
    let top = art.center().y - size.y - gap * 0.5;
    let mut out = None;
    for (i, tpl) in STARTS.into_iter().enumerate() {
        let r = Rect::from_min_size(pos2(art.left() + (i % 2) as f32 * (size.x + gap), top + (i / 2) as f32 * (size.y + gap)), size);
        let resp = ui.interact(r, ui.id().with(("start", i)), Sense::click());
        kit::paint_pressable(ui, r, &resp, tpl.name(), |ui, r, _| {
            let cr = t::radius(20);
            let img = crate::start_page::template_picture(ui.ctx(), tpl);
            crate::start_page::picture(ui.painter(), r, cr, img, 0.0);
            let p = ui.painter();
            let foot = Rect::from_min_max(pos2(r.left() + 6.0, r.bottom() - 42.0), pos2(r.right() - 6.0, r.bottom() - 6.0));
            kit::glass(p, foot, 14, kit::Glass::Thick);
            kit::text_in(p, foot.center(), Align2::CENTER_CENTER, tpl.name(), t::TYPE_BODY, W::Semibold, t::text(), foot.width() - 16.0);
        });
        if resp.clicked() {
            crate::android_bridge::haptic(crate::android_bridge::HapticKind::Click);
            out = Some(tpl);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icons_exist() {
        for (i, _, _) in GESTURES {
            assert!(rustudio_engine::ti::has(i), "{i}");
        }
    }
}
