//! The game check: looks a game over before it goes to Roblox and says, in
//! plain words, what is broken, why it matters and what to do about it.
//! Nothing here stops anyone from publishing.

use egui::{pos2, vec2, Align2, Rect, Sense, Ui, Vec2};
use glam::Vec3;
use rbx_dom_weak::types::{Attributes, Ref, Variant};
use rbx_dom_weak::{ustr, InstanceBuilder};
use rustudio_core::doc::{self, Document};
use rustudio_engine::ti;

use super::behaviors::{self, attr_string, Value};
use super::kit::{self, Kind, W};
use super::{tokens as t, EditorMode};
use crate::android_bridge::{haptic, HapticKind};
use crate::app::Editor;
use crate::mobile_ui::ActionToastTone;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Level {
    /// Players will notice something broken.
    Broken,
    /// It works, but probably not the way it was meant.
    Look,
    /// Worth knowing.
    Tip,
}

/// What one tap can do about it.
#[derive(Clone, PartialEq, Debug)]
pub enum Fix {
    AddSpawn,
    Anchor(Vec<Ref>),
    Remove(Vec<Ref>),
    /// Moves scripts for the player's own device to where they run.
    ToPlayers(Vec<Ref>),
}

#[derive(Clone, PartialEq, Debug)]
pub struct Finding {
    pub level: Level,
    pub title: String,
    /// Why it matters and what to do.
    pub words: String,
    /// What to show in the game.
    pub at: Option<Ref>,
    pub fix: Option<(&'static str, Fix)>,
}

#[derive(Clone, Default, Debug)]
pub struct Report {
    pub found: Vec<Finding>,
    pub parts: usize,
    pub scripts: usize,
    /// Scripts left unread because the game has so many.
    pub unread: usize,
}

const MANY_PARTS: usize = 8_000;
const TOO_MANY_PARTS: usize = 20_000;
const MANY_LIGHTS: usize = 60;
const MANY_EFFECTS: usize = 60;
const MOST_LETTERS: usize = 6_000_000; // of scripts read in one check

fn attrs(i: &rbx_dom_weak::Instance) -> Option<&Attributes> {
    match i.properties.get(&ustr("Attributes")) {
        Some(Variant::Attributes(a)) => Some(a),
        _ => None,
    }
}
fn text(a: &Attributes, k: &str) -> String {
    a.get(k).and_then(attr_string).unwrap_or_default()
}
fn on(d: &Document, r: Ref, prop: &str, or: bool) -> bool {
    match d.prop(r, prop) {
        Some(Variant::Bool(b)) => b,
        _ => or,
    }
}
fn source(i: &rbx_dom_weak::Instance) -> &str {
    match i.properties.get(&ustr("Source")) {
        Some(Variant::String(s)) => s,
        _ => "",
    }
}

/// The compiler's message, without its own file name: (line, words).
fn syntax(src: &str) -> Option<(u32, String)> {
    let e = mlua::chunk::Compiler::new().compile(src).err()?.to_string();
    // [string "?"]:12: Expected ... / :12: Expected ...
    let mut parts = e.split(':').skip_while(|p| p.trim().parse::<u32>().is_err());
    let line = parts.next().and_then(|n| n.trim().parse().ok()).unwrap_or(1);
    let words = parts.collect::<Vec<_>>().join(":");
    let words = words.trim();
    Some((line, if words.is_empty() { e.clone() } else { words.to_string() }))
}

/// Code without its comments and strings, for the few words looked for below.
fn bare(src: &str) -> String {
    let mut out = String::with_capacity(src.len());
    let mut it = src.chars().peekable();
    while let Some(c) = it.next() {
        match c {
            '-' if it.peek() == Some(&'-') => {
                it.next();
                // Long comments too: --[[ ... ]]
                let long = it.peek() == Some(&'[');
                let mut last = ' ';
                for c in it.by_ref() {
                    if (long && c == ']' && last == ']') || (!long && c == '\n') {
                        break;
                    }
                    last = c;
                }
                out.push('\n');
            }
            '"' | '\'' => {
                let mut esc = false;
                for x in it.by_ref() {
                    if x == '\n' || (x == c && !esc) {
                        break;
                    }
                    esc = x == '\\' && !esc;
                }
                out.push_str("\"\"");
            }
            _ => out.push(c),
        }
    }
    out
}

fn many(n: usize, one: &str, more: &str) -> String {
    if n == 1 {
        format!("1 {one}")
    } else {
        format!("{n} {more}")
    }
}

/// Something in the game that sells for Robux.
pub(super) struct ForSale {
    pub name: String,
    /// It has its number from Roblox.
    pub number: bool,
    pub kind: &'static str,
    /// What a player loses when they leave a game without "Save progress".
    pub kept: bool,
    pub part: Ref,
}

pub(super) fn for_sale(d: &Document) -> Vec<ForSale> {
    let mut out: Vec<ForSale> = Vec::new();
    for i in d.dom.descendants().filter(|i| i.class == "Script") {
        let Some((b, a)) = attrs(i).and_then(|a| Some((behaviors::kind_of(a)?, a))) else { continue };
        let v = b.read(a);
        let Some(name) = behaviors::sells_as(b, &v) else { continue };
        let kept = b.id == "robux_item" && matches!(v.get("Gives"), Some(Value::Text(s)) if s == "Coins" || s == "Skip a stage");
        out.push(ForSale { name, number: behaviors::sale_number(b, &v).is_some(), kind: b.id, kept, part: i.parent() });
    }
    out
}

/// Looks the whole game over.
pub fn check(d: &Document) -> Report {
    let mut out = Report::default();
    let Some(ws) = d.workspace() else { return out };
    let mut add = |level, title: String, words: String, at: Option<Ref>, fix: Option<(&'static str, Fix)>| out.found.push(Finding { level, title, words, at, fix });
    let name = |r: Ref| d.dom.get_by_ref(r).map(|i| i.name.clone()).unwrap_or_default();

    let screens = super::screens::outline(d);
    let screen_names: Vec<&str> = screens.iter().map(|s| s.name.as_str()).collect();

    // ── One walk over everything ──
    let mut jointed = rustc_hash::FxHashSet::default();
    let mut names = rustc_hash::FxHashSet::default();
    let mut people = rustc_hash::FxHashSet::default();
    let (mut scripts, mut loose, mut spawns) = (Vec::new(), Vec::new(), Vec::new());
    let (mut parts, mut lights, mut effects) = (0usize, 0usize, 0usize);
    let mut lowest: Vec<Ref> = Vec::new();
    let floor = match d.prop(ws, "FallenPartsDestroyHeight") {
        Some(Variant::Float32(v)) => v,
        _ => -500.0,
    };
    let mut saves: Vec<Ref> = Vec::new();
    // (instance, inside Workspace, inside something that moves by itself)
    let mut stack: Vec<(Ref, bool, bool)> = d.dom.root().children().iter().map(|&r| (r, r == ws, false)).collect();
    while let Some((r, inside, moves)) = stack.pop() {
        let Some(i) = d.dom.get_by_ref(r) else { continue };
        let class = i.class.as_str();
        let mut moves = moves || matches!(class, "Tool" | "Accessory" | "Hat" | "Backpack");
        if class == "Model" {
            moves |= i.children().iter().any(|&c| d.dom.get_by_ref(c).is_some_and(|c| matches!(c.class.as_str(), "Humanoid" | "AnimationController" | "VehicleSeat")));
        }
        for p in ["Part0", "Part1"] {
            if let Some(Variant::Ref(x)) = i.properties.get(&ustr(p)) {
                jointed.insert(*x);
            }
        }
        for p in ["Attachment0", "Attachment1"] {
            if let Some(Variant::Ref(x)) = i.properties.get(&ustr(p)) {
                jointed.insert(d.dom.get_by_ref(*x).map_or(*x, |a| a.parent()));
            }
        }
        if inside && r != ws {
            names.insert(i.name.as_str());
        }
        match class {
            "Script" | "LocalScript" | "ModuleScript" => {
                scripts.push((r, inside));
                if let Some(a) = attrs(i) {
                    match text(a, behaviors::ATTR_KIND).as_str() {
                        "talking_character" => {
                            people.insert(text(a, "CharacterName"));
                        }
                        "save_progress" => saves.push(r),
                        _ => {}
                    }
                }
            }
            "PointLight" | "SpotLight" | "SurfaceLight" if inside => lights += usize::from(on(d, r, "Enabled", true)),
            "ParticleEmitter" | "Fire" | "Smoke" | "Sparkles" | "Trail" | "Beam" if inside => effects += usize::from(on(d, r, "Enabled", true)),
            "Terrain" => {}
            _ if inside && doc::is_a(class, "BasePart") => {
                parts += 1;
                if class == "SpawnLocation" {
                    spawns.push(r);
                }
                if !moves && !on(d, r, "Anchored", false) {
                    loose.push(r);
                }
                if doc::xform_of(d, r).is_some_and(|x| x.pos.y < floor) {
                    lowest.push(r);
                }
            }
            _ => {}
        }
        stack.extend(i.children().iter().map(|&c| (c, inside, moves)));
    }

    // ── Where players start ──
    let open: Vec<Ref> = spawns.iter().copied().filter(|&r| on(d, r, "Enabled", true)).collect();
    if open.is_empty() {
        let words = if spawns.is_empty() { "Players would appear in the middle of the map, maybe in the air or inside something. Add a spawn point and put it where they should start." } else { "There is one, but it's switched off. Turn on Enabled in its properties, or add another." };
        add(Level::Broken, "No spawn point".into(), words.into(), spawns.first().copied(), Some(("Add one", Fix::AddSpawn)));
    }

    // ── Scripts ──
    let mut read = 0usize;
    let mut unread = 0usize;
    let mut wrong_home = Vec::new();
    let mut outside = Vec::new();
    for &(r, inside) in &scripts {
        let Some(i) = d.dom.get_by_ref(r) else { continue };
        let src = source(i);
        read += src.len();
        if read > MOST_LETTERS {
            unread += 1;
            continue;
        }
        let made = attrs(i).and_then(behaviors::kind_of);
        if let Some((line, words)) = syntax(src) {
            let words = format!("Line {line}: {words}. The script doesn't run at all until this is fixed.");
            add(Level::Broken, format!("\"{}\" has a mistake in its code", i.name), words, Some(r), None);
            continue;
        }
        if made.is_some() {
            continue; // our own code, checked when the app is built
        }
        let class = i.class.as_str();
        let code = bare(src);
        if class != "ModuleScript" && code.contains("while true do") && !["wait", "Wait", "Heartbeat", "Stepped", "yield"].iter().any(|w| code.contains(w)) {
            add(Level::Broken, format!("\"{}\" can freeze the game", i.name), "It has a loop that never pauses. Put task.wait() inside the loop.".into(), Some(r), None);
        }
        let dense: String = code.chars().filter(|c| !c.is_whitespace()).collect();
        if dense.contains("loadstring(") || dense.match_indices("require(").any(|(at, _)| dense[at + 8..].starts_with(|c: char| c.is_ascii_digit())) {
            outside.push(r);
        }
        if class == "LocalScript" && on(d, r, "Enabled", true) && !on(d, r, "Disabled", false) {
            // These only run on a player's device, from a few places.
            let mut up = i.parent();
            let mut home = "";
            let mut tool = false;
            while let Some(p) = d.dom.get_by_ref(up) {
                tool |= p.class.as_str() == "Tool";
                if p.parent() == d.dom.root_ref() {
                    home = p.class.as_str();
                }
                up = p.parent();
            }
            if !tool && (inside || matches!(home, "ServerScriptService" | "ServerStorage")) {
                wrong_home.push(r);
            }
        }
    }
    if !wrong_home.is_empty() {
        let title = match wrong_home.len() {
            1 => "1 player script never starts".into(),
            n => format!("{n} player scripts never start"),
        };
        add(Level::Broken, title, format!("\"{}\" is a LocalScript. Roblox only runs those from the player's own places, not from where it is now.", name(wrong_home[0])), Some(wrong_home[0]), Some(("Move it", Fix::ToPlayers(wrong_home.clone()))));
    }
    if !outside.is_empty() {
        add(Level::Look, format!("{} code from somewhere else", if outside.len() == 1 { "1 script loads".to_string() } else { format!("{} scripts load", outside.len()) }), format!("\"{}\" runs code that isn't in your game, so someone else can change what it does. That's often how free models take over a game. Keep it only if you know who made it.", name(outside[0])), Some(outside[0]), None);
    }

    // ── Robux ──
    let sale = for_sale(d);
    let bare: Vec<&ForSale> = sale.iter().filter(|s| !s.number).collect();
    if let Some(s) = bare.first() {
        let title = if bare.len() == 1 { format!("\"{}\" can't be bought yet", s.name) } else { format!("{} things for Robux can't be bought yet", bare.len()) };
        let what = if s.kind == "game_pass" { "a pass" } else { "a developer product" };
        add(Level::Look, title, format!("\"{}\" has no number from Roblox. Publish your game, make {what} for it on Roblox, then put its number in Behaviors.", s.name), Some(s.part), None);
    }
    if saves.is_empty() {
        if let Some(s) = sale.iter().find(|s| s.kept) {
            add(Level::Look, "What players pay for isn't saved".into(), format!("Someone who buys \"{}\" loses it when they leave. Add the Save progress piece, under Add, Game.", s.name), Some(s.part), None);
        }
    }

    // ── What behaviors point at ──
    for &(r, _) in &scripts {
        let Some(i) = d.dom.get_by_ref(r) else { continue };
        let Some(a) = attrs(i) else { continue };
        let Some(b) = behaviors::kind_of(a) else { continue };
        let v = b.read(a);
        let get = |k: &str| match v.get(k) {
            Some(Value::Text(s)) => s.as_str(),
            _ => "",
        };
        let on_part = name(i.parent());
        let (what, target, there) = match b.id {
            "teleporter" | "button" => ("part", get("Target"), names.contains(get("Target"))),
            "open_screen" => ("screen", get("Screen"), screen_names.contains(&get("Screen"))),
            "rounds" if get("Win") == "First to the goal" && !names.contains(get("Goal")) => ("part", get("Goal"), false),
            "rounds" => ("part", get("Start"), names.contains(get("Start"))),
            "talking_character" => match get("Quest") {
                "Reach a place" => ("part", get("Target"), names.contains(get("Target"))),
                "Talk to someone" => ("character", get("Target"), people.contains(get("Target"))),
                _ => continue,
            },
            _ => continue,
        };
        if !there {
            let words = match what {
                "screen" => format!("There is no screen called \"{target}\". Make it under More, Screens, or change the name in Behaviors."),
                "character" => format!("There is no character called \"{target}\", so the quest can't be finished. Add one, or change the name in Behaviors."),
                _ => format!("There is nothing called \"{target}\" in the game. Give the right part that name, or change the name in Behaviors."),
            };
            add(Level::Broken, format!("{} on \"{on_part}\" points at nothing", b.name), words, Some(i.parent()), None);
        }
    }

    // ── Screens ──
    for s in &screens {
        for (button, action, target) in &s.buttons {
            let (what, there) = match action.as_str() {
                "Open a screen" => ("screen", screen_names.contains(&target.as_str())),
                "Go to a place" => ("part", names.contains(target.as_str())),
                "Sell for Robux" => ("Robux piece", sale.iter().any(|s| s.name == *target)),
                _ => continue,
            };
            if !there {
                let which = if target.is_empty() { format!("It doesn't say which {what} yet.") } else { format!("There is no {what} called \"{target}\".") };
                add(Level::Broken, format!("The \"{button}\" button on \"{}\" does nothing", s.name), format!("{which} Change it under More, Screens."), None, None);
            }
        }
        if s.open && s.hold && !s.buttons.iter().any(|b| matches!(b.1.as_str(), "Start the game" | "Close this screen")) {
            add(Level::Broken, format!("Players can't get past \"{}\"", s.name), "They wait until this screen closes, and no button closes it. Give one button the action \"Start the game\".".into(), None, None);
        }
    }

    // ── Parts ──
    loose.retain(|r| !jointed.contains(r));
    if !loose.is_empty() {
        let n = loose.len();
        add(
            Level::Look,
            format!("{} will fall or roll away", many(n, "part", "parts")),
            format!("Like \"{}\". Nothing holds {} in place when the game starts. If {} should move, like a ball, leave it.", name(loose[0]), if n == 1 { "it" } else { "them" }, if n == 1 { "it" } else { "one" }),
            Some(loose[0]),
            Some((if n == 1 { "Hold it in place" } else { "Hold them all" }, Fix::Anchor(loose.clone()))),
        );
    }
    if !lowest.is_empty() {
        let n = lowest.len();
        add(Level::Look, format!("{} too far down", if n == 1 { "1 part is".to_string() } else { format!("{n} parts are") }), "Roblox deletes what is that deep under the world, so players never see it.".into(), Some(lowest[0]), Some(("Delete", Fix::Remove(lowest.clone()))));
    }
    if parts > MANY_PARTS {
        let much = parts > TOO_MANY_PARTS;
        add(if much { Level::Look } else { Level::Tip }, format!("A heavy game: {parts} parts"), format!("Weak phones may {}. Delete what nobody sees, and use one big part instead of many small ones.", if much { "stutter or close the game" } else { "slow down" }), None, None);
    }
    if lights > MANY_LIGHTS {
        add(Level::Tip, format!("Many lights: {lights}"), "Each one costs speed on a phone. A neon part glows without a light.".into(), None, None);
    }
    if effects > MANY_EFFECTS {
        add(Level::Tip, format!("Many effects running: {effects}"), "Fire, smoke, sparkles and trails add up on weak phones. Switch off the ones far from where people play.".into(), None, None);
    }
    if saves.len() > 1 {
        add(Level::Tip, "Save progress is in here more than once".into(), "One is enough. The game uses the first and ignores the rest.".into(), Some(saves[1]), Some(("Remove the extra", Fix::Remove(saves[1..].iter().filter_map(|&r| d.dom.get_by_ref(r).map(|i| i.parent())).filter(|p| *p != ws).collect()))));
    }

    out.found.sort_by_key(|f| f.level);
    out.parts = parts;
    out.scripts = scripts.len();
    out.unread = unread;
    out
}

impl Report {
    /// Worth stopping for before publishing.
    pub fn worries(&self) -> bool {
        self.found.iter().any(|f| f.level != Level::Tip)
    }
}

/// Does what a finding's button says, as one step that Undo takes back.
pub fn mend(d: &mut Document, fix: &Fix) {
    match fix {
        Fix::AddSpawn => {
            let Some(ws) = d.workspace() else { return };
            let at = landing(d);
            let b = InstanceBuilder::new("SpawnLocation")
                .with_property("Size", rbx_dom_weak::types::Vector3::new(8.0, 1.0, 8.0))
                .with_property("CFrame", rbx_dom_weak::types::CFrame::new(rbx_dom_weak::types::Vector3::new(at.x, at.y + 0.5, at.z), rbx_dom_weak::types::Matrix3::identity()))
                .with_property("Anchored", true)
                .with_property("Neutral", true);
            let r = d.insert(ws, b);
            d.selection = vec![r];
        }
        Fix::Anchor(list) => {
            let edits = list.iter().map(|&r| (r, ustr("Anchored"), Variant::Bool(true))).collect();
            d.set_props("Hold in place", edits, None);
        }
        Fix::Remove(list) => {
            d.remove(list);
        }
        Fix::ToPlayers(list) => {
            let home = d.dom.root().children().iter().copied().find(|&r| d.class_of(r).as_deref() == Some("StarterPlayer")).and_then(|s| d.find_child(s, "StarterPlayerScripts"));
            if let Some(home) = home {
                d.reparent(list, home);
            }
        }
    }
}

/// The top of the highest wide, flat part near the middle: ground to stand on.
fn landing(d: &Document) -> Vec3 {
    let mut best = Vec3::ZERO;
    let mut size = 0.0f32;
    for i in d.workspace().map_or(Vec::new(), |w| d.subtree(w)) {
        let Some(s) = doc::vec3_of(d.prop(i, "Size")) else { continue };
        let Some(x) = doc::xform_of(d, i) else { continue };
        let flat = (x.rot * Vec3::Y).y.abs() > 0.99;
        if flat && s.x.min(s.z) >= 8.0 && s.x * s.z > size && on(d, i, "CanCollide", true) {
            size = s.x * s.z;
            best = x.pos + Vec3::Y * s.y * 0.5;
        }
    }
    best
}

// ── The sheet ────────────────────────────────────────────────────────────────

impl Editor {
    pub fn rush_check_now(&mut self) -> bool {
        let report = check(&self.game.doc);
        let worries = report.worries();
        self.rush.shell.report = Some(report);
        worries
    }

    /// The findings. `publish`: they were on their way to Roblox.
    pub fn rush_sheet_check(&mut self, ui: &mut Ui, open: &mut bool, publish: bool) {
        let Some(report) = self.rush.shell.report.clone() else {
            *open = false;
            return;
        };
        let ctx = ui.ctx().clone();
        let w = ui.available_width();
        let mut done: Option<Fix> = None;
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let looked = format!("Looked at {} and {}.", many(report.parts, "part", "parts"), many(report.scripts, "script", "scripts"));
            if report.found.is_empty() {
                kit::empty(ui, "circle-check", "Nothing is broken", &format!("{looked} Play it once more yourself before you publish: I can't see whether it's fun."));
            } else {
                let broken = report.found.iter().filter(|f| f.level == Level::Broken).count();
                let head = match broken {
                    0 => format!("Nothing is broken. {} worth a look.", many(report.found.len(), "thing is", "things are")),
                    n => format!("{} to fix before players come.", many(n, "thing", "things")),
                };
                kit::label(ui, &head, t::TYPE_BODY, W::Semibold, t::text());
                ui.add_space(4.0);
                kit::label(ui, &looked, t::TYPE_LABEL, W::Regular, t::text_dim());
            }
            ui.add_space(14.0);
            for (n, f) in report.found.iter().enumerate() {
                let (icon, ink) = match f.level {
                    Level::Broken => ("alert-triangle", t::danger()),
                    Level::Look => ("eye", t::warning()),
                    Level::Tip => ("bulb", t::accent()),
                };
                let inner = w - 32.0;
                let words = kit::galley(ui.painter(), &f.words, t::TYPE_BODY - 1.0, W::Regular, t::text_dim(), inner, 8);
                let title = kit::galley(ui.painter(), &f.title, t::TYPE_BODY, W::Semibold, t::text(), inner - 40.0, 3);
                let head = title.size().y.max(28.0);
                let buttons = f.at.is_some() || f.fix.is_some();
                let (r, _) = ui.allocate_exact_size(vec2(w, 16.0 + head + 8.0 + words.size().y + if buttons { 54.0 } else { 0.0 } + 14.0), Sense::hover());
                let p = ui.painter();
                p.rect_filled(r, t::radius(20), t::surface());
                kit::tile(p, Rect::from_min_size(r.min + vec2(16.0, 16.0), Vec2::splat(28.0)), icon, ink);
                p.galley(pos2(r.left() + 56.0, r.top() + 16.0 + (head - title.size().y) * 0.5), title, t::text());
                let y = r.top() + 16.0 + head + 8.0;
                let below = y + words.size().y + 12.0;
                p.galley(pos2(r.left() + 16.0, y), words, t::text_dim());
                let half = (inner - 8.0) * 0.5;
                let mut x = r.left() + 16.0;
                if let Some((name, fix)) = &f.fix {
                    let mut c = ui.new_child(egui::UiBuilder::new().id_salt(("rush_check_fix", n)).max_rect(Rect::from_min_size(pos2(x, below), vec2(half, 42.0))));
                    if kit::button_h(&mut c, vec2(half, 42.0), None, name, Kind::Tinted).clicked() {
                        done = Some(fix.clone());
                    }
                    x += half + 8.0;
                }
                if let Some(at) = f.at {
                    let mut c = ui.new_child(egui::UiBuilder::new().id_salt(("rush_check_show", n)).max_rect(Rect::from_min_size(pos2(x, below), vec2(half, 42.0))));
                    if kit::button_h(&mut c, vec2(half, 42.0), None, "Show me", Kind::Quiet).clicked() {
                        *open = false;
                        self.rush_check_show(&ctx, at);
                    }
                }
                ui.add_space(10.0);
            }
            if report.unread > 0 {
                kit::label(ui, &format!("{} not read, because there is so much code.", many(report.unread, "script was", "scripts were")), t::TYPE_LABEL, W::Regular, t::text_dim());
                ui.add_space(10.0);
            }
            if publish {
                if kit::button(ui, w, Some("upload"), "Publish anyway", Kind::Primary).clicked() {
                    *open = false;
                    self.ui_action(&ctx, "publish");
                }
            }
        });
        if let Some(fix) = done {
            haptic(HapticKind::Click);
            mend(&mut self.game.doc, &fix);
            self.rush_check_now();
            self.show_mobile_toast("check", "Done. Undo takes it back", ActionToastTone::Success);
        }
    }

