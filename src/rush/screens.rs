//! The screen maker: menus, buttons, health bars and counters, placed by
//! dragging on a picture of a phone.
//!
//! A screen is an ordinary `ScreenGui` in StarterGui, marked `RushScreen`,
//! with everything in one Frame called "Root" that a script scales to the
//! player's screen. Each thing hangs from the corner, edge or middle nearest
//! to it, so it stays there on a tablet or a computer. What a button does is
//! kept in its attributes; two scripts of ours (`luau/screens_*.luau`) read
//! them, and the server's half decides what may be bought.

use egui::{pos2, vec2, Align2, Color32, Context, Id, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, Vec2};
use rbx_dom_weak::types::{Attributes, Color3, Enum, Ref, UDim, UDim2, Variant, Vector2};
use rbx_dom_weak::{ustr, InstanceBuilder};
use rustudio_core::doc::Document;
use rustudio_engine::ti;

use super::behaviors::{self, attr_string, source_hash};
use super::kit::{self, Kind, Trail, W};
use super::shell::COLORS;
use super::tokens as t;
use crate::android_bridge::{haptic, HapticKind};
use crate::app::Editor;
use crate::mobile_ui::ActionToastTone;

const CLIENT: &str = include_str!("luau/screens_client.luau");
const SCRIPT: &str = "RushScreens";

/// What the design is drawn on, in the same units as the offsets it saves.
const DEVICES: [(&str, Vec2); 4] = [("Phone", vec2(800.0, 360.0)), ("Upright", vec2(390.0, 720.0)), ("Tablet", vec2(1024.0, 700.0)), ("Computer", vec2(1440.0, 760.0))];
const ACTIONS: [(&str, &str); 8] = [
    ("Nothing", ""),
    ("Open a screen", "Shows another screen"),
    ("Close this screen", "Hides the screen the button is on"),
    ("Start the game", "Closes the menu, and players can walk"),
    ("Buy", "Pays with a score and gets something"),
    ("Sell for Robux", "Sells a game pass or Robux item"),
    ("Go to a place", "Moves the player to a part"),
    ("Say something", "Shows a short message"),
];
const DEEP: [u8; 3] = [20, 22, 28];
const BLUE: [u8; 3] = [42, 107, 255];
const GREEN: [u8; 3] = [52, 199, 89];
const GOLD: [u8; 3] = [250, 204, 21];
const RED: [u8; 3] = [226, 74, 74];
const WHITE: [u8; 3] = [255, 255, 255];

/// How much a screen of this size shows the design bigger or smaller. The
/// same sum as `fit` in `luau/screens_client.luau`.
pub(super) fn scale_for(size: Vec2) -> f32 {
    let s = if size.x >= size.y { (size.x / 800.0).min(size.y / 360.0) } else { size.x / 520.0 };
    s.clamp(0.6, 1.5)
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Item {
    Button,
    Text,
    Panel,
    Picture,
    Health,
    Counter,
}

impl Item {
    const ALL: [Item; 6] = [Item::Button, Item::Text, Item::Counter, Item::Health, Item::Panel, Item::Picture];
    fn key(self) -> &'static str {
        match self {
            Item::Button => "Button",
            Item::Text => "Text",
            Item::Panel => "Panel",
            Item::Picture => "Picture",
            Item::Health => "Health",
            Item::Counter => "Counter",
        }
    }
    fn words(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Item::Button => ("Button", "click", "Opens, closes, buys or takes players somewhere"),
            Item::Text => ("Text", "text-size", "A title or a few words"),
            Item::Panel => ("Panel", "square", "A box to put other things on"),
            Item::Picture => ("Picture", "photo", "A picture from Roblox, by its number"),
            Item::Health => ("Health bar", "heart", "Shows the player's health by itself"),
            Item::Counter => ("Counter", "coin", "Shows coins or another score by itself"),
        }
    }
    fn of(a: &Attributes) -> Option<Item> {
        let k = a.get("Kind").and_then(attr_string)?;
        Item::ALL.into_iter().find(|i| i.key() == k)
    }
}

/// Which finger movement is under way: the thing as it was, and where from.
#[derive(Clone, Copy)]
struct Drag {
    item: Ref,
    from: Pos2,
    was: Rect,
    now: Rect,
    /// Which corner is pulled (-1 or 1 on each axis), or `None` to move.
    corner: Option<Vec2>,
}

#[derive(Clone, PartialEq, Debug)]
enum Page {
    Add,
    Item,
    Screens,
    Screen,
}

#[derive(Default)]
pub struct ScreensState {
    pub open: bool,
    screen: Option<Ref>,
    item: Option<Ref>,
    device: usize,
    drag: Option<Drag>,
    page: Option<Page>,
    page_open: bool,
    /// What was picked in the game before this opened, for "Go to a place".
    picked: Option<String>,
}

/// One thing on a screen, read from the document.
#[derive(Clone)]
struct Look {
    r: Ref,
    name: String,
    kind: Item,
    at: UDim2,
    size: UDim2,
    anchor: Vec2,
    fill: Color32,
    ink: Color32,
    text: String,
    text_size: f32,
    left: bool,
    round: f32,
    attrs: Attributes,
}

// ── Reading and writing the document ─────────────────────────────────────────

fn attrs_of(d: &Document, r: Ref) -> Attributes {
    match d.dom.get_by_ref(r).and_then(|i| i.properties.get(&ustr("Attributes"))) {
        Some(Variant::Attributes(a)) => a.clone(),
        _ => Attributes::new(),
    }
}

fn is_on(a: &Attributes, k: &str) -> bool {
    matches!(a.get(k), Some(Variant::Bool(true)))
}

fn service(d: &Document, class: &str) -> Option<Ref> {
    d.dom.root().children().iter().copied().find(|&r| d.dom.get_by_ref(r).is_some_and(|i| i.class.as_str() == class))
}

/// The screens made here, in their order.
pub(super) fn screens(d: &Document) -> Vec<(Ref, String)> {
    let Some(gui) = service(d, "StarterGui").and_then(|r| d.dom.get_by_ref(r)) else { return Vec::new() };
    gui.children()
        .iter()
        .filter_map(|&r| d.dom.get_by_ref(r).map(|i| (r, i)))
        .filter(|(r, i)| i.class.as_str() == "ScreenGui" && is_on(&attrs_of(d, *r), "RushScreen"))
        .map(|(r, i)| (r, i.name.clone()))
        .collect()
}

/// A screen in short, for the game check.
pub(super) struct Outline {
    pub name: String,
    pub open: bool,
    pub hold: bool,
    /// Each button's name, action and target.
    pub buttons: Vec<(String, String, String)>,
}

pub(super) fn outline(d: &Document) -> Vec<Outline> {
    screens(d)
        .into_iter()
        .map(|(r, name)| {
            let get = |a: &Attributes, k: &str| a.get(k).and_then(attr_string).unwrap_or_default();
            let buttons = root_of(d, r).map_or(Vec::new(), |x| looks(d, x)).into_iter().filter(|l| l.kind == Item::Button).map(|l| (l.name.clone(), get(&l.attrs, "Action"), get(&l.attrs, "Target"))).collect();
            Outline { name, open: matches!(d.prop(r, "Enabled"), Some(Variant::Bool(true)) | None), hold: is_on(&attrs_of(d, r), "Hold"), buttons }
        })
        .collect()
}

fn root_of(d: &Document, screen: Ref) -> Option<Ref> {
    let kids = d.dom.get_by_ref(screen)?.children();
    kids.iter().copied().find(|&r| d.dom.get_by_ref(r).is_some_and(|i| i.name == "Root"))
}

fn child(d: &Document, r: Ref, name: &str) -> Option<Ref> {
    d.dom.get_by_ref(r)?.children().iter().copied().find(|&c| d.dom.get_by_ref(c).is_some_and(|i| i.name == name))
}

fn color(d: &Document, r: Ref, prop: &str, clear: &str, or: [u8; 3]) -> Color32 {
    let [cr, cg, cb] = match d.prop(r, prop) {
        Some(Variant::Color3(c)) => [c.r, c.g, c.b].map(|v| (v * 255.0).round() as u8),
        Some(Variant::Color3uint8(c)) => [c.r, c.g, c.b],
        _ => or,
    };
    let a = 1.0 - num(d, r, clear).unwrap_or(0.0).clamp(0.0, 1.0);
    Color32::from_rgba_unmultiplied(cr, cg, cb, (a * 255.0).round() as u8)
}

fn num(d: &Document, r: Ref, prop: &str) -> Option<f32> {
    match d.prop(r, prop) {
        Some(Variant::Float32(v)) => Some(v),
        Some(Variant::Float64(v)) => Some(v as f32),
        Some(Variant::Int32(v)) => Some(v as f32),
        _ => None,
    }
}

fn udim2(x: (f32, f32), y: (f32, f32)) -> UDim2 {
    UDim2::new(UDim::new(x.0, x.1.round() as i32), UDim::new(y.0, y.1.round() as i32))
}

fn looks(d: &Document, root: Ref) -> Vec<Look> {
    let Some(inst) = d.dom.get_by_ref(root) else { return Vec::new() };
    let mut out: Vec<(i32, Look)> = Vec::new();
    for &r in inst.children() {
        let Some(i) = d.dom.get_by_ref(r) else { continue };
        let attrs = attrs_of(d, r);
        let Some(kind) = Item::of(&attrs) else { continue };
        let zero = UDim2::new(UDim::new(0.0, 0), UDim::new(0.0, 0));
        let at = |p: &str| match d.prop(r, p) {
            Some(Variant::UDim2(u)) => u,
            _ => zero,
        };
        let anchor = match d.prop(r, "AnchorPoint") {
            Some(Variant::Vector2(v)) => vec2(v.x, v.y),
            _ => Vec2::ZERO,
        };
        let words = child(d, r, "Words").unwrap_or(r);
        let round = child(d, r, "Round").and_then(|c| match d.prop(c, "CornerRadius") {
            Some(Variant::UDim(u)) => Some(u.offset as f32),
            _ => None,
        });
        out.push((
            num(d, r, "ZIndex").unwrap_or(1.0) as i32,
            Look {
                r,
                name: i.name.clone(),
                kind,
                at: at("Position"),
                size: at("Size"),
                anchor,
                fill: color(d, r, "BackgroundColor3", "BackgroundTransparency", DEEP),
                ink: color(d, words, "TextColor3", "TextTransparency", WHITE),
                text: match d.prop(words, "Text") {
                    Some(Variant::String(s)) => s,
                    _ => String::new(),
                },
                text_size: num(d, words, "TextSize").unwrap_or(18.0),
                left: matches!(d.prop(words, "TextXAlignment"), Some(Variant::Enum(e)) if e.to_u32() == 0),
                round: round.unwrap_or(0.0),
                attrs,
            },
        ));
    }
    out.sort_by_key(|(z, _)| *z);
    out.into_iter().map(|(_, l)| l).collect()
}

