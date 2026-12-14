//! RushStudio's offline game templates: complete, playable places built from
//! Studio's Baseplate plus parts wired with Rush Behaviors. They need no
//! network and no Roblox sign-in.
//!
//! Every template is real project data (parts + Luau scripts); nothing here is
//! a thumbnail that opens an empty place.

use glam::Vec3;
use rbx_dom_weak::types::{Enum, UDim2, Vector3};
#[cfg(test)]
use rbx_dom_weak::types::Variant;
use rbx_dom_weak::{InstanceBuilder, WeakDom};

use rustudio_core::doc::{self, Document};

use super::behaviors::{self, Value, Values};
use crate::start_page::templates as upstream;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RushTemplate {
    Baseplate,
    Obby,
    Simulator,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Difficulty {
    Beginner,
    Intermediate,
}

impl Difficulty {
    pub fn label(self) -> &'static str {
        match self {
            Difficulty::Beginner => "Beginner",
            Difficulty::Intermediate => "Intermediate",
        }
    }
}

impl RushTemplate {
    pub const ALL: [RushTemplate; 3] = [RushTemplate::Baseplate, RushTemplate::Obby, RushTemplate::Simulator];

    pub fn name(self) -> &'static str {
        match self {
            Self::Baseplate => "Empty Baseplate",
            Self::Obby => "Classic Obby",
            Self::Simulator => "Coin Simulator",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Baseplate => "A clean grey world and a spawn point. Build anything.",
            Self::Obby => "A finished obstacle course: jumps, lava, moving and vanishing platforms, checkpoints and a timed finish.",
            Self::Simulator => "Collect coins, spend them on upgrades, collect faster. The core loop of every simulator.",
        }
    }

    pub fn difficulty(self) -> Difficulty {
        match self {
            Self::Baseplate | Self::Obby => Difficulty::Beginner,
            Self::Simulator => Difficulty::Intermediate,
        }
    }

    /// The mechanics a template ships with (shown on its card).
    pub fn mechanics(self) -> &'static [&'static str] {
        match self {
            Self::Baseplate => &["Spawn point"],
            Self::Obby => &["Checkpoints", "Lava", "Moving platform", "Vanishing platforms", "Jump boost", "Coins", "Timer + Win zone"],
            Self::Simulator => &["Coins", "Leaderboard", "Multiplier upgrade", "Speed upgrade", "Jump upgrade"],
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Self::Baseplate => "square-plus",
            Self::Obby => "stairs",
            Self::Simulator => "coin",
        }
    }

    /// Builds the template as a fresh, unsaved place.
    pub fn build(self) -> Document {
        let mut dom = upstream::builtin(upstream::DEFAULT_PLACE_ID).expect("Baseplate is built in");
        match self {
            Self::Baseplate => {}
            Self::Obby => build_obby(&mut dom),
            Self::Simulator => build_simulator(&mut dom),
        }
        let mut doc = Document::from_template_dom(dom, self.name().to_string());
        upstream::strip_template_root_metadata(&mut doc);
        doc
    }
}

// ── Building helpers ─────────────────────────────────────────────────────────

const MAT_SMOOTH: u32 = 272;
const MAT_NEON: u32 = 288;

const INDIGO: [u8; 3] = [99, 102, 241];
const GREEN: [u8; 3] = [34, 197, 94];
const RED: [u8; 3] = [239, 68, 68];
const AMBER: [u8; 3] = [245, 158, 11];
const VIOLET: [u8; 3] = [167, 139, 250];
const GOLD: [u8; 3] = [250, 204, 21];
const SKY: [u8; 3] = [56, 189, 248];
const SLATE: [u8; 3] = [71, 85, 105];

fn workspace(dom: &WeakDom) -> rbx_dom_weak::types::Ref {
    let root = dom.root();
    root.children()
        .iter()
        .copied()
        .find(|r| dom.get_by_ref(*r).is_some_and(|i| i.class == "Workspace"))
        .expect("template has a Workspace")
}

fn block(name: &str, pos: [f32; 3], size: [f32; 3], color: [u8; 3], material: u32) -> InstanceBuilder {
    doc::new_part(name, 1, Vec3::from(pos), Vec3::from(size), color).with_property("Material", Enum::from_u32(material))
}