    /// Picks what a finding is about and brings it into view.
    fn rush_check_show(&mut self, ctx: &egui::Context, r: Ref) {
        haptic(HapticKind::Tick);
        let d = &self.game.doc;
        let Some(class) = d.class_of(r).map(|c| c.to_string()) else { return };
        if matches!(class.as_str(), "Script" | "LocalScript" | "ModuleScript") {
            if self.rush.mode == EditorMode::Pro {
                self.open_script.push(r);
                self.mobile_ui.open_drawer = Some(crate::mobile_ui::MobileDrawer::Scripts);
                return;
            }
            // Easy has no code panel: show what the script sits on.
            let up = d.dom.get_by_ref(r).map(|i| i.parent());
            self.game.doc.selection = up.filter(|&p| d.class_of(p).is_some_and(|c| doc::is_a(&c, "BasePart"))).into_iter().collect();
            if self.game.doc.selection.is_empty() {
                self.show_mobile_toast("code", "Switch to Pro under More to open this script", ActionToastTone::Neutral);
                return;
            }
        } else {
            self.game.doc.selection = vec![r];
        }
        self.ui_action(ctx, "focus");
    }
}

#[cfg(test)]
mod tests {
    use super::super::templates::{block, with_behavior};
    use super::*;

    fn game(extra: Vec<(&str, InstanceBuilder)>) -> Document {
        let dom = crate::start_page::templates::builtin(crate::start_page::templates::DEFAULT_PLACE_ID).unwrap();
        let mut d = Document::from_template_dom(dom, "check".into());
        for (home, b) in extra {
            let home = d.dom.root().children().iter().copied().find(|&r| d.class_of(r).as_deref() == Some(home)).unwrap();
            d.insert(home, b);
        }
        d
    }
    fn titles(d: &Document) -> Vec<String> {
        check(d).found.into_iter().map(|f| f.title).collect()
    }
    fn part(name: &str, anchored: bool) -> InstanceBuilder {
        block(name, [0.0, 5.0, 0.0], [4.0, 1.0, 4.0], [200, 200, 200], 272).with_property("Anchored", anchored)
    }
    fn script(class: &str, name: &str, src: &str) -> InstanceBuilder {
        InstanceBuilder::new(class).with_name(name).with_property("Source", src.to_string())
    }