impl Look {
    /// Where it is on a root of this size.
    fn rect(&self, root: Vec2) -> Rect {
        let size = vec2(self.size.x.scale * root.x + self.size.x.offset as f32, self.size.y.scale * root.y + self.size.y.offset as f32);
        let at = pos2(self.at.x.scale * root.x + self.at.x.offset as f32, self.at.y.scale * root.y + self.at.y.offset as f32);
        Rect::from_min_size(at - size * self.anchor, size)
    }
    fn covers(&self) -> bool {
        self.size.x.scale >= 1.0 && self.size.y.scale >= 1.0
    }
}

/// The corner, edge or middle a rectangle belongs to.
fn hang(r: Rect, root: Vec2) -> Vec2 {
    let one = |c: f32, a: f32, b: f32, w: f32| {
        if (c - w * 0.5).abs() < w * 0.03 || (a < w * 0.2 && b > w * 0.8) {
            0.5
        } else if c < w * 0.36 {
            0.0
        } else if c > w * 0.64 {
            1.0
        } else {
            0.5
        }
    };
    vec2(one(r.center().x, r.left(), r.right(), root.x), one(r.center().y, r.top(), r.bottom(), root.y))
}

/// Position, size and anchor that put it at `r`, hanging from `a`.
fn place(r: Rect, root: Vec2, a: Vec2) -> [(&'static str, Variant); 3] {
    let at = r.min.to_vec2() + r.size() * a - root * a;
    [
        ("AnchorPoint", Variant::Vector2(Vector2::new(a.x, a.y))),
        ("Position", Variant::UDim2(udim2((a.x, at.x), (a.y, at.y)))),
        ("Size", Variant::UDim2(udim2((0.0, r.width()), (0.0, r.height())))),
    ]
}

/// A name no other child has.
fn free_name(d: &Document, parent: Ref, want: &str, me: Option<Ref>) -> String {
    let taken: Vec<String> = d.dom.get_by_ref(parent).map_or(Vec::new(), |p| p.children().iter().filter(|&&c| Some(c) != me).filter_map(|&c| d.dom.get_by_ref(c)).map(|i| i.name.clone()).collect());
    let want = want.trim();
    let want = if want.is_empty() { "Thing" } else { want };
    if !taken.iter().any(|n| n == want) {
        return want.to_string();
    }
    (2..).map(|n| format!("{want} {n}")).find(|n| !taken.contains(n)).unwrap_or_default()
}

fn rgb([r, g, b]: [u8; 3]) -> Color3 {
    Color3::new(f32::from(r) / 255.0, f32::from(g) / 255.0, f32::from(b) / 255.0)
}

fn round(px: i32) -> InstanceBuilder {
    InstanceBuilder::new("UICorner").with_name("Round").with_property("CornerRadius", UDim::new(0.0, px))
}

fn words(class: &str, text: &str, size: f32, ink: [u8; 3]) -> InstanceBuilder {
    InstanceBuilder::new(class)
        .with_property("BorderSizePixel", 0i32)
        .with_property("Text", text.to_string())
        .with_property("TextSize", size)
        .with_property("TextWrapped", true)
        .with_property("TextColor3", rgb(ink))
        .with_property("Font", Enum::from_u32(19))
}

type Set = Vec<(&'static str, Variant)>;

/// Something to put on a screen: its kind, name, place, words, fill and settings.
struct Made {
    kind: Item,
    name: &'static str,
    r: Rect,
    text: &'static str,
    fill: [u8; 3],
    set: Set,
    size: f32,
}

fn made(kind: Item, name: &'static str, r: [f32; 4], text: &'static str, fill: [u8; 3], size: f32, set: Set) -> Made {
    Made { kind, name, r: Rect::from_min_size(pos2(r[0], r[1]), vec2(r[2], r[3])), text, fill, set, size }
}

fn build(m: &Made, root: Vec2, a: Vec2, z: i32) -> InstanceBuilder {
    let mut attrs = Attributes::new().with("Kind", Variant::String(m.kind.key().into()));
    if m.kind == Item::Counter {
        attrs = attrs.with("Stat", Variant::String("Coins".into()));
    }
    if m.kind == Item::Button {
        attrs = attrs.with("Action", Variant::String("Nothing".into()));
    }
    for (k, v) in &m.set {
        attrs = attrs.with(*k, v.clone());
    }
    let full = UDim2::new(UDim::new(1.0, 0), UDim::new(1.0, 0));
    let b = match m.kind {
        Item::Button => words("TextButton", m.text, m.size, WHITE).with_property("AutoButtonColor", true).with_child(round(14)),
        Item::Text => words("TextLabel", m.text, m.size, m.fill).with_property("BackgroundTransparency", 1.0f32).with_property("TextStrokeTransparency", 0.7f32),
        Item::Panel => InstanceBuilder::new("Frame").with_property("BackgroundTransparency", 0.08f32).with_child(round(22)),
        Item::Picture => InstanceBuilder::new("ImageLabel").with_property("BackgroundTransparency", 0.6f32).with_property("ScaleType", Enum::from_u32(3)).with_child(round(14)),
        Item::Health => InstanceBuilder::new("Frame")
            .with_property("BackgroundTransparency", 0.25f32)
            .with_child(round(12))
            .with_child(InstanceBuilder::new("Frame").with_name("Fill").with_property("Size", full).with_property("BorderSizePixel", 0i32).with_property("BackgroundColor3", rgb(GREEN)).with_child(round(12)))
            .with_child(words("TextLabel", "100", m.size, WHITE).with_name("Words").with_property("Size", full).with_property("BackgroundTransparency", 1.0f32).with_property("ZIndex", 2i32)),
        Item::Counter => InstanceBuilder::new("Frame")
            .with_property("BackgroundTransparency", 0.25f32)
            .with_child(round(18))
            .with_child(
                InstanceBuilder::new("Frame")
                    .with_name("Coin")
                    .with_property("AnchorPoint", Vector2::new(0.0, 0.5))
                    .with_property("Position", udim2((0.0, 8.0), (0.5, 0.0)))
                    .with_property("Size", udim2((0.0, 20.0), (0.0, 20.0)))
                    .with_property("BorderSizePixel", 0i32)
                    .with_property("BackgroundColor3", rgb(GOLD))
                    .with_child(round(10)),
            )
            .with_child(
                words("TextLabel", "0", m.size, WHITE)
                    .with_name("Words")
                    .with_property("Position", udim2((0.0, 36.0), (0.0, 0.0)))
                    .with_property("Size", udim2((1.0, -46.0), (1.0, 0.0)))
                    .with_property("BackgroundTransparency", 1.0f32)
                    .with_property("TextWrapped", false)
                    .with_property("TextXAlignment", Enum::from_u32(0)),
            ),
    };
    let mut b = b.with_name(m.name).with_property("BorderSizePixel", 0i32).with_property("ZIndex", z);
    if m.kind != Item::Text {
        b = b.with_property("BackgroundColor3", rgb(m.fill));
    }
    for (k, v) in place(m.r, root, a) {
        b = b.with_property(k, v);
    }
    b.with_property("Attributes", Variant::Attributes(attrs))
}

/// The screens to start from.
pub(super) const STARTS: [(&str, &str, &str); 4] = [
    ("Health and coins", "heart", "A health bar and a coin counter, always there"),
    ("Main menu", "player-play", "A title and a Play button before the game starts"),
    ("Shop", "shopping-cart", "Three things to buy, and a button that opens it"),
    ("Empty screen", "square-plus", "Build your own"),
];

fn things(start: &str) -> Vec<Made> {
    use Item::*;
    let s = |x: &str| Variant::String(x.into());
    let n = Variant::Float64;
    match start {
        "Health and coins" => vec![
            made(Health, "Health bar", [290.0, 14.0, 220.0, 26.0], "", DEEP, 15.0, vec![]),
            made(Counter, "Coins", [664.0, 14.0, 122.0, 36.0], "", DEEP, 18.0, vec![]),
        ],
        "Main menu" => vec![
            made(Panel, "Back", [220.0, 50.0, 360.0, 260.0], "", DEEP, 18.0, vec![]),
            made(Text, "Title", [240.0, 78.0, 320.0, 90.0], "My game", WHITE, 40.0, vec![]),
            made(Button, "Play", [300.0, 206.0, 200.0, 60.0], "Play", BLUE, 24.0, vec![("Action", s("Start the game"))]),
        ],
        "Shop" => {
            let mut v = vec![
                made(Panel, "Back", [190.0, 28.0, 420.0, 304.0], "", DEEP, 18.0, vec![]),
                made(Text, "Title", [260.0, 42.0, 280.0, 40.0], "Shop", WHITE, 26.0, vec![]),
                made(Button, "Close", [556.0, 40.0, 42.0, 42.0], "X", RED, 18.0, vec![("Action", s("Close this screen"))]),
            ];
            for (i, (name, text, item, price, power)) in [("Buy sword", "Sword\n25 Coins", "Sword", 25.0, 35.0), ("Buy shoes", "Speed shoes\n50 Coins", "Speed shoes", 50.0, 40.0), ("Buy shield", "Shield\n75 Coins", "Shield", 75.0, 50.0)].into_iter().enumerate() {
                let set = vec![("Action", s("Buy")), ("Gives", s(item)), ("Price", n(price)), ("Stat", s("Coins")), ("Strength", n(power))];
                v.push(made(Button, name, [212.0 + i as f32 * 130.0, 110.0, 116.0, 190.0], text, [[54, 84, 214], [226, 120, 34], [36, 148, 92]][i], 17.0, set));
            }
            v
        }
        _ => vec![],
    }
}

fn screen(name: &str, open: bool, hold: bool, items: &[Made]) -> InstanceBuilder {
    let half = UDim2::new(UDim::new(0.5, 0), UDim::new(0.5, 0));
    let full = UDim2::new(UDim::new(1.0, 0), UDim::new(1.0, 0));
    let size = DEVICES[0].1;
    let mut root = InstanceBuilder::new("Frame")
        .with_name("Root")
        .with_property("AnchorPoint", Vector2::new(0.5, 0.5))
        .with_property("Position", half)
        .with_property("Size", full)
        .with_property("BackgroundTransparency", 1.0f32)
        .with_property("BorderSizePixel", 0i32)
        .with_child(InstanceBuilder::new("UIScale"));
    let panel = items.iter().find(|m| m.kind == Item::Panel).map(|m| m.r);
    for (i, m) in items.iter().enumerate() {
        let a = match panel {
            Some(p) if p.contains(m.r.center()) => hang(p, size),
            _ => hang(m.r, size),
        };
        root = root.with_child(build(m, size, a, i as i32 + 1));
    }
    let attrs = Attributes::new().with("RushScreen", Variant::Bool(true)).with("Hold", Variant::Bool(hold));
    InstanceBuilder::new("ScreenGui")
        .with_name(name)
        .with_property("Enabled", open)
        .with_property("ResetOnSpawn", false)
        .with_property("ZIndexBehavior", Enum::from_u32(1))
        .with_property("DisplayOrder", if hold { 20i32 } else { 1i32 })
        .with_property("Attributes", Variant::Attributes(attrs))
        .with_child(root)
}

/// Puts one of [`STARTS`] into the game, with the scripts it needs.
pub(super) fn add_start(d: &mut Document, start: &str) -> Option<Ref> {
    let gui = service(d, "StarterGui")?;
    // A menu would lie over the world while building. The screen maker shows it;
    // Play and Roblox don't look at this switch. Somebody's own screens stay.
    let first = !d.dom.get_by_ref(gui).is_some_and(|g| g.children().iter().any(|&c| d.class_of(c).as_deref() == Some("ScreenGui")));
    if first {
        d.set_props("Hide screens while building", vec![(gui, ustr("ShowDevelopmentGui"), Variant::Bool(false))], None);
    }
    keep_scripts(d);
    let want = if start == "Empty screen" { "Screen" } else { start };
    let name = free_name(d, gui, want, None);
    if start == "Shop" {
        // The button that opens it goes on the screen that is always there.
        let made_ = made(Item::Button, "Shop button", [14.0, 150.0, 96.0, 48.0], "Shop", BLUE, 18.0, vec![("Action", Variant::String("Open a screen".into())), ("Target", Variant::String(name.clone()))]);
        let size = DEVICES[0].1;
        let hud = screens(d).into_iter().find(|(r, _)| matches!(d.prop(*r, "Enabled"), Some(Variant::Bool(true)) | None) && !is_on(&attrs_of(d, *r), "Hold"));
        match hud.and_then(|(r, _)| root_of(d, r)) {
            Some(root) => {
                let z = looks(d, root).len() as i32 + 1;
                let mut made_ = made_;
                // Beside whatever is there already.
                while looks(d, root).iter().any(|l| l.rect(size).intersects(made_.r)) && made_.r.bottom() < 300.0 {
                    made_.r = made_.r.translate(vec2(0.0, 56.0));
                }
                let mut b = build(&made_, size, hang(made_.r, size), z);
                b = b.with_name(free_name(d, root, "Shop button", None));
                d.insert(root, b);
            }
            None => {
                let mut items = things("Health and coins");
                items.push(made_);
                let n = free_name(d, gui, "Health and coins", None);
                d.insert(gui, screen(&n, true, false, &items));
            }
        }
    }
    let r = d.insert(gui, screen(&name, start != "Shop", start == "Main menu", &things(start)));
    Some(r)
}

/// The two scripts behind the screens: put in once, and brought up to date
/// unless someone changed them by hand.
fn keep_scripts(d: &mut Document) {
    let sps = service(d, "StarterPlayer").and_then(|s| d.find_child(s, "StarterPlayerScripts").or(Some(s)));
    for (class, home, src) in [("Script", service(d, "ServerScriptService"), behaviors::screens_server()), ("LocalScript", sps, CLIENT.to_string())] {
        let Some(home) = home else { continue };
        let hash = source_hash(&src);
        if let Some(r) = child(d, home, SCRIPT) {
            let mut a = attrs_of(d, r);
            let old = a.get("RushHash").and_then(attr_string);
            let now = match d.prop(r, "Source") {
                Some(Variant::String(s)) => s,
                _ => String::new(),
            };
            if old.as_deref() == Some(source_hash(&now).as_str()) && old.as_deref() != Some(hash.as_str()) {
                a.insert("RushHash".into(), Variant::String(hash));
                d.set_props("Update screens", vec![(r, ustr("Source"), Variant::String(src)), (r, ustr("Attributes"), Variant::Attributes(a))], None);
            }
            continue;
        }
        let a = Attributes::new().with("RushHash", Variant::String(hash));
        d.insert(home, InstanceBuilder::new(class).with_name(SCRIPT).with_property("Source", src).with_property("Attributes", Variant::Attributes(a)));
    }
}

// ── The editor ───────────────────────────────────────────────────────────────

impl Editor {
    pub fn rush_open_screens(&mut self) {
        let d = &self.game.doc;
        let picked = d.selection.first().and_then(|r| d.dom.get_by_ref(*r)).map(|i| i.name.clone());
        let s = &mut self.rush.screens;
        s.open = true;
        s.picked = picked;
        s.device = 0;
        self.mobile_ui.open_drawer = None;
        self.rush.shell.paint = false;
        self.rush.shell.sheet_open = false;
        if !screens(&self.game.doc).is_empty() {
            keep_scripts(&mut self.game.doc);
        }
    }

    /// Android back. Returns whether it did something.
    pub fn rush_screens_back(&mut self) -> bool {
        let s = &mut self.rush.screens;
        if !s.open {
            return false;
        }
        if s.page_open {
            s.page_open = false;
        } else if s.item.take().is_none() {
            s.open = false;
        }
        true
    }

    fn rush_screens_show(&mut self, p: Page) {
        haptic(HapticKind::Tick);
        self.rush.screens.page = Some(p);
        self.rush.screens.page_open = true;
    }

    /// The screen maker over the editor. Returns whether it is showing.
    pub fn rush_screens(&mut self, ui: &mut Ui, ctx: &Context) -> bool {
        if !self.rush.screens.open {
            return false;
        }
        let list = screens(&self.game.doc);
        {
            // Undo and the Explorer can take things away.
            let s = &mut self.rush.screens;
            if !s.screen.is_some_and(|r| list.iter().any(|(x, _)| *x == r)) {
                s.screen = list.first().map(|x| x.0);
                s.item = None;
            }
            if s.item.is_some_and(|r| self.game.doc.dom.get_by_ref(r).is_none() || !self.game.doc.exists(r)) {
                s.item = None;
            }
        }
        let ins = crate::android_bridge::safe_insets_for(ctx);
        egui::CentralPanel::default().frame(egui::Frame::NONE.fill(t::bg())).show(ui, |ui| {
            let full = ui.max_rect();
            let r = Rect::from_min_max(pos2(full.left() + ins[0].max(12.0), full.top() + ins[1].max(6.0)), pos2(full.right() - ins[2].max(12.0), full.bottom() - ins[3].max(8.0)));
            let bar = Rect::from_min_size(r.min, vec2(r.width(), 46.0));
            let name = list.iter().find(|x| Some(x.0) == self.rush.screens.screen).map_or("Screens", |x| x.1.as_str());
            self.rush_screens_bar(ui, bar, name, !list.is_empty());
            let body = Rect::from_min_max(pos2(r.left(), bar.bottom() + 8.0), r.max);
            match self.rush.screens.screen {
                Some(s) => self.rush_screens_canvas(ui, body, s),
                None => self.rush_screens_first(ui, body),
            }
        });
        self.rush_screens_sheet(ctx);
        true
    }

    fn rush_screens_bar(&mut self, ui: &mut Ui, r: Rect, name: &str, any: bool) {
        let narrow = r.width() < 560.0;
        let at = |x: f32, w: f32| Rect::from_min_size(pos2(x, r.top() + 3.0), vec2(w, 40.0));
        let put = |ui: &mut Ui, r: Rect, f: &mut dyn FnMut(&mut Ui) -> bool| {
            let mut c = ui.new_child(egui::UiBuilder::new().max_rect(r));
            f(&mut c)
        };
        if put(ui, at(r.right() - 76.0, 76.0), &mut |ui| kit::button_h(ui, vec2(76.0, 40.0), None, "Done", Kind::Primary).clicked()) {
            haptic(HapticKind::Click);
            self.rush.screens.open = false;
        }
        if !any {
            kit::text(ui.painter(), pos2(r.left() + 6.0, r.center().y), Align2::LEFT_CENTER, "Screens", t::TYPE_TITLE, W::Bold, t::text());
            return;
        }
        // The screen's name opens the list of screens.
        let w = if narrow { (r.width() - 76.0 - 150.0).max(90.0) } else { 190.0 };
        let nr = at(r.left(), w);
        let resp = ui.interact(nr, Id::new("rush_screens_name"), Sense::click());
        kit::paint_pressable(ui, nr, &resp, "Screens", |ui, r, k| {
            ui.painter().rect_filled(r, t::radius(14), kit::pressed_fill(t::surface(), k));
            kit::text_in(ui.painter(), pos2(r.left() + 14.0, r.center().y), Align2::LEFT_CENTER, name, t::TYPE_BODY, W::Semibold, t::text(), r.width() - 44.0);
            ti::paint(ui.painter(), Rect::from_center_size(pos2(r.right() - 18.0, r.center().y), Vec2::splat(16.0)), "chevron-down", t::text_dim());
        });
        if resp.clicked() {
            self.rush_screens_show(Page::Screens);
        }
        let mut x = nr.right() + 8.0;
        for (icon, name, on) in [("arrow-back-up", "Undo", self.game.doc.can_undo().is_some()), ("arrow-forward-up", "Redo", self.game.doc.can_redo().is_some()), ("settings", "This screen", true)] {
            let hit = put(ui, Rect::from_min_size(pos2(x, r.top() + 1.0), vec2(44.0, 44.0)), &mut |ui| {
                if !on {
                    ui.multiply_opacity(0.35);
                }
                kit::icon_button(ui, 38.0, icon, name).clicked()
            });
            x += 44.0;
            if hit && on {
                match name {
                    "Undo" => {
                        self.game.doc.undo();
                    }
                    "Redo" => {
                        self.game.doc.redo();
                    }
                    _ => self.rush_screens_show(Page::Screen),
                }
            }
        }
        if !narrow {
            let labels: Vec<&str> = DEVICES.iter().map(|d| d.0).collect();
            let w = (r.right() - 84.0 - x - 8.0).min(340.0);
            if w > 220.0 {
                let mut c = ui.new_child(egui::UiBuilder::new().max_rect(at(r.right() - 88.0 - w, w)));
                if let Some(i) = kit::segmented(&mut c, Id::new("rush_screens_device"), &labels, self.rush.screens.device, w, 38.0) {
                    haptic(HapticKind::Tick);
                    self.rush.screens.device = i;
                }
            }
        }
    }

    /// Nothing made yet: what to start with.
    fn rush_screens_first(&mut self, ui: &mut Ui, r: Rect) {
        let mut c = ui.new_child(egui::UiBuilder::new().max_rect(r));
        let mut pick = None;
        egui::ScrollArea::vertical().id_salt("rush_screens_first").auto_shrink([false, false]).show(&mut c, |ui| {
            let w = ui.available_width().min(640.0);
            ui.vertical_centered(|ui| {
                ui.set_max_width(w);
                kit::label(ui, "Make what players see on their screen: a menu, buttons, a health bar, a coin counter. Pick one to start with. You can change everything.", t::TYPE_BODY, W::Regular, t::text_dim());
                ui.add_space(14.0);
                pick = starts(ui);
            });
        });
        if let Some(s) = pick {
            self.rush_screens_start(s);
        }
    }

    fn rush_screens_start(&mut self, start: &str) {
        haptic(HapticKind::Click);
        match add_start(&mut self.game.doc, start) {
            Some(r) => {
                self.rush.screens.screen = Some(r);
                self.rush.screens.item = None;
                self.rush.screens.page_open = false;
            }
            None => self.show_mobile_toast("alert-triangle", "This game has no StarterGui to put screens in", ActionToastTone::Neutral),
        }
    }

    // ── Canvas ───────────────────────────────────────────────────────────────

    fn rush_screens_canvas(&mut self, ui: &mut Ui, area: Rect, screen: Ref) {
        let Some(root) = root_of(&self.game.doc, screen) else { return };
        let narrow = area.width() < 560.0;
        let mut area = area;
        if narrow {
            let labels: Vec<&str> = DEVICES.iter().map(|d| d.0).collect();
            let mut c = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(area.min, vec2(area.width(), 38.0))));
            if let Some(i) = kit::segmented(&mut c, Id::new("rush_screens_device"), &labels, self.rush.screens.device, area.width(), 38.0) {
                haptic(HapticKind::Tick);
                self.rush.screens.device = i;
            }
            area.min.y += 46.0;
        }
        let tools = Rect::from_min_max(pos2(area.left(), area.bottom() - 48.0), area.max);
        area.max.y = tools.top() - 8.0;

        let device = DEVICES[self.rush.screens.device.min(DEVICES.len() - 1)].1;
        let fit = (area.width() / device.x).min(area.height() / device.y).max(0.05);
        let glass = Rect::from_center_size(area.center(), device * fit);
        let k = fit * scale_for(device);
        let size = device / scale_for(device);
        let to = |p: Pos2| glass.min + p.to_vec2() * k;
        let back = |p: Pos2| ((p - glass.min) / k).to_pos2();
        let shown = |r: Rect| Rect::from_min_max(to(r.min), to(r.max));

        let list = looks(&self.game.doc, root);
        let resp = ui.interact(area, Id::new("rush_screens_canvas"), Sense::click_and_drag());
        let p = ui.painter().with_clip_rect(area.expand(6.0));
        // The game behind it, only hinted at.
        backdrop(&p, glass);
        p.rect_stroke(glass, t::radius(6), Stroke::new(1.5, t::border()), StrokeKind::Outside);
        // Where Roblox puts its own stick and jump button on a phone.
        if self.rush.screens.device < 2 {
            let ghost = Color32::from_white_alpha(38);
            for (at, rad) in [(pos2(96.0, size.y - 86.0), 44.0), (pos2(size.x - 70.0, size.y - 66.0), 34.0)] {
                p.circle(to(at), rad * k, ghost, Stroke::new(1.5, Color32::from_white_alpha(80)));
            }
        }
        let drag = self.rush.screens.drag;
        let rect_of = |l: &Look| drag.filter(|d| d.item == l.r).map_or_else(|| l.rect(size), |d| d.now);
        let carried: Vec<Ref> = drag.filter(|d| d.corner.is_none()).and_then(|d| list.iter().position(|l| l.r == d.item)).map_or(Vec::new(), |i| riders(&list, i, size));
        let shift = drag.map_or(Vec2::ZERO, |d| d.now.min - d.was.min);
        for l in &list {
            let mut r = rect_of(l);
            if carried.contains(&l.r) {
                r = r.translate(shift);
            }
            paint_look(&p, l, shown(r), k);
        }

        // ── Fingers ──
        let sel = self.rush.screens.item;
        let sel_rect = sel.and_then(|s| list.iter().find(|l| l.r == s)).map(|l| (l.clone(), rect_of(l)));
        let grip = |c: Vec2, r: Rect| {
            let r = shown(r).expand(9.0);
            pos2(if c.x < 0.0 { r.left() } else { r.right() }, if c.y < 0.0 { r.top() } else { r.bottom() })
        };
        const CORNERS: [Vec2; 4] = [vec2(1.0, 1.0), vec2(-1.0, -1.0), vec2(1.0, -1.0), vec2(-1.0, 1.0)];
        let hit = |at: Pos2| list.iter().rev().find(|l| !l.covers() && shown(rect_of(l)).expand2(((vec2(34.0, 34.0) - shown(rect_of(l)).size()) * 0.5).max(Vec2::ZERO)).contains(at)).or_else(|| list.iter().rev().find(|l| l.covers()));
        if resp.drag_started() {
            if let Some(at) = ui.input(|i| i.pointer.press_origin()).or(resp.interact_pointer_pos()) {
                let corner = sel_rect.as_ref().filter(|(l, _)| !l.covers()).and_then(|(l, r)| CORNERS.into_iter().filter(|c| grip(*c, *r).distance(at) < 22.0).min_by(|a, b| grip(*a, *r).distance(at).total_cmp(&grip(*b, *r).distance(at))).map(|c| (l.r, c, *r)));
                // The thing that is picked goes first, even under another one.
                let own = sel_rect.as_ref().filter(|(l, r)| !l.covers() && shown(*r).contains(at)).map(|(l, r)| (l.r, *r));
                let what = corner.map(|(r, c, was)| (r, Some(c), was)).or_else(|| own.map(|(r, was)| (r, None, was))).or_else(|| hit(at).filter(|l| !l.covers()).map(|l| (l.r, None, l.rect(size))));
                if let Some((item, corner, was)) = what {
                    if self.rush.screens.item != Some(item) {
                        haptic(HapticKind::Tick);
                    }
                    self.rush.screens.item = Some(item);
                    self.rush.screens.drag = Some(Drag { item, from: back(at), was, now: was, corner });
                }
            }
        }
        if let (Some(mut d), Some(at)) = (self.rush.screens.drag, resp.interact_pointer_pos()) {
            let by = back(at) - d.from;
            let others: Vec<Rect> = list.iter().filter(|l| l.r != d.item && !carried.contains(&l.r) && !l.covers()).map(|l| l.rect(size)).collect();
            let (now, gx, gy) = match d.corner {
                None => {
                    let (r, gx, gy) = snap(d.was.translate(by), size, &others, 6.0 / k.max(0.2) * 0.8);
                    (r, gx, gy)
                }
                Some(c) => {
                    let mut r = d.was;
                    let least = vec2(24.0, 14.0);
                    if c.x > 0.0 { r.max.x = (r.max.x + by.x).max(r.min.x + least.x) } else { r.min.x = (r.min.x + by.x).min(r.max.x - least.x) }
                    if c.y > 0.0 { r.max.y = (r.max.y + by.y).max(r.min.y + least.y) } else { r.min.y = (r.min.y + by.y).min(r.max.y - least.y) }
                    (Rect::from_min_max(pos2(even(r.min.x), even(r.min.y)), pos2(even(r.max.x), even(r.max.y))), None, None)
                }
            };
            let line = Stroke::new(1.5, Color32::from_rgb(255, 92, 160));
            if let Some(x) = gx {
                p.line_segment([to(pos2(x, 0.0)), to(pos2(x, size.y))], line);
            }
            if let Some(y) = gy {
                p.line_segment([to(pos2(0.0, y)), to(pos2(size.x, y))], line);
            }
            d.now = now;
            self.rush.screens.drag = Some(d);
        }
        if resp.drag_stopped() {
            if let Some(d) = self.rush.screens.drag.take() {
                if d.now != d.was {
                    self.rush_screens_move(&list, d, size);
                }
            }
        } else if !resp.dragged() && !resp.drag_started() {
            self.rush.screens.drag = None;
        }
        if resp.clicked() {
            if let Some(at) = resp.interact_pointer_pos() {
                let new = hit(at).map(|l| l.r);
                if new.is_some() {
                    haptic(HapticKind::Tick);
                }
                // A second tap opens what it says and does.
                if new.is_some() && new == self.rush.screens.item {
                    self.rush_screens_show(Page::Item);
                }
                self.rush.screens.item = new;
            }
        }
        if let Some((l, r)) = &sel_rect {
            let r = shown(*r);
            p.rect_stroke(r.expand(3.0), t::radius(8), Stroke::new(2.0, t::accent_ink()), StrokeKind::Outside);
            if !l.covers() {
                for c in CORNERS {
                    let g = grip(c, l.rect(size));
                    let g = drag.filter(|d| d.item == l.r).map_or(g, |d| grip(c, d.now));
                    p.circle(g, 7.0, Color32::WHITE, Stroke::new(2.0, t::accent()));
                }
            }
        }
        if list.is_empty() {
            kit::text(&p, glass.center(), Align2::CENTER_CENTER, "Tap Add to put something here", t::TYPE_BODY, W::Semibold, Color32::from_white_alpha(230));
        }
        self.rush_screens_tools(ui, tools, root, &list);
    }

    /// Saves a finished drag, with whatever stands on a panel that moved.
    fn rush_screens_move(&mut self, list: &[Look], d: Drag, size: Vec2) {
        let Some(i) = list.iter().position(|l| l.r == d.item) else { return };
        let mut now: Vec<(usize, Rect)> = vec![(i, d.now)];
        if d.corner.is_none() {
            let by = d.now.min - d.was.min;
            for r in riders(list, i, size) {
                if let Some(j) = list.iter().position(|l| l.r == r) {
                    now.push((j, list[j].rect(size).translate(by)));
                }
            }
        }
        let at = |j: usize| now.iter().find(|(n, _)| *n == j).map_or_else(|| list[j].rect(size), |x| x.1);
        let mut edits = Vec::new();
        for &(j, r) in &now {
            // On a panel: hang from where the panel hangs, so they stay together.
            let panel = (0..j).rev().filter(|&p| list[p].kind == Item::Panel && !list[p].covers()).map(at).find(|p| p.contains(r.center()) && p.area() > r.area());
            let a = hang(panel.unwrap_or(r), size);
            edits.extend(place(r, size, a).map(|(k, v)| (list[j].r, ustr(k), v)));
        }
        haptic(HapticKind::Tick);
        self.game.doc.set_props(if d.corner.is_some() { "Resize" } else { "Move" }, edits, None);
    }

    fn rush_screens_tools(&mut self, ui: &mut Ui, r: Rect, root: Ref, list: &[Look]) {
        let sel = self.rush.screens.item.and_then(|s| list.iter().position(|l| l.r == s));
        let mut jobs: Vec<(&str, &str)> = vec![("plus", "Add")];
        if sel.is_some() {
            jobs.extend([("pencil", "Edit"), ("copy", "Copy"), ("stack-push", "Forward"), ("stack-pop", "Back"), ("trash", "Delete")]);
        }
        let w = (r.width() / jobs.len() as f32).min(112.0);
        let x0 = r.center().x - w * jobs.len() as f32 * 0.5;
        for (i, (icon, name)) in jobs.iter().enumerate() {
            let c = Rect::from_min_size(pos2(x0 + i as f32 * w, r.top()), vec2(w, r.height())).shrink2(vec2(3.0, 0.0));
            let resp = ui.interact(c, Id::new(("rush_screens_tool", *name)), Sense::click());
            kit::paint_pressable(ui, c, &resp, name, |ui, c, k| {
                let main = *name == "Add";
                ui.painter().rect_filled(c, t::radius(16), kit::pressed_fill(if main { t::accent() } else { t::surface() }, k));
                let ink = if main { t::on_accent() } else if *name == "Delete" { t::danger() } else { t::text() };
                if c.width() < 78.0 {
                    ti::paint(ui.painter(), Rect::from_center_size(c.center() - vec2(0.0, 7.0), Vec2::splat(18.0)), icon, ink);
                    kit::text_in(ui.painter(), pos2(c.center().x, c.bottom() - 11.0), Align2::CENTER_CENTER, name, 10.5, W::Medium, ink, c.width());
                } else {
                    ti::paint(ui.painter(), Rect::from_center_size(pos2(c.left() + 22.0, c.center().y), Vec2::splat(18.0)), icon, ink);
                    kit::text_in(ui.painter(), pos2(c.left() + 38.0, c.center().y), Align2::LEFT_CENTER, name, t::TYPE_LABEL + 1.0, W::Semibold, ink, c.width() - 42.0);
                }
            });
            if !resp.clicked() {
                continue;
            }
            haptic(HapticKind::Tick);
            match (*name, sel) {
                ("Add", _) => self.rush_screens_show(Page::Add),
                ("Edit", _) => self.rush_screens_show(Page::Item),
                ("Copy", Some(i)) => {
                    let l = &list[i];
                    if let Some(b) = clone_of(&self.game.doc, l.r) {
                        let name = free_name(&self.game.doc, root, &l.name, None);
                        let mut at = l.at;
                        at.x.offset += 18;
                        at.y.offset += 18;
                        let z = list.len() as i32 + 1;
                        let new = self.game.doc.insert(root, b.with_name(name).with_property("Position", at).with_property("ZIndex", z));
                        self.rush.screens.item = Some(new);
                    }
                }
                ("Forward" | "Back", Some(i)) => {
                    let mut order: Vec<Ref> = list.iter().map(|l| l.r).collect();
                    let j = if *name == "Forward" { (i + 1).min(order.len() - 1) } else { i.saturating_sub(1) };
                    order.swap(i, j);
                    let edits = order.into_iter().enumerate().map(|(z, r)| (r, ustr("ZIndex"), Variant::Int32(z as i32 + 1))).collect();
                    self.game.doc.set_props("Order", edits, None);
                }
                ("Delete", Some(i)) => {
                    self.game.doc.remove(&[list[i].r]);
                    self.rush.screens.item = None;
                    self.show_mobile_toast("trash", "Deleted. Undo brings it back", ActionToastTone::Neutral);
                }
                _ => {}
            }
        }
    }

    // ── Sheets ───────────────────────────────────────────────────────────────

    fn rush_screens_sheet(&mut self, ctx: &Context) {
        let Some(page) = self.rush.screens.page.clone() else { return };
        let mut open = self.rush.screens.page_open;
        let item = self.rush.screens.item;
        let title = match &page {
            Page::Add => "Add to the screen".to_string(),
            Page::Item => item.and_then(|r| self.game.doc.dom.get_by_ref(r)).map_or(String::new(), |i| i.name.clone()),
            Page::Screens => "Your screens".to_string(),
            Page::Screen => "This screen".to_string(),
        };
        let shown = kit::sheet(ctx, kit::Sheet { id: "screens", title: &title, tall: 0.72 }, &mut open, |ui, open| {
            egui::ScrollArea::vertical().id_salt(("rush_screens_sheet", &title)).auto_shrink([false, false]).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                match page {
                    Page::Add => self.rush_screens_add(ui, open),
                    Page::Item => self.rush_screens_item(ui, open),
                    Page::Screens => self.rush_screens_list(ui, open),
                    Page::Screen => self.rush_screens_one(ui, open),
                }
                ui.add_space(28.0);
            });
        });
        // A tap inside may have asked for another page.
        self.rush.screens.page_open = open;
        if shown.is_none() && !open {
            self.rush.screens.page = None;
        }
    }

    fn rush_screens_add(&mut self, ui: &mut Ui, open: &mut bool) {
        let Some(root) = self.rush.screens.screen.and_then(|s| root_of(&self.game.doc, s)) else { return };
        let mut pick = None;
        kit::group(ui, "", "", |ui| {
            for (i, it) in Item::ALL.into_iter().enumerate() {
                let (name, icon, sub) = it.words();
                if kit::row(ui, Some((icon, t::accent())), name, sub, Trail::None, i + 1 == Item::ALL.len()).clicked() {
                    pick = Some(it);
                }
            }
        });
        let Some(kind) = pick else { return };
        let (name, _, _) = kind.words();
        let m = match kind {
            Item::Button => made(kind, name, [320.0, 156.0, 160.0, 50.0], "Button", BLUE, 18.0, vec![]),
            Item::Text => made(kind, name, [280.0, 60.0, 240.0, 40.0], "Some words", WHITE, 24.0, vec![]),
            Item::Panel => made(kind, name, [220.0, 60.0, 360.0, 240.0], "", DEEP, 18.0, vec![]),
            Item::Picture => made(kind, name, [350.0, 130.0, 100.0, 100.0], "", [196, 202, 212], 18.0, vec![]),
            Item::Health => made(kind, name, [290.0, 14.0, 220.0, 26.0], "", DEEP, 15.0, vec![]),
            Item::Counter => made(kind, name, [664.0, 14.0, 122.0, 36.0], "", DEEP, 18.0, vec![]),
        };
        let size = DEVICES[0].1;
        let list = looks(&self.game.doc, root);
        let mut m = m;
        // Not on top of its twin.
        while list.iter().any(|l| (l.rect(size).min - m.r.min).length() < 8.0) && m.r.bottom() < size.y - 60.0 {
            m.r = m.r.translate(vec2(0.0, 44.0));
        }
        let panel = list.iter().rev().filter(|l| l.kind == Item::Panel && !l.covers()).map(|l| l.rect(size)).find(|p| p.contains(m.r.center()) && p.area() > m.r.area());
        let a = hang(panel.unwrap_or(m.r), size);
        // A panel goes under what is there; everything else on top.
        let z = if kind == Item::Panel { 0 } else { list.len() as i32 + 1 };
        let b = build(&m, size, a, z).with_name(free_name(&self.game.doc, root, name, None));
        let r = self.game.doc.insert(root, b);
        haptic(HapticKind::Click);
        self.rush.screens.item = Some(r);
        *open = false;
    }

    fn rush_screens_list(&mut self, ui: &mut Ui, open: &mut bool) {
        let list = screens(&self.game.doc);
        kit::group(ui, "", "", |ui| {
            for (i, (r, name)) in list.iter().enumerate() {
                let on = matches!(self.game.doc.prop(*r, "Enabled"), Some(Variant::Bool(true)) | None);
                if kit::row(ui, Some(("device-mobile", t::accent())), name, if on { "There from the start" } else { "Opens with a button" }, Trail::Check(self.rush.screens.screen == Some(*r)), i + 1 == list.len()).clicked() {
                    self.rush.screens.screen = Some(*r);
                    self.rush.screens.item = None;
                    *open = false;
                }
            }
        });
        kit::label(ui, "New screen", t::TYPE_HEADING, W::Semibold, t::text());
        ui.add_space(8.0);
        if let Some(s) = starts(ui) {
            self.rush_screens_start(s);
            *open = false;
        }
    }

    fn rush_screens_one(&mut self, ui: &mut Ui, open: &mut bool) {
        let Some(r) = self.rush.screens.screen else { return };
        let Some(name) = self.game.doc.dom.get_by_ref(r).map(|i| i.name.clone()) else { return };
        let on = matches!(self.game.doc.prop(r, "Enabled"), Some(Variant::Bool(true)) | None);
        let mut attrs = attrs_of(&self.game.doc, r);
        let hold = is_on(&attrs, "Hold");
        kit::label(ui, "Name", t::TYPE_LABEL, W::Semibold, t::text_dim());
        ui.add_space(6.0);
        if let Some(new) = self.rush_screens_text(ui, ("name", r), &name, false) {
            self.rush_screens_rename(r, &name, &new);
        }
        ui.add_space(18.0);
        kit::group(ui, "", "A menu that players wait for goes away with a \"Start the game\" button.", |ui| {
            if kit::row(ui, None, "There from the start", "Off: a button or a part opens it", Trail::Switch(on), false).clicked() {
                self.game.doc.set_props("Screen", vec![(r, ustr("Enabled"), Variant::Bool(!on))], None);
            }
            if kit::row(ui, None, "Players wait until it closes", "They can't walk while it is open", Trail::Switch(hold), true).clicked() {
                attrs.insert("Hold".into(), Variant::Bool(!hold));
                self.game.doc.set_props("Screen", vec![(r, ustr("Attributes"), Variant::Attributes(attrs.clone()))], None);
            }
        });
        let w = ui.available_width();
        if kit::button(ui, w, Some("trash"), "Delete this screen", Kind::Danger).clicked() {
            self.game.doc.remove(&[r]);
            self.rush.screens.screen = None;
            self.rush.screens.item = None;
            self.show_mobile_toast("trash", "Deleted. Undo brings it back", ActionToastTone::Neutral);
            *open = false;
        }
    }

    /// Renames a screen, and the buttons that open it.
    fn rush_screens_rename(&mut self, r: Ref, old: &str, new: &str) {
        let Some(gui) = self.game.doc.dom.get_by_ref(r).map(|i| i.parent()) else { return };
        let new = free_name(&self.game.doc, gui, new, Some(r));
        let mut edits = Vec::new();
        for (s, _) in screens(&self.game.doc) {
            for l in root_of(&self.game.doc, s).map_or(Vec::new(), |x| looks(&self.game.doc, x)) {
                if l.attrs.get("Action").and_then(attr_string).as_deref() == Some("Open a screen") && l.attrs.get("Target").and_then(attr_string).as_deref() == Some(old) {
                    let mut a = l.attrs.clone();
                    a.insert("Target".into(), Variant::String(new.clone()));
                    edits.push((l.r, ustr("Attributes"), Variant::Attributes(a)));
                }
            }
        }
        self.game.doc.rename(r, &new);
        if !edits.is_empty() {
            self.game.doc.set_props("Rename screen", edits, None);
        }
    }

    /// A text field that hands its words over once they are done typing.
    fn rush_screens_text(&mut self, ui: &mut Ui, key: (&str, Ref), now: &str, long: bool) -> Option<String> {
        let id = Id::new(("rush_screens_text", key.0, key.1));
        let field = format!("rush_screens_{}", key.0);
        let mut s = ui.data(|d| d.get_temp::<String>(id)).unwrap_or_else(|| now.to_string());
        let resp = if long { kit::text_area(ui, &field, "", &mut s, 2, 160) } else { kit::text_field(ui, &field, "", &mut s) };
        if resp.has_focus() {
            ui.data_mut(|d| d.insert_temp(id, s.clone()));
            // What is typed so far is kept even if the sheet is thrown away.
            if s != now && long {
                return Some(s);
            }
            return None;
        }
        let was = ui.data_mut(|d| d.remove_temp::<String>(id));
        was.filter(|w| w != now)
    }

    fn rush_screens_item(&mut self, ui: &mut Ui, open: &mut bool) {
        let Some(r) = self.rush.screens.item else {
            *open = false;
            return;
        };
        let Some(root) = self.game.doc.dom.get_by_ref(r).map(|i| i.parent()) else { return };
        let Some(l) = looks(&self.game.doc, root).into_iter().find(|l| l.r == r) else { return };
        let say = child(&self.game.doc, r, "Words").unwrap_or(r);
        let head = |ui: &mut Ui, s: &str| {
            kit::label(ui, s, t::TYPE_LABEL, W::Semibold, t::text_dim());
            ui.add_space(6.0);
        };
        let mut attrs = l.attrs.clone();
        let get = |a: &Attributes, k: &str| a.get(k).and_then(attr_string).unwrap_or_default();
        let mut set: Vec<(Ref, &'static str, Variant)> = Vec::new();
        let mut changed = false;

        if matches!(l.kind, Item::Button | Item::Text) {
            head(ui, "Words");
            if let Some(s) = self.rush_screens_text(ui, ("words", r), &l.text, true) {
                set.push((r, "Text", Variant::String(s)));
            }
            ui.add_space(18.0);
        }
        if l.kind == Item::Counter {
            head(ui, "Shows this score");
            let now = get(&attrs, "Stat");
            if let Some(s) = self.rush_screens_text(ui, ("stat", r), &now, false) {
                attrs.insert("Stat".into(), Variant::String(s.trim().to_string()));
                changed = true;
            }
            ui.add_space(4.0);
            kit::label(ui, "The name on the leaderboard, like Coins or Level.", t::TYPE_LABEL, W::Regular, t::text_dim());
            ui.add_space(18.0);
        }
        if l.kind == Item::Picture {
            head(ui, "Picture number");
            let now = match self.game.doc.prop(r, "Image") {
                Some(Variant::ContentId(c)) => c.as_str().to_string(),
                Some(Variant::String(s)) => s,
                Some(Variant::Content(c)) => c.as_uri().unwrap_or("").to_string(),
                _ => String::new(),
            };
            let digits = |s: &str| s.chars().filter(char::is_ascii_digit).collect::<String>();
            if let Some(s) = self.rush_screens_text(ui, ("image", r), &digits(&now), false) {
                let n = digits(&s);
                let uri = if n.is_empty() { String::new() } else { format!("rbxassetid://{n}") };
                set.push((r, "Image", Variant::ContentId(uri.as_str().into())));
            }
            ui.add_space(4.0);
            kit::label(ui, "The number in the picture's address on Roblox. Upload one, or pick one in Assets.", t::TYPE_LABEL, W::Regular, t::text_dim());
            ui.add_space(18.0);
        }

        if l.kind == Item::Button {
            let action = get(&attrs, "Action");
            kit::group(ui, "When it is pressed", "", |ui| {
                for (i, (name, sub)) in ACTIONS.iter().enumerate() {
                    if kit::row(ui, None, name, sub, Trail::Check(action == *name), i + 1 == ACTIONS.len()).clicked() && action != *name {
                        attrs.insert("Action".into(), Variant::String((*name).into()));
                        // Something sensible to begin with.
                        let first = match *name {
                            "Open a screen" => screens(&self.game.doc).into_iter().find(|s| Some(s.0) != self.rush.screens.screen).map_or(String::new(), |s| s.1),
                            "Go to a place" => self.rush.screens.picked.clone().unwrap_or_default(),
                            "Sell for Robux" => super::check::for_sale(&self.game.doc).into_iter().next().map_or(String::new(), |s| s.name),
                            "Say something" => "Hello!".into(),
                            _ => String::new(),
                        };
                        attrs.insert("Target".into(), Variant::String(first));
                        if *name == "Buy" {
                            for (k, v) in [("Gives", Variant::String("Sword".into())), ("Price", Variant::Float64(25.0)), ("Stat", Variant::String("Coins".into())), ("Strength", Variant::Float64(35.0))] {
                                if attrs.get(k).is_none() {
                                    attrs.insert(k.into(), v);
                                }
                            }
                        }
                        changed = true;
                    }
                }
            });
            let target = get(&attrs, "Target");
            match action.as_str() {
                "Open a screen" => {
                    let list: Vec<_> = screens(&self.game.doc).into_iter().filter(|s| Some(s.0) != self.rush.screens.screen).collect();
                    if list.is_empty() {
                        kit::label(ui, "There is no other screen yet. Make one with the name at the top left.", t::TYPE_BODY, W::Regular, t::text_dim());
                        ui.add_space(18.0);
                    } else {
                        kit::group(ui, "Which screen?", "", |ui| {
                            for (i, (_, name)) in list.iter().enumerate() {
                                if kit::row(ui, None, name, "", Trail::Check(*name == target), i + 1 == list.len()).clicked() {
                                    attrs.insert("Target".into(), Variant::String(name.clone()));
                                    changed = true;
                                }
                            }
                        });
                    }
                }
                "Go to a place" => {
                    head(ui, "Name of the part");
                    if let Some(s) = self.rush_screens_text(ui, ("target", r), &target, false) {
                        attrs.insert("Target".into(), Variant::String(s.trim().to_string()));
                        changed = true;
                    }
                    ui.add_space(4.0);
                    let found = !target.is_empty() && self.game.doc.dom.descendants().any(|i| i.name == target && !matches!(i.class.as_str(), "Folder"));
                    let (words, ink) = if found { ("Found in your game.", t::success()) } else { ("Nothing in your game has this name yet.", t::warning()) };
                    kit::label(ui, words, t::TYPE_LABEL, W::Medium, ink);
                    ui.add_space(18.0);
                }
                "Sell for Robux" => {
                    let list = super::check::for_sale(&self.game.doc);
                    if list.is_empty() {
                        kit::label(ui, "First add something to sell: in the editor, Add, then Robux. What it gives and its number on Roblox are set there.", t::TYPE_BODY, W::Regular, t::text_dim());
                        ui.add_space(18.0);
                    } else {
                        kit::group(ui, "What does it sell?", "These are the Robux pieces in your game.", |ui| {
                            for (i, s) in list.iter().enumerate() {
                                if kit::row(ui, None, &s.name, if s.number { "" } else { "No number from Roblox yet" }, Trail::Check(s.name == target), i + 1 == list.len()).clicked() {
                                    attrs.insert("Target".into(), Variant::String(s.name.clone()));
                                    changed = true;
                                }
                            }
                        });
                    }
                }
                "Say something" => {
                    head(ui, "Message");
                    if let Some(s) = self.rush_screens_text(ui, ("target", r), &target, true) {
                        attrs.insert("Target".into(), Variant::String(s));
                        changed = true;
                    }
                    ui.add_space(18.0);
                }
                "Buy" => {
                    let gives = get(&attrs, "Gives");
                    kit::group(ui, "They get", "", |ui| {
                        let all = behaviors::SHOP_ITEMS;
                        for (i, name) in all.iter().enumerate() {
                            if kit::row(ui, None, name, "", Trail::Check(gives == *name), i + 1 == all.len()).clicked() {
                                attrs.insert("Gives".into(), Variant::String((*name).into()));
                                changed = true;
                            }
                        }
                    });
                    for (key, title, or, max, step) in [("Price", "Price", 25.0, 1000.0, 5.0), ("Strength", "Strength", 35.0, 200.0, 5.0)] {
                        let now = match attrs.get(key) {
                            Some(Variant::Float64(v)) => *v as f32,
                            _ => or,
                        };
                        if let Some(v) = self.rush_screens_slide(ui, (key, r), title, now, 0.0, max, step) {
                            attrs.insert(key.into(), Variant::Float64(f64::from(v)));
                            changed = true;
                        }
                    }
                    head(ui, "Paid with this score");
                    let now = get(&attrs, "Stat");
                    if let Some(s) = self.rush_screens_text(ui, ("stat", r), &now, false) {
                        attrs.insert("Stat".into(), Variant::String(s.trim().to_string()));
                        changed = true;
                    }
                    ui.add_space(18.0);
                }
                _ => {}
            }
        }

        // ── Looks ──
        let fill_at = if l.kind == Item::Health { child(&self.game.doc, r, "Fill").unwrap_or(r) } else { r };
        if l.kind != Item::Text {
            let now = if l.kind == Item::Health { color(&self.game.doc, fill_at, "BackgroundColor3", "BackgroundTransparency", GREEN) } else { l.fill };
            head(ui, "Color");
            if let Some(c) = swatches(ui, "fill", now) {
                set.push((fill_at, "BackgroundColor3", Variant::Color3(rgb(c))));
            }
            ui.add_space(14.0);
        }
        if l.kind != Item::Panel && l.kind != Item::Picture {
            head(ui, "Color of the words");
            if let Some(c) = swatches(ui, "ink", l.ink) {
                set.push((say, "TextColor3", Variant::Color3(rgb(c))));
            }
            ui.add_space(14.0);
            if let Some(v) = self.rush_screens_slide(ui, ("size", r), "Size of the words", l.text_size, 8.0, 72.0, 1.0) {
                set.push((say, "TextSize", Variant::Float32(v)));
            }
        }
        if l.kind != Item::Text {
            let clear = num(&self.game.doc, r, "BackgroundTransparency").unwrap_or(0.0);
            if let Some(v) = self.rush_screens_slide(ui, ("clear", r), "See-through", clear * 100.0, 0.0, 100.0, 5.0) {
                set.push((r, "BackgroundTransparency", Variant::Float32(v / 100.0)));
            }
            if let Some(c) = child(&self.game.doc, r, "Round") {
                if let Some(v) = self.rush_screens_slide(ui, ("round", r), "Round corners", l.round, 0.0, 40.0, 1.0) {
                    set.push((c, "CornerRadius", Variant::UDim(UDim::new(0.0, v as i32))));
                    if let Some(f) = child(&self.game.doc, r, "Fill").and_then(|f| child(&self.game.doc, f, "Round")) {
                        set.push((f, "CornerRadius", Variant::UDim(UDim::new(0.0, v as i32))));
                    }
                }
            }
        }
        if l.kind == Item::Panel {
            let covers = l.covers();
            kit::group(ui, "", "Good behind a menu.", |ui| {
                if kit::row(ui, None, "Covers the whole screen", "", Trail::Switch(covers), true).clicked() {
                    let size = DEVICES[0].1;
                    if covers {
                        let rect = Rect::from_center_size((size * 0.5).to_pos2(), vec2(360.0, 240.0));
                        set.extend(place(rect, size, vec2(0.5, 0.5)).map(|(k, v)| (r, k, v)));
                    } else {
                        // Past the edges, so no strip stays free beside a camera hole.
                        set.push((r, "AnchorPoint", Variant::Vector2(Vector2::new(0.5, 0.5))));
                        set.push((r, "Position", Variant::UDim2(udim2((0.5, 0.0), (0.5, 0.0)))));
                        set.push((r, "Size", Variant::UDim2(udim2((1.0, 400.0), (1.0, 400.0)))));
                    }
                }
            });
        }
        head(ui, "Name");
        if let Some(new) = self.rush_screens_text(ui, ("name", r), &l.name, false) {
            let new = free_name(&self.game.doc, root, &new, Some(r));
            self.game.doc.rename(r, &new);
        }
        if changed {
            set.push((r, "Attributes", Variant::Attributes(attrs)));
        }
        if !set.is_empty() {
            let key = format!("rush_screens_{:?}_{}", r, set[0].1);
            // Sliding and typing make one undo step; a tap makes its own.
            let merge = matches!(set[0].1, "Text" | "TextSize" | "BackgroundTransparency" | "CornerRadius") || changed && matches!(get(&l.attrs, "Action").as_str(), "Say something" | "Buy");
            self.game.doc.set_props("Edit screen", set.into_iter().map(|(r, k, v)| (r, ustr(k), v)).collect(), merge.then_some(key));
        }
    }

    fn rush_screens_slide(&mut self, ui: &mut Ui, key: (&str, Ref), title: &str, now: f32, min: f32, max: f32, step: f32) -> Option<f32> {
        let mut v = now;
        let w = ui.available_width();
        let (r, _) = ui.allocate_exact_size(vec2(w, 20.0), Sense::hover());
        kit::text(ui.painter(), r.left_center(), Align2::LEFT_CENTER, title, t::TYPE_LABEL, W::Semibold, t::text_dim());
        kit::text(ui.painter(), r.right_center(), Align2::RIGHT_CENTER, &format!("{}", now.round()), t::TYPE_LABEL, W::Semibold, t::text());
        let hit = kit::slider(ui, Id::new(("rush_screens_slide", key.0, key.1)), &mut v, min, max.max(now), step, w).changed();
        ui.add_space(14.0);
        (hit && v != now).then_some(v)
    }
}

