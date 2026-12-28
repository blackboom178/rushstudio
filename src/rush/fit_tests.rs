//! Every dialog in `show.rs`, on small, large, sideways and zoomed phones:
//! no window past the edge of the screen, and no words cut off.

use crate::app::{Harness, RustudioApp};
use egui::{Rect, Shape, Vec2, pos2, vec2};

/// Portrait, a small phone, the largest text size, a tall one, sideways, a tablet.
pub(crate) const PHONES: [(&str, Vec2); 6] = [
    ("phone", vec2(360.0, 780.0)),
    ("small", vec2(320.0, 568.0)),
    ("big text", vec2(277.0, 600.0)),
    ("tall", vec2(412.0, 892.0)),
    ("sideways", vec2(780.0, 360.0)),
    ("tablet", vec2(800.0, 1200.0)),
];

fn texts<'a>(s: &'a Shape, out: &mut Vec<&'a egui::epaint::TextShape>) {
    match s {
        Shape::Text(t) => out.push(t),
        Shape::Vec(v) => v.iter().for_each(|s| texts(s, out)),
        _ => {}
    }
}

/// Words that show, but not to their end. (Icons and lines being edited aside.)
pub(crate) fn cut_off(out: &egui::FullOutput, screen: Rect) -> Vec<String> {
    let mut found = Vec::new();
    for c in &out.shapes {
        let mut all = Vec::new();
        texts(&c.shape, &mut all);
        let clip = c.clip_rect.intersect(screen);
        for t in all {
            let r = t.visual_bounding_rect();
            let words = t.galley.text();
            // A line being typed in scrolls, and so do these rows of tabs and of games.
            if !t.galley.job.break_on_newline || ["More", "Communication", "Monetization", "Physics & Character", "Shared with Me", "Group Experiences", "My Experiences", "Module 0", "Local 0", "Drivable karts, Lap counter, Gates in order", "The Manor", "A monster that hunts, Hidden keys, Hiding places", "Battle Arena", "Rounds, Three weapons, Computer knights"].contains(&words) || words.starts_with("-- ") || words.contains("no wgpu device") || words.chars().filter(|c| c.is_alphanumeric()).count() < 2 || t.opacity_factor < 0.05 || t.fallback_color.a() == 0 && t.override_text_color.is_some_and(|c| c.a() == 0) {
                continue;
            }
            let seen = r.intersect(clip);
            if !seen.is_positive() || seen.height() < r.height().min(8.0) || seen.width() < 1.0 {
                continue;
            }
            let (left, right) = (clip.left() - r.left(), r.right() - clip.right());
            let slack = if screen.width() < 300.0 { 6.0 } else { 2.5 };
            if left > slack || right > slack {
                found.push(format!("{:?} is cut by {:.0} at {:.0?}", words.chars().take(46).collect::<String>(), left.max(right), r));
            }
        }
    }
    found.dedup();
    found
}

/// Words drawn over other words. What lies under a window or a panel is
/// covered, and doesn't count.
pub(crate) fn on_top(out: &egui::FullOutput, screen: Rect) -> Vec<String> {
    enum Item {
        Words(Rect, String),
        Cover(Rect),
    }
    fn walk(s: &Shape, clip: Rect, out: &mut Vec<Item>) {
        match s {
            Shape::Vec(v) => v.iter().for_each(|s| walk(s, clip, out)),
            Shape::Rect(r) if r.fill.a() > 200 && r.rect.width() > 150.0 && r.rect.height() > 60.0 => out.push(Item::Cover(r.rect.intersect(clip))),
            Shape::Text(t) if t.opacity_factor > 0.05 => {
                let words = t.galley.text();
                if words.chars().filter(|c| c.is_alphanumeric()).count() > 1 && t.galley.job.break_on_newline {
                    for row in &t.galley.rows {
                        let r = row.rect_without_leading_space().translate(t.pos.to_vec2()).intersect(clip);
                        if r.width() > 4.0 && r.height() > 4.0 {
                            out.push(Item::Words(r, words.chars().take(40).collect()));
                        }
                    }
                }
            }
            _ => {}
        }
    }
    let mut items = Vec::new();
    out.shapes.iter().for_each(|c| walk(&c.shape, c.clip_rect.intersect(screen), &mut items));
    let mut found = Vec::new();
    for (i, late) in items.iter().enumerate() {
        let Item::Words(b, late) = late else { continue };
        let mut covers: Vec<Rect> = Vec::new();
        for early in items[..i].iter().rev() {
            match early {
                Item::Cover(r) => covers.push(*r),
                Item::Words(a, early) => {
                    let both = a.shrink2(vec2(1.0, 3.0)).intersect(b.expand2(vec2(1.0, -3.0)));
                    if early != late && (late.as_str(), early.as_str()) != ("Done", "Skip") && both.width() > 2.0 && both.height() > 2.0 && !covers.iter().any(|c| c.contains_rect(both)) {
                        found.push(format!("{late:?} is drawn over {early:?} at {both:.0?}"));
                    }
                }
            }
        }
    }
    found.dedup();
    found
}