    /// Every template we ship must pass its own check.
    #[test]
    fn our_own_games_are_clean() {
        for tpl in super::super::templates::RushTemplate::ALL {
            let r = check(&tpl.build());
            assert!(!r.worries(), "{}: {:#?}", tpl.name(), r.found);
            assert!(r.parts > 0 && r.unread == 0);
        }
        assert!(!check(&game(vec![])).found.iter().any(|f| f.level == Level::Broken));
    }

    #[test]
    fn a_mistake_in_a_script_says_which_line() {
        let d = game(vec![("ServerScriptService", script("Script", "Coins", "local a = 1\nif a then\nprint(a\nend"))]);
        let f = check(&d).found.into_iter().find(|f| f.title.contains("mistake")).unwrap();
        assert_eq!(f.level, Level::Broken);
        assert!(f.title.contains("Coins"), "{}", f.title);
        assert!(f.words.starts_with("Line 4:") || f.words.starts_with("Line 3:"), "{}", f.words);
        assert!(!f.words.contains("[string"), "{}", f.words);
    }

    #[test]
    fn endless_loops_and_strangers_code_are_found_but_not_in_comments() {
        let d = game(vec![
            ("ServerScriptService", script("Script", "Freeze", "while true do\n x = 1\nend")),
            ("ServerScriptService", script("Script", "Fine", "while true do\n task.wait(1)\nend\n-- loadstring(\"x\")\nlocal s = \"require(123)\"")),
            ("ServerScriptService", script("Script", "Door", "require( 1234567 )")),
        ]);
        let t = titles(&d);
        assert!(t.iter().any(|x| x == "\"Freeze\" can freeze the game"), "{t:?}");
        assert!(!t.iter().any(|x| x.contains("Fine")), "{t:?}");
        assert!(t.iter().any(|x| x == "1 script loads code from somewhere else"), "{t:?}");
    }