/// The things that stand on a panel, so they move with it.
fn riders(list: &[Look], i: usize, size: Vec2) -> Vec<Ref> {
    let p = &list[i];
    if p.kind != Item::Panel || p.covers() {
        return Vec::new();
    }
    let r = p.rect(size);
    list[i + 1..].iter().filter(|l| !l.covers() && r.contains(l.rect(size).center()) && r.area() > l.rect(size).area()).map(|l| l.r).collect()
}

fn even(v: f32) -> f32 {
    (v / 2.0).round() * 2.0
}

/// Pulls a moving rectangle to the middle, the margins and the edges and
/// middles of the others. Also returns the lines to show.
fn snap(r: Rect, size: Vec2, others: &[Rect], near: f32) -> (Rect, Option<f32>, Option<f32>) {
    let one = |a: f32, b: f32, whole: f32, lines: Vec<f32>| -> (f32, Option<f32>) {
        let mut best: Option<(f32, f32)> = None;
        for (mine, line) in [(a + b) * 0.5, a, b].into_iter().flat_map(|m| lines.iter().map(move |l| (m, *l))) {
            let by = line - mine;
            if by.abs() < near && best.is_none_or(|x| by.abs() < x.0.abs() - 0.01) {
                best = Some((by, line));
            }
        }
        let by = best.map_or(even(a) - a, |x| x.0);
        // A thumb's worth always stays on the screen.
        let by = by.max(24.0 - b).min(whole - 24.0 - a);
        (by, best.map(|x| x.1))
    };
    let xs = [size.x * 0.5, 14.0, size.x - 14.0].into_iter().chain(others.iter().flat_map(|o| [o.left(), o.center().x, o.right()])).collect();
    let ys = [size.y * 0.5, 14.0, size.y - 14.0].into_iter().chain(others.iter().flat_map(|o| [o.top(), o.center().y, o.bottom()])).collect();
    let (dx, gx) = one(r.left(), r.right(), size.x, xs);
    let (dy, gy) = one(r.top(), r.bottom(), size.y, ys);
    (r.translate(vec2(dx, dy)), gx, gy)
}

