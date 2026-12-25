//! Ready-made scripts for Pro mode: short, commented, with the numbers to
//! change at the top. All of them are written for RushStudio, and each one is
//! played in the engine before a release (docs/TEST_REPORT.md).

use egui::{pos2, vec2, Align2, Rect, Sense, Ui, Vec2};
use rbx_dom_weak::types::{Attributes, Ref, Variant};
use rbx_dom_weak::InstanceBuilder;
use rustudio_core::doc::{self, Document};

use super::kit::{self, Kind, Trail, W};
use super::shell::ShellSheet;
use super::tokens as t;
use crate::android_bridge::{haptic, HapticKind};
use crate::app::Editor;
use crate::mobile_ui::ActionToastTone;

/// Where a script has to be to run.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Home {
    Server,
    Player,
    Shared,
    Part,
}

impl Home {
    fn class(self) -> &'static str {
        match self {
            Home::Server | Home::Part => "Script",
            Home::Player => "LocalScript",
            Home::Shared => "ModuleScript",
        }
    }
    pub fn words(self) -> &'static str {
        match self {
            Home::Server => "Goes into ServerScriptService and runs for everyone.",
            Home::Player => "Goes into StarterPlayerScripts and runs on each player's own device.",
            Home::Shared => "Goes into ReplicatedStorage. Your other scripts use it with require.",
            Home::Part => "Goes inside the part you picked.",
        }
    }
}

pub struct Ready {
    pub id: &'static str,
    pub name: &'static str,
    pub about: &'static str,
    /// Other words people may look for.
    pub also: &'static str,
    pub icon: &'static str,
    pub home: Home,
    pub code: &'static str,
}

macro_rules! ready {
    ($($id:literal $name:literal $about:literal $also:literal $icon:literal $home:ident;)*) => {
        &[$(Ready { id: $id, name: $name, about: $about, also: $also, icon: $icon, home: Home::$home, code: include_str!(concat!("scripts/", $id, ".luau")) }),*]
    };
}

pub static ALL: &[Ready] = ready! {
    "leaderboard" "Leaderboard" "Scores for every player, like Coins and Level" "leaderstats points money cash stats" "trophy" Server;
    "coins_over_time" "Coins over time" "Everyone earns while they play" "money idle passive income cash" "coin" Server;
    "save_scores" "Save scores" "Scores are still there next time" "datastore data store load leaderstats" "device-floppy" Server;
    "rounds" "Rounds" "Wait, play, name the winner, start again" "round game loop intermission lobby timer" "refresh" Server;
    "round_label" "Round label" "Shows what the Rounds script says" "timer text status gui screen" "message" Player;
    "teams" "Two teams" "Red against blue, always the same size" "team balance" "users" Server;
    "knockouts" "Knockouts" "Counts who beat whom" "kills ko deaths kill counter combat" "swords" Server;
    "starter_item" "Starter item" "Everyone gets a tool when they appear" "give tool sword gear backpack weapon" "backpack" Server;
    "item_rain" "Item rain" "Drops things to pick up around the map" "drop spawn coins random" "cloud-rain" Server;
    "fall_damage" "Fall damage" "Landing hard hurts" "health height" "arrow-bar-to-down" Server;
    "day_night" "Day and night" "The sun goes round" "time clock lighting cycle" "sun" Server;
    "playlist" "Playlist" "Plays songs one after another" "music sound audio" "music" Server;
    "owner_commands" "Owner commands" "Type /speed 50 or /heal in the chat" "admin chat speed heal bring" "terminal-2" Server;
    "double_jump" "Double jump" "Press jump again in the air" "triple jump parkour obby" "arrow-up" Player;
    "sprint" "Sprint" "Hold Shift or the Run button to go faster" "run speed walk faster" "run" Player;
    "dash" "Dash" "A quick push forward" "ability dodge" "bolt" Player;
    "first_person" "First person" "Players see through the character's eyes" "camera view fps" "eye" Player;
    "tips" "Tips" "A different message at the top now and then" "message notification announcement gui" "bulb" Player;
    "camera_shake" "Camera shake" "For explosions and hard hits" "effect module screen" "device-mobile-vibration" Shared;
    "loot_table" "Loot table" "Picks at random, rare things less often" "chance random crate egg rarity module" "dice-5" Shared;
    "short_numbers" "Short numbers" "1250 becomes 1.25K" "format abbreviate k m b money module" "numbers" Shared;
    "when_touched" "When touched" "A start for anything that happens on touch" "touch part event trigger" "hand-finger" Part;
    "when_pressed" "When pressed" "A button that floats over a part" "proximity prompt click e interact" "click" Part;
    "slide" "Slide" "Moves a part to another spot and back" "tween move door wall smooth" "arrows-move-vertical" Part;
};