fn coin(name: &str, pos: [f32; 3]) -> InstanceBuilder {
    // A cylinder's axis is X, so a thin X size makes an upright disc.
    doc::new_part(name, 2, Vec3::from(pos), Vec3::new(0.4, 2.5, 2.5), GOLD)
        .with_property("Material", Enum::from_u32(MAT_NEON))
        .with_property("CanCollide", false)
        .with_child(with_behavior("collectible_coin", &[("RespawnTime", Value::Num(8.0))]))
}

/// The behavior's Script with some settings overridden.
fn with_behavior(id: &str, overrides: &[(&'static str, Value)]) -> InstanceBuilder {
    let b = behaviors::by_id(id).unwrap_or_else(|| panic!("unknown behavior {id}"));
    let mut v: Values = b.defaults();
    for (k, val) in overrides {
        v.insert(k, val.clone());
    }
    b.script(&v)
}

/// A floating label above a part (BillboardGui + TextLabel).
fn label(text: &str, height: f32) -> InstanceBuilder {
    InstanceBuilder::new("BillboardGui")
        .with_name("Label")
        .with_property("Size", UDim2::new(rbx_dom_weak::types::UDim::new(0.0, 220), rbx_dom_weak::types::UDim::new(0.0, 56)))
        .with_property("StudsOffset", Vector3::new(0.0, height, 0.0))
        .with_property("AlwaysOnTop", true)
        .with_property("MaxDistance", 120.0f32)
        .with_child(
            InstanceBuilder::new("TextLabel")
                .with_name("Text")
                .with_property("Size", UDim2::new(rbx_dom_weak::types::UDim::new(1.0, 0), rbx_dom_weak::types::UDim::new(1.0, 0)))
                .with_property("BackgroundTransparency", 1.0f32)
                .with_property("Text", text.to_string())
                .with_property("TextScaled", true)
                .with_property("TextColor3", rbx_dom_weak::types::Color3::new(1.0, 1.0, 1.0))
                .with_property("TextStrokeTransparency", 0.4f32),
        )
}

fn add(dom: &mut WeakDom, parent: rbx_dom_weak::types::Ref, b: InstanceBuilder) {
    dom.insert(parent, b);
}

fn model(name: &str) -> InstanceBuilder {
    InstanceBuilder::new("Model").with_name(name)
}

// ── Classic Obby ─────────────────────────────────────────────────────────────

fn build_obby(dom: &mut WeakDom) {
    let ws = workspace(dom);
    // Course runs along +Z from the spawn at the origin; platform tops at y = 4.
    let y = 3.5;
    let mut course = model("ObbyCourse");

    course = course.with_child(
        block("StartLine", [0.0, 0.6, 9.0], [12.0, 0.2, 2.0], SKY, MAT_NEON)
            .with_property("CanCollide", false)
            .with_child(with_behavior("timer", &[]))
            .with_child(label("START", 4.0)),
    );
    course = course.with_child(block("Stage1", [0.0, y, 16.0], [8.0, 1.0, 8.0], GREEN, MAT_SMOOTH).with_child(with_behavior("checkpoint", &[("Stage", Value::Num(1.0))])));

    for (i, z) in [26.0, 34.0, 42.0].into_iter().enumerate() {
        course = course.with_child(block(&format!("Jump{}", i + 1), [if i % 2 == 0 { -2.0 } else { 2.0 }, y, z], [5.0, 1.0, 5.0], INDIGO, MAT_SMOOTH));
    }
    course = course.with_child(coin("Coin1", [0.0, y + 3.0, 34.0]));

    course = course.with_child(block("Stage2", [0.0, y, 52.0], [8.0, 1.0, 8.0], GREEN, MAT_SMOOTH).with_child(with_behavior("checkpoint", &[("Stage", Value::Num(2.0))])));

    course = course.with_child(
        block("MovingPlatform", [-5.0, y, 63.0], [6.0, 1.0, 6.0], VIOLET, MAT_SMOOTH).with_child(with_behavior(
            "moving_platform",
            &[("Axis", Value::Text("X".into())), ("Distance", Value::Num(10.0)), ("Speed", Value::Num(5.0))],
        )),
    );
    course = course.with_child(block("Landing", [0.0, y, 73.0], [6.0, 1.0, 6.0], INDIGO, MAT_SMOOTH));
    for (i, z) in [81.0, 88.0, 95.0].into_iter().enumerate() {
        course = course.with_child(
            block(&format!("Vanishing{}", i + 1), [0.0, y, z], [5.0, 1.0, 5.0], AMBER, MAT_SMOOTH)
                .with_child(with_behavior("disappearing_platform", &[("VisibleTime", Value::Num(0.8))])),
        );
    }
    course = course.with_child(coin("Coin2", [0.0, y + 3.0, 88.0]));

    course = course.with_child(block("Stage3", [0.0, y, 105.0], [8.0, 1.0, 8.0], GREEN, MAT_SMOOTH).with_child(with_behavior("checkpoint", &[("Stage", Value::Num(3.0))])));

    // A kill strip to hop over, then a jump pad up to a high ledge.
    course = course.with_child(block("Walkway", [0.0, y, 117.0], [6.0, 1.0, 16.0], INDIGO, MAT_SMOOTH));
    course = course.with_child(
        block("KillStrip", [0.0, y + 0.6, 117.0], [6.0, 0.2, 1.5], RED, MAT_NEON)
            .with_child(with_behavior("damage_block", &[("InstantKill", Value::Bool(true))])),
    );
    course = course.with_child(
        block("JumpPad", [0.0, y + 0.6, 123.0], [4.0, 0.2, 4.0], SKY, MAT_NEON)
            .with_child(with_behavior("jump_boost", &[("JumpPower", Value::Num(90.0)), ("Duration", Value::Num(4.0))]))
            .with_child(label("JUMP!", 3.0)),
    );
    course = course.with_child(block("HighLedge", [0.0, y + 12.0, 133.0], [8.0, 1.0, 8.0], INDIGO, MAT_SMOOTH));
    course = course.with_child(coin("Coin3", [0.0, y + 15.0, 133.0]));

    course = course.with_child(
        block("WinZone", [0.0, y + 12.0, 143.0], [10.0, 1.0, 10.0], GOLD, MAT_NEON)
            .with_child(with_behavior("win_zone", &[]))
            .with_child(label("FINISH", 5.0)),
    );

    // Lava under the whole course (not under the spawn).
    course = course.with_child(
        block("Lava", [0.0, 0.5, 82.0], [60.0, 1.0, 140.0], RED, MAT_NEON)
            .with_child(with_behavior("damage_block", &[("InstantKill", Value::Bool(true))])),
    );
    add(dom, ws, course);

    // The leaderboard shows Stage and Wins from the start.
    add(
        dom,
        ws,
        InstanceBuilder::new("Folder").with_name("RushGame").with_child(with_behavior("score_counter", &[("Stat", Value::Text("Coins".into()))])),
    );
}

// ── Coin Simulator ───────────────────────────────────────────────────────────

fn build_simulator(dom: &mut WeakDom) {
    let ws = workspace(dom);

    let mut field = model("CoinField");
    let mut n = 0;
    for gx in -3..=3 {
        for gz in 0..4 {
            n += 1;
            let x = gx as f32 * 7.0;
            let z = 18.0 + gz as f32 * 7.0;
            field = field.with_child(coin(&format!("Coin{n}"), [x, 1.8, z]));
        }
    }
    add(dom, ws, field);

    let mut shop = model("UpgradeShop");
    let pads: [(&str, &str, f64, f64, [u8; 3], f32); 3] = [
        ("Multiplier", "+1 Coin Multiplier\n10 Coins", 10.0, 1.0, VIOLET, -14.0),
        ("WalkSpeed", "+4 Speed\n25 Coins", 25.0, 4.0, SKY, 0.0),
        ("JumpPower", "+10 Jump\n25 Coins", 25.0, 10.0, GREEN, 14.0),
    ];
    for (kind, text, cost, amount, color, x) in pads {
        shop = shop.with_child(
            block(&format!("Upgrade{kind}"), [x, 0.6, -16.0], [8.0, 0.2, 8.0], color, MAT_NEON)
                .with_property("CanCollide", false)
                .with_child(with_behavior(
                    "upgrade_pad",
                    &[("Upgrade", Value::Text(kind.into())), ("Cost", Value::Num(cost)), ("Amount", Value::Num(amount))],
                ))
                .with_child(label(text, 4.0)),
        );
    }
    shop = shop.with_child(block("ShopFloor", [0.0, 0.25, -16.0], [44.0, 0.5, 14.0], SLATE, MAT_SMOOTH));
    add(dom, ws, shop);

    add(
        dom,
        ws,
        InstanceBuilder::new("Folder").with_name("RushGame").with_child(with_behavior("score_counter", &[("Stat", Value::Text("Coins".into()))])),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scripts(doc: &Document) -> Vec<(String, String)> {
        doc.dom
            .descendants()
            .filter(|i| i.class == "Script")
            .map(|i| {
                let src = match i.properties.get(&rbx_dom_weak::ustr("Source")) {
                    Some(Variant::String(s)) => s.clone(),
                    _ => String::new(),
                };
                (i.name.clone(), src)
            })
            .collect()
    }

    #[test]
    fn every_template_builds_a_real_place() {
        for t in RushTemplate::ALL {
            let doc = t.build();
            assert_eq!(doc.title, t.name());
            assert!(doc.dom.descendants().any(|i| i.class == "SpawnLocation"), "{t:?} has a spawn");
            assert!(!t.mechanics().is_empty());
        }
    }

    #[test]
    fn obby_and_simulator_ship_working_mechanics() {
        let obby = RushTemplate::Obby.build();
        let names: Vec<String> = scripts(&obby).into_iter().map(|(n, _)| n).collect();
        for needed in ["Rush_Checkpoint", "Rush_DamageBlock", "Rush_MovingPlatform", "Rush_DisappearingPlatform", "Rush_WinZone", "Rush_Timer", "Rush_JumpBoost", "Rush_CollectibleCoin"] {
            assert!(names.iter().any(|n| n == needed), "obby is missing {needed}");
        }
        let sim = RushTemplate::Simulator.build();
        let s: Vec<String> = scripts(&sim).into_iter().map(|(n, _)| n).collect();
        assert!(s.iter().filter(|n| *n == "Rush_CollectibleCoin").count() >= 20);
        assert_eq!(s.iter().filter(|n| *n == "Rush_UpgradePad").count(), 3);
    }

    #[test]
    fn templates_round_trip_through_rbxl() {
        // RUSH_TEMPLATE_OUT=<dir> also writes each template as an .rbxl, for
        // playing it in the real engine (`rustudio <file> --play ...`).
        let out_dir = std::env::var_os("RUSH_TEMPLATE_OUT").map(std::path::PathBuf::from);
        for t in RushTemplate::ALL {
            let doc = t.build();
            let bytes = doc.encode_all(false).expect("encode");
            if let Some(dir) = &out_dir {
                let name = format!("{:?}.rbxl", t).to_lowercase();
                std::fs::write(dir.join(name), &bytes).expect("write template");
            }
            let back = Document::from_place_bytes(&bytes, "reopened".into()).expect("decode");
            assert_eq!(scripts(&back).len(), scripts(&doc).len(), "{t:?} scripts survive save + reopen");
            // Attributes (behavior settings) survive too.
            let with_marker = back
                .dom
                .descendants()
                .filter(|i| matches!(i.properties.get(&rbx_dom_weak::ustr("Attributes")), Some(Variant::Attributes(a)) if behaviors::kind_of(a).is_some()))
                .count();
            assert_eq!(with_marker, scripts(&doc).len());
        }
    }

    #[test]
    fn template_scripts_are_unmodified_generations() {
        let doc = RushTemplate::Obby.build();
        for i in doc.dom.descendants().filter(|i| i.class == "Script") {
            let Some(Variant::Attributes(a)) = i.properties.get(&rbx_dom_weak::ustr("Attributes")) else { panic!() };
            let Some(Variant::String(src)) = i.properties.get(&rbx_dom_weak::ustr("Source")) else { panic!() };
            assert!(!behaviors::is_modified(src, a), "{}", i.name);
        }
    }
}