/// A copy of a thing and what is inside it.
fn clone_of(d: &Document, r: Ref) -> Option<InstanceBuilder> {
    let i = d.dom.get_by_ref(r)?;
    let mut b = InstanceBuilder::new(i.class.as_str()).with_name(i.name.clone());
    for (k, v) in i.properties.iter() {
        if k.as_str() != "UniqueId" && k.as_str() != "HistoryId" {
            b = b.with_property(k.as_str(), v.clone());
        }
    }
    for &c in i.children() {
        b = b.with_child(clone_of(d, c)?);
    }
    Some(b)
}

fn starts(ui: &mut Ui) -> Option<&'static str> {
    let mut pick = None;
    kit::group(ui, "", "", |ui| {
        for (i, (name, icon, sub)) in STARTS.into_iter().enumerate() {
            if kit::row(ui, Some((icon, t::accent())), name, sub, Trail::Chevron, i + 1 == STARTS.len()).clicked() {
                pick = Some(name);
            }
        }
    });
    pick
}

fn swatches(ui: &mut Ui, id: &str, now: Color32) -> Option<[u8; 3]> {
    let w = ui.available_width();
    let cols = if w > 420.0 { 10 } else { 7 };
    let (cw, ch) = (w / cols as f32, 42.0);
    let all: Vec<[u8; 3]> = [BLUE, DEEP].into_iter().chain(COLORS).collect();
    let (g, _) = ui.allocate_exact_size(vec2(w, all.len().div_ceil(cols) as f32 * ch), Sense::hover());
    let mut pick = None;
    let [nr, ng, nb, _] = now.to_srgba_unmultiplied();
    for (i, c) in all.into_iter().enumerate() {
        let cell = Rect::from_min_size(g.min + vec2((i % cols) as f32 * cw, (i / cols) as f32 * ch), vec2(cw, ch));
        let resp = ui.interact(cell, Id::new(("rush_screens_color", id, i)), Sense::click());
        let near = |a: u8, b: u8| a.abs_diff(b) <= 2;
        let on = near(c[0], nr) && near(c[1], ng) && near(c[2], nb);
        kit::paint_pressable(ui, cell, &resp, &format!("Color {}", i + 1), |ui, r, _| {
            ui.painter().circle_filled(r.center(), 14.0, Color32::from_rgb(c[0], c[1], c[2]));
            ui.painter().circle_stroke(r.center(), 14.0, Stroke::new(0.75, t::text().gamma_multiply(0.25)));
            if on {
                ui.painter().circle_stroke(r.center(), 17.0, Stroke::new(2.0, t::accent_ink()));
            }
        });
        if resp.clicked() {
            haptic(HapticKind::Tick);
            pick = Some(c);
        }
    }
    pick
}