/// The scripts that fit what was typed, best first.
pub fn find(words: &str) -> Vec<&'static Ready> {
    let words = words.trim().to_lowercase();
    if words.is_empty() {
        return ALL.iter().collect();
    }
    let asked: Vec<&str> = words.split_whitespace().collect();
    let mut out: Vec<(usize, &Ready)> = ALL
        .iter()
        .filter_map(|r| {
            let (name, rest) = (r.name.to_lowercase(), format!("{} {}", r.about, r.also).to_lowercase());
            asked.iter().all(|w| name.contains(w) || rest.contains(w)).then(|| (usize::from(!asked.iter().any(|w| name.contains(w))), r))
        })
        .collect();
    out.sort_by_key(|x| x.0);
    out.into_iter().map(|x| x.1).collect()
}

/// Puts a script where it runs. `part`: what is picked. `None`: it needs a
/// part and none is.
pub fn insert(d: &mut Document, r: &Ready, part: Option<Ref>) -> Option<Ref> {
    let top = |d: &Document, class: &str| d.dom.root().children().iter().copied().find(|&c| d.class_of(c).as_deref() == Some(class));
    let home = match r.home {
        Home::Server => top(d, "ServerScriptService")?,
        Home::Shared => top(d, "ReplicatedStorage")?,
        Home::Player => top(d, "StarterPlayer").and_then(|s| d.find_child(s, "StarterPlayerScripts"))?,
        Home::Part => part.filter(|&p| d.class_of(p).is_some_and(|c| doc::is_a(&c, "BasePart")))?,
    };
    // "Double jump" becomes DoubleJump, and a second one DoubleJump2.
    let base: String = r.name.split(' ').map(|w| w[..1].to_uppercase() + &w[1..]).collect();
    let taken: Vec<String> = d.dom.get_by_ref(home)?.children().iter().filter_map(|&c| d.dom.get_by_ref(c)).map(|i| i.name.clone()).collect();
    let name = std::iter::once(base.clone()).chain((2..).map(|n| format!("{base}{n}"))).find(|n| !taken.contains(n))?;
    let mut b = InstanceBuilder::new(r.home.class()).with_name(name).with_property("Source", r.code.to_string());
    if r.id == "save_scores" {
        // Play keeps its saves on this device until the game is published.
        b = b.with_property("Attributes", Variant::Attributes(Attributes::new().with("RushTestSaves", Variant::Bool(true))));
    }
    Some(d.insert(home, b))
}