/// Every word on the screen, to tell whether something opened.
pub(crate) fn words(out: &egui::FullOutput) -> std::collections::HashSet<String> {
    let mut all = Vec::new();
    out.shapes.iter().for_each(|c| texts(&c.shape, &mut all));
    all.iter().map(|t| t.galley.text().to_string()).collect()
}

/// Windows and dialogs that reach past the screen.
pub(crate) fn outside(ctx: &egui::Context, screen: Rect) -> Vec<String> {
    let layers: Vec<egui::LayerId> = ctx.memory(|m| m.areas().visible_layer_ids().into_iter().collect());
    let mut found = Vec::new();
    for l in layers {
        let Some((narrow, scroll, scale)) = egui::containers::fit::how_it_fits(ctx, l.id) else { continue };
        let Some(r) = ctx.memory(|m| m.area_rect(l.id)) else { continue };
        let r = egui::containers::fit::transform_of(ctx, l) * r;
        if !screen.expand(1.5).contains_rect(r) {
            found.push(format!("a window at {r:.0?} (rows break: {narrow}, scrolls: {scroll}, size: {scale:.2})"));
        } else if scale < if screen.width() < 300.0 { 0.8 } else { 0.95 } {
            found.push(format!("a window drawn at {scale:.2} of its size"));
            // What makes it so wide.
            let room = (screen.width() - 14.0) / scale;
            let mut wide: Vec<String> = ctx.viewport(|v| v.prev_pass.widgets.get_layer(l).filter(|w| w.rect.width() > room - 30.0 || w.rect.right() > screen.center().x + room * 0.5 - 24.0).map(|w| format!("{:.0?}", w.rect)).collect());
            wide.dedup();
            found.push(format!("wide: {}", wide.into_iter().take(9).collect::<Vec<_>>().join(" ")));
        }
    }
    found
}

pub(crate) struct Phone {
    pub ctx: egui::Context,
    pub app: RustudioApp,
    size: Vec2,
    time: f64,
}

impl Phone {
    pub fn new(size: Vec2, home: bool) -> Self {
        let ctx = egui::Context::default();
        let mut harness = Harness::test_empty();
        harness.no_plugins = true;
        harness.no_addons = true;
        harness.run.no_ui = false;
        let mut app = RustudioApp::new_in(&ctx, None, None, None, harness, false);
        app.ed.new_place();
        app.ed.ui.setup_open = false;
        app.ed.start.visible = home;
        app.ed.start.doc_id = app.ed.game.doc.id;
        crate::rush::kit::install(&ctx, None);
        Self { ctx, app, size, time: 0.0 }
    }
    pub fn screen(&self) -> Rect {
        Rect::from_min_size(pos2(0.0, 0.0), self.size)
    }
    pub fn frame(&mut self, events: Vec<egui::Event>, time: f64) -> egui::FullOutput {
        let raw = egui::RawInput { screen_rect: Some(self.screen()), events, time: Some(time), ..Default::default() };
        let (ctx, app) = (self.ctx.clone(), &mut self.app);
        let mut out = ctx.run_ui(raw, |ui| app.frame(ui));
        out.textures_delta.clear();
        out
    }
    /// The screen once everything has come to rest.
    pub fn settle(&mut self) -> egui::FullOutput {
        for _ in 0..10 {
            self.time += 0.12;
            self.frame(vec![], self.time);
        }
        self.time += 2.0;
        self.frame(vec![], self.time)
    }
}