/// Sky over grass.
fn backdrop(p: &egui::Painter, r: Rect) {
    let mut m = egui::Mesh::default();
    let stops = [(0.0, [98, 146, 202]), (0.62, [172, 202, 226]), (0.62, [116, 162, 106]), (1.0, [82, 128, 82])];
    for (at, [cr, cg, cb]) in stops {
        let y = r.top() + r.height() * at;
        for x in [r.left(), r.right()] {
            m.colored_vertex(pos2(x, y), Color32::from_rgb(cr, cg, cb));
        }
    }
    for i in [0u32, 2, 4] {
        m.add_triangle(i, i + 1, i + 2);
        m.add_triangle(i + 1, i + 2, i + 3);
    }
    p.add(m);
}

fn paint_look(p: &egui::Painter, l: &Look, r: Rect, k: f32) {
    let rad = |r: Rect| egui::CornerRadius::same((l.round * k).min(r.width().min(r.height()) * 0.5).clamp(0.0, 255.0) as u8);
    p.rect_filled(r, rad(r), l.fill);
    let mut words = r;
    match l.kind {
        Item::Health => {
            let f = Rect::from_min_max(r.min, pos2(r.left() + r.width() * 0.72, r.bottom()));
            p.rect_filled(f, rad(f), Color32::from_rgb(GREEN[0], GREEN[1], GREEN[2]));
        }
        Item::Counter => {
            p.circle_filled(pos2(r.left() + 18.0 * k, r.center().y), 10.0 * k, Color32::from_rgb(GOLD[0], GOLD[1], GOLD[2]));
            words.min.x += 36.0 * k;
            words.max.x -= 10.0 * k;
        }
        Item::Picture => {
            ti::paint(p, Rect::from_center_size(r.center(), Vec2::splat(r.width().min(r.height()) * 0.4)), "photo", Color32::from_white_alpha(210));
            return;
        }
        Item::Panel => return,
        _ => {}
    }
    let text = match l.kind {
        Item::Health => "72",
        Item::Counter => "120",
        _ => l.text.as_str(),
    };
    if text.is_empty() {
        return;
    }
    let size = (l.text_size * k * 0.86).max(4.0);
    let c = p.with_clip_rect(r.intersect(p.clip_rect()));
    if l.left {
        let g = kit::galley(&c, text, size, W::Bold, l.ink, words.width().max(8.0), 6);
        c.galley(pos2(words.left(), words.center().y - g.size().y * 0.5), g, l.ink);
    } else {
        let g = kit::galley_centred(&c, text, size, W::Bold, l.ink, words.width().max(8.0), 6);
        c.galley(pos2(words.center().x, words.center().y - g.size().y * 0.5), g, l.ink);
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    fn place_() -> Document {
        let dom = crate::start_page::templates::builtin(crate::start_page::templates::DEFAULT_PLACE_ID).unwrap();
        Document::from_template_dom(dom, "screens".into())
    }

    #[test]
    fn every_start_makes_a_screen_that_survives_a_save() {
        let mut d = place_();
        for (name, icon, _) in STARTS {
            assert!(ti::has(icon), "{icon}");
            assert!(add_start(&mut d, name).is_some(), "{name}");
        }
        assert_eq!(screens(&d).len(), 4);
        let back = Document::from_place_bytes(&d.encode_all(false).unwrap(), "back".into()).unwrap();
        let list = screens(&back);
        assert_eq!(list.len(), 4);
        for (r, name) in &list {
            let root = root_of(&back, *r).unwrap_or_else(|| panic!("{name} has no Root"));
            let there = back.dom.get_by_ref(root).unwrap().children().len();
            assert_eq!(looks(&back, root).len() + 1, there, "{name}: everything but the UIScale is a thing");
        }
        // One pair of scripts for all of them.
        let n = back.dom.descendants().filter(|i| i.name == SCRIPT).count();
        assert_eq!(n, 2);
        // The shop's button points at the shop and stays out of the bars' way.
        let hud = root_of(&back, list.iter().find(|x| x.1 == "Health and coins").unwrap().0).unwrap();
        let b = looks(&back, hud).into_iter().find(|l| l.kind == Item::Button).unwrap();
        assert_eq!(b.attrs.get("Target").and_then(attr_string).as_deref(), Some("Shop"));
        assert_eq!(b.anchor.x, 0.0);
    }

    #[test]
    fn things_stay_at_their_edge_on_every_screen() {
        let phone = DEVICES[0].1;
        let r = Rect::from_min_size(pos2(664.0, 14.0), vec2(122.0, 36.0));
        let a = hang(r, phone);
        assert_eq!(a, vec2(1.0, 0.0));
        let mut d = place_();
        add_start(&mut d, "Health and coins").unwrap();
        let root = root_of(&d, screens(&d)[0].0).unwrap();
        for (name, device) in DEVICES {
            let size = device / scale_for(device);
            for l in looks(&d, root) {
                let r = l.rect(size);
                assert!(Rect::from_min_size(Pos2::ZERO, size).contains_rect(r), "{} leaves the {name}", l.name);
                if l.kind == Item::Counter {
                    assert!((size.x - r.right() - 14.0).abs() < 0.6, "{name}");
                } else {
                    assert!((r.center().x - size.x * 0.5).abs() < 0.6, "{name}");
                }
            }
        }
    }

    #[test]
    fn placing_then_reading_gives_the_same_rectangle() {
        let size = vec2(800.0, 360.0);
        for r in [Rect::from_min_size(pos2(14.0, 14.0), vec2(120.0, 40.0)), Rect::from_min_size(pos2(500.0, 200.0), vec2(260.0, 100.0)), Rect::from_min_size(pos2(330.0, 120.0), vec2(140.0, 60.0))] {
            let [(_, a), (_, at), (_, s)] = place(r, size, hang(r, size));
            let (Variant::Vector2(a), Variant::UDim2(at), Variant::UDim2(s)) = (a, at, s) else { panic!() };
            let l = Look { r: Ref::none(), name: String::new(), kind: Item::Text, at, size: s, anchor: vec2(a.x, a.y), fill: Color32::WHITE, ink: Color32::WHITE, text: String::new(), text_size: 1.0, left: false, round: 0.0, attrs: Attributes::new() };
            let back = l.rect(size);
            assert!((back.min - r.min).length() < 1.1 && (back.max - r.max).length() < 1.1, "{r:?} {back:?}");
        }
    }

    #[test]
    fn a_menu_does_not_cover_the_world_while_building() {
        let mut d = place_();
        add_start(&mut d, "Main menu").unwrap();
        let gui = service(&d, "StarterGui").unwrap();
        assert!(matches!(d.prop(gui, "ShowDevelopmentGui"), Some(Variant::Bool(false))));
        // Someone who made their own screens sees them as before.
        let mut d = place_();
        let gui = service(&d, "StarterGui").unwrap();
        d.insert(gui, InstanceBuilder::new("ScreenGui"));
        add_start(&mut d, "Shop").unwrap();
        assert!(!matches!(d.prop(gui, "ShowDevelopmentGui"), Some(Variant::Bool(false))));
    }

    #[test]
    fn moving_a_panel_takes_what_is_on_it() {
        let mut d = place_();
        add_start(&mut d, "Main menu").unwrap();
        let list = looks(&d, root_of(&d, screens(&d)[0].0).unwrap());
        assert_eq!(list[0].kind, Item::Panel);
        assert_eq!(riders(&list, 0, DEVICES[0].1).len(), 2);
        assert!(riders(&list, 1, DEVICES[0].1).is_empty());
    }

    #[test]
    fn snapping_finds_the_middle_and_keeps_things_reachable() {
        let size = vec2(800.0, 360.0);
        let (r, gx, _) = snap(Rect::from_center_size(pos2(403.0, 100.0), vec2(100.0, 40.0)), size, &[], 6.0);
        assert_eq!((r.center().x, gx), (400.0, Some(400.0)));
        let (r, _, _) = snap(Rect::from_min_size(pos2(-500.0, 900.0), vec2(100.0, 40.0)), size, &[], 6.0);
        assert!(r.right() >= 24.0 && r.top() <= 336.0);
    }

    #[test]
    fn the_scripts_compile_and_a_changed_one_is_left_alone() {
        let lua = mlua::Lua::new();
        for src in [behaviors::screens_server(), CLIENT.to_string()] {
            lua.load(&src).into_function().unwrap();
        }
        let mut d = place_();
        add_start(&mut d, "Empty screen").unwrap();
        let sss = service(&d, "ServerScriptService").unwrap();
        let r = child(&d, sss, SCRIPT).unwrap();
        let old = Variant::String("-- old".into());
        // Ours, but older: brought up to date.
        let a = Attributes::new().with("RushHash", Variant::String(source_hash("-- old")));
        d.set_props("t", vec![(r, ustr("Source"), old), (r, ustr("Attributes"), Variant::Attributes(a))], None);
        keep_scripts(&mut d);
        assert!(matches!(d.prop(r, "Source"), Some(Variant::String(s)) if s.len() > 1000));
        // Changed by hand: theirs.
        d.set_props("t", vec![(r, ustr("Source"), Variant::String("-- mine".into()))], None);
        keep_scripts(&mut d);
        assert!(matches!(d.prop(r, "Source"), Some(Variant::String(s)) if s == "-- mine"));
    }
}