impl Editor {
    /// The list, or one script with its code. `open_id`: which one.
    pub fn rush_sheet_scripts(&mut self, ui: &mut Ui, one: Option<usize>, open: &mut bool, next: &mut Option<ShellSheet>) {
        let w = ui.available_width();
        let Some(r) = one.and_then(|i| ALL.get(i)) else {
            let id = egui::Id::new("rush_scripts_words");
            let mut words = ui.data(|d| d.get_temp::<String>(id)).unwrap_or_default();
            if kit::search(ui, "rush_scripts_search", "Search scripts", &mut words).changed() {
                ui.data_mut(|d| d.insert_temp(id, words.clone()));
            }
            ui.add_space(12.0);
            let list = find(&words);
            if list.is_empty() {
                kit::empty(ui, "search", "Nothing by that name", "Try a shorter word, like jump, coins or team.");
                return;
            }
            kit::group(ui, "", "Written for RushStudio. Use and change them any way you like.", |ui| {
                for (n, r) in list.iter().enumerate() {
                    if kit::row(ui, Some((r.icon, t::accent())), r.name, r.about, Trail::Chevron, n + 1 == list.len()).clicked() {
                        *next = Some(ShellSheet::Scripts(ALL.iter().position(|x| x.id == r.id)));
                    }
                }
            });
            return;
        };
        ui.horizontal(|ui| {
            if kit::icon_button(ui, 34.0, "chevron-left", "All scripts").clicked() {
                *next = Some(ShellSheet::Scripts(None));
            }
            ui.add_space(6.0);
            let (b, _) = ui.allocate_exact_size(vec2(ui.available_width(), 44.0), Sense::hover());
            kit::tile(ui.painter(), Rect::from_min_size(b.min + vec2(0.0, 4.0), Vec2::splat(36.0)), r.icon, t::accent());
            kit::text_in(ui.painter(), pos2(b.left() + 48.0, b.center().y - 9.0), Align2::LEFT_CENTER, r.name, t::TYPE_HEADING, W::Semibold, t::text(), b.width() - 48.0);
            kit::text_in(ui.painter(), pos2(b.left() + 48.0, b.center().y + 10.0), Align2::LEFT_CENTER, r.about, t::TYPE_LABEL, W::Regular, t::text_dim(), b.width() - 48.0);
        });
        ui.add_space(12.0);
        kit::label(ui, r.home.words(), t::TYPE_BODY, W::Regular, t::text_dim());
        ui.add_space(12.0);
        let part = self.game.doc.selection.first().copied().filter(|&p| self.game.doc.class_of(p).is_some_and(|c| doc::is_a(&c, "BasePart")));
        let ready = r.home != Home::Part || part.is_some();
        if ready {
            if kit::button(ui, w, Some("plus"), "Add it", Kind::Primary).clicked() {
                haptic(HapticKind::Click);
                match insert(&mut self.game.doc, r, part) {
                    Some(new) => {
                        *open = false;
                        self.game.doc.selection = vec![new];
                        self.open_script.push(new);
                        self.mobile_ui.open_drawer = Some(crate::mobile_ui::MobileDrawer::Scripts);
                        self.show_mobile_toast("check", format!("{} added. Press Play to try it", r.name), ActionToastTone::Success);
                    }
                    None => self.show_mobile_toast("alert-triangle", "This game has no place for it", ActionToastTone::Warning),
                }
            }
        } else {
            kit::label(ui, "Tap a part in your game first, then come back here to add it.", t::TYPE_BODY, W::Semibold, t::warning());
        }
        ui.add_space(14.0);
        // The code, to read before adding it.
        egui::Frame::new().fill(t::surface()).corner_radius(t::radius(18)).inner_margin(egui::Margin::same(14)).show(ui, |ui| {
            ui.set_width(w - 28.0);
            egui::ScrollArea::horizontal().id_salt(("rush_script_code", r.id)).show(ui, |ui| {
                ui.add(egui::Label::new(egui::RichText::new(r.code.trim_end().replace('\t', "    ")).monospace().size(12.0).color(t::text())).extend());
            });
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game() -> Document {
        Document::from_template_dom(crate::start_page::templates::builtin(crate::start_page::templates::DEFAULT_PLACE_ID).unwrap(), "scripts".into())
    }

    #[test]
    fn every_script_compiles_says_where_it_goes_and_passes_the_game_check() {
        let lua = mlua::Lua::new();
        assert!(ALL.len() >= 20);
        for r in ALL {
            lua.load(r.code).set_name(r.id).into_function().unwrap_or_else(|e| panic!("{}: {e}", r.id));
            assert!(rustudio_engine::ti::has(r.icon), "{}", r.icon);
            let home = match r.home {
                Home::Server => "ServerScriptService",
                Home::Player => "StarterPlayerScripts",
                Home::Shared => "ReplicatedStorage",
                Home::Part => "inside a part",
            };
            let top: String = r.code.lines().take_while(|l| l.starts_with("--")).collect();
            assert!(top.contains(home), "{}: {top}", r.id);
            assert!(r.code.starts_with(&format!("-- {}:", r.name)), "{}", r.id);
            let mut d = game();
            let ws = d.workspace().unwrap();
            let part = d.insert(ws, super::super::templates::block("Pad", [0.0, 4.0, 0.0], [4.0, 1.0, 4.0], [9, 9, 9], 272));
            let new = insert(&mut d, r, Some(part)).unwrap_or_else(|| panic!("{}", r.id));
            assert_eq!(d.class_of(new).as_deref(), Some(r.home.class()));
            let found = super::super::check::check(&d).found;
            assert!(!found.iter().any(|f| f.level == super::super::check::Level::Broken || f.title.contains("somewhere else")), "{}: {found:?}", r.id);
        }
    }

    /// `RUSH_TEMPLATE_OUT=folder`: a place with every script in it, to play.
    #[test]
    fn all_of_them_fit_in_one_game() {
        let mut d = game();
        let ws = d.workspace().unwrap();
        for (i, r) in ALL.iter().enumerate() {
            let b = super::super::templates::block(&format!("Part {}", r.name), [-40.0 + i as f32 * 4.0, 2.0, -30.0], [3.0, 1.0, 3.0], [90, 160, 240], 272);
            let part = (r.home == Home::Part).then(|| d.insert(ws, b));
            insert(&mut d, r, part).unwrap();
        }
        let tool = InstanceBuilder::new("Tool").with_name("Sword").with_child(super::super::templates::block("Handle", [0.0, 0.0, 0.0], [1.0, 1.0, 4.0], [200, 200, 200], 272).with_property("Anchored", false));
        let store = d.dom.root().children().iter().copied().find(|&c| d.class_of(c).as_deref() == Some("ServerStorage")).unwrap();
        d.insert(store, tool);
        assert!(super::super::check::check(&d).found.iter().all(|f| f.level != super::super::check::Level::Broken));
        if let Some(dir) = std::env::var_os("RUSH_TEMPLATE_OUT") {
            std::fs::write(std::path::Path::new(&dir).join("scripts.rbxl"), d.encode_all(false).unwrap()).unwrap();
        }
    }

    #[test]
    fn names_never_clash_and_a_part_script_needs_a_part() {
        let mut d = game();
        let jump = ALL.iter().find(|r| r.id == "double_jump").unwrap();
        let names: Vec<String> = (0..3).map(|_| insert(&mut d, jump, None).unwrap()).collect::<Vec<_>>().into_iter().map(|r| d.dom.get_by_ref(r).unwrap().name.clone()).collect();
        assert_eq!(names, ["DoubleJump", "DoubleJump2", "DoubleJump3"]);
        assert!(insert(&mut d, ALL.iter().find(|r| r.id == "slide").unwrap(), None).is_none());
    }

    #[test]
    fn searching_finds_what_people_call_things() {
        let ids = |w: &str| find(w).iter().map(|r| r.id).collect::<Vec<_>>();
        assert_eq!(ids("").len(), ALL.len());
        assert_eq!(ids("jump")[0], "double_jump");
        assert!(ids("datastore").contains(&"save_scores"));
        assert!(ids("ADMIN").contains(&"owner_commands"));
        assert!(ids("kills").contains(&"knockouts"));
        assert!(ids("qqq").is_empty());
    }
}