    #[test]
    fn missing_targets_are_named() {
        let tele = |to: &str| part("Pad", true).with_child(with_behavior("teleporter", &[("Target", Value::Text(to.into()))]));
        assert!(titles(&game(vec![("Workspace", tele("Island"))])).iter().any(|x| x == "Teleporter on \"Pad\" points at nothing"));
        assert!(!titles(&game(vec![("Workspace", tele("Island")), ("Workspace", part("Island", true))])).iter().any(|x| x.contains("nothing")));
        let open = part("Shop pad", true).with_child(with_behavior("open_screen", &[("Screen", Value::Text("Shop".into()))]));
        let mut d = game(vec![("Workspace", open)]);
        assert!(titles(&d).iter().any(|x| x.contains("Open a Screen on \"Shop pad\"")));
        super::super::screens::add_start(&mut d, "Shop").unwrap();
        assert!(!titles(&d).iter().any(|x| x.contains("nothing")), "{:?}", titles(&d));
        // A menu nobody can leave.
        super::super::screens::add_start(&mut d, "Main menu").unwrap();
        assert!(!titles(&d).iter().any(|x| x.contains("can't get past")));
        let play = d.dom.descendants().find(|i| i.name == "Play" && i.class.as_str() == "TextButton").unwrap().referent();
        d.remove(&[play]);
        assert!(titles(&d).iter().any(|x| x == "Players can't get past \"Main menu\""));
    }