/// One part of the dialogs, so that they can be checked side by side.
fn check(names: &[&str], part: usize, parts: usize) {
    let _mode = rustudio_core::rustudio_settings::override_ui_mode_for_thread(Some(true), Some(true));
    let only = std::env::var("RUSH_ONLY").ok();
    let mut bad = Vec::new();
    for what in names.iter().skip(part).step_by(parts) {
        if only.as_ref().is_some_and(|o| !o.split(',').any(|o| o == *what)) {
            continue;
        }
        let start = std::time::Instant::now();
        // What a plugin asks is kept for the whole app, so nothing else looks meanwhile.
        static ASKS: std::sync::RwLock<()> = std::sync::RwLock::new(());
        let (_alone, _others) = if what.starts_with("plugin-") { (ASKS.write().ok(), None) } else { (None, ASKS.read().ok()) };
        for (n, (phone, size)) in PHONES.into_iter().enumerate() {
            // Over the home screen on some, over the editor on the others.
            let home = if what.starts_with("home-") || ["opening", "toast"].contains(what) { true } else { n % 2 == 0 && !["easy-", "pro-", "find", "toolbox", "avatar", "play-"].iter().any(|s| what.starts_with(s)) };
            let mut p = Phone::new(size, home);
            let before = words(&p.settle());
            assert!(p.app.ed.rush_show(what), "{what} isn't known");
            let out = if *what == "toast" { p.frame(vec![], p.time + 0.4); p.frame(vec![], p.time + 0.8) } else { p.settle() };
            let new: Vec<_> = words(&out).difference(&before).cloned().collect();
            if std::env::var("RUSH_DUMP").is_ok_and(|p| p == phone) {
                let l = p.ctx.memory(|m| m.areas().visible_layer_ids().into_iter().find(|l| egui::containers::fit::how_it_fits(&p.ctx, l.id).is_some()));
                if let Some(l) = l {
                    println!("FIT {:?}", egui::containers::fit::how_it_fits(&p.ctx, l.id));
                    p.ctx.viewport(|v| v.prev_pass.widgets.get_layer(l).for_each(|w| println!("  W {:.0?} {:?}", w.rect, v.prev_pass.widgets.info(w.id).map(|i| (i.typ, i.label.clone())))));
                }
            }
            if n == 0 {
                println!("OPENED {what}: {:?} OVER {:?}", new.iter().take(5).collect::<Vec<_>>(), before.iter().take(12).collect::<Vec<_>>());
            }
            if new.is_empty() && !["home-Home", "easy-editor"].contains(what) {
                bad.push(format!("{what} on {phone}: nothing opened"));
            }
            let screen = p.screen();
            let mut all = outside(&p.ctx, screen);
            // (The profiler draws a chart: words end where their bar does. A note is see-through.)
            if !what.ends_with("Profiler") && *what != "toast" {
                all.extend(cut_off(&out, screen));
                all.extend(on_top(&out, screen));
            }
            if !all.is_empty() {
                bad.push(format!("{what} on {phone}{}:\n    {}", if home { "" } else { ", in the editor" }, all.join("\n    ")));
            }
        }
        if let Ok(mut g) = crate::plugin_store::permissions::global().lock() {
            if _alone.is_some() {
                g.prompts.clear();
            }
        }
        println!("LOOKED {what} {:.1}s", start.elapsed().as_secs_f32());
    }
    for b in &bad {
        println!("BAD {b}");
    }
    assert!(bad.is_empty(), "{} don't fit", bad.len());
}

#[test]
fn every_dialog_fits_every_phone_1() {
    check(super::show::ALL, 0, 4);
}
#[test]
fn every_dialog_fits_every_phone_2() {
    check(super::show::ALL, 1, 4);
}
#[test]
fn every_dialog_fits_every_phone_3() {
    check(super::show::ALL, 2, 4);
}
#[test]
fn every_dialog_fits_every_phone_4() {
    check(super::show::ALL, 3, 4);
}

fn screens(part: usize) {
    let all = super::show::screens();
    check(&all.iter().map(String::as_str).collect::<Vec<_>>(), part, 4);
}
#[test]
fn every_screen_fits_every_phone_1() {
    screens(0);
}
#[test]
fn every_screen_fits_every_phone_2() {
    screens(1);
}
#[test]
fn every_screen_fits_every_phone_3() {
    screens(2);
}
#[test]
fn every_screen_fits_every_phone_4() {
    screens(3);
}

#[test]
fn the_update_screen_fits_every_phone() {
    let _mode = rustudio_core::rustudio_settings::override_ui_mode_for_thread(Some(true), Some(true));
    let r = super::update::sample();
    let mut bad = Vec::new();
    for (phone, size) in PHONES {
        let mut p = Phone::new(size, true);
        p.settle();
        let (ctx, screen) = (p.ctx.clone(), p.screen());
        let mut out = None;
        for i in 0..12 {
            let raw = egui::RawInput { screen_rect: Some(screen), time: Some(10.0 + i as f64 * 0.12), ..Default::default() };
            let ed = &mut p.app.ed;
            out = Some(ctx.run_ui(raw, |ui| ed.rush_required_ui(ui, &r, screen, 24.0)));
        }
        let out = out.unwrap();
        assert!(words(&out).contains("Time to update"));
        let mut all = cut_off(&out, screen);
        all.extend(on_top(&out, screen));
        if !all.is_empty() {
            bad.push(format!("{phone}: {}", all.join("\n    ")));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// The tools beside the game never lie over an open panel.
#[test]
fn tools_and_panels_share_the_screen() {
    let _mode = rustudio_core::rustudio_settings::override_ui_mode_for_thread(Some(true), Some(true));
    for size in [vec2(360.0, 780.0), vec2(360.0, 800.0), vec2(400.0, 888.0), vec2(412.0, 892.0), vec2(320.0, 568.0), vec2(360.0, 640.0), vec2(800.0, 1200.0)] {
        for what in ["pro-panel-Properties", "pro-panel-Explorer", "pro-panel-Scripts"] {
            let mut p = Phone::new(size, false);
            p.settle();
            assert!(p.app.ed.rush_show(what));
            p.settle();
            let panel = p.app.ed.mobile_ui.widget_rects["mobile_drawer_sheet"];
            // (Drawn in this pass, or else they are away.)
            let tools = p.ctx.memory(|m| {
                let id = egui::Id::new(("rush_bar", "palette"));
                m.areas().visible_layer_ids().iter().any(|l| l.id == id).then(|| m.area_rect(id)).flatten()
            });
            if let Some(t) = tools {
                assert!(!t.intersects(panel), "{what} on {size}: tools {t:.0?} lie over the panel {panel:.0?}");
            }
        }
    }
}