    #[test]
    fn every_fix_fixes_and_undo_brings_it_back() {
        // Its spawn point goes first.
        let mut d = game(vec![
            ("Workspace", part("Crate", false)),
            ("Workspace", part("Crate2", false)),
            ("Workspace", block("Deep", [0.0, -9000.0, 0.0], [4.0, 1.0, 4.0], [1, 1, 1], 272)),
            ("Workspace", script("LocalScript", "Hud", "print(1)")),
        ]);
        let spawns: Vec<Ref> = d.dom.descendants().filter(|i| i.class.as_str() == "SpawnLocation").map(|i| i.referent()).collect();
        d.remove(&spawns);
        let before = titles(&d);
        for want in ["No spawn point", "2 parts will fall or roll away", "1 part is too far down", "1 player script never starts"] {
            assert!(before.iter().any(|x| x == want), "{want} in {before:?}");
        }
        for _ in 0..4 {
            let f = check(&d).found.into_iter().find(|f| f.fix.is_some()).unwrap();
            let left = check(&d).found.len();
            mend(&mut d, &f.fix.unwrap().1);
            assert_eq!(check(&d).found.len(), left - 1, "{}", f.title);
        }
        assert!(!check(&d).worries());
        for _ in 0..4 {
            d.undo();
        }
        assert_eq!(titles(&d), before);
    }

    /// `RUSH_TEMPLATE_OUT=folder`: a game with a bit of everything wrong, to look at.
    #[test]
    fn a_game_with_many_mistakes_lists_the_broken_ones_first() {
        let mut d = game(vec![
            ("ServerScriptService", script("Script", "Coins", "local a = 1\nif a then\nprint(a\nend")),
            ("Workspace", part("Pad", true).with_child(with_behavior("teleporter", &[("Target", Value::Text("Island".into()))]))),
            ("Workspace", part("Crate", false)),
            ("Workspace", part("Crate2", false)),
            ("Workspace", script("LocalScript", "Hud", "print(1)")),
        ]);
        let spawns: Vec<Ref> = d.dom.descendants().filter(|i| i.class.as_str() == "SpawnLocation").map(|i| i.referent()).collect();
        d.remove(&spawns);
        let levels: Vec<bool> = check(&d).found.iter().map(|f| f.level == Level::Broken).collect();
        assert!(levels[0] && levels.windows(2).all(|w| w[0] || !w[1]), "{levels:?}");
        if let Some(dir) = std::env::var_os("RUSH_TEMPLATE_OUT") {
            std::fs::write(std::path::Path::new(&dir).join("broken.rbxl"), d.encode_all(false).unwrap()).unwrap();
        }
    }

    #[test]
    fn welded_and_living_things_are_not_loose() {
        let body = part("Head", false);
        let model = InstanceBuilder::new("Model").with_name("Zed").with_child(body).with_child(InstanceBuilder::new("Humanoid"));
        assert!(!titles(&game(vec![("Workspace", model)])).iter().any(|x| x.contains("fall")));
    }

    #[test]
    fn a_big_game_is_checked_quickly() {
        let mut d = game(vec![]);
        let ws = d.workspace().unwrap();
        for i in 0..9000 {
            d.dom.insert(ws, block("P", [i as f32, 5.0, 0.0], [1.0, 1.0, 1.0], [9, 9, 9], 272));
        }
        let at = std::time::Instant::now();
        let r = check(&d);
        assert!(r.found.iter().any(|f| f.title.starts_with("A heavy game: 90")), "{:?}", r.found);
        assert!(at.elapsed().as_millis() < 1500, "{:?}", at.elapsed());
    }
}
