//! The worlds behind the offline game templates: scenery, layout and wiring.
//!
//! Every world is ordinary parts, smooth terrain, lights, interface and Luau
//! (`luau/*.luau`), so it opens and plays with no network and can be taken
//! apart in the editor. Cards show a real render of these places
//! (`tools/rush/render_templates.sh`).

use glam::{Mat3, Vec3};
use rbx_dom_weak::types::{
    Attributes, BinaryString, CFrame, Color3, ColorSequence, CustomPhysicalProperties, Enum, Matrix3, NumberRange, NumberSequence, NumberSequenceKeypoint, PhysicalProperties, Ref, UDim, UDim2, Variant, Vector3,
};
use rbx_dom_weak::{ustr, InstanceBuilder, WeakDom};
use rustudio_core::doc;

use super::behaviors::Value;
use super::scenery::*;
use super::templates::{add, folder, label, model, with_behavior, workspace, sign};

pub(super) type Rgb = [u8; 3];

pub(super) const SMOOTH: u32 = 272;
pub(super) const NEON: u32 = 288;
pub(super) const GLASS: u32 = 1568;
pub(super) const WOOD: u32 = 512;
pub(super) const PLANKS: u32 = 528;
pub(super) const GRASS: u32 = 1280;
pub(super) const SAND: u32 = 1296;
pub(super) const METAL: u32 = 1088;
pub(super) const CONCRETE: u32 = 816;
pub(super) const SLATE: u32 = 800;

pub(super) const BLOCK: u32 = 1;
pub(super) const BALL: u32 = 0;
pub(super) const CYL: u32 = 2;
pub(super) const WEDGE: u32 = 3;

pub(super) const WHITE: Rgb = [244, 246, 250];
pub(super) const INK: Rgb = [32, 36, 46];
pub(super) const COBALT: Rgb = [45, 105, 255];
pub(super) const SKY: Rgb = [96, 190, 255];
pub(super) const LEAF: Rgb = [92, 178, 92];
pub(super) const PINE: Rgb = [46, 116, 86];
pub(super) const BARK: Rgb = [112, 78, 56];
pub(super) const SUN: Rgb = [255, 200, 64];
pub(super) const CORAL: Rgb = [255, 104, 92];
pub(super) const MINT: Rgb = [84, 220, 170];
pub(super) const PLUM: Rgb = [150, 96, 230];
pub(super) const ORANGE: Rgb = [255, 146, 52];

// ── Small deterministic random (the same world every time) ───────────────────

pub(super) struct Dice(pub(super) u32);
impl Dice {
    pub(super) fn f(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / (1u32 << 24) as f32
    }
    pub(super) fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }
    pub(super) fn pick<T: Copy>(&mut self, xs: &[T]) -> T {
        xs[((self.f() * xs.len() as f32) as usize).min(xs.len() - 1)]
    }
}

// ── Parts ────────────────────────────────────────────────────────────────────

pub(super) fn v3(v: Vec3) -> Vector3 {
    Vector3::new(v.x, v.y, v.z)
}

pub(super) fn cframe(pos: Vec3, m: Mat3) -> CFrame {
    CFrame::new(
        v3(pos),
        Matrix3::new(
            Vector3::new(m.x_axis.x, m.y_axis.x, m.z_axis.x),
            Vector3::new(m.x_axis.y, m.y_axis.y, m.z_axis.y),
            Vector3::new(m.x_axis.z, m.y_axis.z, m.z_axis.z),
        ),
    )
}

/// Yaw, pitch, roll in degrees.
pub(super) fn rot(yaw: f32, pitch: f32, roll: f32) -> Mat3 {
    Mat3::from_rotation_y(yaw.to_radians()) * Mat3::from_rotation_x(pitch.to_radians()) * Mat3::from_rotation_z(roll.to_radians())
}

pub(super) fn look_at(eye: Vec3, at: Vec3) -> Mat3 {
    let z = (eye - at).normalize_or(Vec3::Z);
    let x = Vec3::Y.cross(z).normalize_or(Vec3::X);
    Mat3::from_cols(x, z.cross(x), z)
}

pub(super) fn solid(name: &str, shape: u32, pos: Vec3, size: Vec3, m: Mat3, color: Rgb, mat: u32) -> InstanceBuilder {
    doc::new_part(name, shape, pos, size, color).with_property("Material", Enum::from_u32(mat)).with_property("CFrame", cframe(pos, m))
}

pub(super) fn block(name: &str, pos: [f32; 3], size: [f32; 3], color: Rgb, mat: u32) -> InstanceBuilder {
    solid(name, BLOCK, pos.into(), size.into(), Mat3::IDENTITY, color, mat)
}

pub(super) fn turned(name: &str, pos: [f32; 3], size: [f32; 3], yaw: f32, color: Rgb, mat: u32) -> InstanceBuilder {
    solid(name, BLOCK, pos.into(), size.into(), rot(yaw, 0.0, 0.0), color, mat)
}

pub(super) fn ball(name: &str, pos: [f32; 3], d: f32, color: Rgb, mat: u32) -> InstanceBuilder {
    solid(name, BALL, pos.into(), Vec3::splat(d), Mat3::IDENTITY, color, mat)
}

/// An upright cylinder: `d` across, `h` tall.
pub(super) fn pillar(name: &str, pos: [f32; 3], d: f32, h: f32, color: Rgb, mat: u32) -> InstanceBuilder {
    solid(name, CYL, pos.into(), Vec3::new(h, d, d), rot(0.0, 0.0, 90.0), color, mat)
}

pub(super) fn wedge(name: &str, pos: [f32; 3], size: [f32; 3], yaw: f32, color: Rgb, mat: u32) -> InstanceBuilder {
    solid(name, WEDGE, pos.into(), size.into(), rot(yaw, 0.0, 0.0), color, mat)
}

/// Scenery nobody should bump into.
pub(super) fn ghost(b: InstanceBuilder) -> InstanceBuilder {
    b.with_property("CanCollide", false).with_property("CanTouch", false)
}

pub(super) fn hidden(b: InstanceBuilder) -> InstanceBuilder {
    b.with_property("Transparency", 1.0f32).with_property("CanCollide", false)
}

pub(super) fn clear(b: InstanceBuilder, t: f32) -> InstanceBuilder {
    b.with_property("Transparency", t)
}

pub(super) fn lamp(color: Rgb, range: f32, brightness: f32) -> InstanceBuilder {
    InstanceBuilder::new("PointLight")
        .with_name("Light")
        .with_property("Color", rgb(color))
        .with_property("Range", range)
        .with_property("Brightness", brightness)
        .with_property("Shadows", false)
}

pub(super) fn curve(at: &[f32]) -> NumberSequence {
    let last = (at.len() - 1).max(1) as f32;
    NumberSequence { keypoints: at.iter().enumerate().map(|(i, v)| NumberSequenceKeypoint::new(i as f32 / last, *v, 0.0)).collect() }
}

/// A few glints (the class's own sparkle) drifting off a part. Few on purpose: the engine draws fewer
/// still on a slow phone.
pub(super) fn glints(color: Rgb, rate: f32, size: f32) -> InstanceBuilder {
    InstanceBuilder::new("ParticleEmitter")
        .with_name("Glints")
        .with_property("Color", ColorSequence { keypoints: vec![rbx_dom_weak::types::ColorSequenceKeypoint::new(0.0, rgb(color)), rbx_dom_weak::types::ColorSequenceKeypoint::new(1.0, rgb(color))] })
        .with_property("LightEmission", 0.9f32)
        .with_property("Rate", rate)
        .with_property("Lifetime", NumberRange::new(1.2, 2.2))
        .with_property("Speed", NumberRange::new(0.4, 1.4))
        .with_property("Size", curve(&[0.0, size, 0.0]))
        .with_property("Transparency", curve(&[1.0, 0.15, 1.0]))
        .with_property("SpreadAngle", rbx_dom_weak::types::Vector2::new(180.0, 180.0))
        .with_property("Rotation", NumberRange::new(0.0, 360.0))
}

/// Glints that rise and fade, for a fire.
pub(super) fn embers(color: Rgb, rate: f32) -> InstanceBuilder {
    glints(color, rate, 0.8)
        .with_name("Embers")
        .with_property("Speed", NumberRange::new(3.0, 6.0))
        .with_property("Acceleration", Vector3::new(0.6, 2.0, 0.0))
        .with_property("SpreadAngle", rbx_dom_weak::types::Vector2::new(24.0, 24.0))
}

/// A thin cloud of glints over an area: pollen by day, fireflies by night.
/// Locked, so a tap in the editor reaches what is behind it.
pub(super) fn drift(pos: [f32; 3], size: [f32; 3], color: Rgb, rate: f32) -> InstanceBuilder {
    hidden(block("Drift", pos, size, WHITE, SMOOTH)).with_property("Locked", true).with_property("CanQuery", false).with_property("CastShadow", false).with_child(
        glints(color, rate, 0.8)
            .with_property("Lifetime", NumberRange::new(4.0, 7.0))
            .with_property("Transparency", curve(&[1.0, 0.3, 0.7, 0.2, 1.0])),
    )
}

pub(super) fn point(name: &str, at: [f32; 3]) -> InstanceBuilder {
    InstanceBuilder::new("Attachment").with_name(name).with_property("CFrame", CFrame::new(Vector3::new(at[0], at[1], at[2]), Matrix3::identity()))
}

/// A soft column of light standing on a point: "over here".
pub(super) fn pillar_of_light(pos: [f32; 3], w: f32, h: f32, color: Rgb) -> InstanceBuilder {
    let (lo, hi) = (point("Low", [0.0, 0.0, 0.0]), point("High", [0.0, h, 0.0]));
    let beam = InstanceBuilder::new("Beam")
        .with_name("Light")
        .with_property("Attachment0", Variant::Ref(lo.referent()))
        .with_property("Attachment1", Variant::Ref(hi.referent()))
        .with_property("Color", ColorSequence { keypoints: vec![rbx_dom_weak::types::ColorSequenceKeypoint::new(0.0, rgb(color)), rbx_dom_weak::types::ColorSequenceKeypoint::new(1.0, rgb(color))] })
        .with_property("Transparency", curve(&[0.45, 0.8, 1.0]))
        .with_property("LightEmission", 0.8f32)
        .with_property("LightInfluence", 0.0f32)
        .with_property("Width0", w)
        .with_property("Width1", w)
        .with_property("Segments", 2i32)
        .with_property("FaceCamera", true);
    hidden(block("LightColumn", pos, [1.0, 1.0, 1.0], color, SMOOTH)).with_property("Locked", true).with_property("CanQuery", false).with_child(lo).with_child(hi).with_child(beam)
}

/// A fading streak behind something fast.
pub(super) fn streak(at: [f32; 3], width: f32, color: Rgb) -> [InstanceBuilder; 3] {
    let (a, b) = (point("StreakA", [at[0] - width * 0.5, at[1], at[2]]), point("StreakB", [at[0] + width * 0.5, at[1], at[2]]));
    let t = InstanceBuilder::new("Trail")
        .with_name("Streak")
        .with_property("Attachment0", Variant::Ref(a.referent()))
        .with_property("Attachment1", Variant::Ref(b.referent()))
        .with_property("Color", ColorSequence { keypoints: vec![rbx_dom_weak::types::ColorSequenceKeypoint::new(0.0, rgb(color)), rbx_dom_weak::types::ColorSequenceKeypoint::new(1.0, rgb(color))] })
        .with_property("Transparency", curve(&[0.35, 1.0]))
        .with_property("WidthScale", curve(&[1.0, 0.2]))
        .with_property("LightEmission", 0.6f32)
        .with_property("Lifetime", 0.55f32)
        .with_property("MinLength", 0.4f32);
    [a, b, t]
}

pub(super) fn rgb(c: Rgb) -> Color3 {
    Color3::new(c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0)
}

pub(super) fn attrs(b: InstanceBuilder, list: &[(&str, Variant)]) -> InstanceBuilder {
    let mut a = Attributes::new();
    for (k, v) in list {
        a.insert((*k).to_string(), v.clone());
    }
    b.with_property("Attributes", Variant::Attributes(a))
}

pub(super) fn n(v: f64) -> Variant {
    Variant::Float64(v)
}
pub(super) fn s(v: &str) -> Variant {
    Variant::String(v.into())
}

pub(super) fn code(class: &str, name: &str, source: &str, settings: &[(&str, Variant)]) -> InstanceBuilder {
    attrs(InstanceBuilder::new(class).with_name(name).with_property("Source", super::behaviors::whole(source)), settings)
}

/// Background music, on the start pad: tap the pad to change the track.
pub(super) fn music(dom: &mut WeakDom, track: &str) {
    if let Some(r) = find(dom, "SpawnLocation") {
        dom.insert(r, with_behavior("music", &[("Track", Value::Text(track.into())), ("Volume", Value::Num(30.0))]));
    }
}

/// A round leafy tree or a pointed pine.
pub(super) fn tree(r: &mut Dice, pos: [f32; 3], scale: f32, pine: bool) -> InstanceBuilder {
    if pine {
        pine_tree(r, pos, scale, false)
    } else {
        let leaf = r.pick(&GREENS);
        leafy_tree(r, pos, scale, leaf)
    }
}

pub(super) fn rock(r: &mut Dice, pos: [f32; 3], size: f32) -> InstanceBuilder {
    boulder(r, pos, size, [150, 150, 160], ROCK)
}

pub(super) fn cloud(r: &mut Dice, pos: [f32; 3], w: f32) -> InstanceBuilder {
    let mut m = model("Cloud");
    for i in 0..4 {
        let t = i as f32 / 3.0 - 0.5;
        let d = w * r.range(0.32, 0.5) * (1.0 - t.abs() * 0.7);
        m = m.with_child(ghost(ball("Puff", [pos[0] + t * w, pos[1] + d * 0.2, pos[2] + r.range(-2.0, 2.0)], d, WHITE, SMOOTH)).with_property("CastShadow", false));
    }
    m
}

// ── The place around them ────────────────────────────────────────────────────

pub(super) fn find(dom: &WeakDom, class: &str) -> Option<Ref> {
    dom.descendants().find(|i| i.class == class).map(|i| i.referent())
}

pub(super) fn named(dom: &WeakDom, name: &str) -> Option<Ref> {
    dom.descendants().find(|i| i.name == name).map(|i| i.referent())
}

pub(super) fn service(dom: &mut WeakDom, class: &str) -> Ref {
    match find(dom, class) {
        Some(r) => r,
        None => {
            let root = dom.root_ref();
            dom.insert(root, InstanceBuilder::new(class).with_name(class))
        }
    }
}

pub(super) fn set(dom: &mut WeakDom, r: Option<Ref>, props: &[(&str, Variant)]) {
    if let Some(i) = r.and_then(|r| dom.get_by_ref_mut(r)) {
        for (k, v) in props {
            i.properties.insert(ustr(k), v.clone());
        }
    }
}

pub(super) fn camera(dom: &mut WeakDom, eye: [f32; 3], at: [f32; 3]) {
    let (e, a) = (Vec3::from(eye), Vec3::from(at));
    let r = find(dom, "Camera");
    set(dom, r, &[("CFrame", cframe(e, look_at(e, a)).into()), ("Focus", CFrame::new(v3(a), Matrix3::identity()).into())]);
}

/// Replaces the grey grid with a floor of this size and colour, top at y = 0.
pub(super) fn floor(dom: &mut WeakDom, size: [f32; 2], color: Rgb, mat: u32) {
    if let Some(b) = named(dom, "Baseplate") {
        for c in dom.get_by_ref(b).map(|i| i.children().to_vec()).unwrap_or_default() {
            dom.destroy(c);
        }
        set(
            dom,
            Some(b),
            &[
                ("Size", Vector3::new(size[0], 16.0, size[1]).into()),
                ("Color", rbx_dom_weak::types::Color3uint8::new(color[0], color[1], color[2]).into()),
                ("Material", Enum::from_u32(mat).into()),
            ],
        );
    }
}

pub(super) fn no_floor(dom: &mut WeakDom) {
    if let Some(b) = named(dom, "Baseplate") {
        dom.destroy(b);
    }
}

pub(super) fn spawn(dom: &mut WeakDom, pos: [f32; 3], yaw: f32, size: f32, color: Option<Rgb>) {
    let r = find(dom, "SpawnLocation");
    if let Some(sp) = r {
        for c in dom.get_by_ref(sp).map(|i| i.children().to_vec()).unwrap_or_default() {
            dom.destroy(c);
        }
    }
    let p = Vec3::from(pos);
    set(
        dom,
        r,
        &[("CFrame", cframe(p, rot(yaw, 0.0, 0.0)).into()), ("Size", Vector3::new(size, 1.0, size).into()), ("Transparency", if color.is_some() { 0.0f32 } else { 1.0 }.into())],
    );
    if let Some(c) = color {
        set(dom, r, &[("Color", rbx_dom_weak::types::Color3uint8::new(c[0], c[1], c[2]).into()), ("Material", Enum::from_u32(SMOOTH).into())]);
    }
}

pub(super) struct Mood {
    pub(super) time: &'static str,
    pub(super) latitude: f32,
    pub(super) ambient: Rgb,
    pub(super) sun: f32,
    pub(super) haze: Rgb,
    pub(super) density: f32,
}

pub(super) const DAY: Mood = Mood { time: "14:10:00", latitude: 32.0, ambient: [110, 122, 152], sun: 2.35, haze: [192, 216, 245], density: 0.21 };

pub(super) fn mood(dom: &mut WeakDom, m: Mood) {
    let l = find(dom, "Lighting");
    set(
        dom,
        l,
        &[
            ("TimeOfDay", s(m.time)),
            ("GeographicLatitude", m.latitude.into()),
            ("Ambient", rgb([m.ambient[0] / 2, m.ambient[1] / 2, m.ambient[2] / 2]).into()),
            ("OutdoorAmbient", rgb(m.ambient).into()),
            ("Brightness", m.sun.into()),
        ],
    );
    // A warm key light against the cool shade of the ambient.
    set(dom, l, &[("ColorShift_Top", rgb([34, 24, 6]).into())]);
    let a = find(dom, "Atmosphere");
    set(dom, a, &[("Color", rgb(m.haze).into()), ("Decay", rgb([104, 144, 206]).into()), ("Density", m.density.into()), ("Haze", 0.4f32.into())]);
    // Only what is really bright glows; at night the lamps should.
    let night = m.sun < 2.0;
    let b = find(dom, "BloomEffect");
    set(dom, b, &[("Intensity", if night { 0.7f32 } else { 0.4 }.into()), ("Size", 22.0f32.into()), ("Threshold", if night { 1.2f32 } else { 1.5 }.into())]);
    let rays = find(dom, "SunRaysEffect");
    set(dom, rays, &[("Intensity", 0.05f32.into()), ("Spread", 0.7f32.into())]);
    if let Some(l) = l {
        dom.insert(
            l,
            InstanceBuilder::new("ColorCorrectionEffect")
                .with_name("Colors")
                .with_property("Saturation", if night { 0.08f32 } else { 0.16 })
                .with_property("Contrast", if night { 0.04f32 } else { 0.11 })
                .with_property("TintColor", rgb([252, 249, 243])),
        );
    }
}

pub(super) fn put(dom: &mut WeakDom, b: InstanceBuilder) {
    let ws = workspace(dom);
    add(dom, ws, b);
}

pub(super) fn server(dom: &mut WeakDom, b: InstanceBuilder) {
    let r = service(dom, "ServerScriptService");
    dom.insert(r, b);
}

pub(super) fn screen(dom: &mut WeakDom, b: InstanceBuilder) {
    let r = service(dom, "StarterGui");
    dom.insert(r, b);
}

// ── Interface pieces ─────────────────────────────────────────────────────────

pub(super) fn ud(xs: f32, xo: i32, ys: f32, yo: i32) -> UDim2 {
    UDim2::new(UDim::new(xs, xo), UDim::new(ys, yo))
}

pub(super) fn gui(name: &str) -> InstanceBuilder {
    InstanceBuilder::new("ScreenGui").with_name(name).with_property("ResetOnSpawn", false).with_property("IgnoreGuiInset", true)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn text(class: &str, name: &str, words: &str, anchor: [f32; 2], pos: UDim2, size: UDim2, pt: f32, bg: Option<Rgb>) -> InstanceBuilder {
    let mut b = InstanceBuilder::new(class)
        .with_name(name)
        .with_property("AnchorPoint", rbx_dom_weak::types::Vector2::new(anchor[0], anchor[1]))
        .with_property("Position", pos)
        .with_property("Size", size)
        .with_property("Text", words.to_string())
        .with_property("TextSize", pt)
        .with_property("Font", Enum::from_u32(19))
        .with_property("TextColor3", Color3::new(1.0, 1.0, 1.0))
        .with_property("BorderSizePixel", 0i32);
    match bg {
        Some(c) => {
            b = b.with_property("BackgroundColor3", rgb(c)).with_child(InstanceBuilder::new("UICorner").with_property("CornerRadius", UDim::new(0.0, 14)));
        }
        None => b = b.with_property("BackgroundTransparency", 1.0f32).with_property("TextStrokeTransparency", 0.6f32),
    }
    b
}

fn notice_gui(dom: &mut WeakDom) {
    let line = |name: &str, y: i32, pt: f32| {
        text("TextLabel", name, "", [0.5, 0.0], ud(0.5, 0, 0.16, y), ud(0.9, 0, 0.0, 44), pt, None)
            .with_property("TextTransparency", 1.0f32)
            .with_property("TextStrokeTransparency", 1.0f32)
    };
    let g = gui("Notice").with_child(line("Title", 0, 38.0)).with_child(line("Text", 40, 20.0)).with_child(code("LocalScript", "NoticeScript", include_str!("luau/notice_hud.luau"), &[]));
    screen(dom, g);
}

// ── Tower Obby ───────────────────────────────────────────────────────────────

pub fn tower_obby(dom: &mut WeakDom) {
    let mut r = Dice(77);
    let floors: [Rgb; 5] = [COBALT, MINT, SUN, CORAL, PLUM];
    let looks: [u32; 5] = [TILES, LEAFY, SANDSTONE, BRICK, MARBLE];
    // A round island: level by the tower, dunes and woods behind, then beach.
    let hill = |x: f32, z: f32| {
        let d = x.hypot(z);
        let rolls = ease(50.0, 96.0, d) * (4.0 + 5.0 * bumps(x, z, 34.0, 7) + 2.0 * bumps(x, z, 13.0, 8));
        let shore = ease(118.0, 178.0, d + 14.0 * bumps(x, z, 40.0, 9));
        rolls.max(0.0) * (1.0 - shore) - 17.0 * shore
    };
    let paint = |x: f32, z: f32, h: f32, slope: f32| {
        if x.hypot(z) < 38.0 || (x.abs() < 7.0 && z > 0.0 && z < 54.0) {
            "Ground"
        } else if x.hypot(z) > 90.0 && h < 0.4 {
            "Sand"
        } else {
            meadow_paint(x, z, h, slope)
        }
    };
    Land { half: [58, 58], middle: [0, 0], height: &hill, paint: &paint, sea: Some(-1), colors: &MEADOW, blades: false }.lay(dom);
    spawn(dom, [0.0, 1.6, 46.0], 0.0, 10.0, Some(WHITE));
    music(dom, "Upbeat");
    let stone: Rgb = [222, 214, 200];
    let mut t = folder("Tower")
        .with_child(pillar("Plinth", [0.0, 0.5, 0.0], 72.0, 1.0, [206, 206, 214], PAVING))
        .with_child(pillar("PlinthStep", [0.0, 1.2, 0.0], 30.0, 1.6, STONE, COBBLE))
        .with_child(pillar("Core", [0.0, 68.0, 0.0], 22.0, 136.0, stone, LIMESTONE))
        .with_child(turned("Path", [0.0, 0.55, 40.0], [10.0, 1.1, 26.0], 0.0, [214, 210, 206], PAVING));
    for (i, c) in floors.into_iter().enumerate() {
        let y = 4.0 + i as f32 * 26.5;
        t = t
            .with_child(pillar("Band", [0.0, y + 13.0, 0.0], 23.0, 1.2, c, NEON))
            .with_child(pillar("Moulding", [0.0, y + 14.2, 0.0], 24.0, 1.2, WHITE, MARBLE))
            .with_child(pillar("Moulding", [0.0, y + 11.8, 0.0], 24.0, 1.2, WHITE, MARBLE))
            .with_child(pillar("Collar", [0.0, y, 0.0], 25.0, 2.0, [92, 96, 110], SLATE));
        for w in 0..6 {
            let a = (w as f32 * 60.0 + i as f32 * 20.0).to_radians();
            let m = Mat3::from_rotation_y(a);
            t = window(t, Vec3::new(a.sin() * 11.05, y + 6.6, a.cos() * 11.05), m, 3.0, 5.0, w % 3 == 0);
            // Pilasters between the windows, and a flower box under every other.
            let b = a + 30f32.to_radians();
            t = t.with_child(solid("Pilaster", BLOCK, Vec3::new(b.sin() * 11.0, y + 6.2, b.cos() * 11.0), Vec3::new(1.8, 10.4, 1.2), Mat3::from_rotation_y(b), WHITE, MARBLE));
            if w % 2 == 0 {
                t = t
                    .with_child(tiny(solid("Box", BLOCK, Vec3::new(a.sin() * 11.9, y + 3.2, a.cos() * 11.9), Vec3::new(3.6, 0.9, 1.3), m, TIMBER, PLANKS)))
                    .with_child(tiny(solid("Leaves", BLOCK, Vec3::new(a.sin() * 12.0, y + 3.9, a.cos() * 12.0), Vec3::new(3.3, 0.9, 1.1), m, GREENS[1], LEAFY)))
                    .with_child(tiny(solid("Bloom", BLOCK, Vec3::new(a.sin() * 12.2, y + 4.4, a.cos() * 12.2), Vec3::new(2.6, 0.4, 0.8), m * rot(8.0, 0.0, 6.0), c, SMOOTH)));
            }
        }
        // A bright flag above each floor.
        let a = (i as f32 * 74.0 + 30.0).to_radians();
        t = t.with_child(flag([a.sin() * 34.0, 1.0, a.cos() * 34.0], 13.0, i as f32 * 40.0, c));
    }
    let mut steps = folder("Steps");
    for i in 0..60 {
        let a = (i as f32 * 18.0).to_radians();
        let (c, look) = (floors[i / 12], looks[i / 12]);
        let k = i % 12;
        let y = 2.6 + i as f32 * 2.15;
        let (rad, size) = match k {
            0 => (20.0, [11.0, 1.2, 11.0]),
            3 | 8 => (20.5, [4.0, 1.2, 4.0]),
            _ => (20.0, [5.6, 1.2, 5.6]),
        };
        let p = Vec3::new(a.sin() * rad, y, a.cos() * rad);
        let m = Mat3::from_rotation_y(a);
        let mut b = solid(&format!("Step{:02}", i + 1), BLOCK, p, size.into(), m, if k == 0 { WHITE } else { c }, if k == 0 { MARBLE } else { look });
        if k == 0 {
            b = b.with_child(with_behavior("checkpoint", &[("Stage", Value::Num((i / 12 + 1) as f64))])).with_child(label(&format!("Floor {}", i / 12 + 1), 4.5));
        } else if k == 5 {
            b = clear(b, 0.25).with_child(with_behavior("disappearing_platform", &[("VisibleTime", Value::Num(0.9))]));
        } else if k == 10 && i > 12 {
            // A low bar sweeps over these steps: jump it.
            let bar = solid("Sweeper", BLOCK, Vec3::new(0.0, y + 1.5, 0.0), Vec3::new(52.0, 0.9, 0.9), Mat3::from_rotation_y(a + 1.6), CORAL, NEON)
                .with_property("CanCollide", false)
                .with_child(with_behavior("rotating_object", &[("Speed", Value::Num(55.0 + i as f64 * 0.6))]))
                .with_child(with_behavior("damage_block", &[("Damage", Value::Num(35.0))]));
            steps = steps.with_child(bar);
        }
        steps = steps.with_child(b);
        if k != 5 {
            // A darker underside, and a strut that holds it to the tower.
            let under = p - Vec3::Y * 0.85;
            steps = steps
                .with_child(tiny(solid("Under", BLOCK, under, Vec3::new(size[0] * 0.86, 0.6, size[2] * 0.86), m, [92, 96, 110], SLATE)))
                .with_child(tiny(solid("Strut", BLOCK, Vec3::new(a.sin() * 14.6, y - 2.4, a.cos() * 14.6), Vec3::new(0.7, 0.7, 7.6), m * rot(0.0, -26.0, 0.0), IRON, METAL)));
        }
        if k == 7 {
            steps = steps.with_child(super::templates::coin(&format!("Coin{}", i / 12 + 1), [p.x, y + 3.2, p.z]));
        }
    }
    let top = 2.6 + 60.0 * 2.15;
    t = t
        .with_child(pillar("Crown", [0.0, top + 5.0, 0.0], 40.0, 2.0, WHITE, MARBLE).with_child(with_behavior("win_zone", &[])).with_child(label("SUMMIT", 12.0)))
        .with_child(pillar("CrownRim", [0.0, top + 4.6, 0.0], 42.0, 1.4, SUN, NEON))
        .with_child(pillar("CrownNeck", [0.0, top + 1.6, 0.0], 32.0, 4.8, [92, 96, 110], SLATE))
        .with_child(ghost(ball("Beacon", [0.0, top + 14.0, 0.0], 7.0, SUN, NEON)).with_child(lamp(SUN, 50.0, 2.0)).with_child(glints(SUN, 5.0, 2.2)))
        .with_child(pillar("BeaconSeat", [0.0, top + 8.2, 0.0], 5.0, 4.6, STONE, MARBLE))
        .with_child(pillar_of_light([0.0, top + 6.0, 0.0], 14.0, 90.0, SUN));
    for i in 0..10 {
        let a = (i as f32 * 36.0).to_radians();
        t = t.with_child(solid("Merlon", BLOCK, Vec3::new(a.sin() * 18.6, top + 7.3, a.cos() * 18.6), Vec3::new(4.0, 2.8, 1.8), Mat3::from_rotation_y(a), stone, LIMESTONE));
    }
    let mut garden = folder("Garden");
    for i in 0..34 {
        let a = i as f32 * 0.71;
        let d = r.range(50.0, 124.0);
        let p = [a.sin() * d, 0.0, a.cos() * d];
        // (nothing on the path, or right in front of the first view)
        if (p[0].abs() < 16.0 && p[2] > 0.0) || (p[0] > 16.0 && p[2] > 40.0) {
            continue;
        }
        let at = [p[0], hill(p[0], p[2]) - 0.5, p[2]];
        let k = r.range(1.1, 1.8);
        garden = garden.with_child(match i % 6 {
            0 => boulder(&mut r, at, 7.0 * k, STONE, ROCK),
            3 => pine_tree(&mut r, at, k, false),
            _ => {
                let leaf = r.pick(&GREENS);
                leafy_tree(&mut r, at, k, leaf)
            }
        });
    }
    for x in [-1.0f32, 1.0] {
        for i in 0..3 {
            let z = 36.0 + i as f32 * 9.0;
            garden = garden.with_child(if i == 1 { street_lamp([x * 8.6, 0.0, z], 8.0, None) } else { bush(&mut r, [x * 8.8, 0.0, z], 1.0) });
        }
        garden = garden.with_child(bench([x * 26.0, 1.0, 26.0], x * -45.0 + 180.0)).with_child(flowers(&mut r, [x * 13.0, 0.0, 48.0], &[CORAL, SUN, WHITE, PLUM]));
    }
    for b in [t, steps, garden, folder_stat("Coins")] {
        put(dom, b);
    }
    mood(dom, DAY);
    camera(dom, [60.0, 30.0, 98.0], [0.0, 56.0, 0.0]);
}

fn folder_stat(stat: &str) -> InstanceBuilder {
    InstanceBuilder::new("Folder").with_name("RushGame").with_child(with_behavior("score_counter", &[("Stat", Value::Text(stat.into()))]))
}

// ── Tycoon ───────────────────────────────────────────────────────────────────

pub fn tycoon(dom: &mut WeakDom) {
    let mut r = Dice(5);
    let hill = |x: f32, z: f32| {
        let o = outside(x, z, [0.0, 16.0], [150.0, 68.0]);
        ease(0.0, 70.0, o) * (12.0 + 12.0 * bumps(x, z, 42.0, 31) + 4.0 * bumps(x, z, 15.0, 32)).max(0.0)
    };
    let paint = |x: f32, z: f32, h: f32, slope: f32| {
        let plot = (x.abs() - 52.0).abs() < 43.0 && z.abs() < 42.0;
        if plot || (z > 40.0 && z < 71.0) || outside(x, z, [0.0, 86.0], [104.0, 13.0]) < 1.0 { "Concrete" } else { meadow_paint(x, z, h, slope) }
    };
    Land { half: [52, 40], middle: [0, 0], height: &hill, paint: &paint, sea: None, colors: &MEADOW, blades: false }.lay(dom);
    spawn(dom, [0.0, 0.7, 62.0], 0.0, 10.0, Some([214, 220, 232]));
    music(dom, "Happy");
    let mut plots = InstanceBuilder::new("Folder").with_name("Plots");
    for (i, (ox, tint)) in [(-52.0f32, COBALT), (52.0, ORANGE)].into_iter().enumerate() {
        plots = plots.with_child(tycoon_plot(&format!("Plot{}", i + 1), ox, tint));
    }
    let mut town = folder("Town")
        .with_child(block("Road", [0.0, 0.1, 58.0], [412.0, 0.2, 20.0], [96, 98, 108], ASPHALT))
        .with_child(block("Walk", [0.0, 0.25, 45.0], [412.0, 0.5, 5.0], [206, 204, 210], PAVING))
        .with_child(block("Walk", [0.0, 0.25, 71.0], [412.0, 0.5, 6.0], [206, 204, 210], PAVING));
    for i in 0..20 {
        town = town.with_child(block("Line", [-190.0 + i as f32 * 20.0, 0.22, 58.0], [8.0, 0.1, 0.8], WHITE, SMOOTH));
    }
    for x in [-1.0f32, 1.0] {
        for i in 0..4 {
            town = town.with_child(street_lamp([x * (12.0 + i as f32 * 38.0), 0.4, 44.4], 11.0, None));
        }
        town = town.with_child(bench([x * 20.0, 0.5, 72.0], 0.0)).with_child(barrel([x * 6.0, 0.0, -30.0], 2.8)).with_child(crate_box([x * 6.0, 0.0, -24.0], 3.4, 14.0 * x));
    }
    // Shops across the road.
    for (i, (x, c, words)) in [(-84.0f32, CORAL, "BAKERY"), (-50.0, SKY, "TOYS"), (-16.0, SUN, "CAFE"), (18.0, MINT, "BOOKS"), (52.0, PLUM, "MUSIC"), (86.0, ORANGE, "SPORT")].into_iter().enumerate() {
        town = town.with_child(shop_front([x, 0.0, 86.0], c, words, 13.0 + (i % 3) as f32 * 4.0));
    }
    for i in 0..26 {
        let x = -190.0 + i as f32 * 15.4;
        let z = -62.0 - (i % 3) as f32 * 16.0;
        let k = r.range(1.1, 1.8);
        town = town.with_child(tree(&mut r, [x, hill(x, z) - 0.5, z], k, i % 4 == 0));
    }
    put(dom, plots);
    put(dom, town);
    server(dom, code("Script", "Tycoon", include_str!("luau/tycoon.luau"), &[]));
    mood(dom, DAY);
    camera(dom, [-8.0, 40.0, 66.0], [-50.0, 5.0, -4.0]);
}

/// A small shop facing -Z: brick, a big window, an awning and its name.
fn shop_front(at: [f32; 3], c: Rgb, words: &str, h: f32) -> InstanceBuilder {
    let [x, y, z] = at;
    let mut b = model("Shop")
        .with_child(block("Walls", [x, y + h * 0.5, z], [30.0, h, 18.0], [204, 134, 108], BRICK))
        .with_child(block("Front", [x, y + 4.6, z - 9.1], [28.0, 9.2, 0.6], [240, 234, 222], PLASTER))
        .with_child(block("Glass", [x - 3.6, y + 4.6, z - 9.5], [16.0, 6.0, 0.3], [150, 200, 232], GLASS))
        .with_child(block("Door", [x + 9.4, y + 3.8, z - 9.5], [4.6, 7.4, 0.4], c, PLANKS))
        .with_child(sign(block("Name", [x, y + 10.6, z - 9.4], [28.0, 2.8, 0.7], c, SMOOTH), words))
        .with_child(block("Cornice", [x, y + h + 0.3, z], [31.4, 1.0, 19.4], [232, 226, 214], CONCRETE));
    for k in 0..8 {
        let sx = x - 12.4 + k as f32 * 3.55;
        b = b.with_child(solid("Awning", BLOCK, Vec3::new(sx, y + 8.6, z - 11.0), Vec3::new(3.55, 0.25, 4.4), rot(0.0, -18.0, 0.0), if k % 2 == 0 { c } else { WHITE }, FABRIC));
    }
    for k in [-0.36f32, 0.0, 0.36] {
        if h > 16.0 {
            b = window(b, Vec3::new(x + k * 26.0, y + h - 3.6, z - 9.1), rot(180.0, 0.0, 0.0), 3.0, 3.6, false);
        }
    }
    b
}

fn tycoon_plot(name: &str, ox: f32, tint: Rgb) -> InstanceBuilder {
    let at = |x: f32, y: f32, z: f32| [ox + x, y, z];
    let steel: Rgb = [206, 212, 224];
    let mut items = InstanceBuilder::new("Folder").with_name("Items");
    let free = |b: InstanceBuilder, more: &[(&str, Variant)]| {
        let mut l = vec![("Free", Variant::Bool(true))];
        l.extend(more.iter().cloned());
        attrs(b, &l)
    };
    // Belt runs away from the street (its front is -Z).
    items = items
        .with_child(free(block("Belt", at(-18.0, 1.9, 1.0), [6.0, 0.6, 52.0], [72, 76, 88], TREAD), &[("Speed", n(9.0))]))
        .with_child(free(block("Collector", at(-18.0, 3.4, -28.0), [8.0, 5.0, 6.0], [44, 200, 128], NEON), &[]));
    let dropper = |id: &str, z: f32, value: f64, every: f64, ore: Rgb, is_free: bool| {
        let mut l = vec![("Value", n(value)), ("Every", n(every)), ("OreColor", Variant::Color3(rgb(ore)))];
        if is_free {
            l.push(("Free", Variant::Bool(true)));
        }
        let mut d = attrs(model(id), &l)
            .with_child(block("Body", at(-28.0, 5.5, z), [7.0, 10.0, 7.0], steel, METAL))
            .with_child(block("Foot", at(-28.0, 1.3, z), [8.0, 1.0, 8.0], [92, 98, 112], TREAD))
            .with_child(block("Stripe", at(-28.0, 8.0, z), [7.2, 1.2, 7.2], ore, NEON))
            .with_child(block("Cap", at(-28.0, 10.8, z), [7.8, 0.8, 7.8], [92, 98, 112], METAL))
            .with_child(block("Arm", at(-21.5, 9.6, z), [8.0, 1.8, 3.0], [92, 100, 118], METAL))
            .with_child(block("Spout", at(-18.0, 8.2, z), [2.6, 1.6, 2.6], ore, NEON))
            .with_child(tiny(solid("Gauge", CYL, at(-24.4, 5.4, z + 1.4).into(), Vec3::new(0.4, 1.8, 1.8), Mat3::IDENTITY, WHITE, SMOOTH)))
            .with_child(tiny(solid("Hatch", BLOCK, at(-24.4, 3.6, z - 1.4).into(), Vec3::new(0.3, 2.6, 2.6), Mat3::IDENTITY, tint, SMOOTH)));
        for (k, y) in [(0.0f32, 15.0f32), (3.2, 13.6)] {
            d = d.with_child(pillar("Chimney", at(-30.0 + k, y * 0.5 + 5.6, z + 1.5), 1.6, y - 11.0 + 4.6, [150, 118, 104], RUST)).with_child(tiny(pillar("Rim", at(-30.0 + k, y + 0.6, z + 1.5), 2.1, 0.5, [92, 98, 112], METAL)));
        }
        d
    };
    items = items
        .with_child(dropper("Dropper1", 20.0, 5.0, 1.4, SUN, true))
        .with_child(dropper("Dropper2", 9.0, 12.0, 1.4, SKY, false))
        .with_child(dropper("Dropper3", -2.0, 30.0, 1.6, PLUM, false));
    let mut up = attrs(model("Upgrader"), &[("Multiply", n(2.0))])
        .with_child(block("PostA", at(-22.4, 5.0, -13.0), [1.6, 9.0, 4.0], IRON, METAL))
        .with_child(block("PostB", at(-13.6, 5.0, -13.0), [1.6, 9.0, 4.0], IRON, METAL))
        .with_child(block("Top", at(-18.0, 10.2, -13.0), [10.4, 1.6, 4.0], IRON, METAL))
        .with_child(clear(block("Beam", at(-18.0, 5.6, -13.0), [7.2, 7.0, 1.0], MINT, NEON), 0.45).with_property("CanCollide", false));
    for x in [-22.4f32, -13.6] {
        for y in [3.0f32, 5.4, 7.8] {
            up = up.with_child(tiny(block("Coil", at(x, y, -13.0), [2.0, 0.6, 4.4], MINT, NEON)));
        }
    }
    items = items.with_child(up);
    let wall: Rgb = [214, 128, 100];
    let mut walls = model("Walls").with_child(block("Back", at(0.0, 9.0, -38.0), [80.0, 17.0, 1.6], wall, BRICK)).with_child(block("Coping", at(0.0, 17.8, -38.0), [81.6, 0.8, 2.6], STONE, CONCRETE));
    for x in [-39.2f32, 39.2] {
        walls = walls.with_child(block("Side", at(x, 9.0, -8.0), [1.6, 17.0, 60.0], wall, BRICK)).with_child(block("Coping", at(x, 17.8, -8.0), [2.6, 0.8, 61.0], STONE, CONCRETE));
        for z in [-26.0f32, -10.0, 6.0] {
            walls = walls.with_child(block("Glass", at(x, 10.0, z), [1.9, 9.0, 10.0], [170, 214, 246], GLASS));
            for k in [-0.5f32, 0.0, 0.5] {
                walls = walls.with_child(tiny(block("Mullion", at(x, 10.0, z + k * 10.0), [2.2, 9.4, 0.5], IRON, METAL)));
            }
        }
    }
    for x in [-24.0f32, 0.0, 24.0] {
        walls = walls.with_child(block("Glass", at(x, 10.0, -38.0), [16.0, 9.0, 1.9], [170, 214, 246], GLASS));
        for k in [-0.5f32, 0.0, 0.5] {
            walls = walls.with_child(tiny(block("Mullion", at(x + k * 16.0, 10.0, -38.0), [0.5, 9.4, 2.2], IRON, METAL)));
        }
        walls = walls.with_child(tiny(block("Bar", at(x, 10.0, -38.0), [16.0, 0.5, 2.2], IRON, METAL)));
    }
    items = items.with_child(walls);
    items = items.with_child(
        model("Office")
            .with_child(block("Floor", at(20.0, 9.6, -26.0), [36.0, 1.0, 22.0], [196, 152, 110], PLANKS))
            .with_child(block("Desk", at(20.0, 13.4, -30.0), [10.0, 0.5, 4.4], DARK_TIMBER, WOOD))
            .with_child(block("DeskSide", at(15.6, 11.6, -30.0), [0.6, 3.2, 4.0], DARK_TIMBER, WOOD))
            .with_child(block("DeskSide", at(24.4, 11.6, -30.0), [0.6, 3.2, 4.0], DARK_TIMBER, WOOD))
            .with_child(tiny(block("Screen", at(20.0, 15.0, -30.6), [4.4, 2.6, 0.3], INK, SMOOTH)))
            .with_child(tiny(block("ScreenGlow", at(20.0, 15.0, -30.4), [4.0, 2.2, 0.1], SKY, NEON)))
            .with_child(block("Rug", at(20.0, 10.15, -24.0), [16.0, 0.1, 8.0], tint, FABRIC))
            .with_child(block("Rail", at(20.0, 13.2, -15.2), [36.0, 0.5, 0.5], tint, NEON))
            .with_child(block("RailPost", at(3.0, 11.6, -15.2), [0.5, 3.2, 0.5], IRON, METAL))
            .with_child(block("RailPost", at(20.0, 11.6, -15.2), [0.5, 3.2, 0.5], IRON, METAL))
            .with_child(block("Column", at(4.0, 5.0, -17.0), [1.4, 8.4, 1.4], IRON, METAL))
            .with_child(solid("Stairs", WEDGE, Vec3::from(at(34.0, 5.1, -8.0)), Vec3::new(7.0, 9.0, 14.0), rot(180.0, 0.0, 0.0), [196, 152, 110], PLANKS)),
    );
    let mut buttons = InstanceBuilder::new("Folder").with_name("Buttons");
    for (id, z, cost, unlocks, requires, words) in [
        ("BuyDropper2", 24.0, 60.0, "Dropper2", "", "Second dropper"),
        ("BuyUpgrader", 14.0, 200.0, "Upgrader", "BuyDropper2", "Upgrader x2"),
        ("BuyWalls", 4.0, 350.0, "Walls", "BuyDropper2", "Factory walls"),
        ("BuyDropper3", -6.0, 900.0, "Dropper3", "BuyUpgrader", "Crystal dropper"),
        ("BuyOffice", -16.0, 1500.0, "Office", "BuyWalls", "Office"),
    ] {
        buttons = buttons.with_child(
            attrs(pillar(id, at(-4.0, 1.25, z), 5.0, 0.5, tint, NEON), &[("Cost", n(cost)), ("Unlocks", s(unlocks)), ("Requires", s(requires))]).with_child(label(&format!("{words}\n${cost}"), 3.4)),
        );
    }
    folder(name)
        .with_child(block("Base", at(0.0, 0.5, 0.0), [82.0, 1.0, 80.0], [206, 208, 216], PAVING))
        .with_child(block("Works", at(-22.0, 1.02, -3.0), [30.0, 0.1, 66.0], [150, 154, 168], TREAD))
        .with_child(block("Trim", at(0.0, 0.45, 40.6), [82.0, 1.1, 1.4], tint, NEON))
        .with_child(block("BeltLeft", at(-21.4, 2.0, 1.0), [0.8, 1.6, 52.0], tint, METAL))
        .with_child(block("BeltRight", at(-14.6, 2.0, 1.0), [0.8, 1.6, 52.0], tint, METAL))
        .with_child(pillar("Claim", at(16.0, 1.2, 30.0), 9.0, 0.4, tint, NEON).with_child(label("CLAIM", 5.0)))
        .with_child(pillar("Collect", at(14.0, 1.2, 8.0), 8.0, 0.4, [44, 200, 128], NEON).with_child(label("COLLECT\n$0", 4.0)))
        .with_child(items)
        .with_child(buttons)
}

// ── Racing ───────────────────────────────────────────────────────────────────

/// A point on the oval and its heading, `t` in 0..1.
fn oval(t: f32) -> (Vec3, f32) {
    const HALF: f32 = 90.0;
    const R: f32 = 58.0;
    let arc = std::f32::consts::PI * R;
    let total = HALF * 4.0 + arc * 2.0;
    let mut d = t.rem_euclid(1.0) * total;
    if d < HALF * 2.0 {
        return (Vec3::new(-HALF + d, 0.0, R), 90.0);
    }
    d -= HALF * 2.0;
    if d < arc {
        let a = d / R;
        return (Vec3::new(HALF + a.sin() * R, 0.0, a.cos() * R), 90.0 + a.to_degrees());
    }
    d -= arc;
    if d < HALF * 2.0 {
        return (Vec3::new(HALF - d, 0.0, -R), 270.0);
    }
    d -= HALF * 2.0;
    let a = d / R;
    (Vec3::new(-HALF - a.sin() * R, 0.0, -a.cos() * R), 270.0 + a.to_degrees())
}

pub fn racing(dom: &mut WeakDom) {
    let mut r = Dice(12);
    let track_gap = |x: f32, z: f32| {
        // Distance from the middle of the road.
        let over = (x.abs() - 90.0).max(0.0);
        (if over > 0.0 { over.hypot(z) } else { z.abs() } - 58.0).abs()
    };
    let hill = |x: f32, z: f32| {
        let o = outside(x, z, [0.0, 8.0], [168.0, 104.0]);
        let far = ease(0.0, 60.0, o) * (10.0 + 12.0 * bumps(x, z, 46.0, 21) + 4.0 * bumps(x, z, 16.0, 22)).max(0.0);
        // A pond in the infield.
        far - 5.0 * ease(24.0, 13.0, (x - 34.0).hypot((z + 2.0) * 1.3) + 3.0 * bumps(x, z, 11.0, 23))
    };
    let paint = |x: f32, z: f32, h: f32, slope: f32| {
        if h < -0.8 {
            "Sand"
        } else if track_gap(x, z) < 19.5 || (z > 72.0 && z < 108.0 && x > -62.0 && x < 72.0) {
            "Ground"
        } else {
            meadow_paint(x, z, h, slope)
        }
    };
    Land { half: [58, 46], middle: [0, 0], height: &hill, paint: &paint, sea: Some(0), colors: &MEADOW, blades: false }.lay(dom);
    spawn(dom, [-46.0, 0.6, 81.0], 0.0, 8.0, Some(WHITE));
    music(dom, "Upbeat");
    const N: usize = 88;
    let mut road = folder("Road");
    for i in 0..N {
        let (p, yaw) = oval(i as f32 / N as f32);
        let side = rot(yaw, 0.0, 0.0) * Vec3::X;
        // Alternate heights a hair apart so overlapping pieces don't flicker.
        let lift = if i % 2 == 0 { 0.0 } else { 0.03 };
        road = road.with_child(solid("Tarmac", BLOCK, p + Vec3::Y * (0.2 + lift), Vec3::new(26.0, 0.4, 9.6), rot(yaw, 0.0, 0.0), [92, 94, 104], ASPHALT));
        for (k, c) in [(-1.0f32, CORAL), (1.0, WHITE)] {
            let c = if i % 2 == 0 { c } else if c == CORAL { WHITE } else { CORAL };
            let len = if p.x.abs() > 90.0 { 8.4 + k * 2.2 } else { 8.4 };
            road = road.with_child(solid("Kerb", BLOCK, p + side * (13.6 * k) + Vec3::Y * 0.3, Vec3::new(1.8, 0.6, len), rot(yaw, 0.0, 0.0), c, SMOOTH));
        }
        if i % 4 == 0 {
            road = road.with_child(solid("Dash", BLOCK, p + Vec3::Y * 0.44, Vec3::new(0.7, 0.08, 4.0), rot(yaw, 0.0, 0.0), WHITE, SMOOTH));
        }
    }
    // Chequered start line.
    let start_x = -20.0;
    for i in 0..13 {
        for k in 0..2 {
            let c = if (i + k) % 2 == 0 { WHITE } else { [24, 26, 32] };
            road = road.with_child(block("Chequer", [start_x + k as f32 * 2.0, 0.46, 46.0 + i as f32 * 2.0], [2.0, 0.08, 2.0], c, SMOOTH));
        }
    }
    let mut gates = InstanceBuilder::new("Folder").with_name("Gates");
    let mut arches = folder("Arches");
    let start_t = 70.0 / (360.0 + std::f32::consts::TAU * 58.0);
    for i in 0..5 {
        let (p, yaw) = oval(start_t + i as f32 / 5.0);
        let m = rot(yaw, 0.0, 0.0);
        let c = if i == 0 { COBALT } else { ORANGE };
        gates = gates.with_child(attrs(hidden(solid(&format!("Gate{}", i + 1), BLOCK, p + Vec3::Y * 6.0, Vec3::new(28.0, 12.0, 3.0), m, c, SMOOTH)), &[("Order", n(i as f64 + 1.0))]));
        for k in [-1.0f32, 1.0] {
            // Lattice masts: two uprights and rungs.
            for q in [-0.8f32, 0.8] {
                arches = arches.with_child(solid("Post", BLOCK, p + m * Vec3::new(16.4 * k + q, 7.5, 0.0), Vec3::new(0.5, 15.0, 0.9), m, IRON, METAL));
            }
            for g in 0..5 {
                arches = arches.with_child(tiny(solid("Rung", BLOCK, p + m * Vec3::new(16.4 * k, 1.8 + g as f32 * 2.9, 0.0), Vec3::new(2.0, 0.35, 0.5), m * rot(0.0, 0.0, if g % 2 == 0 { 38.0 } else { -38.0 }), IRON, METAL)));
            }
            arches = arches.with_child(solid("Foot", BLOCK, p + m * Vec3::new(16.4 * k, 0.5, 0.0), Vec3::new(3.6, 1.4, 3.0), m, STONE, CONCRETE));
        }
        let mut banner = solid("Banner", BLOCK, p + Vec3::Y * 15.4, Vec3::new(35.0, 4.2, 1.8), m, c, if i == 0 { SMOOTH } else { NEON });
        if i == 0 {
            banner = sign(banner, "START");
            // The start lights, one above each lane.
            for k in 0..5 {
                arches = arches
                    .with_child(solid("LightBox", BLOCK, p + m * Vec3::new(k as f32 * 3.0 - 6.0, 12.2, 0.0), Vec3::new(2.0, 1.9, 1.2), m, INK, SMOOTH))
                    .with_child(tiny(solid("StartLight", BALL, p + m * Vec3::new(k as f32 * 3.0 - 6.0, 12.2, 0.55), Vec3::splat(1.3), m, [92, 224, 120], NEON)));
            }
        }
        arches = arches.with_child(banner);
    }
    let track = InstanceBuilder::new("Folder").with_name("Track").with_child(road).with_child(gates).with_child(arches);

    let mut karts = InstanceBuilder::new("Folder").with_name("Karts");
    for (i, c) in [COBALT, CORAL, SUN, MINT].into_iter().enumerate() {
        karts = karts.with_child(kart(&format!("Kart{}", i + 1), Vec3::new(-34.0 - (i / 2) as f32 * 11.0, 1.7, 53.0 + (i % 2) as f32 * 10.0), c));
    }

    let mut side = folder("Trackside");
    for row in 0..5 {
        let (y, z) = (1.5 + row as f32 * 2.4, 82.0 + row as f32 * 4.0);
        side = side.with_child(block("Stand", [20.0, y * 0.5 + 0.4, z], [90.0, y + 0.8, 4.0], [206, 206, 214], CONCRETE));
        for k in 0..3 {
            side = side.with_child(block("Seats", [-10.0 + k as f32 * 30.0, y + 1.5, z + 0.7], [27.0, 0.5, 1.8], [COBALT, WHITE][(row + k) % 2], SMOOTH)).with_child(block("Backs", [-10.0 + k as f32 * 30.0, y + 2.6, z + 1.6], [27.0, 1.8, 0.4], [COBALT, WHITE][(row + k) % 2], SMOOTH));
        }
    }
    side = side
        .with_child(block("StandBack", [20.0, 9.0, 101.6], [92.0, 18.0, 1.2], [150, 108, 96], BRICK))
        .with_child(solid("StandRoof", BLOCK, Vec3::new(20.0, 22.4, 91.0), Vec3::new(96.0, 0.7, 25.0), rot(0.0, 7.0, 0.0), WHITE, METAL))
        .with_child(block("RoofEdge", [20.0, 20.9, 78.7], [96.0, 1.6, 0.6], COBALT, SMOOTH));
    for i in 0..5 {
        let x = -24.0 + i as f32 * 22.0;
        side = side
            .with_child(block("StandPost", [x, 11.0, 100.4], [1.1, 22.4, 1.1], IRON, METAL))
            .with_child(solid("Truss", BLOCK, Vec3::new(x, 21.0, 91.0), Vec3::new(0.6, 0.9, 24.0), rot(0.0, 7.0, 0.0), IRON, METAL))
            .with_child(solid("Brace", BLOCK, Vec3::new(x, 18.4, 97.0), Vec3::new(0.5, 9.0, 0.5), rot(0.0, 46.0, 0.0), IRON, METAL))
            .with_child(flag([x, 23.0, 101.0], 7.0, 90.0, [CORAL, SUN, MINT, SKY, PLUM][i]));
    }
    // The pit building with its garages, beside the stand.
    side = side
        .with_child(block("Pits", [-54.0, 5.5, 97.0], [40.0, 11.0, 12.0], [226, 226, 232], PLASTER))
        .with_child(block("PitRoof", [-54.0, 11.4, 96.0], [42.0, 0.9, 15.0], [70, 74, 88], METAL))
        .with_child(sign(block("PitSign", [-54.0, 9.4, 90.6], [30.0, 2.2, 0.5], COBALT, SMOOTH), "PIT LANE"));
    for i in 0..4 {
        let x = -69.0 + i as f32 * 10.0;
        side = side.with_child(block("Garage", [x, 3.9, 90.9], [7.6, 7.4, 0.5], if i == 1 { [52, 56, 68] } else { [CORAL, INK, SUN, MINT][i] }, TREAD));
    }
    for i in 0..22 {
        let a = i as f32 / 22.0;
        let (p, yaw) = oval(a);
        let m = rot(yaw, 0.0, 0.0);
        if p.x.abs() > 92.0 {
            // Tyre walls in the bends.
            let out = m * Vec3::X * 18.4;
            let s = if (p + out).length() > p.length() { 1.0 } else { -1.0 };
            for k in 0..4 {
                let q = p + out * s + m * Vec3::Z * (k as f32 * 3.1 - 4.6);
                for l in 0..2 {
                    side = side.with_child(pillar("Tyres", [q.x, 0.7 + l as f32 * 1.35, q.z], 3.1, 1.25, if (k + l) % 2 == 0 { [36, 38, 44] } else { [226, 228, 232] }, 2311));
                }
            }
        } else {
            // A steel barrier along the straights, on the inside.
            let q = p - Vec3::Z * p.z.signum() * 18.2;
            side = side.with_child(block("Barrier", [q.x, 2.1, q.z], [30.0, 1.3, 0.3], [196, 200, 208], METAL)).with_child(block("BarrierPost", [q.x, 1.0, q.z], [0.6, 2.6, 0.6], IRON, METAL));
        }
    }
    // Infield: a scoreboard, reeds by the pond, trees and light masts.
    side = side
        .with_child(block("Board", [-44.0, 14.0, -4.0], [35.0, 15.0, 2.0], IRON, METAL))
        .with_child(sign(block("BoardFace", [-44.0, 14.0, -2.8], [32.0, 12.0, 0.6], [22, 44, 110], SMOOTH), "RUSH CIRCUIT"))
        .with_child(block("BoardGlow", [-44.0, 21.9, -3.4], [35.0, 0.6, 1.4], SKY, NEON));
    for x in [-56.0f32, -32.0] {
        side = side.with_child(block("BoardLeg", [x, 3.4, -4.0], [1.4, 7.0, 1.4], IRON, METAL)).with_child(block("BoardFoot", [x, 0.4, -4.0], [4.0, 1.4, 4.0], STONE, CONCRETE));
    }
    for i in 0..5 {
        let a = i as f32 * 1.31;
        side = side.with_child(boulder(&mut r, [34.0 + a.cos() * 21.0, 0.0, -2.0 + a.sin() * 16.0], 3.4, STONE, ROCK)).with_child(bush(&mut r, [34.0 + a.sin() * 22.0, 0.0, -2.0 + a.cos() * 17.0], 1.4));
    }
    for (x, z) in [(-100.0f32, 0.0f32), (100.0, 0.0), (0.0, -32.0)] {
        side = side.with_child(pillar("Mast", [x, 15.0, z], 1.1, 30.0, IRON, METAL)).with_child(block("Floods", [x, 30.0, z], [8.0, 3.0, 0.8], IRON, METAL));
        for k in 0..3 {
            side = side.with_child(tiny(block("Flood", [x - 2.6 + k as f32 * 2.6, 30.0, z + 0.4], [2.0, 2.0, 0.5], [255, 250, 232], NEON)));
        }
    }
    for i in 0..46 {
        let inside = i < 10;
        let (x, z) = if inside { (r.range(-80.0, 100.0), r.range(-30.0, 30.0)) } else { (r.range(-215.0, 215.0), r.range(-172.0, -86.0)) };
        if inside && ((x - 34.0).hypot(z + 2.0) < 29.0 || (x + 44.0).abs() < 22.0) {
            continue;
        }
        let k = r.range(1.0, 1.9);
        side = side.with_child(tree(&mut r, [x, hill(x, z) - 0.5, z], k, i % 3 == 0));
    }
    for b in [track, karts, side] {
        put(dom, b);
    }
    server(
        dom,
        code("Script", "Race", include_str!("luau/racing.luau"), &[("Laps", n(3.0)), ("TopSpeed", n(85.0)), ("Acceleration", n(45.0)), ("Turning", n(1.9))]),
    );
    screen(
        dom,
        gui("RaceHud")
            .with_child(text("TextLabel", "Message", "", [0.5, 0.0], ud(0.5, 0, 0.14, 0), ud(0.8, 0, 0.0, 56), 34.0, None).with_property("Visible", false))
            .with_child(code("LocalScript", "RaceHudScript", include_str!("luau/race_hud.luau"), &[])),
    );
    mood(dom, DAY);
    camera(dom, [-84.0, 16.0, 70.0], [2.0, 4.0, 44.0]);
}

/// A kart: one VehicleSeat with its body welded on. Its front is -Z of the
/// seat, turned to face along the straight.
fn kart(name: &str, at: Vec3, color: Rgb) -> InstanceBuilder {
    let m = rot(-90.0, 0.0, 0.0);
    let slick = PhysicalProperties::Custom(CustomPhysicalProperties::new(1.2, 0.05, 0.0, 100.0, 1.0, 1.0));
    let seat = InstanceBuilder::new("VehicleSeat")
        .with_name("Seat")
        .with_property("Size", Vector3::new(3.0, 0.8, 3.2))
        .with_property("CFrame", cframe(at + m * Vec3::new(0.0, 0.3, 1.0), m))
        .with_property("Color", rbx_dom_weak::types::Color3uint8::new(38, 42, 52))
        .with_property("Material", Enum::from_u32(SMOOTH))
        .with_property("TopSurface", Enum::from_u32(0))
        .with_property("BottomSurface", Enum::from_u32(0))
        .with_property("MaxSpeed", 0.0f32)
        .with_property("Torque", 0.0f32)
        .with_property("HeadsUpDisplay", false)
        .with_property("Anchored", false);
    let seat_ref = seat.referent();
    let mut k = model(name);
    let mut weld = |b: InstanceBuilder, collide: bool| {
        let b = b
            .with_property("Anchored", false)
            .with_property("CanCollide", collide)
            .with_property("Massless", !collide)
            .with_property("CustomPhysicalProperties", Variant::PhysicalProperties(slick));
        let part = b.referent();
        let joint = InstanceBuilder::new("WeldConstraint").with_property("Part0", Variant::Ref(seat_ref)).with_property("Part1", Variant::Ref(part));
        b.with_child(joint)
    };
    let p = |x: f32, y: f32, z: f32| at + m * Vec3::new(x, y, z);
    let mut parts = vec![
        weld(solid("Chassis", BLOCK, p(0.0, -0.6, 0.0), Vec3::new(4.6, 0.9, 9.0), m, color, SMOOTH), true),
        weld(solid("Nose", WEDGE, p(0.0, 0.2, -3.2), Vec3::new(3.0, 1.0, 3.4), m, color, SMOOTH), false),
        weld(solid("Back", BLOCK, p(0.0, 1.5, 2.8), Vec3::new(2.8, 2.6, 0.7), m * rot(0.0, 10.0, 0.0), [38, 42, 52], FABRIC), false),
        weld(solid("Engine", BLOCK, p(0.0, 0.5, 4.0), Vec3::new(2.6, 1.5, 1.6), m, [150, 158, 172], METAL), false),
        weld(solid("PodL", BLOCK, p(-2.0, 0.1, 0.4), Vec3::new(1.1, 1.0, 4.0), m, color, SMOOTH), false),
        weld(solid("PodR", BLOCK, p(2.0, 0.1, 0.4), Vec3::new(1.1, 1.0, 4.0), m, color, SMOOTH), false),
        weld(solid("Stripe", BLOCK, p(0.0, 0.33, -3.3), Vec3::new(0.8, 0.95, 3.3), m * rot(0.0, 0.0, 0.0), WHITE, SMOOTH).with_property("Shape", Enum::from_u32(WEDGE)), false),
        weld(solid("Bumper", BLOCK, p(0.0, -0.5, -4.8), Vec3::new(5.2, 0.6, 0.5), m, [38, 42, 52], 2311), false),
        weld(solid("Column", BLOCK, p(0.0, 1.0, -1.7), Vec3::new(0.25, 0.25, 1.6), m * rot(0.0, 34.0, 0.0), IRON, METAL), false),
        weld(solid("Wheel ring", CYL, p(0.0, 1.5, -1.1), Vec3::new(0.25, 1.5, 1.5), m * rot(0.0, 34.0, 0.0) * rot(90.0, 0.0, 0.0), [30, 32, 38], 2311), false),
        weld(solid("ExhaustL", CYL, p(-1.0, 0.8, 5.0), Vec3::new(1.4, 0.45, 0.45), m * rot(90.0, 0.0, 0.0), [190, 196, 206], METAL), false),
        weld(solid("ExhaustR", CYL, p(1.0, 0.8, 5.0), Vec3::new(1.4, 0.45, 0.45), m * rot(90.0, 0.0, 0.0), [190, 196, 206], METAL), false),
        weld(solid("WingPost", BLOCK, p(0.0, 1.7, 4.6), Vec3::new(2.6, 1.6, 0.25), m, [38, 42, 52], SMOOTH), false),
        streak([0.0, 0.0, 0.7], 5.0, color).into_iter().fold(weld(solid("Wing", BLOCK, p(0.0, 2.6, 4.6), Vec3::new(5.4, 0.3, 1.5), m, color, SMOOTH), false), |b, c| b.with_child(c)),
        weld(solid("LightL", BALL, p(-1.2, 0.2, -4.4), Vec3::splat(0.8), m, [255, 246, 210], NEON), false),
        weld(solid("LightR", BALL, p(1.2, 0.2, -4.4), Vec3::splat(0.8), m, [255, 246, 210], NEON), false),
    ];
    for (x, z) in [(-2.9f32, -3.0f32), (2.9, -3.0), (-2.9, 3.0), (2.9, 3.0)] {
        parts.push(weld(solid("Wheel", CYL, p(x, -0.5, z), Vec3::new(1.3, 2.3, 2.3), m, [34, 36, 42], 2311), false));
        parts.push(weld(solid("Hub", CYL, p(x, -0.5, z), Vec3::new(1.4, 1.1, 1.1), m, [206, 212, 222], METAL), false));
    }
    k = k.with_child(seat);
    for b in parts {
        k = k.with_child(b);
    }
    k
}

// ── Survival ─────────────────────────────────────────────────────────────────

pub fn survival(dom: &mut WeakDom) {
    let mut r = Dice(31);
    // A clearing in a wooded valley: level camp, rising ground, dark ridges.
    let hill = |x: f32, z: f32| {
        let d = x.hypot(z);
        let rolls = ease(34.0, 70.0, d) * (1.6 + 2.6 * bumps(x, z, 26.0, 3) + 1.2 * bumps(x, z, 9.0, 4));
        let ridge = ease(118.0, 176.0, d) * (26.0 + 16.0 * bumps(x, z, 44.0, 5) + 7.0 * bumps(x, z, 17.0, 6));
        rolls.max(0.0) + ridge.max(0.0)
    };
    let paint = |x: f32, z: f32, _: f32, slope: f32| {
        let d = x.hypot(z) + 5.0 * bumps(x, z, 9.0, 11);
        if d < 27.0 || (x.abs() + 2.5 * bumps(x, z, 12.0, 12) < 5.0 && z > 0.0 && z < 92.0) {
            "Ground"
        } else if slope > 4.4 {
            "Rock"
        } else if bumps(x, z, 20.0, 13) > 0.45 {
            "Mud"
        } else {
            "LeafyGrass"
        }
    };
    let night: [(rbx_dom_weak::types::TerrainMaterials, Rgb); 4] = {
        use rbx_dom_weak::types::TerrainMaterials as T;
        [(T::LeafyGrass, [92, 128, 72]), (T::Ground, [146, 116, 84]), (T::Mud, [104, 84, 62]), (T::Rock, [120, 122, 132])]
    };
    Land { half: [46, 46], middle: [0, 0], height: &hill, paint: &paint, sea: None, colors: &night, blades: false }.lay(dom);
    spawn(dom, [0.0, 0.2, 20.0], 0.0, 8.0, None);
    music(dom, "Adventure");
    let mut camp = folder("Camp")
        .with_child(pillar("FireBase", [0.0, 0.3, 0.0], 6.0, 0.8, [64, 60, 58], BASALT))
        .with_child(ghost(ball("Flame", [0.0, 2.8, 0.0], 3.2, ORANGE, NEON)).with_child(lamp([255, 186, 128], 60.0, 2.0)).with_child(embers([255, 170, 70], 9.0)))
        .with_child(ghost(ball("Ember", [0.3, 4.4, 0.2], 1.7, SUN, NEON)))
        .with_child(hidden(block("FireSign", [0.0, 6.0, 0.0], [1.0, 1.0, 1.0], WHITE, SMOOTH)).with_child(label("Campfire: 60 s", 2.0)));
    for i in 0..9 {
        // A ring of stones around the fire.
        let a = (i as f32 * 40.0).to_radians();
        let c = r.range(96.0, 130.0) as u8;
        camp = camp.with_child(solid("RingStone", BLOCK, Vec3::new(a.sin() * 3.5, 0.6, a.cos() * 3.5), Vec3::new(2.1, 1.5, 1.6), rot(i as f32 * 40.0, r.range(-12.0, 12.0), r.range(-12.0, 12.0)), [c, c, c + 6], ROCK));
    }
    for i in 0..5 {
        let a = i as f32 * 72.0;
        camp = camp.with_child(solid("Log", CYL, rot(a, 0.0, 0.0) * Vec3::new(1.2, 1.6, 0.0), Vec3::new(4.4, 0.9, 0.9), rot(a, 0.0, 34.0), if i % 2 == 0 { BARK } else { [70, 50, 40] }, WOOD));
        let q = rot(a + 20.0, 0.0, 0.0) * Vec3::new(11.0, 0.95, 0.0);
        if i != 3 {
            let m = rot(a + 110.0, 0.0, 0.0);
            camp = camp.with_child(solid("Bench", CYL, q, Vec3::new(7.0, 1.9, 1.9), m, [128, 92, 64], WOOD));
            for k in [-1.0f32, 1.0] {
                camp = camp.with_child(tiny(solid("Cut", CYL, q + m * Vec3::new(3.52 * k, 0.0, 0.0), Vec3::new(0.08, 1.7, 1.7), m, [214, 178, 130], WOOD)));
            }
        }
    }
    for (x, z, yaw, c) in [(-19.0f32, -9.0f32, 60.0f32, CORAL), (18.0, -12.0, -52.0, COBALT), (-2.0, -23.0, 4.0, SUN)] {
        for b in tent([x, 0.0, z], yaw, c) {
            camp = camp.with_child(b);
        }
    }
    for (x, y, z, k) in [(13.0f32, 0.0f32, 12.0f32, 3.2f32), (16.4, 0.0, 9.6, 3.0), (14.4, 3.2, 11.4, 2.6)] {
        camp = camp.with_child(crate_box([x, y, z], k, x * 9.0));
    }
    camp = camp.with_child(barrel([18.6, 0.0, 13.6], 2.6)).with_child(barrel([-13.6, 0.0, 9.6], 2.6));
    // A chopping block with a log pile, and lanterns on poles by the path.
    for row in 0..3 {
        for i in 0..(4 - row) {
            let q = Vec3::new(-17.0 + row as f32 * 0.9 + i as f32 * 1.8, 0.95 + row as f32 * 1.55, 14.0);
            camp = camp
                .with_child(solid("Firewood", CYL, q, Vec3::new(6.0, 1.75, 1.75), rot(90.0, 0.0, 0.0), if (i + row) % 2 == 0 { [122, 86, 60] } else { [104, 74, 52] }, WOOD))
                .with_child(tiny(solid("Cut", CYL, q + Vec3::Z * 3.02, Vec3::new(0.08, 1.55, 1.55), rot(90.0, 0.0, 0.0), [214, 178, 130], WOOD)));
        }
    }
    for (x, z, lit) in [(-7.4f32, 30.0f32, true), (7.4, 30.0, false), (-7.4, 52.0, false), (7.4, 52.0, true)] {
        let y = hill(x, z);
        camp = camp
            .with_child(block("Pole", [x, y + 3.4, z], [0.6, 7.6, 0.6], DARK_TIMBER, WOOD))
            .with_child(block("Arm", [x - x.signum() * 1.0, y + 6.8, z], [2.6, 0.4, 0.4], DARK_TIMBER, WOOD));
        let mut glow = tiny(block("Lantern", [x - x.signum() * 1.9, y + 5.6, z], [0.9, 1.3, 0.9], WARM, NEON));
        if lit {
            glow = glow.with_child(lamp([255, 196, 110], 26.0, 1.8));
        }
        camp = camp.with_child(glow).with_child(tiny(block("LanternCap", [x - x.signum() * 1.9, y + 6.4, z], [1.3, 0.3, 1.3], IRON, METAL)));
    }
    let mut trees = InstanceBuilder::new("Folder").with_name("Trees");
    let mut wild = folder("Forest");
    for i in 0..80 {
        let a = i as f32 * 2.399;
        let d = 40.0 + (i as f32 / 80.0).sqrt() * 112.0;
        let p = [a.sin() * d, 0.0, a.cos() * d];
        // Keep a gap towards the camera so the camp can be seen.
        if p[2] > 20.0 && p[0].abs() < 26.0 {
            continue;
        }
        let at = [p[0], hill(p[0], p[2]) - 0.6, p[2]];
        if i % 9 == 4 {
            let sz = r.range(6.0, 11.0);
            wild = wild.with_child(boulder(&mut r, at, sz, [122, 124, 134], ROCK));
        } else if i % 7 == 3 {
            // Fallen trunks and ferns between the pines.
            let m = rot(r.range(0.0, 180.0), 0.0, 0.0);
            wild = wild.with_child(solid("Fallen", CYL, Vec3::from(at) + Vec3::Y * 1.6, Vec3::new(r.range(10.0, 16.0), 2.2, 2.2), m, [92, 74, 58], WOOD)).with_child(bush(&mut r, [at[0] + 3.0, at[1] + 0.5, at[2] + 2.0], 1.5));
        } else {
            let k = r.range(1.5, 2.6);
            trees = trees.with_child(pine_tree(&mut r, at, k, false));
        }
    }
    let flies = drift([0.0, 6.0, 0.0], [120.0, 9.0, 120.0], [214, 255, 140], 9.0);
    for b in [camp, trees, wild, flies] {
        put(dom, b);
    }
    server(
        dom,
        code(
            "Script",
            "Survival",
            include_str!("luau/survival.luau"),
            &[("DayLength", n(60.0)), ("NightLength", n(45.0)), ("StartFuel", n(60.0)), ("FuelPerWood", n(12.0)), ("WoodPerTree", n(3.0)), ("SlimeSpeed", n(11.0)), ("SlimeDamage", n(12.0)), ("SlimeHealth", n(60.0))],
        ),
    );
    let pack = service(dom, "StarterPack");
    dom.insert(pack, sword());
    mood(dom, Mood { time: "18:12:00", latitude: 24.0, ambient: [84, 92, 132], sun: 1.7, haze: [150, 128, 150], density: 0.36 });
    camera(dom, [4.0, 13.0, 44.0], [-1.0, 4.0, -4.0]);
}

/// A ridge tent of canvas with poles, guy ropes, a bedroll and a lantern.
fn tent(at: [f32; 3], yaw: f32, c: Rgb) -> Vec<InstanceBuilder> {
    let m = rot(yaw, 0.0, 0.0);
    let p = |x: f32, y: f32, z: f32| Vec3::from(at) + m * Vec3::new(x, y, z);
    let dark = c.map(|v| (v as f32 * 0.72) as u8);
    let mut v = Vec::new();
    for k in [-1.0f32, 1.0] {
        v.push(solid("Tent", BLOCK, p(k * 2.6, 3.4, 0.0), Vec3::new(0.35, 8.6, 11.0), m * rot(0.0, 0.0, k * 38.0), c, FABRIC));
        v.push(solid("Hem", BLOCK, p(k * 5.15, 0.35, 0.0), Vec3::new(0.5, 0.9, 11.2), m * rot(0.0, 0.0, k * 38.0), dark, FABRIC));
        v.push(solid("Pole", BLOCK, p(0.0, 3.4, k * 5.3), Vec3::new(0.4, 7.2, 0.4), m, DARK_TIMBER, WOOD));
        for s in [-1.0f32, 1.0] {
            v.push(tiny(solid("Rope", BLOCK, p(s * 5.9, 1.7, k * 5.6), Vec3::new(0.1, 5.2, 0.1), m * rot(0.0, 0.0, s * 46.0), [226, 214, 190], SMOOTH)));
        }
    }
    v.push(solid("Ridge", BLOCK, p(0.0, 6.95, 0.0), Vec3::new(0.7, 0.4, 11.6), m, dark, FABRIC));
    v.push(solid("TentBack", WEDGE, p(-2.5, 3.2, -5.2), Vec3::new(0.3, 6.2, 5.0), m * rot(90.0, 0.0, 0.0), dark, FABRIC));
    v.push(solid("TentBack", WEDGE, p(2.5, 3.2, -5.2), Vec3::new(0.3, 6.2, 5.0), m * rot(-90.0, 0.0, 0.0), dark, FABRIC));
    v.push(solid("Bedroll", BLOCK, p(0.0, 0.45, 0.0), Vec3::new(3.6, 0.6, 8.0), m, [232, 226, 212], FABRIC));
    v.push(solid("Pillow", BLOCK, p(0.0, 0.9, -3.0), Vec3::new(3.0, 0.6, 1.5), m, WHITE, FABRIC));
    v.push(ghost(ball("Lantern", p(0.0, 4.8, 3.4).into(), 0.9, SUN, NEON)).with_child(lamp([255, 196, 110], 18.0, 1.8)));
    v
}

fn sword() -> InstanceBuilder {
    let part = |name: &str, y: f32, size: [f32; 3], c: Rgb, mat: u32| {
        block(name, [0.0, 10.0 + y, 0.0], size, c, mat).with_property("Anchored", false).with_property("CanCollide", false).with_property("Massless", true)
    };
    let handle = part("Handle", 0.0, [0.4, 1.4, 0.4], BARK, WOOD);
    let hr = handle.referent();
    let mut tool = attrs(
        InstanceBuilder::new("Tool")
            .with_name("Sword")
            .with_property("ToolTip", "Tap to swing".to_string())
            .with_property("Grip", CFrame::new(Vector3::new(0.0, -0.3, 0.0), Matrix3::identity())),
        &[("Damage", n(30.0)), ("Reach", n(11.0)), ("Cooldown", n(0.45))],
    )
    .with_child(handle);
    for b in [part("Guard", 0.8, [1.5, 0.3, 0.5], SUN, SMOOTH), part("Blade", 2.9, [0.5, 4.0, 0.16], [214, 226, 240], METAL)] {
        let joint = InstanceBuilder::new("WeldConstraint").with_property("Part0", Variant::Ref(hr)).with_property("Part1", Variant::Ref(b.referent()));
        tool = tool.with_child(b.with_child(joint));
    }
    tool.with_child(code("Script", "SwordScript", include_str!("luau/sword.luau"), &[]))
}

// ── Parkour ──────────────────────────────────────────────────────────────────

pub fn parkour(dom: &mut WeakDom) {
    let mut r = Dice(9);
    floor(dom, [640.0, 640.0], [84, 86, 100], ASPHALT);
    let mut city = folder("City");
    // The run: rooftops in order (x, z, width, depth, roof height).
    let run: [([f32; 5], Rgb); 9] = [
        ([0.0, 0.0, 34.0, 30.0, 60.0], [226, 150, 116]),
        ([4.0, -44.0, 26.0, 24.0, 62.0], [92, 118, 176]),
        ([36.0, -60.0, 24.0, 24.0, 67.0], [236, 196, 140]),
        ([70.0, -48.0, 22.0, 26.0, 72.0], [204, 112, 112]),
        ([84.0, -86.0, 26.0, 24.0, 70.0], [120, 146, 196]),
        ([52.0, -106.0, 22.0, 22.0, 76.0], [230, 170, 122]),
        ([18.0, -112.0, 26.0, 24.0, 82.0], [104, 128, 182]),
        ([-14.0, -92.0, 20.0, 22.0, 88.0], [214, 126, 118]),
        ([-46.0, -104.0, 34.0, 32.0, 94.0], [240, 204, 150]),
    ];
    let mut route = folder("Route");
    let edge: Rgb = ORANGE;
    for (i, ([x, z, w, d, h], c)) in run.into_iter().enumerate() {
        city = city.with_child(tower(&mut r, [x, z], [w, d], h, c, true));
        // Bright edges mark where to go next.
        route = route
            .with_child(block("Edge", [x, h + 0.55, z - d * 0.5 + 0.6], [w, 0.5, 1.2], edge, NEON))
            .with_child(block("Edge", [x, h + 0.55, z + d * 0.5 - 0.6], [w, 0.5, 1.2], edge, NEON));
        if i > 0 {
            route = route.with_child(
                block(&format!("Checkpoint{i}"), [x, h + 0.6, z], [7.0, 0.4, 7.0], MINT, NEON).with_child(with_behavior("checkpoint", &[("Stage", Value::Num(i as f64))])),
            );
        }
    }
    let top = 60.0;
    spawn(dom, [0.0, top + 0.6, 6.0], 0.0, 8.0, Some(WHITE));
    music(dom, "Upbeat");
    route = route
        .with_child(block("StartLine", [0.0, top + 0.75, -6.0], [16.0, 0.2, 1.6], WHITE, NEON).with_property("CanCollide", false).with_child(with_behavior("timer", &[])).with_child(label("GO", 5.0)))
        // Planks, walls to kick off, a zip pad and a crane to cross.
        .with_child(block("Plank", [2.0, 61.6, -24.0], [4.0, 0.6, 18.0], [186, 138, 92], PLANKS))
        .with_child(block("Vault", [4.0, 64.0, -44.0], [16.0, 3.0, 2.0], [196, 120, 100], BRICK))
        .with_child(block("WallA", [21.0, 71.0, -58.0], [1.6, 18.0, 14.0], CORAL, BRICK))
        .with_child(block("Sign", [53.0, 73.0, -62.0], [14.0, 1.0, 5.0], COBALT, TREAD))
        .with_child(block("ZipPad", [70.0, 72.7, -54.0], [6.0, 0.4, 6.0], SKY, NEON).with_child(with_behavior("speed_boost", &[("WalkSpeed", Value::Num(46.0)), ("Duration", Value::Num(3.0))])).with_child(label("SPRINT", 3.5)))
        .with_child(block("Crane", [68.0, 76.0, -98.0], [26.0, 1.4, 2.2], SUN, METAL))
        .with_child(block("LiftA", [35.0, 78.0, -110.0], [6.0, 0.8, 6.0], WHITE, SMOOTH).with_child(with_behavior("moving_platform", &[("Axis", Value::Text("Y".into())), ("Distance", Value::Num(6.0)), ("Speed", Value::Num(4.0))])))
        .with_child(block("StepA", [2.0, 85.0, -101.0], [4.0, 0.8, 4.0], WHITE, SMOOTH))
        .with_child(block("LedgeA", [-26.0, 91.0, -96.0], [4.0, 0.8, 4.0], WHITE, SMOOTH));
    route = route.with_child(
        pillar("Helipad", [-46.0, 94.8, -104.0], 22.0, 0.6, SUN, NEON).with_child(with_behavior("win_zone", &[])).with_child(label("FINISH", 7.0)),
    )
    .with_child(pillar_of_light([-46.0, 95.2, -104.0], 12.0, 80.0, SUN));
    // The rest of the skyline.
    let walls: [Rgb; 5] = [[70, 84, 128], [92, 100, 146], [132, 104, 140], [84, 110, 150], [150, 116, 128]];
    for gx in -4..=5 {
        for gz in -6..=2 {
            let (x, z) = (gx as f32 * 50.0 + r.range(-8.0, 8.0), gz as f32 * 46.0 + r.range(-8.0, 8.0));
            let near = run.iter().any(|([rx, rz, rw, rd, _], _)| (x - rx).abs() < rw * 0.5 + 21.0 && (z - rz).abs() < rd * 0.5 + 21.0);
            // Open air in front of the camera.
            if near || (z > 14.0 && x.abs() < 70.0) || (x < -6.0 && z > -60.0 && x > -70.0) {
                continue;
            }
            let h = r.range(26.0, 58.0) + if z < -140.0 { 40.0 } else { 0.0 };
            let (w, d) = (r.range(22.0, 32.0), r.range(22.0, 32.0));
            let c = r.pick(&walls);
            city = city.with_child(tower(&mut r, [x, z], [w, d], h, c, false));
        }
    }
    let net = hidden(block("StreetNet", [0.0, 14.0, -60.0], [640.0, 2.0, 640.0], WHITE, SMOOTH)).with_child(with_behavior("damage_block", &[("InstantKill", Value::Bool(true))]));
    for b in [city, route, net] {
        put(dom, b);
    }
    let sps = service(dom, "StarterPlayerScripts");
    dom.insert(sps, code("LocalScript", "ParkourMoves", include_str!("luau/parkour_moves.luau"), &[("DoubleJumpPower", n(58.0)), ("RunSpeed", n(24.0)), ("WallJump", Variant::Bool(true))]));
    screen(
        dom,
        gui("Tip").with_child(text("TextLabel", "Tip", "Jump again in the air. Jump off walls.", [0.5, 1.0], ud(0.5, 0, 1.0, -24), ud(0.0, 330, 0.0, 34), 16.0, Some([20, 24, 40])).with_property("BackgroundTransparency", 0.35f32)),
    );
    mood(dom, Mood { time: "17:20:00", latitude: 18.0, ambient: [136, 116, 150], sun: 2.6, haze: [238, 200, 178], density: 0.34 });
    camera(dom, [-34.0, 82.0, 26.0], [26.0, 60.0, -58.0]);
}

/// A city block of a building. Bands of glass and the piers that cross them
/// read as rows of windows for a handful of parts.
fn tower(r: &mut Dice, at: [f32; 2], size: [f32; 2], h: f32, c: Rgb, near: bool) -> InstanceBuilder {
    let [x, z] = at;
    let [w, d] = size;
    let wall = r.pick(&[BRICK, BRICK, PLASTER, CONCRETE]);
    let trim = c.map(|v| (v as f32 * 0.55 + 100.0).min(255.0) as u8);
    let mut b = model("Building").with_child(block("Walls", [x, h * 0.5, z], [w, h, d], c.map(|v| (v as f32 * 1.12).min(255.0) as u8), wall));
    let lit: [Rgb; 3] = [[255, 208, 134], [92, 122, 168], [255, 222, 164]];
    let mut y = h - 7.0;
    let mut row = 0;
    while y > 8.0 && row < if near { 6 } else { 4 } {
        let g = r.pick(&lit);
        let mat = if g[0] == 255 { NEON } else { GLASS };
        b = b
            .with_child(block("Windows", [x, y, z], [w * 0.84, 4.4, d + 0.3], g, mat))
            .with_child(block("Windows", [x, y, z], [w + 0.3, 4.4, d * 0.8], g, mat))
;
        if near {
            b = b.with_child(block("Sill", [x, y - 2.5, z], [w + 1.0, 0.5, d + 1.0], trim, CONCRETE));
        }
        y -= 9.0;
        row += 1;
    }
    let low = (y + 4.0).max(4.0);
    let tall = h - low;
    let piers = if near { 4 } else { 3 };
    for i in 0..piers {
        let t = i as f32 / (piers - 1) as f32 - 0.5;
        b = b
            .with_child(block("Pier", [x + t * w * 0.84, low + tall * 0.5, z], [1.3, tall, d + 0.7], c, wall))
            .with_child(block("Pier", [x, low + tall * 0.5, z + t * d * 0.8], [w + 0.7, tall, 1.3], c, wall));
    }
    // The roof with its low wall, which never closes a jump.
    b = b.with_child(block("Roof", [x, h + 0.2, z], [w + 1.2, 0.6, d + 1.2], [104, 106, 118], CONCRETE)).with_child(block("Cornice", [x, h - 0.9, z], [w + 2.0, 1.2, d + 2.0], trim, CONCRETE));
    // Rooftop clutter stays in the corners, off the running line.
    if !near {
        return b.with_child(block("Vent", [x + w * 0.3, h + 1.9, z + d * 0.26], [5.0, 2.8, 4.0], [178, 182, 192], METAL)).with_child(pillar("Tank", [x - w * 0.3, h + 3.4, z + d * 0.2], 4.6, 6.0, [146, 104, 80], PLANKS));
    }
    let (vx, vz) = (x + w * 0.34, z + d * 0.3);
    b = b
        .with_child(block("Vent", [vx, h + 1.9, vz], [4.2, 2.8, 4.0], [178, 182, 192], METAL))
        .with_child(pillar("Fan", [vx, h + 3.4, vz], 3.0, 0.3, [58, 62, 74], TREAD))
        .with_child(block("Duct", [vx - 3.6, h + 1.2, vz + 0.6], [3.4, 1.4, 1.4], [178, 182, 192], METAL));
    let (tx, tz) = (x - w * 0.34, z + d * 0.28);
    b = b.with_child(pillar("Tank", [tx, h + 4.4, tz], 4.4, 5.0, [146, 104, 80], PLANKS)).with_child(tiny(pillar("Hoop", [tx, h + 5.4, tz], 4.6, 0.3, IRON, METAL)));
    for p in pyramid("TankRoof", Vec3::new(tx, h + 6.9, tz), 5.4, 2.2, rot(20.0, 0.0, 0.0), [92, 72, 62], SHINGLES) {
        b = b.with_child(p);
    }
    for (kx, kz) in [(-1.4f32, -1.4f32), (1.4, -1.4), (1.4, 1.4), (-1.4, 1.4)] {
        b = b.with_child(tiny(block("TankLeg", [tx + kx, h + 1.3, tz + kz], [0.4, 2.0, 0.4], IRON, METAL)));
    }
    b.with_child(tiny(pillar("Aerial", [vx + 0.6, h + 7.0, vz + 1.4], 0.2, 8.0, IRON, METAL)))
}

// ── Showcase ─────────────────────────────────────────────────────────────────

pub fn showcase(dom: &mut WeakDom) {
    let mut r = Dice(41);
    // A green headland: hills behind the villa, a beach and the sea in front.
    let hill = |x: f32, z: f32| {
        let o = outside(x, z, [2.0, 14.0], [66.0, 58.0]);
        let back = ease(0.0, 70.0, o) * ease(20.0, -60.0, z) * (22.0 + 16.0 * bumps(x, z, 44.0, 41) + 5.0 * bumps(x, z, 15.0, 42));
        let coast = ease(62.0, 104.0, z + 0.35 * x.abs() + 10.0 * bumps(x, z, 30.0, 43));
        back.max(0.0) + ease(0.0, 24.0, o) * 1.6 * bumps(x, z, 12.0, 44) * (1.0 - coast) - 14.0 * coast
    };
    let paint = |x: f32, z: f32, h: f32, slope: f32| {
        let terrace = x.abs() < 51.0 && (z - 8.0).abs() < 41.0;
        if terrace {
            "Ground"
        } else if h < -0.9 || (z > 60.0 && h < 0.4 && bumps(x, z, 14.0, 45) + (z - 60.0) * 0.06 > 0.6) {
            "Sand"
        } else {
            meadow_paint(x, z, h, slope)
        }
    };
    Land { half: [52, 52], middle: [0, 0], height: &hill, paint: &paint, sea: Some(-1), colors: &MEADOW, blades: false }.lay(dom);
    spawn(dom, [-26.0, 1.4, 46.0], 0.0, 8.0, None);
    music(dom, "Relaxed");
    let stone: Rgb = [226, 222, 214];
    let wood: Rgb = [170, 118, 78];
    let glass: Rgb = [170, 214, 240];
    let mut v = folder("Villa")
        .with_child(block("Terrace", [0.0, 0.5, 8.0], [96.0, 1.0, 76.0], stone, LIMESTONE))
        .with_child(block("Deck", [22.0, 1.15, 20.0], [44.0, 0.4, 46.0], wood, PLANKS))
        // Pool, set into the deck.
        .with_child(block("PoolRim", [22.0, 1.3, 20.0], [31.0, 0.6, 33.0], [222, 236, 244], TILES))
        .with_child(clear(block("Water", [22.0, 1.5, 20.0], [28.0, 0.5, 30.0], [54, 178, 226], GLASS), 0.15))
        // Ground floor.
        .with_child(block("LivingFloor", [-18.0, 1.2, -12.0], [50.0, 0.6, 30.0], [206, 176, 140], PLANKS))
        .with_child(block("BackWall", [-18.0, 7.5, -26.6], [50.0, 12.0, 1.2], WHITE, PLASTER))
        .with_child(block("SideWall", [-42.6, 7.5, -12.0], [1.2, 12.0, 30.0], [186, 178, 168], SLATE))
        .with_child(block("Fireplace", [-42.0, 5.0, -12.0], [2.4, 7.2, 8.0], [92, 94, 102], BASALT))
        .with_child(tiny(block("Fire", [-40.9, 3.0, -12.0], [0.5, 1.8, 4.4], ORANGE, NEON)))
        .with_child(clear(block("FrontGlass", [-18.0, 7.5, 2.6], [48.0, 12.0, 0.4], glass, GLASS), 0.55))
        .with_child(clear(block("RightGlass", [6.6, 7.5, -12.0], [0.4, 12.0, 29.0], glass, GLASS), 0.55))
        .with_child(block("Slab", [-14.0, 14.2, -10.0], [66.0, 1.4, 40.0], WHITE, CONCRETE))
        .with_child(block("Soffit", [-14.0, 13.4, -10.0], [64.0, 0.2, 38.0], wood, PLANKS))
        // Upper floor pushed out over the terrace.
        .with_child(block("UpperBack", [-4.0, 20.6, -25.0], [46.0, 11.4, 1.2], wood, PLANKS))
        .with_child(block("UpperSide", [18.4, 20.6, -11.0], [1.2, 11.4, 29.0], wood, PLANKS))
        .with_child(block("UpperSideL", [-26.4, 20.6, -11.0], [1.2, 11.4, 29.0], WHITE, PLASTER))
        .with_child(clear(block("UpperGlass", [-4.0, 20.6, 1.4], [44.0, 11.4, 0.4], glass, GLASS), 0.5))
        .with_child(block("Roof", [-4.0, 27.0, -9.0], [56.0, 1.4, 42.0], [78, 82, 94], SLATE))
        .with_child(block("RoofLining", [-4.0, 26.2, -9.0], [54.0, 0.2, 40.0], wood, PLANKS))
        .with_child(block("Rail", [-14.0, 16.8, 9.6], [64.0, 0.4, 0.4], INK, METAL))
        .with_child(clear(block("RailGlass", [-14.0, 15.8, 9.6], [64.0, 2.0, 0.2], glass, GLASS), 0.6));
    for x in [-38.0f32, -20.0, -2.0, 16.0] {
        v = v.with_child(block("Column", [x, 7.5, 8.4], [1.4, 12.6, 1.4], WHITE, MARBLE));
    }
    // Slim frames turn the big panes into windows.
    for i in 0..9 {
        v = v.with_child(tiny(block("Frame", [-42.0 + i as f32 * 6.0, 7.5, 2.7], [0.3, 12.0, 0.6], IRON, METAL)));
        if i < 8 {
            v = v.with_child(tiny(block("Frame", [-25.6 + i as f32 * 6.17, 20.6, 1.5], [0.3, 11.4, 0.6], IRON, METAL)));
        }
    }
    for i in 0..13 {
        v = v.with_child(tiny(block("RailPost", [-45.0 + i as f32 * 5.2, 15.8, 9.6], [0.2, 2.2, 0.3], IRON, METAL)));
    }
    // Pool steps and lights under water, a hedge around the terrace.
    v = v.with_child(block("PoolStep", [9.6, 1.55, 20.0], [2.0, 0.55, 8.0], [222, 236, 244], TILES)).with_child(tiny(block("PoolGlow", [22.0, 1.76, 35.2], [24.0, 0.1, 0.4], [170, 240, 255], NEON)));
    for (x, z, w, d) in [(-47.2f32, -4.0f32, 2.6f32, 50.0f32), (47.2, 8.0, 2.6, 74.0), (24.0, -29.0, 46.0, 2.6)] {
        v = v.with_child(block("Hedge", [x, 2.7, z], [w, 3.4, d], GREENS[2], LEAFY));
    }
    for (x, z) in [(-43.0f32, 42.0f32), (-10.0, 42.0), (43.0, 42.6), (-6.0, 11.4)] {
        // Planted pots.
        v = v.with_child(pillar("Pot", [x, 2.1, z], 2.8, 2.4, [196, 116, 86], CLAY)).with_child(bush(&mut r, [x, 3.0, z], 0.95));
    }
    // Furniture and warm light inside.
    v = v
        .with_child(block("Sofa", [-26.0, 2.8, -10.0], [14.0, 2.0, 5.0], [104, 126, 166], FABRIC))
        .with_child(block("SofaBack", [-26.0, 4.4, -12.0], [14.0, 3.4, 1.4], [104, 126, 166], FABRIC))
        .with_child(block("SofaArm", [-33.2, 3.4, -10.4], [1.4, 3.2, 5.4], [92, 112, 150], FABRIC))
        .with_child(block("SofaArm", [-18.8, 3.4, -10.4], [1.4, 3.2, 5.4], [92, 112, 150], FABRIC))
        .with_child(solid("Cushion", BLOCK, Vec3::new(-30.4, 4.6, -10.8), Vec3::new(2.6, 2.2, 0.8), rot(0.0, -14.0, 6.0), SUN, FABRIC))
        .with_child(solid("Cushion", BLOCK, Vec3::new(-21.8, 4.6, -10.8), Vec3::new(2.6, 2.2, 0.8), rot(0.0, -14.0, -6.0), CORAL, FABRIC))
        .with_child(block("Table", [-26.0, 2.9, -4.0], [8.0, 0.4, 3.6], DARK_TIMBER, WOOD))
        .with_child(block("TableLeg", [-29.2, 2.2, -4.0], [0.5, 1.4, 3.0], IRON, METAL))
        .with_child(block("TableLeg", [-22.8, 2.2, -4.0], [0.5, 1.4, 3.0], IRON, METAL))
        .with_child(block("Rug", [-24.0, 1.55, -4.0], [18.0, 0.1, 10.0], [230, 214, 190], FABRIC))
        .with_child(block("Counter", [-2.0, 3.2, -20.0], [12.0, 3.4, 4.0], [120, 92, 70], PLANKS))
        .with_child(block("CounterTop", [-2.0, 5.1, -20.0], [12.8, 0.5, 4.8], WHITE, MARBLE))
        .with_child(block("Cabinets", [-2.0, 9.4, -25.2], [12.0, 3.4, 1.8], [120, 92, 70], PLANKS))
        .with_child(block("Picture", [-26.0, 9.0, -25.9], [10.0, 5.6, 0.3], DARK_TIMBER, WOOD))
        .with_child(block("Canvas", [-26.0, 9.0, -25.7], [9.0, 4.6, 0.2], SKY, FABRIC))
        .with_child(block("Sunrise", [-26.0, 7.8, -25.55], [9.0, 2.0, 0.1], ORANGE, FABRIC))
        .with_child(block("Bed", [-4.0, 16.4, -16.0], [12.0, 2.6, 14.0], WHITE, FABRIC))
        .with_child(block("Blanket", [-4.0, 17.8, -13.0], [12.4, 0.4, 8.4], [104, 126, 166], FABRIC))
        .with_child(block("Headboard", [-4.0, 18.0, -23.0], [14.0, 5.0, 1.0], [150, 104, 72], PLANKS));
    let glow = |b: InstanceBuilder, range: f32| ghost(b).with_child(attrs(lamp([255, 206, 140], range, 2.0), &[("Lamp", Variant::Bool(true))]));
    for (x, y, z, rg) in [(-26.0f32, 11.6f32, -8.0f32, 34.0f32), (-6.0, 11.6, -12.0, 30.0), (-4.0, 24.4, -10.0, 36.0)] {
        v = v.with_child(glow(ball("Pendant", [x, y, z], 1.8, [255, 226, 176], NEON), rg));
    }
    for x in [2.0f32, 42.0] {
        for z in [6.0f32, 20.0, 34.0] {
            v = v
                .with_child(block("LampPost", [x, 2.6, z], [0.5, 3.0, 0.5], INK, METAL))
                .with_child(glow(block("LampHead", [x, 4.4, z], [1.0, 0.8, 1.0], [255, 226, 176], NEON), 16.0));
        }
    }
    for i in 0..3 {
        let z = 10.0 + i as f32 * 9.0;
        v = v
            .with_child(block("Lounger", [41.0, 2.4, z + 2.0], [7.0, 0.7, 3.2], WHITE, FABRIC).with_property("CanCollide", false))
            .with_child(block("LoungerBase", [42.0, 1.7, z + 2.0], [8.0, 0.8, 2.6], wood, PLANKS))
            .with_child(solid("LoungerBack", BLOCK, Vec3::new(44.6, 3.6, z + 2.0), Vec3::new(3.6, 0.7, 3.2), rot(0.0, 0.0, 42.0), WHITE, FABRIC));
        if i != 1 {
            // A parasol of eight panels.
            v = v.with_child(pillar("Pole", [38.6, 6.0, z + 5.4], 0.4, 10.0, [236, 230, 218], WOOD));
            for (k, b) in pyramid("Parasol", Vec3::new(38.6, 10.0, z + 5.4), 10.0, 2.4, rot(0.0, 0.0, 0.0), WHITE, FABRIC).into_iter().chain(pyramid("Parasol", Vec3::new(38.6, 9.98, z + 5.4), 9.6, 2.35, rot(45.0, 0.0, 0.0), CORAL, FABRIC)).enumerate() {
                let _ = k;
                v = v.with_child(b);
            }
        }
    }
    let mut garden = folder("Garden");
    for (x, z, h) in [(-54.0f32, 30.0f32, 1.0f32), (-50.0, 8.0, 1.15), (52.0, 40.0, 1.1), (56.0, 2.0, 1.25), (30.0, -34.0, 1.3), (-58.0, -26.0, 1.2), (12.0, 52.0, 0.9)] {
        garden = garden.with_child(palm(&mut r, [x, hill(x, z) - 0.4, z], h)).with_child(bush(&mut r, [x + 2.0, hill(x, z), z + 1.6], 1.2));
    }
    for i in 0..30 {
        let (x, z) = (r.range(-190.0, 190.0), r.range(-190.0, -52.0));
        let k = r.range(1.4, 2.6);
        garden = garden.with_child(tree(&mut r, [x, hill(x, z) - 0.6, z], k, i % 2 == 0));
    }
    for i in 0..7 {
        garden = garden.with_child(flowers(&mut r, [-34.0 + (i % 2) as f32 * 14.0, hill(-30.0, 50.0 + i as f32 * 4.0), 50.0 + i as f32 * 4.0], &[CORAL, SUN, WHITE]));
    }
    for i in 0..9 {
        garden = garden.with_child(turned("Stepping", [-26.0 + (i as f32 * 0.7).sin() * 2.0, hill(-26.0, 50.0 + i as f32 * 5.0) + 0.1, 50.0 + i as f32 * 5.0], [6.0, 0.6, 3.4], (i * 13) as f32, stone, SLATE));
    }
    let dial = pillar("Sundial", [-34.0, 2.6, 34.0], 5.0, 3.2, [236, 196, 110], MARBLE).with_child(code("Script", "TimeOfDay", include_str!("luau/showcase_lights.luau"), &[]));
    let mut tour = InstanceBuilder::new("Folder").with_name("Tour");
    for (i, (eye, at, secs)) in [
        ([-70.0, 26.0, 84.0], [0.0, 8.0, 0.0], 0.0_f64),
        ([50.0, 10.0, 66.0], [10.0, 6.0, 4.0], 6.0),
        ([34.0, 5.0, 30.0], [-20.0, 8.0, -8.0], 5.0),
        ([-6.0, 7.0, 16.0], [-26.0, 5.0, -14.0], 5.0),
        ([-4.0, 22.0, 24.0], [-4.0, 20.0, -14.0], 5.0),
        ([64.0, 44.0, 62.0], [0.0, 8.0, 0.0], 7.0),
    ]
    .into_iter()
    .enumerate()
    {
        let (e, a): (Vec3, Vec3) = (Vec3::from(eye), Vec3::from(at));
        tour = tour.with_child(attrs(hidden(solid(&format!("Camera{}", i + 1), BLOCK, e, Vec3::ONE, look_at(e, a), WHITE, SMOOTH)), &[("Seconds", n(secs.max(1.0)))]));
    }
    for b in [v, garden, dial, tour] {
        put(dom, b);
    }
    screen(
        dom,
        gui("TourGui")
            .with_child(text("TextButton", "TourButton", "Tour", [0.5, 1.0], ud(0.5, 0, 1.0, -28), ud(0.0, 150, 0.0, 50), 19.0, Some(COBALT)))
            .with_child(code("LocalScript", "TourScript", include_str!("luau/showcase_tour.luau"), &[])),
    );
    mood(dom, Mood { time: "17:24:00", latitude: 16.0, ambient: [126, 118, 140], sun: 2.8, haze: [226, 210, 206], density: 0.28 });
    camera(dom, [52.0, 15.0, 66.0], [-4.0, 9.0, -4.0]);
}

fn palm(r: &mut Dice, at: [f32; 3], k: f32) -> InstanceBuilder {
    let lean = r.range(-5.0, 5.0);
    let mut m = model("Palm");
    let mut p = Vec3::from(at);
    for i in 0..6 {
        let q = p + Vec3::new(lean * 0.11 * i as f32, 3.9 * k, 0.0);
        let tilt = -(lean * 0.11 * i as f32 / (3.9 * k)).atan();
        m = m.with_child(solid("Trunk", CYL, (p + q) * 0.5, Vec3::new(4.3 * k, (2.0 - i as f32 * 0.17) * k, (2.0 - i as f32 * 0.17) * k), Mat3::from_rotation_z(tilt) * rot(0.0, 0.0, 90.0), if i % 2 == 0 { [176, 138, 100] } else { [158, 122, 88] }, WOOD));
        p = q;
    }
    for i in 0..9 {
        // Each frond bends in three pieces, thinner towards the tip.
        let a = i as f32 * 40.0 + r.range(-8.0, 8.0);
        let shade = r.pick(&[[96, 158, 66], [116, 174, 72], [84, 142, 62]]);
        let droop = r.range(-4.0, 8.0);
        let m3 = rot(a, 0.0, 0.0);
        let mut tip = p + Vec3::Y * 0.5 * k;
        for (len, w, down) in [(4.0f32, 1.9f32, -16.0f32), (3.8, 2.3, 14.0), (3.6, 1.4, 42.0)] {
            let t = m3 * rot(0.0, down + droop, 0.0);
            let next = tip + t * Vec3::new(0.0, 0.0, len * k);
            m = m.with_child(ghost(solid("Frond", BLOCK, (tip + next) * 0.5, Vec3::new(w * k, 0.24, (len + 0.5) * k), t, shade, LEAFY)));
            tip = next;
        }
    }
    for a in [0.4f32, 2.4, 4.6] {
        m = m.with_child(tiny(ball("Coconut", [p.x + a.cos() * 1.1 * k, p.y - 0.4 * k, p.z + a.sin() * 1.1 * k], 1.3 * k, [112, 78, 52], WOOD)));
    }
    m
}

// ── Open World ───────────────────────────────────────────────────────────────

/// Island height in studs at (x, z); below 0 is sea bed.
fn island(x: f32, z: f32) -> f32 {
    let d = (x * x + z * z).sqrt();
    let coast = 1.0 - (d / (218.0 + 24.0 * (z / 61.0).sin() + 20.0 * (x / 47.0).cos())).powi(4);
    let roll = 5.0 * (x / 39.0).sin() * (z / 47.0).cos() + 3.0 * ((x + z) / 23.0).sin();
    let peak = |px: f32, pz: f32, h: f32, w: f32| h * (-((x - px).powi(2) + (z - pz).powi(2)) / (w * w)).exp();
    let hills = peak(-78.0, -92.0, 92.0, 52.0) + peak(-122.0, -40.0, 46.0, 40.0) + peak(-30.0, -132.0, 40.0, 36.0) + peak(116.0, -84.0, 34.0, 44.0);
    let lake = peak(52.0, 6.0, 26.0, 34.0);
    (10.0 + roll + hills - lake) * coast.clamp(-1.5, 1.0) - if coast < 0.0 { 8.0 } else { 0.0 }
}

pub fn open_world(dom: &mut WeakDom) {
    use rustudio_core::terrain::{material_index, Voxels, WATER};
    let mut r = Dice(1234);
    no_floor(dom);
    let mat = |n: &str, d: u8| material_index(n).unwrap_or(d);
    let (grass, sand, rock_m, snow, ground) = (mat("Grass", 2), mat("Sand", 6), mat("Rock", 8), mat("Snow", 10), mat("Ground", 11));
    let mut v = Voxels::empty();
    let mut cells = Vec::new();
    const E: i32 = 68;
    for cx in -E..E {
        for cz in -E..E {
            let (x, z) = (cx as f32 * 4.0 + 2.0, cz as f32 * 4.0 + 2.0);
            let h = island(x, z);
            let slope = (island(x + 4.0, z) - h).abs().max((island(x, z + 4.0) - h).abs());
            let top = if h < 2.6 {
                sand
            } else if h > 74.0 {
                snow
            } else if slope > 4.2 || h > 56.0 {
                rock_m
            } else if slope > 2.9 {
                ground
            } else {
                grass
            };
            // (the ground reaches up from the middle of its topmost cell)
            let h = h - 2.0;
            for cy in -5..=((h.max(0.0) / 4.0) as i32 + 1) {
                let base = cy as f32 * 4.0;
                let fill = ((h - base) / 4.0).clamp(0.0, 1.0);
                if fill > 0.02 {
                    cells.push(([cx, cy, cz], if h - base > 8.0 { rock_m } else { top }, fill));
                } else if base < 0.0 {
                    cells.push(([cx, cy, cz], WATER, 1.0));
                }
            }
        }
    }
    v.set_many(cells);
    let terrain = find(dom, "Terrain");
    set(
        dom,
        terrain,
        &[("Decoration", true.into()), ("SmoothGrid", Variant::BinaryString(BinaryString::from(v.encode()))), ("WaterColor", rgb([24, 118, 168]).into()), ("WaterTransparency", 0.35f32.into()), ("WaterWaveSize", 0.12f32.into())],
    );
    // A brighter island than Studio's default palette.
    let mut palette = rbx_dom_weak::types::MaterialColors::new();
    use rbx_dom_weak::types::TerrainMaterials as T;
    for (m, c) in [(T::Grass, [122, 176, 78]), (T::Sand, [236, 212, 158]), (T::Rock, [176, 172, 176]), (T::Ground, [172, 144, 104]), (T::Snow, [238, 244, 252])] {
        palette.set_color(m, rbx_dom_weak::types::Color3uint8::new(c[0], c[1], c[2]));
    }
    set(dom, terrain, &[("MaterialColors", Variant::MaterialColors(palette))]);
    let g = |x: f32, z: f32| island(x, z).max(0.0);
    spawn(dom, [14.0, g(14.0, 118.0) + 0.6, 118.0], 0.0, 8.0, None);
    music(dom, "Adventure");

    // Village by the lake.
    let mut village = folder("Lake Village");
    for (x, z, yaw, c) in [(6.0f32, 40.0f32, 70.0f32, [232, 214, 188]), (22.0, 66.0, 20.0, [216, 226, 236]), (62.0, 62.0, -24.0, [236, 206, 180]), (92.0, 44.0, -70.0, [222, 228, 214])] {
        village = village.with_child(cottage([x, g(x, z) - 0.6, z], yaw, c, [206, 112, 84]));
    }
    village = village
        .with_child(solid("Pier", BLOCK, Vec3::new(44.0, 2.2, 33.0), Vec3::new(5.0, 0.6, 26.0), rot(-10.0, 0.0, 0.0), [160, 118, 80], PLANKS));
    for i in 0..4 {
        for k in [-2.6f32, 2.6] {
            let p = Vec3::new(44.0, 0.6, 33.0) + rot(-10.0, 0.0, 0.0) * Vec3::new(k, 0.0, -11.0 + i as f32 * 7.4);
            village = village.with_child(pillar("PierPost", [p.x, p.y, p.z], 0.9, 6.4, DARK_TIMBER, WOOD));
        }
    }
    // A rowing boat: keel, two sides that lean out, bow, bench and oars.
    let bm = rot(34.0, 0.0, 0.0);
    let bp = |v: [f32; 3]| Vec3::new(38.0, 1.0, 14.0) + bm * Vec3::from(v);
    village = village
        .with_child(solid("Boat", BLOCK, bp([0.0, 0.0, 0.0]), Vec3::new(3.2, 0.5, 9.0), bm, TIMBER, PLANKS))
        .with_child(solid("BoatSide", BLOCK, bp([-1.9, 0.8, 0.0]), Vec3::new(0.35, 1.9, 9.4), bm * rot(0.0, 0.0, 18.0), CORAL, PLANKS))
        .with_child(solid("BoatSide", BLOCK, bp([1.9, 0.8, 0.0]), Vec3::new(0.35, 1.9, 9.4), bm * rot(0.0, 0.0, -18.0), CORAL, PLANKS))
        .with_child(solid("Stern", BLOCK, bp([0.0, 0.8, 4.6]), Vec3::new(4.0, 1.9, 0.35), bm, CORAL, PLANKS))
        .with_child(solid("Bow", WEDGE, bp([0.0, 0.6, -5.8]), Vec3::new(3.6, 1.6, 3.0), bm, CORAL, PLANKS))
        .with_child(solid("Thwart", BLOCK, bp([0.0, 0.9, 1.0]), Vec3::new(3.8, 0.3, 1.2), bm, TIMBER, WOOD))
        .with_child(tiny(solid("Oar", BLOCK, bp([-3.4, 1.6, 0.6]), Vec3::new(6.4, 0.25, 0.25), bm * rot(0.0, 0.0, 16.0), TIMBER, WOOD)))
        .with_child(tiny(solid("Oar", BLOCK, bp([3.4, 1.6, 0.6]), Vec3::new(6.4, 0.25, 0.25), bm * rot(0.0, 0.0, -16.0), TIMBER, WOOD)));
    for (x, z) in [(30.0f32, 52.0f32), (46.0, 60.0), (74.0, 52.0), (14.0, 54.0)] {
        village = village.with_child(street_lamp([x, g(x, z) - 0.2, z], 9.0, None));
    }
    for (x, z) in [(36.0f32, 58.0f32), (56.0, 50.0), (80.0, 58.0)] {
        village = village.with_child(flowers(&mut r, [x, g(x, z), z], &[CORAL, SUN, WHITE, PLUM])).with_child(bush(&mut r, [x + 5.0, g(x + 5.0, z), z + 2.0], 1.3));
    }
    village = village.with_child(barrel([12.0, g(12.0, 50.0), 50.0], 2.6)).with_child(crate_box([15.4, g(15.4, 51.0), 51.0], 3.0, 24.0)).with_child(bench([40.0, g(40.0, 50.0), 50.0], 10.0));
    // Watchtower, stone circle, lighthouse.
    let (tx, tz) = (116.0f32, -84.0f32);
    let ty = g(tx, tz);
    let mut marks = folder("Landmarks")
        .with_child(block("TowerFoot", [tx, ty + 1.0, tz], [15.0, 6.0, 15.0], [150, 150, 160], COBBLE))
        .with_child(block("TowerBase", [tx, ty + 11.0, tz], [12.0, 26.0, 12.0], [190, 188, 192], COBBLE))
        .with_child(block("TowerTop", [tx, ty + 25.0, tz], [16.0, 3.0, 16.0], [140, 138, 146], COBBLE))
        .with_child(block("TowerDoor", [tx, ty + 6.6, tz + 6.1], [4.0, 7.0, 0.5], [122, 78, 54], PLANKS))
        .with_child(ghost(ball("TowerFire", [tx, ty + 29.0, tz], 4.0, ORANGE, NEON)).with_child(lamp(ORANGE, 44.0, 2.4)).with_child(embers(SUN, 6.0)));
    for k in 0..8 {
        let a = (k as f32 * 45.0).to_radians();
        let (x, z) = (-104.0 + a.cos() * 15.0, 74.0 + a.sin() * 15.0);
        marks = marks.with_child(solid("Stone", BLOCK, Vec3::new(x, g(x, z) + 5.0, z), Vec3::new(4.0, 12.0 + (k % 3) as f32 * 2.0, 2.6), Mat3::from_rotation_y(-a) * rot(0.0, 0.0, (k as f32 - 3.0) * 1.8), [150, 154, 164], ROCK));
        marks = marks.with_child(tiny(solid("Rune", BLOCK, Vec3::new(x, g(x, z) + 6.4, z) - Mat3::from_rotation_y(-a) * Vec3::Z * 1.4, Vec3::new(0.5, 3.0, 0.3), Mat3::from_rotation_y(-a), [120, 240, 255], NEON)));
    }
    for (dx, dz) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0), (0.0, -1.0), (0.0, 1.0), (1.0, 0.0), (-1.0, 0.0)] {
        marks = marks.with_child(block("Merlon", [tx + dx * 6.9, ty + 27.8, tz + dz * 6.9], [2.6, 2.8, 2.6], [140, 138, 146], COBBLE));
    }
    let (lx, lz) = (148.0f32, 106.0f32);
    let ly = g(lx, lz);
    marks = marks
        .with_child(pillar("LightFoot", [lx, ly + 1.0, lz], 15.0, 5.0, STONE, COBBLE))
        .with_child(pillar("LightA", [lx, ly + 9.0, lz], 11.0, 20.0, WHITE, PLASTER))
        .with_child(pillar("LightBand", [lx, ly + 11.0, lz], 11.2, 5.0, CORAL, PLASTER))
        .with_child(pillar("LightB", [lx, ly + 23.0, lz], 9.4, 8.0, CORAL, PLASTER))
        .with_child(pillar("LightC", [lx, ly + 31.0, lz], 8.2, 8.0, WHITE, PLASTER))
        .with_child(pillar("Gallery", [lx, ly + 34.8, lz], 11.0, 0.7, IRON, TREAD))
        .with_child(pillar("GalleryRail", [lx, ly + 36.8, lz], 10.8, 0.3, IRON, METAL))
        .with_child(ghost(pillar("LightGlow", [lx, ly + 37.0, lz], 6.4, 4.0, SUN, NEON)).with_child(lamp(SUN, 60.0, 2.0)))
        .with_child(pillar("LightRoof", [lx, ly + 40.0, lz], 8.6, 2.0, INK, SMOOTH));

    let mut woods = folder("Woods");
    let mut placed = 0;
    for _ in 0..900 {
        if placed >= 120 {
            break;
        }
        let (x, z) = (r.range(-205.0, 205.0), r.range(-205.0, 205.0));
        let h = island(x, z);
        let steep = (island(x + 4.0, z) - h).abs().max((island(x, z + 4.0) - h).abs());
        let clear_spot = [(6.0, 40.0), (22.0, 66.0), (62.0, 62.0), (92.0, 44.0), (116.0, -84.0), (-104.0, 74.0), (148.0, 106.0), (14.0, 118.0)].iter().all(|&(a, b): &(f32, f32)| (x - a).hypot(z - b) > 21.0);
        // Leave the view from the spawn beach open.
        let view = x > -12.0 && x < 64.0 && z > 76.0;
        if h < 5.0 || h > 52.0 || steep > 2.6 || !clear_spot || view || (x > 20.0 && x < 96.0 && z > 70.0) {
            continue;
        }
        placed += 1;
        let k = r.range(1.2, 2.2);
        woods = woods.with_child(tree(&mut r, [x, h - 0.8, z], k, h > 16.0 || x < -40.0));
    }
    let mut places = InstanceBuilder::new("Folder").with_name("Places");
    let mut relics = InstanceBuilder::new("Folder").with_name("Relics");
    for (name, x, z, rad, dx, dz) in [
        ("Lake Village", 44.0f32, 54.0f32, 44.0, 2.0f32, 4.0f32),
        ("Old Watchtower", 116.0, -84.0, 34.0, 13.0, 0.0),
        ("Stone Circle", -104.0, 74.0, 28.0, 0.0, 0.0),
        ("Lighthouse Point", 148.0, 106.0, 32.0, -12.0, 0.0),
        ("Snow Peak", -78.0, -92.0, 40.0, 0.0, 0.0),
    ] {
        places = places.with_child(attrs(hidden(block(name, [x, g(x, z) + 6.0, z], [2.0, 2.0, 2.0], WHITE, SMOOTH)), &[("Radius", n(rad))]));
        let (px, pz) = (x + dx, z + dz);
        relics = relics.with_child(
            solid(&format!("Relic of {name}"), BLOCK, Vec3::new(px, g(px, pz) + 5.0, pz), Vec3::new(2.4, 2.4, 2.4), rot(0.0, 45.0, 35.0), [120, 240, 255], NEON)
                .with_property("CanCollide", false)
                .with_child(lamp(SKY, 22.0, 2.0)),
        );
    }
    let pollen = drift([0.0, 14.0, 20.0], [180.0, 18.0, 180.0], [255, 244, 200], 9.0);
    for b in [village, marks, woods, places, relics, pollen] {
        put(dom, b);
    }
    server(dom, code("Script", "OpenWorld", include_str!("luau/open_world.luau"), &[("HoursPerSecond", n(0.03))]));
    notice_gui(dom);
    mood(dom, Mood { time: "15:40:00", latitude: 30.0, ambient: [128, 138, 160], sun: 3.0, haze: [188, 214, 240], density: 0.3 });
    camera(dom, [66.0, 44.0, 146.0], [-14.0, 24.0, -20.0]);
}

fn house(at: [f32; 3], yaw: f32, c: Rgb) -> InstanceBuilder {
    cottage(at, yaw, c, [206, 112, 84])
}

// ── Clicker ──────────────────────────────────────────────────────────────────

fn shard(name: &str, at: Vec3, d: f32, h: f32, tilt: Mat3, c: Rgb) -> Vec<InstanceBuilder> {
    // Two boxes turned 45 degrees read as an eight-sided gem.
    (0..2).map(|k| ghost(clear(solid(name, BLOCK, at, Vec3::new(d, h, d), tilt * rot(k as f32 * 45.0, 0.0, 0.0), c, GLASS), 0.1))).collect()
}

pub fn clicker(dom: &mut WeakDom) {
    let mut r = Dice(8);
    // A crater in dark rock: a level floor, then walls that climb out of it.
    let hill = |x: f32, z: f32| {
        let d = x.hypot(z) + 6.0 * bumps(x, z, 18.0, 51);
        let gap = ease(-20.0, 6.0, z) * ease(46.0, 24.0, x.abs());
        let wall = ease(56.0, 82.0, d) * (30.0 + 20.0 * bumps(x, z, 30.0, 52) + 9.0 * bumps(x, z, 11.0, 53));
        (wall * (1.0 - 0.8 * gap)).max(0.0) + ease(24.0, 50.0, d) * 1.2 * bumps(x, z, 8.0, 54)
    };
    let paint = |x: f32, z: f32, _: f32, slope: f32| {
        if slope > 3.4 {
            "Basalt"
        } else if bumps(x, z, 13.0, 55) > 0.3 {
            "Slate"
        } else {
            "Rock"
        }
    };
    let dusk: [(rbx_dom_weak::types::TerrainMaterials, Rgb); 3] = {
        use rbx_dom_weak::types::TerrainMaterials as T;
        [(T::Basalt, [74, 70, 112]), (T::Slate, [82, 78, 126]), (T::Rock, [92, 88, 138])]
    };
    Land { half: [34, 34], middle: [0, 0], height: &hill, paint: &paint, sea: None, colors: &dusk, blades: false }.lay(dom);
    spawn(dom, [0.0, 1.6, 34.0], 0.0, 8.0, None);
    music(dom, "Happy");
    let mut cave = folder("Cavern")
        .with_child(pillar("Dais", [0.0, 0.6, 0.0], 62.0, 1.2, [92, 88, 140], PAVING))
        .with_child(pillar("DaisStep", [0.0, 1.8, 0.0], 40.0, 1.2, [112, 106, 166], MARBLE))
        .with_child(pillar("Ring", [0.0, 2.45, 0.0], 32.0, 0.2, [110, 220, 255], NEON))
        .with_child(pillar("RingIn", [0.0, 2.5, 0.0], 29.4, 0.2, [112, 106, 166], MARBLE))
        .with_child(pillar("Seat", [0.0, 3.4, 0.0], 13.0, 2.0, [74, 70, 112], BASALT))
        .with_child(pillar("Halo", [0.0, 4.5, 0.0], 14.6, 0.5, SUN, NEON));
    // The crystal players tap: one solid part, with a bright heart.
    let crystal = clear(solid("Crystal", BLOCK, Vec3::new(0.0, 14.0, 0.0), Vec3::new(9.0, 9.0, 9.0), rot(0.0, 35.26, 45.0), [96, 200, 255], GLASS), 0.12).with_child(lamp([110, 210, 255], 56.0, 3.0));
    cave = cave
        .with_child(ghost(ball("Heart", [0.0, 14.0, 0.0], 5.4, [190, 240, 255], NEON)).with_child(glints([190, 240, 255], 8.0, 2.6)))
        .with_child(ghost(clear(solid("Facet", BLOCK, Vec3::new(0.0, 14.0, 0.0), Vec3::new(8.6, 8.6, 8.6), rot(45.0, 35.26, 45.0), [150, 120, 255], GLASS), 0.35)));
    let hues: [Rgb; 4] = [[96, 200, 255], [168, 120, 255], [96, 236, 200], [255, 130, 200]];
    for i in 0..16 {
        let a = i as f32 / 16.0 * std::f32::consts::TAU + 0.2;
        if a.sin() > 0.75 {
            continue;
        }
        let d = r.range(38.0, 50.0);
        let c = hues[i % 4];
        let base = Vec3::new(a.cos() * d, 0.0, a.sin() * d);
        let out = Mat3::from_rotation_y(-a);
        for k in 0..3 {
            let h = r.range(9.0, 24.0) * if k == 0 { 1.0 } else { 0.55 };
            let w = r.range(2.6, 4.4) * if k == 0 { 1.0 } else { 0.7 };
            let tilt = out * rot(0.0, r.range(-16.0, 16.0) * k as f32, -10.0 - k as f32 * 14.0);
            let at = base + out * Vec3::new(0.0, 0.0, (k as f32 - 1.0) * 5.0) + tilt * Vec3::new(0.0, h * 0.4, 0.0);
            for b in shard("Shard", at, w, h, tilt, c) {
                cave = cave.with_child(b);
            }
        }
        if i % 2 == 0 {
            cave = cave.with_child(ghost(ball("Glow", (base + Vec3::Y * 2.0).into(), 1.4, c, NEON)).with_child(lamp(c, 28.0, 2.4)));
        }
    }
    // Standing stones with glowing marks around the dais.
    for i in 0..8 {
        let a = (i as f32 * 45.0 + 22.5).to_radians();
        let m = Mat3::from_rotation_y(a);
        let q = Vec3::new(a.sin() * 27.0, 0.0, a.cos() * 27.0);
        cave = cave
            .with_child(solid("Pillar", BLOCK, q + Vec3::Y * 4.4, Vec3::new(3.0, 6.6, 2.6), m * rot(0.0, 0.0, if i % 2 == 0 { 3.0 } else { -2.0 }), [112, 106, 166], BASALT))
            .with_child(solid("PillarFoot", BLOCK, q + Vec3::Y * 1.5, Vec3::new(4.2, 1.2, 3.8), m, [92, 88, 140], SLATE))
            .with_child(tiny(solid("Mark", BLOCK, q + Vec3::Y * 4.8 - m * Vec3::Z * 1.36, Vec3::new(0.5, 2.8, 0.2), m, hues[i % 4], NEON)))
            .with_child(tiny(solid("Mark", BLOCK, q + Vec3::Y * 6.9 - m * Vec3::Z * 1.36, Vec3::new(0.7, 0.7, 0.2), m * rot(0.0, 0.0, 45.0), hues[i % 4], NEON)))
            .with_child(tiny(solid("Mark", BLOCK, q + Vec3::Y * 2.8 - m * Vec3::Z * 1.36, Vec3::new(0.7, 0.7, 0.2), m * rot(0.0, 0.0, 45.0), hues[i % 4], NEON)));
    }
    // A miner's corner: rails, a cart full of gems, props and lanterns.
    for i in 0..12 {
        let z = 30.0 + i as f32 * 2.6;
        cave = cave.with_child(turned("Sleeper", [-22.0, hill(-22.0, z) + 0.15, z], [6.0, 0.4, 1.0], r.range(-4.0, 4.0), DARK_TIMBER, WOOD));
    }
    for x in [-23.8f32, -20.2] {
        cave = cave.with_child(block("RailTrack", [x, 0.75, 44.5], [0.35, 0.45, 32.0], [170, 172, 186], METAL));
    }
    cave = cave
        .with_child(block("Cart", [-22.0, 2.9, 40.0], [4.8, 3.0, 6.4], [120, 96, 84], RUST))
        .with_child(block("CartRim", [-22.0, 4.5, 40.0], [5.4, 0.5, 7.0], IRON, METAL));
    for (dx, dz) in [(-1.9f32, -2.0f32), (1.9, -2.0), (-1.9, 2.0), (1.9, 2.0)] {
        cave = cave.with_child(solid("CartWheel", CYL, Vec3::new(-22.0 + dx, 1.3, 40.0 + dz), Vec3::new(0.4, 1.5, 1.5), Mat3::IDENTITY, IRON, METAL));
    }
    for (i, (dx, dz)) in [(-1.2f32, -1.6f32), (0.9, -0.6), (-0.7, 1.0), (1.2, 1.9), (0.1, 0.2)].into_iter().enumerate() {
        cave = cave.with_child(tiny(solid("CartGem", BLOCK, Vec3::new(-22.0 + dx, 4.9, 40.0 + dz), Vec3::splat(1.7), rot(i as f32 * 30.0, 35.0, 45.0), hues[i % 4], NEON)));
    }
    for (x, z) in [(-28.0f32, 34.0f32), (28.0, 34.0)] {
        let y = hill(x, z);
        cave = cave
            .with_child(block("Prop", [x, y + 4.0, z], [0.9, 8.4, 0.9], TIMBER, WOOD))
            .with_child(block("Arm", [x - x.signum() * 1.4, y + 7.4, z], [3.4, 0.6, 0.6], TIMBER, WOOD))
            .with_child(tiny(block("Lantern", [x - x.signum() * 2.6, y + 5.9, z], [1.1, 1.5, 1.1], WARM, NEON)).with_child(lamp([255, 190, 110], 26.0, 2.0)))
            .with_child(crate_box([x + x.signum() * 1.0, y, z - 5.0], 3.0, 20.0));
    }
    let repl = service(dom, "ReplicatedStorage");
    let mut remotes = InstanceBuilder::new("Folder").with_name("ClickerRemotes");
    for name in ["Click", "Buy", "Update", "Ready"] {
        remotes = remotes.with_child(InstanceBuilder::new("RemoteEvent").with_name(name));
    }
    dom.insert(repl, remotes);
    put(dom, cave);
    put(dom, crystal);
    server(
        dom,
        code("Script", "Clicker", include_str!("luau/clicker.luau"), &[("PowerPrice", n(25.0)), ("AutoPrice", n(100.0)), ("Growth", n(1.35)), ("RebirthPrice", n(5000.0))]),
    );
    let shop_button = |name: &str, i: i32, c: Rgb| {
        text("TextButton", name, name, [0.0, 0.0], ud(0.0, 0, 0.0, i * 62), ud(1.0, 0, 0.0, 54), 14.0, Some(c)).with_property("TextWrapped", true)
    };
    let shop = InstanceBuilder::new("Frame")
        .with_name("Shop")
        .with_property("AnchorPoint", rbx_dom_weak::types::Vector2::new(1.0, 0.5))
        .with_property("Position", ud(1.0, -16, 0.5, 0))
        .with_property("Size", ud(0.0, 136, 0.0, 180))
        .with_property("BackgroundTransparency", 1.0f32)
        .with_child(shop_button("Power", 0, COBALT))
        .with_child(shop_button("Auto", 1, [28, 150, 110]))
        .with_child(shop_button("Rebirth", 2, [128, 78, 214]));
    let tap = text("TextButton", "Tap", "TAP", [0.5, 1.0], ud(0.5, 0, 1.0, -30), ud(0.0, 118, 0.0, 118), 28.0, None)
        .with_property("BackgroundTransparency", 0.0f32)
        .with_property("BackgroundColor3", rgb(COBALT))
        .with_child(InstanceBuilder::new("UICorner").with_property("CornerRadius", UDim::new(1.0, 0)))
        .with_child(
            InstanceBuilder::new("UIGradient")
                .with_property("Rotation", 90.0f32)
                .with_property(
                    "Color",
                    ColorSequence {
                        keypoints: vec![rbx_dom_weak::types::ColorSequenceKeypoint::new(0.0, rgb([255, 255, 255])), rbx_dom_weak::types::ColorSequenceKeypoint::new(1.0, rgb([190, 200, 255]))],
                    },
                ),
        );
    screen(
        dom,
        gui("ClickerGui")
            .with_child(text("TextLabel", "Gems", "0 gems", [0.5, 0.0], ud(0.5, 0, 0.09, 0), ud(0.8, 0, 0.0, 48), 40.0, None))
            .with_child(text("TextLabel", "Rate", "", [0.5, 0.0], ud(0.5, 0, 0.09, 46), ud(0.9, 0, 0.0, 24), 16.0, None))
            .with_child(tap)
            .with_child(shop)
            .with_child(code("LocalScript", "ClickerHud", include_str!("luau/clicker_hud.luau"), &[])),
    );
    mood(dom, Mood { time: "20:30:00", latitude: 20.0, ambient: [96, 88, 150], sun: 1.2, haze: [90, 80, 150], density: 0.3 });
    camera(dom, [18.0, 15.0, 44.0], [0.0, 10.0, 0.0]);
}

// ── Collect & Upgrade ────────────────────────────────────────────────────────

pub fn collect(dom: &mut WeakDom) {
    let mut r = Dice(3);
    // Three lands in a row: a meadow, a desert, a glacier, each with its own
    // hills on both sides of a level strip.
    let land_at = |z: f32| if z > -51.0 { 0 } else if z > -133.0 { 1 } else { 2 };
    let hill = |x: f32, z: f32| {
        let o = outside(x, z, [0.0, -52.0], [56.0, 128.0]);
        let n = bumps(x, z, 30.0, 61);
        let rise = match land_at(z) {
            0 => 9.0 + 9.0 * n + 3.0 * bumps(x, z, 11.0, 62),
            1 => 12.0 + 12.0 * n + 5.0 * (x * 0.09 + z * 0.05).sin(),
            _ => 24.0 + 20.0 * n + 9.0 * bumps(x, z, 10.0, 63),
        };
        1.0 + ease(0.0, 46.0, o) * rise.max(0.0)
    };
    let paint = |x: f32, z: f32, h: f32, slope: f32| match land_at(z + 3.0 * bumps(x, z, 9.0, 64)) {
        0 if z > 31.0 && x.abs() < 56.0 => "Ground",
        0 => meadow_paint(x, z, h, slope),
        1 => if slope > 4.6 { "Sandstone" } else { "Sand" },
        _ => if slope > 5.2 { "Rock" } else if slope > 3.4 { "Glacier" } else { "Snow" },
    };
    let mut hues = MEADOW.to_vec();
    hues.push((rbx_dom_weak::types::TerrainMaterials::Glacier, [150, 206, 238]));
    Land { half: [32, 56], middle: [0, -13], height: &hill, paint: &paint, sea: None, colors: &hues, blades: false }.lay(dom);
    spawn(dom, [0.0, 1.2, 52.0], 0.0, 8.0, Some(WHITE));
    music(dom, "Happy");
    let mut zones = InstanceBuilder::new("Folder").with_name("Zones");
    let looks: [(&str, Rgb, u32, Rgb, f64, f64); 3] = [
        ("Meadow", [128, 206, 116], GRASS, [80, 200, 255], 1.0, 0.0),
        ("Desert", [238, 208, 146], SAND, [255, 120, 90], 5.0, 150.0),
        ("Glacier", [216, 236, 250], SMOOTH, [170, 110, 255], 25.0, 1200.0),
    ];
    for (i, (name, ground, mat, gem, value, cost)) in looks.into_iter().enumerate() {
        let cz = -10.0 - i as f32 * 82.0;
        let _ = (ground, mat);
        let mut set = folder("Scenery");
        for k in 0..20 {
            let side = if k % 2 == 0 { -1.0 } else { 1.0 };
            let (px, pz) = (side * r.range(41.0, 66.0), cz + r.range(-34.0, 34.0));
            let p = [px, hill(px, pz) - 0.4, pz];
            let sz = r.range(1.0, 1.6);
            set = match i {
                0 if k % 5 == 4 => set.with_child(boulder(&mut r, p, 5.0 * sz, STONE, ROCK)),
                0 if k % 5 == 3 => set.with_child(bush(&mut r, p, 1.4)).with_child(flowers(&mut r, [p[0] - side * 5.0, p[1], p[2]], &[CORAL, SUN, WHITE])),
                0 => set.with_child(tree(&mut r, p, sz, k % 4 == 0)),
                1 if k % 3 == 0 => set.with_child(boulder(&mut r, p, 7.0 * sz, [214, 158, 108], SANDSTONE)),
                1 => set.with_child(cactus(&mut r, p, sz)),
                _ if k % 3 == 0 => set.with_child(pine_tree(&mut r, p, sz, true)),
                _ => {
                    let h = r.range(7.0, 15.0);
                    let tilt = rot(r.range(0.0, 90.0), 0.0, r.range(-14.0, 14.0));
                    let mut s2 = set;
                    for b in shard("Ice", Vec3::new(p[0], p[1] + h * 0.4, p[2]), 3.6, h, tilt, [176, 226, 255]) {
                        s2 = s2.with_child(b);
                    }
                    s2
                }
            };
        }
        // One thing to remember each land by.
        set = match i {
            0 => {
                let mut m = set.with_child(cottage([-48.0, 0.8, cz + 26.0], 62.0, [240, 226, 204], [196, 98, 76]));
                m = m.with_child(fence([-34.0, 1.0, cz - 34.0], [-34.0, 1.0, cz + 6.0], [240, 236, 228])).with_child(fence([34.0, 1.0, cz - 34.0], [34.0, 1.0, cz + 26.0], [240, 236, 228]));
                m
            }
            1 => {
                // Ruins: broken columns and a half buried arch.
                let mut m = set;
                for (k, (x, z, h)) in [(-40.0f32, 18.0f32, 13.0f32), (-40.0, 4.0, 8.0), (-40.0, -10.0, 15.0), (42.0, 12.0, 6.0), (42.0, -4.0, 12.0)].into_iter().enumerate() {
                    m = m
                        .with_child(pillar("Column", [x, 1.0 + h * 0.5, cz + z], 3.6, h, [226, 186, 136], SANDSTONE))
                        .with_child(block("ColumnFoot", [x, 1.6, cz + z], [5.2, 1.4, 5.2], [206, 164, 116], SANDSTONE));
                    if k % 2 == 0 {
                        m = m.with_child(turned("ColumnTop", [x, 1.6 + h, cz + z], [5.0, 1.2, 5.0], k as f32 * 7.0, [206, 164, 116], SANDSTONE));
                    }
                }
                m.with_child(solid("Lintel", BLOCK, Vec3::new(-40.0, 16.4, cz + 1.0), Vec3::new(4.2, 2.2, 30.0), rot(0.0, -3.0, 0.0), [226, 186, 136], SANDSTONE))
            }
            _ => {
                // An igloo and icicles.
                let (x, z) = (-44.0f32, cz + 16.0);
                let mut m = set.with_child(ball("Igloo", [x, 1.0, z], 20.0, [236, 246, 255], SNOW)).with_child(solid("Porch", CYL, Vec3::new(x + 10.6, 2.6, z), Vec3::new(6.0, 7.6, 7.6), Mat3::IDENTITY, [214, 232, 248], ICE)).with_child(tiny(solid("PorchDark", CYL, Vec3::new(x + 13.0, 2.6, z), Vec3::new(1.4, 5.4, 5.4), Mat3::IDENTITY, [40, 54, 84], SMOOTH)));
                for k in 0..5 {
                    let (px, pz) = (44.0 + (k % 2) as f32 * 5.0, cz - 26.0 + k as f32 * 11.0);
                    for b in pyramid("Spike", Vec3::new(px, 0.6, pz), 5.0, 9.0 + (k * 5 % 7) as f32, rot(k as f32 * 23.0, 0.0, 0.0), [186, 228, 255], ICE) {
                        m = m.with_child(b);
                    }
                }
                m
            }
        };
        let mut gems = InstanceBuilder::new("Folder").with_name("Gems");
        for gx in 0..6 {
            for gz in 0..5 {
                let (x, z) = (-30.0 + gx as f32 * 12.0 + r.range(-2.5, 2.5), cz - 26.0 + gz as f32 * 12.0 + r.range(-2.5, 2.5));
                gems = gems.with_child(solid("Gem", BLOCK, Vec3::new(x, 3.2, z), Vec3::splat(1.9), rot(0.0, 35.26, 45.0), gem, NEON).with_property("CanCollide", false).with_child(glints(gem, 0.9, 1.7)));
            }
        }
        let mut zone = attrs(InstanceBuilder::new("Folder").with_name(name), &[("GemValue", n(value)), ("UnlockCost", n(cost))]).with_child(set).with_child(gems);
        if i > 0 {
            let z = cz + 41.0;
            let (stone, look): (Rgb, u32) = if i == 1 { ([226, 186, 136], SANDSTONE) } else { ([206, 230, 248], ICE) };
            zone = zone
                .with_child(sign(clear(block("Gate", [0.0, 8.0, z], [22.0, 14.0, 1.2], gem, NEON), 0.35), &format!("{name}\n${cost}")))
                .with_child(block("GatePostL", [-13.4, 10.0, z], [5.0, 20.0, 5.0], stone, look))
                .with_child(block("GatePostR", [13.4, 10.0, z], [5.0, 20.0, 5.0], stone, look))
                .with_child(block("GateTop", [0.0, 18.4, z], [31.0, 3.6, 4.0], stone, look))
                .with_child(block("GateBand", [0.0, 16.4, z], [22.0, 0.6, 4.4], gem, NEON));
            for k in [-1.0f32, 1.0] {
                zone = zone
                    .with_child(block("Wall", [k * 40.0, 6.0, z], [48.0, 12.0, 3.0], stone, look))
                    .with_child(block("Coping", [k * 40.0, 12.3, z], [48.6, 1.0, 4.0], stone.map(|v| (v as f32 * 0.8) as u8), look))
                    .with_child(tiny(block("PostGem", [k * 13.4, 21.6, z], [2.0, 2.0, 2.0], gem, NEON)).with_property("CFrame", cframe(Vec3::new(k * 13.4, 22.0, z), rot(0.0, 35.0, 45.0))));
                for t in 0..5 {
                    zone = zone.with_child(block("Merlon", [k * (21.0 + t as f32 * 9.6), 14.0, z], [4.6, 2.6, 3.0], stone, look));
                }
            }
        }
        zones = zones.with_child(zone);
    }
    let mut shop = InstanceBuilder::new("Folder").with_name("Shop").with_child(block("Plaza", [0.0, 0.55, 54.0], [84.0, 1.0, 42.0], [216, 208, 200], COBBLE));
    for (name, x, c, words) in [("Sell", 0.0f32, SUN, "SELL"), ("Backpack", -26.0, COBALT, "Backpack +10\n$25"), ("Gloves", 26.0, [44, 200, 128], "Better gloves\n$60")] {
        let z = 38.0;
        shop = shop.with_child(pillar(name, [x, 1.2, z], 11.0, 0.4, c, NEON).with_child(label(words, 6.0)));
        if name != "Sell" {
            shop = shop.with_child(stall([x, 1.0, z + 8.6], 13.0, c));
        }
    }
    // The sell counter: scales, sacks of gems and a sign.
    shop = shop
        .with_child(block("SellSign", [0.0, 12.0, 50.0], [12.0, 3.2, 0.7], DARK_TIMBER, PLANKS))
        .with_child(block("SellPost", [-5.0, 6.0, 50.2], [0.8, 11.0, 0.8], TIMBER, WOOD))
        .with_child(block("SellPost", [5.0, 6.0, 50.2], [0.8, 11.0, 0.8], TIMBER, WOOD))
        .with_child(crate_box([-7.4, 1.0, 51.6], 3.0, 12.0))
        .with_child(barrel([7.4, 1.0, 51.6], 2.8));
    for (i, x) in [-2.6f32, 0.2, 2.8].into_iter().enumerate() {
        shop = shop.with_child(tiny(solid("SignGem", BLOCK, Vec3::new(x, 12.0, 49.5), Vec3::splat(1.4), rot(0.0, 35.0, 45.0), [[80, 200, 255], [255, 120, 90], [170, 110, 255]][i], NEON)));
    }
    for x in [-1.0f32, 1.0] {
        shop = shop.with_child(street_lamp([x * 14.0, 1.0, 66.0], 10.0, None)).with_child(bench([x * 26.0, 1.0, 66.0], 0.0)).with_child(flag([x * 38.0, 1.0, 40.0], 12.0, 0.0, if x < 0.0 { COBALT } else { MINT })).with_child(bush(&mut r, [x * 39.0, 1.0, 70.0], 1.5));
    }
    put(dom, zones);
    put(dom, shop);
    server(
        dom,
        code(
            "Script",
            "CollectAndUpgrade",
            include_str!("luau/collect.luau"),
            &[("StartBackpack", n(10.0)), ("BackpackStep", n(10.0)), ("BackpackCost", n(25.0)), ("GlovesCost", n(60.0)), ("GemRespawn", n(7.0))],
        ),
    );
    mood(dom, DAY);
    camera(dom, [34.0, 34.0, 76.0], [-2.0, 2.0, -24.0]);
}

/// A branching cactus with a flower on top.
fn cactus(r: &mut Dice, at: [f32; 3], k: f32) -> InstanceBuilder {
    let [x, y, z] = at;
    let green: Rgb = [92, 158, 88];
    let turn = rot(r.range(0.0, 360.0), 0.0, 0.0);
    let p = |v: [f32; 3]| Vec3::new(x, y, z) + turn * Vec3::from(v) * k;
    let up = rot(0.0, 0.0, 90.0);
    let mut m = model("Cactus")
        .with_child(solid("Stem", CYL, p([0.0, 4.4, 0.0]), Vec3::new(9.0, 2.2, 2.2) * k, up, green, FABRIC))
        .with_child(ghost(solid("Top", BALL, p([0.0, 8.9, 0.0]), Vec3::splat(2.2 * k), turn, green, FABRIC)))
        .with_child(tiny(solid("Bloom", BALL, p([0.0, 10.1, 0.0]), Vec3::splat(0.9 * k), turn, [255, 120, 160], SMOOTH)));
    for (s, h, reach) in [(1.0f32, 3.6f32, 3.4f32), (-1.0, 5.0, 2.6)] {
        m = m
            .with_child(solid("Arm", CYL, p([s * 1.4, h, 0.0]), Vec3::new(2.6, 1.4, 1.4) * k, turn, green, FABRIC))
            .with_child(ghost(solid("Elbow", BALL, p([s * 2.7, h, 0.0]), Vec3::splat(1.45 * k), turn, green, FABRIC)))
            .with_child(solid("Arm", CYL, p([s * 2.7, h + reach * 0.5, 0.0]), Vec3::new(reach, 1.4, 1.4) * k, up, green, FABRIC))
            .with_child(ghost(solid("Tip", BALL, p([s * 2.7, h + reach, 0.0]), Vec3::splat(1.4 * k), turn, green, FABRIC)));
    }
    m
}

// ── Grow a Character ─────────────────────────────────────────────────────────

pub fn grow(dom: &mut WeakDom) {
    let mut r = Dice(2024);
    // Strawberry hills with whipped cream on top around a level icing arena, a chocolate moat between.
    let hill = |x: f32, z: f32| {
        let d = x.hypot(z);
        let cream = ease(140.0, 176.0, d) * (20.0 + 14.0 * bumps(x, z, 26.0, 71) + 5.0 * bumps(x, z, 11.0, 72)).max(4.0);
        cream - 5.0 * ease(122.0, 128.0, d) * ease(142.0, 136.0, d)
    };
    let paint = |x: f32, z: f32, h: f32, _: f32| {
        let d = x.hypot(z);
        if h < -0.6 { "Mud" } else if d > 150.0 && (h > 19.0 || bumps(x, z, 15.0, 73) > 0.42) { "Salt" } else { "Limestone" }
    };
    let icing: [(rbx_dom_weak::types::TerrainMaterials, Rgb); 3] = {
        use rbx_dom_weak::types::TerrainMaterials as T;
        [(T::Limestone, [255, 176, 200]), (T::Salt, [255, 244, 248]), (T::Mud, [112, 68, 46])]
    };
    Land { half: [52, 52], middle: [0, 0], height: &hill, paint: &paint, sea: None, colors: &icing, blades: false }.lay(dom);
    spawn(dom, [0.0, 0.9, 26.0], 0.0, 8.0, None);
    music(dom, "Happy");
    let mut land = folder("Candyland").with_child(pillar("Arena", [0.0, 0.2, 0.0], 250.0, 0.8, [255, 244, 230], PLASTER)).with_child(pillar("CentreEdge", [0.0, 0.5, 0.0], 44.0, 0.3, [150, 92, 62], SMOOTH)).with_child(pillar("Centre", [0.0, 0.58, 0.0], 40.0, 0.3, [255, 176, 196], PLASTER));
    for i in 0..60 {
        // Sprinkles pressed into the icing.
        let (a, d) = (r.range(0.0, std::f32::consts::TAU), 24.0 + r.f().sqrt() * 92.0);
        let c = r.pick(&[CORAL, SKY, SUN, MINT, PLUM]);
        land = land.with_child(tiny(solid("Sprinkle", CYL, Vec3::new(a.cos() * d, 0.66, a.sin() * d), Vec3::new(2.4, 0.6, 0.6), rot(r.range(0.0, 180.0), 0.0, 0.0), c, SMOOTH)));
    }
    for i in 0..44 {
        let a = i as f32 / 44.0 * std::f32::consts::TAU;
        let c = [CORAL, WHITE, SKY, WHITE][i % 4];
        // A wafer wall with a coat of icing on top.
        land = land
            .with_child(solid("Rim", BLOCK, Vec3::new(a.sin() * 125.0, 3.0, a.cos() * 125.0), Vec3::new(18.4, 6.0, 3.4), Mat3::from_rotation_y(a), [232, 176, 112], TILES))
            .with_child(solid("Icing", BLOCK, Vec3::new(a.sin() * 125.0, 6.4, a.cos() * 125.0), Vec3::new(18.6, 1.2, 4.4), Mat3::from_rotation_y(a), c, PLASTER))
            .with_child(tiny(solid("Drip", BLOCK, Vec3::new(a.sin() * 122.9, 5.0, a.cos() * 122.9), Vec3::new(3.0, 2.6 + (i % 3) as f32, 0.6), Mat3::from_rotation_y(a), c, PLASTER)));
    }
    for i in 0..9 {
        // Candy canes.
        let a = i as f32 * 0.698 + 0.35;
        let (x, z) = (a.sin() * 96.0, a.cos() * 96.0);
        for k in 0..8 {
            land = land.with_child(pillar("Cane", [x, 2.0 + k as f32 * 3.0, z], 3.0, 3.0, if k % 2 == 0 { [240, 70, 90] } else { WHITE }, SMOOTH));
        }
        for k in 0..7 {
            let t = k as f32 / 6.0 * std::f32::consts::PI;
            land = land.with_child(ball("CaneHook", [x + 4.0 - t.cos() * 4.0, 25.0 + t.sin() * 4.2, z], 3.1, if k % 2 == 0 { WHITE } else { [240, 70, 90] }, SMOOTH));
        }
    }
    for (x, z, c, k) in [(-52.0f32, -44.0f32, PLUM, 1.5f32), (58.0, -40.0, MINT, 1.7), (8.0, -84.0, CORAL, 2.0), (-76.0, 14.0, SUN, 1.3), (80.0, 26.0, SKY, 1.3)] {
        // Lollipops.
        land = land
            .with_child(pillar("Stick", [x, 9.0 * k, z], 1.2 * k, 18.0 * k, WHITE, SMOOTH))
            .with_child(solid("Bow", BLOCK, Vec3::new(x, 12.6 * k, z + 0.6 * k), Vec3::new(4.4 * k, 1.5 * k, 0.6 * k), rot(0.0, 0.0, 14.0), c, FABRIC))
            .with_child(solid("Bow", BLOCK, Vec3::new(x, 12.6 * k, z + 0.6 * k), Vec3::new(4.4 * k, 1.5 * k, 0.6 * k), rot(0.0, 0.0, -14.0), c, FABRIC))
            .with_child(solid("Lolly", CYL, Vec3::new(x, 20.0 * k, z), Vec3::new(2.6 * k, 14.0 * k, 14.0 * k), rot(90.0, 0.0, 0.0), c, GLASS))
            .with_child(solid("Swirl", CYL, Vec3::new(x, 20.0 * k, z), Vec3::new(3.0 * k, 9.4 * k, 9.4 * k), rot(90.0, 0.0, 0.0), WHITE, SMOOTH))
            .with_child(solid("Middle", CYL, Vec3::new(x, 20.0 * k, z), Vec3::new(3.4 * k, 5.0 * k, 5.0 * k), rot(90.0, 0.0, 0.0), c, SMOOTH));
    }
    for (x, z, s0, c) in [(-26.0f32, -20.0f32, 11.0f32, [255, 120, 160]), (30.0, -10.0, 9.0, [130, 220, 170]), (-46.0, 40.0, 8.0, [255, 190, 90])] {
        // Gumdrops to hide behind.
        land = land.with_child(ball("Gumdrop", [x, s0 * 0.35, z], s0 * 1.5, c, SAND));
    }
    for i in 0..14 {
        // Candyfloss trees on the hills, and ice cream cones between them.
        let a = (i as f32 * 25.7 + 8.0).to_radians();
        let d = 158.0 + (i % 3) as f32 * 12.0;
        let (x, z) = (a.sin() * d, a.cos() * d);
        let y = hill(x, z) - 0.6;
        if i % 3 == 2 {
            let c = [[255, 236, 200], [255, 150, 180], [150, 226, 196], [148, 96, 66]][i % 4];
            for b in pyramid("Cone", Vec3::new(x, y + 15.0, z), 13.0, 17.0, rot(0.0, 0.0, 180.0), [226, 164, 98], TILES) {
                land = land.with_child(b);
            }
            land = land.with_child(ball("Scoop", [x, y + 19.0, z], 15.0, c, PLASTER)).with_child(ball("Scoop", [x, y + 28.0, z], 12.0, [[255, 150, 180], [255, 236, 200], [148, 96, 66], [150, 226, 196]][i % 4], PLASTER)).with_child(ball("Cherry", [x, y + 35.0, z], 3.6, [214, 38, 60], SMOOTH));
        } else {
            let k = 1.6 + (i % 4) as f32 * 0.3;
            let floss = r.pick(&[[255, 168, 206], [176, 206, 255], [208, 178, 255]]);
            land = land.with_child(leafy_tree(&mut r, [x, y, z], k, floss));
        }
    }
    for (x, z, c) in [(44.0f32, 62.0f32, [255, 150, 180]), (-70.0, -84.0, [150, 98, 66]), (96.0, -30.0, [255, 236, 200])] {
        // Doughnuts lying about, to jump on.
        for k in 0..12 {
            let a = (k as f32 * 30.0).to_radians();
            let m = Mat3::from_rotation_y(a);
            land = land
                .with_child(solid("Doughnut", CYL, Vec3::new(x + a.sin() * 6.0, 1.9, z + a.cos() * 6.0), Vec3::new(3.6, 3.6, 3.6), m, [226, 164, 98], PLASTER))
                .with_child(tiny(solid("Glaze", CYL, Vec3::new(x + a.sin() * 6.0, 2.5, z + a.cos() * 6.0), Vec3::new(3.7, 3.1, 3.1), m, c, SMOOTH)));
        }
    }
    let mut food = InstanceBuilder::new("Folder").with_name("Food");
    let hues: [Rgb; 6] = [COBALT, CORAL, SUN, MINT, PLUM, ORANGE];
    for i in 0..110 {
        let (a, d) = (r.range(0.0, std::f32::consts::TAU), r.f().sqrt() * 110.0);
        let big = i % 11 == 0;
        let size = if big { 3.6 } else { 1.8 };
        food = food.with_child(
            attrs(ball("Food", [a.cos() * d, 0.8 + size * 0.5 + 0.4, a.sin() * d], size, r.pick(&hues), if big { NEON } else { SMOOTH }), &[("Feeds", n(if big { 0.2 } else { 0.05 }))]).with_property("CanCollide", false),
        );
    }
    put(dom, land);
    put(dom, food);
    server(
        dom,
        code("Script", "Grow", include_str!("luau/grow.luau"), &[("MaxSize", n(12.0)), ("StartSpeed", n(26.0)), ("FoodRespawn", n(5.0)), ("ArenaRadius", n(110.0))]),
    );
    put(dom, drift([0.0, 12.0, 0.0], [170.0, 14.0, 170.0], [255, 170, 210], 10.0));
    mood(dom, Mood { time: "13:20:00", latitude: 34.0, ambient: [156, 146, 164], sun: 2.8, haze: [255, 220, 232], density: 0.24 });
    camera(dom, [26.0, 19.0, 58.0], [-6.0, 9.0, -22.0]);
}

// ── The two first templates, dressed ─────────────────────────────────────────

/// Puts the classic course in a canyon: lava below, rock walls, a green rim.
pub fn dress_obby(dom: &mut WeakDom) {
    let mut r = Dice(41);
    let hill = |x: f32, z: f32| {
        // Level around the start, then two canyon walls with ledges.
        let wall = ease(23.0, 33.0, x.abs() + 4.0 * bumps(x, z, 16.0, 81)) * ease(9.0, 26.0, z) * ease(196.0, 160.0, z);
        let top = 15.0 + 7.0 * bumps(x, z, 34.0, 82) + 2.5 * bumps(x, z, 11.0, 83);
        let far = ease(70.0, 130.0, outside(x, z, [0.0, 70.0], [20.0, 60.0])) * (10.0 + 14.0 * bumps(x, z, 40.0, 84)).max(0.0);
        let ledge = (wall * top / 5.0).floor() * 5.0 * 0.35 + wall * top * 0.65;
        let bed = if z > 13.0 && z < 151.0 && x.abs() < 24.0 { -2.0 * ease(24.0, 20.0, x.abs()) } else { 0.0 };
        ledge + far + bed
    };
    let paint = |x: f32, z: f32, h: f32, slope: f32| {
        if x.abs() < 6.6 && z < 12.0 && z > -9.0 {
            "Ground"
        } else if x.abs() < 24.0 && z > 11.0 && z < 154.0 {
            "Basalt"
        } else if slope > 3.0 {
            if (h * 0.16 + bumps(x, z, 22.0, 85)).sin() > 0.1 { "Sandstone" } else { "Rock" }
        } else {
            "Grass"
        }
    };
    let mut hues = MEADOW.to_vec();
    hues.push((rbx_dom_weak::types::TerrainMaterials::Basalt, [70, 58, 58]));
    hues.push((rbx_dom_weak::types::TerrainMaterials::Rock, [214, 152, 106]));
    hues.push((rbx_dom_weak::types::TerrainMaterials::Sandstone, [240, 182, 126]));
    Land { half: [46, 48], middle: [0, 16], height: &hill, paint: &paint, sea: None, colors: &hues, blades: false }.lay(dom);
    spawn(dom, [0.0, 0.5, 0.0], 180.0, 9.0, Some(WHITE));
    music(dom, "Happy");
    let lava = named(dom, "Lava");
    set(dom, lava, &[("Color", rbx_dom_weak::types::Color3uint8::new(255, 126, 60).into()), ("Material", Enum::from_u32(LAVA).into()), ("Size", Vector3::new(48.0, 1.0, 140.0).into())]);
    if let Some(l) = lava {
        dom.insert(l, embers([255, 150, 60], 14.0));
    }
    // The course itself: stone and timber on rock columns that rise out of the lava.
    let course: Vec<(Ref, String, Vector3, Vector3)> = dom
        .descendants()
        .filter(|i| i.class == "Part")
        .filter_map(|i| match (i.properties.get(&ustr("CFrame")), i.properties.get(&ustr("Size"))) {
            (Some(Variant::CFrame(c)), Some(Variant::Vector3(z))) => Some((i.referent(), i.name.clone(), c.position, *z)),
            _ => None,
        })
        .collect();
    let mut c = folder("Canyon");
    for (at, name, pos, size) in course {
        let look = match name.trim_end_matches(char::is_numeric) {
            "Stage" => TILES,
            "Jump" | "Landing" | "Walkway" | "HighLedge" => COBBLE,
            "Vanishing" => PLANKS,
            "MovingPlatform" => TREAD,
            _ => continue,
        };
        set(dom, Some(at), &[("Material", Enum::from_u32(look).into())]);
        if matches!(look, TILES | COBBLE) {
            let (top, w) = (pos.y - 0.5, size.x.min(size.z));
            c = c
                .with_child(solid("Column", CYL, Vec3::new(pos.x, top * 0.5, pos.z), Vec3::new(top, w * 0.62, w * 0.62), rot(0.0, 0.0, 90.0), [96, 82, 80], BASALT))
                .with_child(tiny(solid("Collar", BLOCK, Vec3::new(pos.x, top - 0.35, pos.z), Vec3::new(size.x * 0.84, 0.8, size.z * 0.84), rot(0.0, 0.0, 0.0), [120, 104, 100], ROCK)));
        } else if look == PLANKS {
            for k in [-1.0f32, 1.0] {
                c = c.with_child(tiny(block("Beam", [pos.x + k * 1.6, pos.y - 0.7, pos.z], [0.5, 0.5, 4.6], DARK_TIMBER, WOOD)));
            }
        }
    }
    for i in 0..14 {
        // Cooled crust and rocks in the lava.
        let (x, z) = (r.pick(&[-1.0f32, 1.0]) * r.range(8.0, 20.0), 18.0 + i as f32 * 9.4);
        c = c.with_child(boulder(&mut r, [x, 0.6, z], 3.0 + (i % 4) as f32, [84, 72, 72], BASALT));
    }
    // A rough stone lip, where the lava meets the grass.
    for i in 0..18 {
        let (x, z, side) = if i < 8 {
            let x = -21.0 + i as f32 * 6.0;
            (x, 11.6, x.abs() < 7.0)
        } else {
            let k = (i - 8) as f32;
            ((if i % 2 == 0 { 1.0 } else { -1.0 }) * 24.0, 13.0 + (k / 2.0).floor() * 6.0, false)
        };
        if !side {
            let h = r.range(1.6, 2.8);
            c = c.with_child(solid("Lip", BLOCK, Vec3::new(x, h * 0.5 - 0.7, z), Vec3::new(6.6, h, 3.2), rot(if i < 8 { r.range(-6.0, 6.0) } else { 90.0 + r.range(-6.0, 6.0) }, r.range(-4.0, 4.0), 0.0), [112, 96, 92], ROCK));
        }
    }
    for (z, w) in [(9.0, 13.0), (143.0, 13.0)] {
        let y = if z > 100.0 { 15.5 } else { 0.0 };
        let c2 = if z > 100.0 { ORANGE } else { COBALT };
        for k in [-1.0f32, 1.0] {
            c = c
                .with_child(block("Post", [k * w * 0.5, y + 5.0, z], [1.2, 10.0, 1.2], TIMBER, WOOD))
                .with_child(block("PostFoot", [k * w * 0.5, y + 0.8, z], [2.2, 1.6, 2.2], STONE, COBBLE))
                .with_child(tiny(block("Torch", [k * w * 0.5, y + 11.0, z], [0.8, 1.4, 0.8], WARM, NEON)));
        }
        c = c.with_child(sign(block("Banner", [0.0, y + 8.6, z], [w - 1.2, 2.8, 0.5], c2, PLANKS), if z > 100.0 { "FINISH" } else { "START" }));
    }
    // A rope bridge high up between the walls, and a waterfall of light at the far end.
    let (by, bz) = (hill(30.0, 62.0).max(hill(-30.0, 62.0)) + 0.4, 62.0);
    for i in 0..15 {
        let t = i as f32 / 14.0 - 0.5;
        let sag = (1.0 - (t * 2.0).powi(2)) * 2.4;
        c = c.with_child(solid("Plank", BLOCK, Vec3::new(t * 58.0, by - sag, bz), Vec3::new(3.4, 0.4, 5.0), rot(0.0, 0.0, t * 18.0), TIMBER, PLANKS));
        for k in [-2.4f32, 2.4] {
            c = c.with_child(tiny(solid("Rope", BLOCK, Vec3::new(t * 58.0, by - sag + 2.4, bz + k), Vec3::new(4.2, 0.2, 0.2), rot(0.0, 0.0, t * 18.0), [226, 206, 170], FABRIC)));
        }
    }
    let mut garden = folder("Garden");
    for i in 0..40 {
        let p = [r.pick(&[-1.0f32, 1.0]) * r.range(38.0, 128.0), 0.0, r.range(-60.0, 206.0)];
        let at = [p[0], hill(p[0], p[2]) - 0.6, p[2]];
        let k = r.range(0.9, 1.6);
        garden = garden.with_child(match i % 6 {
            0 => boulder(&mut r, at, 6.0 * k, [190, 150, 118], ROCK),
            5 => bush(&mut r, at, 1.5 * k),
            _ => tree(&mut r, at, k, i % 3 == 0),
        });
    }
    for x in [-1.0f32, 1.0] {
        garden = garden.with_child(flowers(&mut r, [x * 8.0, 0.0, 3.0], &[SUN, CORAL, WHITE])).with_child(fence([x * 6.4, 0.0, -7.0], [x * 6.4, 0.0, 6.6], TIMBER)).with_child(barrel([x * 9.0, 0.0, 8.0], 2.4));
    }
    put(dom, c);
    put(dom, garden);
    // Morning light, so the canyon's walls are lit and not a dark band.
    mood(dom, Mood { time: "10:10:00", ..DAY });
    camera(dom, [21.0, 20.0, -14.0], [-3.0, 2.0, 38.0]);
}

/// A sunny coin meadow with a paved shop corner.
pub fn dress_simulator(dom: &mut WeakDom) {
    let mut r = Dice(58);
    let hill = |x: f32, z: f32| {
        let o = outside(x, z, [0.0, 10.0], [38.0, 44.0]);
        ease(0.0, 60.0, o) * (7.0 + 12.0 * bumps(x, z, 40.0, 91) + 4.0 * bumps(x, z, 14.0, 92)).max(0.0) - 6.0 * ease(20.0, 10.0, (x + 56.0).hypot((z - 26.0) * 0.8) + 3.0 * bumps(x, z, 9.0, 93))
    };
    let paint = |x: f32, z: f32, h: f32, slope: f32| {
        let shop = x.abs() < 28.0 && z > -28.0 && z < -4.0;
        let path = (x.abs() < 6.5 && z.abs() < 13.0) || (z + 34.0).abs() < 4.0 + bumps(x, z, 8.0, 94);
        if h < -1.2 { "Sand" } else if shop || path { "Ground" } else { meadow_paint(x, z, h, slope) }
    };
    Land { half: [40, 40], middle: [0, 2], height: &hill, paint: &paint, sea: Some(0), colors: &MEADOW, blades: false }.lay(dom);
    spawn(dom, [0.0, 0.5, 2.0], 180.0, 9.0, Some(WHITE));
    music(dom, "Happy");
    let shop = named(dom, "ShopFloor");
    set(dom, shop, &[("Color", rbx_dom_weak::types::Color3uint8::new(214, 206, 200).into()), ("Material", Enum::from_u32(COBBLE).into()), ("Size", Vector3::new(52.0, 0.5, 20.0).into())]);
    let mut m = folder("Meadow")
        .with_child(stones(&mut r, &[[0.0, 0.15, -5.0], [0.0, 0.15, 12.0]], 6.0, [214, 204, 190]));
    for (x, c) in [(-14.0f32, PLUM), (0.0, SKY), (14.0, LEAF)] {
        m = m.with_child(stall([x, 0.4, -23.6], 9.6, c));
    }
    let white: Rgb = [244, 240, 232];
    for (a, b) in [
        ([-27.0, 0.0, 45.0], [27.0, 0.0, 45.0]),
        ([-27.0, 0.0, 12.0], [-7.0, 0.0, 12.0]),
        ([7.0, 0.0, 12.0], [27.0, 0.0, 12.0]),
        ([-27.0, 0.0, 12.0], [-27.0, 0.0, 45.0]),
        ([27.0, 0.0, 12.0], [27.0, 0.0, 45.0]),
    ] {
        m = m.with_child(fence(a, b, white));
    }
    // A farm behind the field: a barn, a windmill, hay and a pond with a jetty.
    m = m.with_child(cottage([44.0, hill(44.0, 60.0) - 0.4, 60.0], -36.0, [206, 84, 72], [120, 92, 84]));
    let (wx, wz) = (-46.0f32, 74.0f32);
    let wy = hill(wx, wz) - 0.5;
    for (i, (w, h)) in [(13.0f32, 8.0f32), (11.0, 8.0), (9.0, 8.0)].into_iter().enumerate() {
        m = m.with_child(pillar("Mill", [wx, wy + 4.0 + i as f32 * 8.0, wz], w, h, [240, 232, 216], PLASTER)).with_child(pillar("MillRing", [wx, wy + 8.0 + i as f32 * 8.0, wz], w - 0.6, 0.8, TIMBER, WOOD));
    }
    for b in pyramid("MillRoof", Vec3::new(wx, wy + 24.2, wz), 11.0, 6.0, rot(20.0, 0.0, 0.0), [196, 98, 76], SHINGLES) {
        m = m.with_child(b);
    }
    let mut sails = solid("Sails", BLOCK, Vec3::new(wx, wy + 22.0, wz - 6.4), Vec3::new(1.6, 1.6, 1.4), Mat3::IDENTITY, DARK_TIMBER, WOOD);
    sails = sails.with_child(with_behavior("rotating_object", &[("Axis", Value::Text("Z".into())), ("Speed", Value::Num(28.0))]));
    let hub = sails.referent();
    m = m.with_child(sails);
    for i in 0..4 {
        let q = rot(0.0, 0.0, i as f32 * 90.0 + 20.0);
        for (off, size, c, mat) in [(Vec3::new(0.0, 6.4, -0.2), Vec3::new(0.5, 12.0, 0.4), TIMBER, WOOD), (Vec3::new(1.4, 7.4, -0.1), Vec3::new(2.4, 9.0, 0.16), WHITE, FABRIC)] {
            let b = ghost(solid("Sail", BLOCK, Vec3::new(wx, wy + 22.0, wz - 6.6) + q * off, size, q, c, mat)).with_property("Anchored", false).with_property("Massless", true);
            let joint = InstanceBuilder::new("WeldConstraint").with_property("Part0", Variant::Ref(hub)).with_property("Part1", Variant::Ref(b.referent()));
            m = m.with_child(b.with_child(joint));
        }
    }
    for (x, z, yaw) in [(34.0f32, 30.0f32, 20.0f32), (35.0, 38.0, 70.0), (-33.0, 6.0, 40.0)] {
        let y = hill(x, z);
        m = m.with_child(solid("Hay", CYL, Vec3::new(x, y + 2.4, z), Vec3::new(4.6, 5.0, 5.0), rot(yaw, 0.0, 0.0), [232, 196, 104], FABRIC)).with_child(tiny(solid("HayEnd", CYL, Vec3::new(x, y + 2.4, z), Vec3::new(4.8, 3.4, 3.4), rot(yaw, 0.0, 0.0), [206, 166, 84], FABRIC)));
    }
    m = m.with_child(block("Jetty", [-44.0, 0.7, 26.0], [12.0, 0.5, 4.4], TIMBER, PLANKS));
    for (x, z) in [(-39.0f32, 24.2f32), (-39.0, 27.8), (-49.0, 24.2), (-49.0, 27.8)] {
        m = m.with_child(block("JettyPost", [x, -0.6, z], [0.7, 4.4, 0.7], DARK_TIMBER, WOOD));
    }
    for i in 0..44 {
        let a = i as f32 * 0.62;
        let d = r.range(58.0, 138.0);
        let k = r.range(0.9, 1.6);
        let (x, z) = (a.sin() * d, a.cos() * d + 10.0);
        if (x + 56.0).hypot(z - 26.0) < 26.0 || (x - 44.0).hypot(z - 60.0) < 18.0 || (x + 46.0).hypot(z - 74.0) < 16.0 {
            continue;
        }
        let at = [x, hill(x, z) - 0.5, z];
        m = m.with_child(match i % 7 {
            0 => boulder(&mut r, at, 5.0 * k, STONE, ROCK),
            3 => bush(&mut r, at, 1.4 * k),
            _ => tree(&mut r, at, k, i % 4 == 0),
        });
    }
    for (x, z) in [(-32.0f32, -14.0f32), (32.0, -10.0), (-10.0, 6.0), (10.5, 6.0), (30.0, 16.0)] {
        m = m.with_child(flowers(&mut r, [x, hill(x, z), z], &[SUN, CORAL, WHITE, PLUM]));
    }
    m = m.with_child(barrel([-23.0, 0.5, -20.0], 2.6)).with_child(crate_box([23.4, 0.5, -20.0], 3.0, 12.0)).with_child(street_lamp([-24.6, 0.4, -8.4], 9.0, None)).with_child(street_lamp([24.6, 0.4, -8.4], 9.0, None));
    put(dom, m);
    mood(dom, DAY);
    camera(dom, [25.0, 17.0, -38.0], [-1.0, 1.0, 8.0]);
}

/// Words floating in the air read badly in a small picture: pictures are
/// taken of a copy without them.
#[cfg(test)]
pub(super) fn picture_copy(d: &rustudio_core::doc::Document) -> Vec<u8> {
    let bytes = d.encode_all(false).unwrap();
    let mut d = rustudio_core::doc::Document::from_place_bytes(&bytes, "picture".into()).unwrap();
    let words: Vec<Ref> = d.dom.descendants().filter(|i| matches!(i.class.as_str(), "BillboardGui" | "ScreenGui")).map(|i| i.referent()).collect();
    for r in words {
        d.dom.destroy(r);
    }
    d.encode_all(false).unwrap()
}

// ── Ready-made pieces (the Add sheet) ────────────────────────────────────────

/// Something finished that can be dropped into a game: scenery, or a part
/// that already does its job.
pub struct Piece {
    pub id: &'static str,
    pub name: &'static str,
    pub group: PieceGroup,
    /// Rough size, for placing it on the ground.
    pub size: [f32; 3],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PieceGroup {
    Gameplay,
    Rounds,
    Fight,
    People,
    Robux,
    Scenery,
}

const fn piece(id: &'static str, name: &'static str, group: PieceGroup, size: [f32; 3]) -> Piece {
    Piece { id, name, group, size }
}

pub static PIECES: [Piece; 49] = [
    piece("coin", "Coin", PieceGroup::Gameplay, [2.5, 3.0, 2.5]),
    piece("lava", "Lava", PieceGroup::Gameplay, [10.0, 1.0, 10.0]),
    piece("checkpoint", "Checkpoint", PieceGroup::Gameplay, [8.0, 8.0, 8.0]),
    piece("finish", "Finish", PieceGroup::Gameplay, [10.0, 9.0, 10.0]),
    piece("mover", "Moving platform", PieceGroup::Gameplay, [8.0, 1.0, 8.0]),
    piece("vanish", "Vanishing platform", PieceGroup::Gameplay, [7.0, 1.0, 7.0]),
    piece("spinner", "Spinning bar", PieceGroup::Gameplay, [18.0, 4.0, 18.0]),
    piece("jump-pad", "Jump pad", PieceGroup::Gameplay, [6.0, 1.0, 6.0]),
    piece("speed-pad", "Speed pad", PieceGroup::Gameplay, [6.0, 1.0, 10.0]),
    piece("teleporter", "Teleporters", PieceGroup::Gameplay, [26.0, 8.0, 7.0]),
    piece("door", "Door", PieceGroup::Gameplay, [10.0, 11.0, 2.0]),
    piece("upgrade", "Upgrade pad", PieceGroup::Gameplay, [8.0, 1.0, 8.0]),
    piece("shop", "Shop", PieceGroup::Gameplay, [17.0, 10.0, 8.0]),
    piece("music", "Music", PieceGroup::Gameplay, [6.0, 6.0, 4.0]),
    piece("save", "Save progress", PieceGroup::Gameplay, [6.0, 6.0, 6.0]),
    piece("rounds", "Round lobby", PieceGroup::Rounds, [18.0, 8.0, 18.0]),
    piece("round-arena", "Falling arena", PieceGroup::Rounds, [36.0, 9.0, 36.0]),
    piece("round-start", "Round start", PieceGroup::Rounds, [8.0, 1.0, 8.0]),
    piece("round-goal", "Round goal", PieceGroup::Rounds, [11.0, 10.0, 11.0]),
    piece("pass-speed", "Speed pass", PieceGroup::Robux, [6.0, 5.4, 6.0]),
    piece("pass-coins", "Double coins", PieceGroup::Robux, [6.0, 5.4, 6.0]),
    piece("vip-door", "VIP door", PieceGroup::Robux, [12.0, 12.0, 3.0]),
    piece("coin-pack", "Coin pack", PieceGroup::Robux, [6.0, 5.4, 6.0]),
    piece("skip-stage", "Skip a stage", PieceGroup::Robux, [6.0, 5.4, 6.0]),
    piece("tip-jar", "Tip jar", PieceGroup::Robux, [6.0, 5.4, 6.0]),
    piece("villager", "Villager", PieceGroup::People, [6.0, 7.0, 6.0]),
    piece("quest", "Quest giver", PieceGroup::People, [6.0, 8.0, 6.0]),
    piece("dog", "Dog", PieceGroup::People, [6.0, 5.0, 6.0]),
    piece("cat", "Cat", PieceGroup::People, [6.0, 5.0, 6.0]),
    piece("dragon", "Dragon", PieceGroup::People, [6.0, 6.0, 6.0]),
    piece("robot-pet", "Robot friend", PieceGroup::People, [6.0, 6.0, 6.0]),
    piece("slimes", "Slimes", PieceGroup::Fight, [7.0, 5.0, 7.0]),
    piece("zombies", "Zombies", PieceGroup::Fight, [7.0, 7.0, 7.0]),
    piece("robots", "Robots", PieceGroup::Fight, [7.0, 7.0, 7.0]),
    piece("ghosts", "Ghosts", PieceGroup::Fight, [7.0, 7.0, 7.0]),
    piece("boss", "Boss", PieceGroup::Fight, [13.0, 13.0, 13.0]),
    piece("waves", "Enemy waves", PieceGroup::Fight, [14.0, 9.0, 14.0]),
    piece("sword", "Sword", PieceGroup::Fight, [5.0, 7.0, 5.0]),
    piece("hammer", "Hammer", PieceGroup::Fight, [5.0, 7.0, 5.0]),
    piece("blaster", "Blaster", PieceGroup::Fight, [5.0, 6.0, 5.0]),
    piece("health", "Health pack", PieceGroup::Fight, [4.0, 4.0, 4.0]),
    piece("tree", "Tree", PieceGroup::Scenery, [9.0, 13.0, 9.0]),
    piece("pine", "Pine tree", PieceGroup::Scenery, [10.0, 14.0, 10.0]),
    piece("rock", "Rock", PieceGroup::Scenery, [7.0, 4.0, 6.0]),
    piece("house", "House", PieceGroup::Scenery, [18.0, 16.0, 14.0]),
    piece("palm", "Palm tree", PieceGroup::Scenery, [14.0, 24.0, 14.0]),
    piece("lamp", "Street lamp", PieceGroup::Scenery, [4.0, 13.0, 4.0]),
    piece("tent", "Tent", PieceGroup::Scenery, [10.0, 7.0, 11.0]),
    piece("cloud", "Cloud", PieceGroup::Scenery, [18.0, 6.0, 8.0]),
];

/// What an enemy or a weapon looks like while you build: (size, offset, color, neon).
/// The same shapes as in `luau/lib_enemy.luau` and `luau/lib_weapon.luau`.
type Look = ([f32; 3], [f32; 3], Rgb, bool);

const INK2: Rgb = [24, 26, 34];
const RED2: Rgb = [255, 72, 72];

fn enemy_look(kind: &str) -> (Vec<Look>, f32) {
    let eyes = |x: f32, y: f32, z: f32, s: [f32; 3], c: Rgb, neon: bool| [(s, [-x, y, z], c, neon), (s, [x, y, z], c, neon)];
    match kind {
        "Slime" => {
            let g = [94, 214, 120];
            let mut v = vec![([3.6, 2.8, 3.6], [0.0, -0.1, 0.0], g, false), ([2.6, 0.7, 2.6], [0.0, 1.6, 0.0], g, false)];
            v.extend(eyes(0.75, 0.45, -1.85, [0.7, 0.8, 0.2], WHITE, false));
            v.extend(eyes(0.7, 0.4, -1.92, [0.35, 0.45, 0.2], INK2, false));
            (v, 0.15)
        }
        "Zombie" => {
            let (skin, legs) = ([122, 168, 96], [58, 50, 46]);
            let mut v = vec![([2.0, 2.0, 1.0], [0.0, 0.5, 0.0], [70, 92, 140], false), ([1.2, 1.2, 1.2], [0.0, 2.1, 0.0], skin, false)];
            v.extend(eyes(0.28, 2.2, -0.61, [0.25, 0.25, 0.1], RED2, true));
            v.extend(eyes(1.45, 1.0, -0.9, [0.9, 0.9, 2.0], skin, false));
            v.extend(eyes(0.5, -1.5, 0.0, [0.95, 2.0, 0.95], legs, false));
            (v, 0.0)
        }
        "Robot" => {
            let dark = [92, 100, 116];
            let mut v = vec![
                ([2.6, 2.2, 1.8], [0.0, 0.3, 0.0], [150, 160, 176], false),
                ([1.7, 1.2, 1.4], [0.0, 2.1, 0.0], [196, 204, 218], false),
                ([1.3, 0.35, 0.1], [0.0, 2.2, -0.72], RED2, true),
                ([0.8, 0.8, 0.1], [0.0, 0.5, -0.92], [90, 200, 255], true),
            ];
            v.extend(eyes(1.7, 0.2, -0.1, [0.7, 2.0, 0.7], dark, false));
            v.extend(eyes(0.7, -1.65, 0.0, [0.9, 1.7, 1.1], dark, false));
            (v, 0.0)
        }
        _ => {
            let mut v = vec![
                ([2.4, 2.6, 1.8], [0.0, 0.3, 0.0], WHITE, false),
                ([1.9, 1.0, 1.5], [0.0, 2.0, 0.0], WHITE, false),
                ([1.5, 0.9, 1.2], [0.0, -1.4, 0.2], WHITE, false),
                ([0.5, 0.4, 0.1], [0.0, 0.3, -0.92], INK2, false),
            ];
            v.extend(eyes(0.5, 1.1, -0.92, [0.45, 0.7, 0.1], INK2, false));
            (v, 0.35)
        }
    }
}

fn weapon_look(kind: &str) -> Vec<Look> {
    let (wood, gold, dark, blue) = ([110, 74, 46], [250, 204, 21], [46, 52, 66], [80, 190, 255]);
    let handle = ([0.4, 1.3, 0.4], [0.0, 0.0, 0.0], wood, false);
    match kind {
        "Hammer" => vec![
            ([0.35, 3.4, 0.35], [0.0, 1.6, 0.0], wood, false),
            ([1.5, 1.4, 2.6], [0.0, 3.6, 0.0], [120, 128, 146], false),
            ([1.6, 0.4, 0.6], [0.0, 3.6, 0.0], gold, false),
        ],
        "Blaster" => vec![
            handle,
            ([0.42, 0.55, 1.0], [0.0, -0.1, -0.1], wood, false),
            ([0.6, 2.4, 0.7], [0.0, 0.9, 0.5], dark, false),
            ([0.4, 0.4, 0.5], [0.0, 2.2, 0.5], blue, true),
            ([0.7, 0.7, 0.3], [0.0, 0.6, 0.95], blue, true),
        ],
        "Shield" => vec![
            ([2.2, 2.4, 0.4], [0.0, 1.6, 0.0], COBALT, false),
            ([1.5, 0.8, 0.4], [0.0, 0.2, 0.0], COBALT, false),
            ([0.5, 1.9, 0.5], [0.0, 1.5, -0.05], gold, false),
        ],
        "Potion" => vec![
            ([1.5, 1.5, 1.5], [0.0, 0.8, 0.0], RED2, false),
            ([0.7, 0.8, 0.7], [0.0, 1.9, 0.0], WHITE, false),
            ([0.8, 0.4, 0.8], [0.0, 2.4, 0.0], wood, false),
        ],
        _ => vec![handle, ([1.5, 0.3, 0.5], [0.0, 0.8, 0.0], gold, false), ([0.5, 4.0, 0.16], [0.0, 2.9, 0.0], [214, 226, 240], false)],
    }
}

/// Someone to talk to. The first part is the one that talks.
fn person_look(kind: &str) -> Vec<Look> {
    let skin = [240, 194, 156];
    let mut v = if kind == "Wizard" {
        vec![
            ([2.2, 2.4, 1.3], [0.0, 0.2, 0.0], [92, 66, 178], false),
            ([2.6, 1.8, 1.7], [0.0, -1.7, 0.0], [76, 54, 152], false),
            ([1.3, 1.3, 1.3], [0.0, 2.1, 0.0], skin, false),
            ([1.2, 1.5, 0.4], [0.0, 1.3, -0.75], WHITE, false),
            ([2.6, 0.25, 2.6], [0.0, 2.8, 0.0], [92, 66, 178], false),
            ([1.5, 0.9, 1.5], [0.0, 3.3, 0.0], [92, 66, 178], false),
            ([0.9, 0.9, 0.9], [0.1, 4.1, 0.0], [92, 66, 178], false),
            ([1.56, 0.25, 1.56], [0.0, 3.0, 0.0], SUN, true),
            ([0.25, 5.6, 0.25], [1.9, 0.2, -0.5], [110, 74, 46], false),
            ([0.7, 0.7, 0.7], [1.9, 3.3, -0.5], SKY, true),
        ]
    } else {
        vec![
            ([2.0, 2.0, 1.1], [0.0, 0.3, 0.0], MINT, false),
            ([1.3, 1.3, 1.3], [0.0, 2.0, 0.0], skin, false),
            ([1.45, 0.5, 1.45], [0.0, 2.65, 0.05], [98, 62, 40], false),
            ([1.45, 1.0, 0.4], [0.0, 2.2, 0.62], [98, 62, 40], false),
            ([2.04, 0.35, 1.14], [0.0, -0.55, 0.0], [98, 62, 40], false),
            ([0.9, 1.9, 1.0], [-0.5, -1.65, 0.0], [58, 74, 120], false),
            ([0.9, 1.9, 1.0], [0.5, -1.65, 0.0], [58, 74, 120], false),
        ]
    };
    for x in [-1.0f32, 1.0] {
        v.push(([0.2, 0.32, 0.1], [0.3 * x, 2.15, -0.68], INK2, false));
        v.push(([0.7, 2.0, 0.8], [1.42 * x, 0.25, if kind == "Wizard" { -0.3 } else { 0.0 }], if kind == "Wizard" { [92, 66, 178] } else { MINT }, false));
        v.push(([0.7, 0.4, 0.8], [1.42 * x, -0.9, if kind == "Wizard" { -0.3 } else { 0.0 }], skin, false));
    }
    v
}

/// The same shapes as in `luau/pet.luau`.
fn pet_look(kind: &str) -> Vec<Look> {
    let (tan, cream, brown, grey, pink) = ([196, 140, 84], [240, 214, 176], [110, 74, 46], [120, 128, 146], [255, 150, 170]);
    let (red, gold, blue) = ([226, 74, 74], [250, 204, 21], [80, 200, 255]);
    let both = |x: f32, y: f32, z: f32, s: [f32; 3], c: Rgb, neon: bool| [(s, [-x, y, z], c, neon), (s, [x, y, z], c, neon)];
    let mut v: Vec<Look>;
    match kind {
        "Dog" => {
            v = vec![
                ([1.3, 1.1, 1.9], [0.0, 0.0, 0.0], tan, false),
                ([1.4, 1.3, 1.2], [0.0, 0.9, -1.1], tan, false),
                ([0.8, 0.55, 0.5], [0.0, 0.65, -1.85], cream, false),
                ([0.35, 0.25, 0.15], [0.0, 0.85, -2.1], INK2, false),
                ([1.1, 0.7, 1.6], [0.0, -0.8, 0.0], cream, false),
                ([0.35, 0.9, 0.35], [0.0, 0.7, 1.0], tan, false),
            ];
            v.extend(both(0.8, 0.95, -1.0, [0.3, 0.9, 0.6], brown, false));
            v.extend(both(0.36, 1.1, -1.72, [0.22, 0.3, 0.1], INK2, false));
        }
        "Cat" => {
            v = vec![
                ([1.1, 1.0, 1.8], [0.0, 0.0, 0.0], grey, false),
                ([1.4, 1.2, 1.1], [0.0, 0.9, -1.1], grey, false),
                ([0.6, 0.4, 0.2], [0.0, 0.65, -1.7], WHITE, false),
                ([0.22, 0.16, 0.12], [0.0, 0.8, -1.8], pink, false),
                ([0.9, 0.7, 1.5], [0.0, -0.8, 0.0], WHITE, false),
                ([0.28, 1.4, 0.28], [0.0, 0.9, 0.95], grey, false),
            ];
            v.extend(both(0.45, 1.7, -1.1, [0.42, 0.55, 0.25], pink, false));
            v.extend(both(0.36, 1.05, -1.68, [0.26, 0.36, 0.1], gold, false));
        }
        "Dragon" => {
            v = vec![
                ([1.4, 1.3, 1.9], [0.0, 0.0, 0.0], red, false),
                ([1.0, 0.9, 1.5], [0.0, -0.3, -0.25], gold, false),
                ([1.3, 1.1, 1.3], [0.0, 1.05, -1.1], red, false),
                ([0.9, 0.5, 0.6], [0.0, 0.8, -1.95], red, false),
                ([0.5, 0.45, 1.2], [0.0, -0.1, 1.4], red, false),
            ];
            v.extend(both(0.4, 1.85, -0.85, [0.25, 0.7, 0.25], gold, false));
            v.extend(both(0.66, 1.2, -1.4, [0.12, 0.3, 0.3], gold, true));
            v.extend(both(1.45, 0.7, 0.1, [1.7, 0.15, 1.2], [255, 140, 90], false));
        }
        _ => {
            v = vec![
                ([1.4, 1.2, 1.4], [0.0, 0.0, 0.0], [150, 160, 176], false),
                ([1.2, 0.9, 1.1], [0.0, 1.1, -0.1], WHITE, false),
                ([0.95, 0.35, 0.1], [0.0, 1.15, -0.7], blue, true),
                ([0.12, 0.6, 0.12], [0.0, 1.8, -0.1], grey, false),
                ([0.3, 0.3, 0.3], [0.0, 2.2, -0.1], red, true),
                ([0.9, 0.2, 0.9], [0.0, -0.8, 0.0], blue, true),
            ];
        }
    }
    v
}

/// A character standing at `at`, looking at you while you build.
fn person(name: &str, at: [f32; 3], kind: &str, set: &[(&'static str, Value)]) -> InstanceBuilder {
    let [x, y, z] = at;
    let m = rot(180.0, 0.0, 0.0);
    let c = Vec3::new(x, y + 2.65, z);
    let looks = person_look(kind);
    let mut all = vec![("CharacterName", Value::Text(name.into()))];
    all.extend_from_slice(set);
    let mut out = model(name);
    for (i, (size, off, color, neon)) in looks.iter().enumerate() {
        let mut p = solid(if i == 0 { "Body" } else { "Look" }, BLOCK, c + m * Vec3::from(*off), Vec3::from(*size), m, *color, if *neon { NEON } else { SMOOTH });
        p = if i == 0 { p.with_child(with_behavior("talking_character", &all)) } else { ghost(p) };
        out = out.with_child(p);
    }
    out
}

/// A cushion with a pet on it.
fn pet_stand(at: [f32; 3], kind: &str, price: f64, tint: Rgb) -> InstanceBuilder {
    let [x, y, z] = at;
    let figure = statue("Preview", &pet_look(kind), Vec3::new(x, y + 2.4, z), rot(155.0, 0.0, 0.0), 1.0, 0.0);
    model(&format!("{kind} pet"))
        .with_child(pillar("Rim", [x, y + 0.3, z], 5.6, 0.6, [54, 62, 82], SMOOTH))
        .with_child(
            pillar("Cushion", [x, y + 0.75, z], 4.8, 0.7, tint, SMOOTH)
                .with_child(figure)
                .with_child(with_behavior("pet", &[("Pet", Value::Text(kind.into())), ("Price", Value::Num(price))])),
        )
}

/// The parts of a look, standing still at `at` and turned by `m`.
fn statue(name: &str, looks: &[Look], at: Vec3, m: Mat3, k: f32, see_through: f32) -> InstanceBuilder {
    looks.iter().fold(model(name), |b, (size, off, c, neon)| {
        let t = if *c == INK2 { 0.0 } else { see_through };
        b.with_child(ghost(clear(solid("Look", BLOCK, at + m * (Vec3::from(*off) * k), Vec3::from(*size) * k, m, *c, if *neon { NEON } else { SMOOTH }), t)))
    })
}

/// A place enemies come from. The figure on it shows what lives there and is
/// gone once the game starts.
fn nest(name: &str, at: [f32; 3], kind: &str, k: f32, tint: Rgb, set: &[(&'static str, Value)]) -> InstanceBuilder {
    let [x, y, z] = at;
    let d = 6.4 * k.max(1.0).powf(0.8);
    let (looks, clear) = enemy_look(kind);
    let mut all = vec![("Kind", Value::Text(kind.into()))];
    all.extend_from_slice(set);
    // Everything in the figure hangs off the pad, so the script finds it.
    let figure = statue("Preview", &looks, Vec3::new(x, y + 0.7 + 2.5 * k, z), rot(200.0, 0.0, 0.0), k, clear);
    model(name)
        .with_child(pillar("Rim", [x, y + 0.2, z], d + 0.9, 0.4, [54, 62, 82], SMOOTH))
        .with_child(pillar("Nest", [x, y + 0.35, z], d, 0.7, tint, NEON).with_child(figure).with_child(with_behavior("enemy", &all)))
}

/// A pedestal with something to pick up.
fn stand(at: [f32; 3], tint: Rgb, look: &str, k: f32) -> [InstanceBuilder; 2] {
    let [x, y, z] = at;
    [
        pillar("Stand", [x, y + 0.5, z], 4.2, 1.0, [54, 62, 82], SMOOTH),
        pillar("Pad", [x, y + 1.05, z], 3.4, 0.3, tint, NEON)
            .with_child(if look == "Blaster" {
                // It is held with +Y forward and +Z up.
                let lying = Mat3::from_cols(Vec3::NEG_Z, Vec3::NEG_X, Vec3::Y);
                statue("Preview", &weapon_look(look), Vec3::new(x + 1.2, y + 2.3, z), rot(24.0, 0.0, -10.0) * lying, k * 1.35, 0.0)
            } else {
                statue("Preview", &weapon_look(look), Vec3::new(x, y + 2.2, z), rot(30.0, 0.0, 14.0), k, 0.0)
            }),
    ]
}

/// A pedestal that sells something for Robux: `goods` stands on it, and the
/// sign over it gets the price from Roblox once the game runs.
fn robux_stand(at: [f32; 3], name: &str, tint: Rgb, job: InstanceBuilder, goods: Vec<InstanceBuilder>) -> InstanceBuilder {
    let [x, y, z] = at;
    let pad = pillar("Pad", [x, y + 1.25, z], 4.4, 0.3, tint, NEON);
    let pad = goods.into_iter().fold(pad, |p, g| p.with_child(ghost(g)));
    model(name)
        .with_child(pillar("Foot", [x, y + 0.3, z], 6.0, 0.6, [54, 62, 82], SMOOTH))
        .with_child(pillar("Stand", [x, y + 0.85, z], 5.0, 0.5, [72, 82, 106], SMOOTH))
        .with_child(pad.with_child(label(&format!("{name}\nRobux"), 6.2)).with_child(job))
}

/// A coin standing on its edge, turned a little.
fn big_coin(at: Vec3, d: f32, yaw: f32) -> [InstanceBuilder; 2] {
    let m = rot(yaw, 0.0, 0.0) * rot(90.0, 0.0, 0.0);
    [solid("Look", CYL, at, Vec3::new(0.36, d, d), m, SUN, SMOOTH), solid("Look", CYL, at, Vec3::new(0.44, d * 0.62, d * 0.62), m, [255, 224, 130], SMOOTH)]
}

/// Builds a piece standing on the ground at `at`.
/// `tag` tells pairs apart (two teleporter pairs need four names).
pub fn build_piece(id: &str, at: [f32; 3], tag: u32) -> Option<InstanceBuilder> {
    let [x, y, z] = at;
    // Same spot, same tree; another spot, another tree.
    let mut r = Dice(((x * 13.0) as i32 as u32) ^ (((z * 29.0) as i32 as u32) << 7) | 1);
    let base = |c: Rgb, d: f32| pillar("Base", [x, y + 0.4, z], d, 0.8, c, SMOOTH);
    Some(match id {
        "coin" => super::templates::coin("Coin", [x, y + 2.2, z]),
        "lava" => block("Lava", [x, y + 0.4, z], [10.0, 0.8, 10.0], [255, 92, 40], NEON).with_child(with_behavior("damage_block", &[("InstantKill", Value::Bool(true))])),
        "checkpoint" => model("Checkpoint")
            .with_child(block("Pad", [x, y + 0.4, z], [8.0, 0.8, 8.0], MINT, SMOOTH).with_child(with_behavior("checkpoint", &[])))
            .with_child(block("Pole", [x - 3.4, y + 4.6, z - 3.4], [0.5, 8.4, 0.5], WHITE, METAL))
            .with_child(ghost(block("Flag", [x - 1.4, y + 7.4, z - 3.4], [3.6, 2.4, 0.3], MINT, NEON))),
        "finish" => model("Finish")
            .with_child(block("Zone", [x, y + 0.4, z], [10.0, 0.8, 10.0], SUN, NEON).with_child(with_behavior("win_zone", &[])))
            .with_child(block("PostL", [x - 5.4, y + 4.8, z], [0.9, 9.6, 0.9], WHITE, SMOOTH))
            .with_child(block("PostR", [x + 5.4, y + 4.8, z], [0.9, 9.6, 0.9], WHITE, SMOOTH))
            .with_child(sign(block("Banner", [x, y + 9.0, z], [11.7, 2.2, 0.6], COBALT, SMOOTH), "FINISH"))
            .with_child(pillar_of_light([x, y + 0.8, z], 7.0, 26.0, SUN)),
        "mover" => block("MovingPlatform", [x, y + 0.5, z], [8.0, 1.0, 8.0], PLUM, SMOOTH).with_child(with_behavior("moving_platform", &[])),
        "vanish" => clear(block("VanishingPlatform", [x, y + 0.5, z], [7.0, 1.0, 7.0], ORANGE, SMOOTH), 0.2).with_child(with_behavior("disappearing_platform", &[])),
        "spinner" => model("SpinningBar").with_child(base(INK, 5.0)).with_child(pillar("Hub", [x, y + 2.0, z], 2.4, 3.2, WHITE, SMOOTH)).with_child(
            block("Bar", [x, y + 2.6, z], [18.0, 1.0, 1.0], CORAL, NEON)
                .with_property("CanCollide", false)
                .with_child(with_behavior("rotating_object", &[("Speed", Value::Num(80.0))]))
                .with_child(with_behavior("damage_block", &[])),
        ),
        "jump-pad" => model("JumpPad")
            .with_child(base([54, 62, 82], 6.4))
            .with_child(pillar("Pad", [x, y + 0.9, z], 5.0, 0.5, SKY, NEON).with_child(with_behavior("jump_boost", &[("JumpPower", Value::Num(110.0)), ("Duration", Value::Num(3.0))]))),
        "speed-pad" => model("SpeedPad")
            .with_child(block("Frame", [x, y + 0.2, z], [6.6, 0.4, 10.6], [54, 62, 82], SMOOTH))
            .with_child(block("Pad", [x, y + 0.5, z], [5.6, 0.3, 9.6], SUN, NEON).with_child(with_behavior("speed_boost", &[]))),
        "teleporter" => {
            let (a, b) = (format!("Teleport{tag}A"), format!("Teleport{tag}B"));
            let mut m = model("Teleporters");
            for (name, to, dx, c) in [(&a, &b, -9.0f32, COBALT), (&b, &a, 9.0, PLUM)] {
                m = m
                    .with_child(pillar("Rim", [x + dx, y + 0.3, z], 7.0, 0.6, [54, 62, 82], SMOOTH))
                    .with_child(pillar(name, [x + dx, y + 0.7, z], 5.6, 0.4, c, NEON).with_child(with_behavior("teleporter", &[("Target", Value::Text(to.clone())), ("Cooldown", Value::Num(3.0))])))
                    .with_child(ghost(clear(pillar("Beam", [x + dx, y + 4.0, z], 5.0, 6.4, c, NEON), 0.75)));
            }
            m
        }
        "door" => model("Doorway")
            .with_child(block("Left", [x - 4.0, y + 5.0, z], [2.0, 10.0, 2.0], [170, 176, 190], CONCRETE))
            .with_child(block("Right", [x + 4.0, y + 5.0, z], [2.0, 10.0, 2.0], [170, 176, 190], CONCRETE))
            .with_child(block("Top", [x, y + 10.6, z], [10.0, 1.6, 2.0], [150, 156, 172], CONCRETE))
            .with_child(block("Door", [x, y + 4.9, z], [6.0, 9.8, 0.7], [176, 116, 72], PLANKS).with_child(with_behavior("door", &[]))),
        "upgrade" => pillar("UpgradePad", [x, y + 0.3, z], 8.0, 0.6, COBALT, NEON).with_child(with_behavior("upgrade_pad", &[])).with_child(label("Upgrade\n10 Coins", 4.0)),
        "save" => {
            let c = Vec3::new(x, y + 3.2, z);
            let bit = |name: &str, off: [f32; 3], size: [f32; 3], c2: Rgb| ghost(solid(name, BLOCK, c + Vec3::from(off), Vec3::from(size), Mat3::IDENTITY, c2, SMOOTH));
            solid("SaveProgress", BLOCK, c, Vec3::new(4.6, 4.6, 0.7), Mat3::IDENTITY, COBALT, SMOOTH)
                .with_property("CanCollide", false)
                .with_child(bit("Slide", [0.3, 1.45, 0.1], [2.6, 1.6, 0.75], [196, 204, 218]))
                .with_child(bit("Hole", [0.9, 1.45, 0.14], [0.6, 1.1, 0.78], INK))
                .with_child(bit("Paper", [0.0, -1.0, 0.1], [3.4, 2.2, 0.75], WHITE))
                .with_child(bit("Line1", [0.0, -0.6, 0.14], [2.5, 0.25, 0.78], [150, 160, 176]))
                .with_child(bit("Line2", [0.0, -1.2, 0.14], [2.5, 0.25, 0.78], [150, 160, 176]))
                .with_child(with_behavior("save_progress", &[]))
        }
        "rounds" => {
            let mut m = model("Round lobby")
                .with_child(pillar("Rim", [x, y + 0.25, z], 20.0, 0.5, [54, 62, 82], SMOOTH))
                .with_child(pillar("Lobby", [x, y + 0.45, z], 18.6, 0.9, COBALT, SMOOTH).with_child(with_behavior("rounds", &[])))
                .with_child(ghost(pillar("Ring", [x, y + 0.5, z], 12.0, 0.9, SKY, NEON)))
                .with_child(ghost(pillar("Middle", [x, y + 0.52, z], 10.8, 0.9, COBALT, SMOOTH)))
                .with_child(sign(block("Banner", [x, y + 8.6, z - 8.6], [13.0, 2.4, 0.6], INK, SMOOTH), "LOBBY"));
            for sx in [-1.0f32, 1.0] {
                m = m.with_child(block("Post", [x + sx * 6.0, y + 4.6, z - 8.6], [0.8, 9.2, 0.8], WHITE, SMOOTH));
            }
            m
        }
        "round-arena" => {
            let mut m = model("Falling arena").with_child(block("Lava", [x, y + 0.4, z], [42.0, 0.8, 42.0], [255, 92, 40], NEON).with_child(with_behavior("damage_block", &[("InstantKill", Value::Bool(true))])));
            for i in 0..5i32 {
                for k in 0..5i32 {
                    let start = (i - 2).abs() + (k - 2).abs() == 2 && i != 2 && k != 2;
                    let c = if start { MINT } else if (i + k) % 2 == 0 { ORANGE } else { SUN };
                    let at = [x + (i - 2) as f32 * 8.2, y + 9.0, z + (k - 2) as f32 * 8.2];
                    let job = with_behavior("disappearing_platform", &[("VisibleTime", Value::Num(if start { 2.0 } else { 0.8 })), ("HiddenTime", Value::Num(6.0))]);
                    m = m.with_child(block(if start { "Round start" } else { "Tile" }, at, [7.6, 1.0, 7.6], c, SMOOTH).with_child(job));
                }
            }
            for (sx, sz) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                m = m.with_child(block("Pillar", [x + sx * 20.4, y + 5.0, z + sz * 20.4], [1.2, 10.0, 1.2], INK, SMOOTH));
            }
            m
        }
        "round-start" => model("Round start")
            .with_child(block("Rim", [x, y + 0.2, z], [8.0, 0.4, 8.0], [54, 62, 82], SMOOTH))
            .with_child(block("Round start", [x, y + 0.35, z], [7.0, 0.7, 7.0], MINT, SMOOTH))
            .with_child(ghost(turned("Mark", [x, y + 0.42, z], [2.6, 0.66, 2.6], 45.0, WHITE, NEON))),
        "round-goal" => model("Round goal")
            .with_child(block("Round goal", [x, y + 0.4, z], [10.0, 0.8, 10.0], PLUM, NEON))
            .with_child(block("PostL", [x - 5.4, y + 4.8, z], [0.9, 9.6, 0.9], WHITE, SMOOTH))
            .with_child(block("PostR", [x + 5.4, y + 4.8, z], [0.9, 9.6, 0.9], WHITE, SMOOTH))
            .with_child(sign(block("Banner", [x, y + 9.0, z], [11.7, 2.2, 0.6], PLUM, SMOOTH), "GOAL"))
            .with_child(pillar_of_light([x, y + 0.8, z], 7.0, 22.0, PLUM)),
        "pass-speed" => {
            let (c, m) = (Vec3::new(x, y + 3.0, z), rot(-58.0, 0.0, 14.0));
            let bit = |off: [f32; 3], size: [f32; 3], c2: Rgb, mat: u32| solid("Look", BLOCK, c + m * Vec3::from(off), Vec3::from(size), m, c2, mat);
            let goods = vec![
                bit([0.0, -0.8, 0.0], [1.5, 0.4, 3.6], WHITE, SMOOTH),
                bit([0.0, -0.2, 0.7], [1.3, 0.9, 2.0], CORAL, SMOOTH),
                bit([0.0, -0.35, -0.9], [1.3, 0.6, 1.4], CORAL, SMOOTH),
                bit([0.0, 0.6, 1.1], [1.2, 0.9, 1.1], CORAL, SMOOTH),
                bit([0.75, 0.3, 1.0], [0.2, 0.35, 1.7], SUN, NEON),
                bit([0.75, 0.75, 1.2], [0.2, 0.35, 1.3], SUN, NEON),
            ];
            let job = with_behavior("game_pass", &[("Gives", Value::Text("Speed shoes".into())), ("PassName", Value::Text("Speed pass".into()))]);
            robux_stand(at, "Speed pass", CORAL, job, goods)
        }
        "pass-coins" => {
            let mut goods: Vec<_> = big_coin(Vec3::new(x - 0.75, y + 2.9, z), 2.5, 24.0).into();
            goods.extend(big_coin(Vec3::new(x + 0.9, y + 3.5, z - 0.5), 2.5, 24.0));
            let job = with_behavior("game_pass", &[("Gives", Value::Text("Double coins".into()))]);
            robux_stand(at, "Double coins", SUN, job, goods)
        }
        "vip-door" => model("VIP door")
            .with_child(block("Left", [x - 4.2, y + 5.2, z], [2.0, 10.4, 2.4], INK, SMOOTH))
            .with_child(block("Right", [x + 4.2, y + 5.2, z], [2.0, 10.4, 2.4], INK, SMOOTH))
            .with_child(sign(block("Top", [x, y + 11.2, z], [10.4, 2.0, 2.4], SUN, SMOOTH), "VIP"))
            .with_child(
                block("VIP door", [x, y + 5.1, z], [6.4, 10.2, 0.8], PLUM, SMOOTH)
                    .with_child(ghost(block("StripeL", [x - 1.6, y + 5.1, z], [0.4, 10.0, 0.9], SUN, SMOOTH)))
                    .with_child(ghost(block("StripeR", [x + 1.6, y + 5.1, z], [0.4, 10.0, 0.9], SUN, SMOOTH)))
                    .with_child(label("VIP door\nRobux", 0.0).with_property("StudsOffsetWorldSpace", Vector3::new(0.0, 0.6, 1.4)))
                    .with_child(with_behavior("game_pass", &[("Gives", Value::Text("VIP door".into()))])),
            ),
        "coin-pack" => {
            let mut goods = Vec::new();
            for (dx, dz, n) in [(-0.9f32, 0.3f32, 3), (0.9, 0.4, 5), (0.0, -0.9, 7)] {
                for i in 0..n {
                    let c = if i % 2 == 0 { SUN } else { [255, 224, 130] };
                    goods.push(pillar("Look", [x + dx, y + 1.6 + i as f32 * 0.36, z + dz], 1.7, 0.34, c, SMOOTH));
                }
            }
            robux_stand(at, "500 Coins", MINT, with_behavior("robux_item", &[]), goods)
        }
        "skip-stage" => {
            let mut goods = Vec::new();
            let m = rot(30.0, 0.0, 0.0);
            for dx in [-1.0f32, 0.8] {
                for k in [-1.0f32, 1.0] {
                    goods.push(solid("Look", BLOCK, Vec3::new(x, y + 3.4 + k * 0.62, z) + m * Vec3::new(dx, 0.0, 0.0), Vec3::new(0.46, 2.1, 0.46), m * rot(0.0, 0.0, k * 42.0), WHITE, NEON));
                }
            }
            robux_stand(at, "Skip a stage", COBALT, with_behavior("robux_item", &[("Gives", Value::Text("Skip a stage".into()))]), goods)
        }
        "tip-jar" => {
            let mut goods = vec![
                clear(pillar("Look", [x, y + 2.8, z], 2.6, 2.6, [200, 226, 255], SMOOTH), 0.55),
                pillar("Look", [x, y + 4.2, z], 2.9, 0.3, WHITE, SMOOTH),
                pillar("Look", [x, y + 2.1, z], 2.2, 1.1, SUN, SMOOTH),
            ];
            goods.extend(big_coin(Vec3::new(x + 0.2, y + 4.9, z), 1.5, 30.0));
            robux_stand(at, "Leave a tip", CORAL, with_behavior("robux_item", &[("Gives", Value::Text("Nothing, it's a tip".into()))]), goods)
        }
        "villager" => person("Mira", at, "Villager", &[]),
        "quest" => person(
            "Orin",
            at,
            "Wizard",
            &[
                ("Hello", Value::Text("Welcome, traveler. I need someone brave.".into())),
                ("Answer1", Value::Text("A wizard. The best one in this valley.".into())),
                ("Quest", Value::Text("Collect".into())),
                ("QuestText", Value::Text("My spell needs 10 coins. Could you collect them for me?".into())),
                ("NameHeight", Value::Num(6.0)),
            ],
        ),
        "dog" => pet_stand(at, "Dog", 25.0, CORAL),
        "cat" => pet_stand(at, "Cat", 25.0, PLUM),
        "dragon" => pet_stand(at, "Dragon", 200.0, ORANGE),
        "robot-pet" => pet_stand(at, "Robot", 100.0, SKY),
        "slimes" => nest("Slimes", at, "Slime", 1.0, [60, 150, 84], &[]),
        "zombies" => nest("Zombies", at, "Zombie", 1.0, [86, 110, 70], &[("Health", Value::Num(80.0)), ("Damage", Value::Num(15.0)), ("Speed", Value::Num(9.0))]),
        "robots" => nest("Robots", at, "Robot", 1.0, [70, 110, 170], &[("Health", Value::Num(120.0)), ("Damage", Value::Num(20.0)), ("Count", Value::Num(1.0)), ("Reward", Value::Num(10.0))]),
        "ghosts" => nest("Ghosts", at, "Ghost", 1.0, [126, 104, 190], &[("Health", Value::Num(40.0)), ("Speed", Value::Num(15.0)), ("Sight", Value::Num(60.0))]),
        "boss" => nest(
            "Boss",
            at,
            "Robot",
            2.6,
            CORAL,
            &[
                ("Count", Value::Num(1.0)),
                ("Size", Value::Num(2.6)),
                ("Health", Value::Num(600.0)),
                ("Damage", Value::Num(30.0)),
                ("Speed", Value::Num(9.0)),
                ("Area", Value::Num(4.0)),
                ("Reward", Value::Num(100.0)),
                ("RespawnTime", Value::Num(60.0)),
            ],
        ),
        "waves" => {
            let mut m = model("EnemyWaves")
                .with_child(pillar("Rim", [x, y + 0.2, z], 14.0, 0.4, [54, 62, 82], SMOOTH))
                .with_child(pillar("Start", [x, y + 0.35, z], 12.4, 0.7, CORAL, NEON).with_child(with_behavior("enemy_waves", &[])))
                .with_child(ghost(pillar("Middle", [x, y + 0.45, z], 8.0, 0.7, [54, 62, 82], SMOOTH)));
            for i in 0..2 {
                let a = 45.0 + i as f32 * 90.0;
                m = m.with_child(ghost(solid("Cross", BLOCK, Vec3::new(x, y + 0.7, z), Vec3::new(6.6, 0.4, 1.1), rot(a, 0.0, 0.0), WHITE, NEON)));
            }
            for (sx, sz) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                m = m
                    .with_child(block("Post", [x + sx * 6.2, y + 2.6, z + sz * 6.2], [0.8, 5.2, 0.8], INK, SMOOTH))
                    .with_child(ghost(ball("Torch", [x + sx * 6.2, y + 5.7, z + sz * 6.2], 1.3, SUN, NEON)));
            }
            m
        }
        "sword" | "hammer" | "blaster" => {
            let (kind, tint, damage) = match id {
                "sword" => ("Sword", COBALT, 25.0),
                "hammer" => ("Hammer", ORANGE, 40.0),
                _ => ("Blaster", SKY, 15.0),
            };
            let [base, pad] = stand(at, tint, kind, 1.0);
            model(kind).with_child(base).with_child(pad.with_child(with_behavior("weapon", &[("Weapon", Value::Text(kind.into())), ("Damage", Value::Num(damage))])))
        }
        "health" => {
            let cross = |name: &str, size: [f32; 3]| ghost(block(name, [x, y + 2.0, z], size, WHITE, NEON));
            block("HealthPack", [x, y + 2.0, z], [2.6, 2.6, 2.6], [232, 64, 84], SMOOTH)
                .with_property("CanCollide", false)
                .with_child(cross("Cross1", [1.7, 0.55, 2.75]))
                .with_child(cross("Cross2", [0.55, 1.7, 2.75]))
                .with_child(cross("Cross3", [2.75, 0.55, 1.7]))
                .with_child(cross("Cross4", [2.75, 1.7, 0.55]))
                .with_child(with_behavior("health_pack", &[]))
        }
        "shop" => {
            let mut m = model("Shop")
                .with_child(block("Floor", [x, y + 0.2, z], [17.0, 0.4, 8.0], [92, 100, 122], SMOOTH))
                .with_child(block("Back", [x, y + 4.0, z - 3.0], [16.0, 7.2, 0.6], [176, 124, 80], PLANKS));
            for sx in [-1.0f32, 1.0] {
                for sz in [-3.0f32, 3.0] {
                    m = m.with_child(block("Post", [x + sx * 7.9, y + if sz > 0.0 { 4.4 } else { 4.8 }, z + sz - 0.4], [0.6, if sz > 0.0 { 8.4 } else { 9.2 }, 0.6], [122, 82, 52], PLANKS));
                }
            }
            for i in 0..8 {
                let c = if i % 2 == 0 { CORAL } else { WHITE };
                m = m.with_child(solid("Awning", BLOCK, Vec3::new(x - 7.35 + i as f32 * 2.1, y + 9.1, z - 0.5), Vec3::new(2.1, 0.35, 7.4), rot(0.0, 8.0, 0.0), c, SMOOTH));
            }
            for (i, (item, look, k, price, power, tint)) in
                [("Sword", "Sword", 0.72, 25.0, 35.0, COBALT), ("Shield", "Shield", 0.9, 40.0, 50.0, MINT), ("Health potion", "Potion", 0.8, 10.0, 60.0, CORAL)].into_iter().enumerate()
            {
                let sx = x - 5.2 + i as f32 * 5.2;
                let at = Vec3::new(sx, y + 3.3, z + 2.1);
                m = m.with_child(block("Counter", [sx, y + 1.4, z + 2.1], [3.6, 2.4, 2.6], [122, 82, 52], PLANKS)).with_child(
                    block(&format!("{item} stand"), [sx, y + 2.75, z + 2.1], [3.2, 0.3, 2.2], tint, NEON)
                        .with_child(statue("Goods", &weapon_look(look), at, rot(0.0, 0.0, if i == 0 { 24.0 } else { 0.0 }), k, 0.0))
                        // The price board, on the front of the counter.
                        .with_child(
                            label(&format!("{item}\n{price} Coins"), 0.0)
                                .with_property("Size", UDim2::new(UDim::new(4.6, 0), UDim::new(1.7, 0)))
                                .with_property("StudsOffsetWorldSpace", Vector3::new(0.0, -1.25, 1.7)),
                        )
                        .with_child(with_behavior("shop_item", &[("Item", Value::Text(item.into())), ("Price", Value::Num(price)), ("Strength", Value::Num(power))])),
                );
            }
            m
        }
        "music" => {
            let mut m = model("Music").with_child(block("Speaker", [x, y + 2.8, z], [4.2, 5.6, 3.0], [62, 70, 92], SMOOTH).with_child(with_behavior("music", &[])));
            for (h, d, c) in [(1.9, 2.9f32, PLUM), (4.4, 1.7, SKY)] {
                m = m
                    .with_child(ghost(solid("Ring", CYL, Vec3::new(x, y + h, z + 1.5), Vec3::new(0.3, d, d), rot(90.0, 0.0, 0.0), c, NEON)))
                    .with_child(ghost(solid("Cone", CYL, Vec3::new(x, y + h, z + 1.55), Vec3::new(0.35, d * 0.72, d * 0.72), rot(90.0, 0.0, 0.0), [54, 62, 82], SMOOTH)));
            }
            m
        }
        "tree" => tree(&mut r, at, 1.0, false),
        "pine" => tree(&mut r, at, 1.1, true),
        "rock" => model("Rocks")
            .with_child(rock(&mut r, at, 6.0))
            .with_child(rock(&mut r, [x + 3.6, y, z + 1.8], 3.4))
            .with_child(rock(&mut r, [x - 2.4, y, z + 3.4], 2.4)),
        "house" => house(at, 0.0, [232, 214, 188]),
        "palm" => palm(&mut r, at, 0.9),
        "lamp" => model("StreetLamp")
            .with_child(base(INK, 2.4))
            .with_child(pillar("Post", [x, y + 6.0, z], 0.6, 11.0, INK, METAL))
            .with_child(block("Arm", [x + 1.0, y + 11.4, z], [2.6, 0.4, 0.4], INK, METAL))
            .with_child(ghost(ball("Bulb", [x + 2.0, y + 10.6, z], 1.5, [255, 230, 176], NEON)).with_child(lamp([255, 214, 150], 26.0, 2.0))),
        "tent" => {
            let mut m = model("Tent");
            for b in tent([x, y, z], 0.0, CORAL) {
                m = m.with_child(b);
            }
            m
        }
        "cloud" => cloud(&mut r, [x, y + 34.0, z], 18.0),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_piece_builds_and_gameplay_pieces_do_something() {
        for p in &PIECES {
            let b = build_piece(p.id, [4.0, 0.0, 9.0], 1).unwrap_or_else(|| panic!("{}", p.id));
            let dom = WeakDom::new(InstanceBuilder::new("Folder").with_child(b));
            assert!(dom.descendants().any(|i| doc::is_a(i.class.as_str(), "BasePart")), "{}", p.id);
            let works = dom.descendants().any(|i| i.class == "Script");
            assert_eq!(works, p.group != PieceGroup::Scenery && !matches!(p.id, "round-start" | "round-goal"), "{}", p.id);
        }
        assert!(build_piece("nothing", [0.0; 3], 1).is_none());
        for b in super::super::behaviors::all() {
            assert!(rustudio_engine::ti::has(b.icon), "{}: no icon {}", b.id, b.icon);
        }
        // RUSH_TEMPLATE_OUT also gets each piece alone on a baseplate, for its picture.
        if let Some(dir) = std::env::var_os("RUSH_TEMPLATE_OUT").map(std::path::PathBuf::from) {
            use rustudio_render::render::MeshKind;
            let shape = |mesh: MeshKind| {
                let (class, kind, h) = match mesh {
                    MeshKind::Block => ("Part", 1, 4.0),
                    MeshKind::Ball => ("Part", 0, 4.6),
                    MeshKind::Cylinder => ("Part", 2, 4.0),
                    MeshKind::Wedge => ("WedgePart", 1, 4.0),
                    MeshKind::CornerWedge => ("CornerWedgePart", 1, 4.0),
                };
                let size = if h > 4.0 { Vec3::splat(h) } else { Vec3::new(5.0, h, 5.0) };
                doc::new_part("Shape", kind, Vec3::new(0.0, h * 0.5, 0.0), size, [86, 140, 255]).with_class(class).with_property("Material", Enum::from_u32(SMOOTH))
            };
            let shapes = [("block", MeshKind::Block), ("ball", MeshKind::Ball), ("cylinder", MeshKind::Cylinder), ("wedge", MeshKind::Wedge), ("corner", MeshKind::CornerWedge)];
            let mut all: Vec<(String, InstanceBuilder, [f32; 3], Rgb)> = shapes.into_iter().map(|(n, m)| (format!("shape-{n}"), shape(m), [5.0, 4.4, 5.0], [226, 230, 240])).collect();
            let pad = |t: f32, h: f32, c: Rgb| block("Spawn", [0.0, h, 0.0], [t, 0.8, t], c, SMOOTH);
            all.push(("shape-spawn".into(), model("Spawn").with_child(pad(8.0, 0.4, WHITE)).with_child(pad(5.0, 0.5, COBALT)).with_child(pad(3.4, 0.55, WHITE)), [8.0, 1.0, 8.0], [226, 230, 240]));
            for p in &PIECES {
                let ground = if p.id == "cloud" { [104, 178, 240] } else if p.group != PieceGroup::Scenery { [52, 62, 98] } else { [134, 206, 120] };
                all.push((p.id.to_string(), build_piece(p.id, [0.0, 0.0, 0.0], 1).unwrap(), p.size, ground));
            }
            for (id, b, size, ground) in all {
                let mut dom = crate::start_page::templates::builtin(crate::start_page::templates::DEFAULT_PLACE_ID).unwrap();
                floor(&mut dom, [2048.0, 2048.0], ground, SMOOTH);
                spawn(&mut dom, [0.0, -40.0, 0.0], 0.0, 4.0, None);
                put(&mut dom, b);
                mood(&mut dom, DAY);
                let s = Vec3::from(size);
                let lift = if id == "cloud" { 34.0 } else { 0.0 };
                let d = s.length().max(5.0) * 0.92;
                camera(&mut dom, [d * 0.52, lift + s.y * 0.5 + d * 0.66, d * 0.80], [0.0, lift + s.y * 0.42, 0.0]);
                let d = rustudio_core::doc::Document::from_template_dom(dom, id.clone());
                std::fs::write(dir.join(format!("piece-{id}.rbxl")), picture_copy(&d)).unwrap();
            }
            // Every gameplay piece side by side, to try them all in Play.
            let mut dom = crate::start_page::templates::builtin(crate::start_page::templates::DEFAULT_PLACE_ID).unwrap();
            floor(&mut dom, [2048.0, 2048.0], [134, 206, 120], SMOOTH);
            spawn(&mut dom, [0.0, 0.2, 60.0], 0.0, 4.0, None);
            for (i, p) in PIECES.iter().filter(|p| !matches!(p.group, PieceGroup::Scenery | PieceGroup::Rounds | PieceGroup::Robux)).enumerate() {
                put(&mut dom, folder(&format!("P_{}", p.id)).with_child(build_piece(p.id, [i as f32 * 40.0, 0.0, 0.0], 7).unwrap()));
            }
            put(&mut dom, block("Button", [0.0, 0.5, -60.0], [4.0, 1.0, 4.0], CORAL, NEON).with_child(with_behavior("button", &[("ResetTime", Value::Num(2.0))])));
            put(&mut dom, block("ButtonTarget", [20.0, 5.0, -60.0], [4.0, 10.0, 4.0], COBALT, SMOOTH));
            put(&mut dom, block("SpawnPoint", [60.0, 0.5, -60.0], [6.0, 1.0, 6.0], WHITE, SMOOTH).with_child(with_behavior("spawn_point", &[])));
            let d = rustudio_core::doc::Document::from_template_dom(dom, "pieces".into());
            // A fighting game made of nothing but pieces.
            let mut f = crate::start_page::templates::builtin(crate::start_page::templates::DEFAULT_PLACE_ID).unwrap();
            floor(&mut f, [2048.0, 2048.0], [134, 206, 120], SMOOTH);
            spawn(&mut f, [0.0, 0.2, 46.0], 0.0, 6.0, None);
            let game: [(&str, [f32; 3]); 16] = [
                ("waves", [0.0, 0.0, 0.0]), ("shop", [0.0, 0.0, 30.0]), ("sword", [-14.0, 0.0, 34.0]), ("blaster", [14.0, 0.0, 34.0]), ("hammer", [20.0, 0.0, 34.0]),
                ("slimes", [-40.0, 0.0, 6.0]), ("ghosts", [40.0, 0.0, 6.0]), ("robots", [44.0, 0.0, -30.0]), ("zombies", [-44.0, 0.0, -30.0]), ("boss", [0.0, 0.0, -60.0]),
                ("health", [-12.0, 0.0, 14.0]), ("music", [-22.0, 0.0, 34.0]), ("tree", [-30.0, 0.0, 26.0]), ("pine", [30.0, 0.0, 24.0]), ("house", [-34.0, 0.0, 48.0]), ("rock", [22.0, 0.0, -14.0]),
            ];
            for (i, (id, at)) in game.into_iter().enumerate() {
                put(&mut f, folder(&format!("F_{id}")).with_child(build_piece(id, at, i as u32).unwrap()));
            }
            mood(&mut f, DAY);
            camera(&mut f, [26.0, 24.0, 58.0], [-2.0, 0.0, 4.0]);
            // A whole game in rounds, and one with everything that sells for Robux.
            let rounds: &[(&str, [f32; 3])] = &[("rounds", [0.0, 0.0, 40.0]), ("round-arena", [0.0, 0.0, 0.0]), ("round-start", [60.0, 0.0, 20.0]), ("round-goal", [60.0, 0.0, -40.0]), ("coin", [60.0, 0.0, 0.0])];
            let robux: &[(&str, [f32; 3])] = &[
                ("pass-speed", [-20.0, 0.0, 10.0]), ("pass-coins", [-10.0, 0.0, 10.0]), ("coin-pack", [0.0, 0.0, 10.0]), ("skip-stage", [10.0, 0.0, 10.0]), ("tip-jar", [20.0, 0.0, 10.0]),
                ("vip-door", [0.0, 0.0, -10.0]), ("save", [-30.0, 0.0, 10.0]), ("checkpoint", [40.0, 0.0, 0.0]), ("coin", [30.0, 0.0, 10.0]),
            ];
            for (name, list) in [("rounds", rounds), ("robux", robux)] {
                let mut v = crate::start_page::templates::builtin(crate::start_page::templates::DEFAULT_PLACE_ID).unwrap();
                floor(&mut v, [2048.0, 2048.0], [134, 206, 120], SMOOTH);
                spawn(&mut v, [0.0, 0.2, 60.0], 0.0, 6.0, None);
                for (i, (id, at)) in list.iter().enumerate() {
                    put(&mut v, folder(&format!("P_{id}")).with_child(build_piece(id, *at, i as u32).unwrap()));
                }
                mood(&mut v, DAY);
                camera(&mut v, [20.0, 26.0, 62.0], [0.0, 2.0, 10.0]);
                let v = rustudio_core::doc::Document::from_template_dom(v, name.into());
                std::fs::write(dir.join(format!("{name}.rbxl")), v.encode_all(false).unwrap()).unwrap();
            }
            // Everyone and every pet, with something to do for them.
            let mut v = crate::start_page::templates::builtin(crate::start_page::templates::DEFAULT_PLACE_ID).unwrap();
            floor(&mut v, [2048.0, 2048.0], [134, 206, 120], SMOOTH);
            spawn(&mut v, [0.0, 0.2, 40.0], 0.0, 6.0, None);
            let village: [(&str, [f32; 3]); 14] = [
                ("villager", [-6.0, 0.0, 26.0]), ("quest", [6.0, 0.0, 26.0]), ("dog", [-14.0, 0.0, 14.0]), ("cat", [-22.0, 0.0, 14.0]), ("dragon", [14.0, 0.0, 14.0]), ("robot-pet", [22.0, 0.0, 14.0]),
                ("save", [-20.0, 0.0, 34.0]), ("shop", [0.0, 0.0, 4.0]), ("checkpoint", [40.0, 0.0, 0.0]), ("upgrade", [40.0, 0.0, 20.0]), ("house", [-34.0, 0.0, -6.0]), ("house", [34.0, 0.0, -14.0]),
                ("tree", [-16.0, 0.0, -14.0]), ("pine", [14.0, 0.0, -18.0]),
            ];
            for (i, (id, at)) in village.into_iter().enumerate() {
                put(&mut v, folder(&format!("V_{id}{i}")).with_child(build_piece(id, at, i as u32).unwrap()));
            }
            for i in 0..12 {
                put(&mut v, super::super::templates::coin("Coin", [-18.0 + i as f32 * 3.0, 2.2, 50.0]));
            }
            put(&mut v, block("Old Well", [0.0, 1.0, -40.0], [6.0, 2.0, 6.0], [150, 156, 172], CONCRETE));
            mood(&mut v, DAY);
            camera(&mut v, [16.0, 14.0, 48.0], [-2.0, 2.0, 14.0]);
            let v = rustudio_core::doc::Document::from_template_dom(v, "village".into());
            std::fs::write(dir.join("village.rbxl"), v.encode_all(false).unwrap()).unwrap();
            // Every screen to start from, with a pad that opens the shop.
            let mut g = crate::start_page::templates::builtin(crate::start_page::templates::DEFAULT_PLACE_ID).unwrap();
            put(&mut g, block("Shop pad", [0.0, 0.6, -30.0], [8.0, 1.0, 8.0], COBALT, SMOOTH).with_child(with_behavior("open_screen", &[])));
            put(&mut g, block("Island", [80.0, 6.0, 0.0], [20.0, 1.0, 20.0], MINT, SMOOTH));
            let mut g = rustudio_core::doc::Document::from_template_dom(g, "screens".into());
            for (start, _, _) in super::super::screens::STARTS {
                super::super::screens::add_start(&mut g, start).unwrap();
            }
            std::fs::write(dir.join("screens.rbxl"), g.encode_all(false).unwrap()).unwrap();
            let f = rustudio_core::doc::Document::from_template_dom(f, "fight".into());
            std::fs::write(dir.join("fight.rbxl"), f.encode_all(false).unwrap()).unwrap();
            std::fs::write(dir.join("pieces.rbxl"), d.encode_all(false).unwrap()).unwrap();
        }
    }

    #[test]
    fn teleporters_point_at_each_other() {
        let dom = WeakDom::new(InstanceBuilder::new("Folder").with_child(build_piece("teleporter", [0.0; 3], 1).unwrap()));
        let names: Vec<String> = dom.descendants().filter(|i| i.name.starts_with("Teleport") && i.class == "Part").map(|i| i.name.clone()).collect();
        assert_eq!(names.len(), 2);
        for i in dom.descendants().filter(|i| i.class == "Script") {
            let Some(Variant::Attributes(a)) = i.properties.get(&ustr("Attributes")) else { panic!() };
            let to = super::super::behaviors::attr_string(a.get("Target").unwrap()).unwrap();
            let own = &dom.get_by_ref(i.parent()).unwrap().name;
            assert!(names.contains(&to) && &to != own);
        }
    }

    #[test]
    fn the_oval_closes() {
        let (a, _) = oval(0.0);
        let (b, _) = oval(0.999_99);
        assert!((a - b).length() < 0.2, "{a} {b}");
        for i in 0..200 {
            let (p, _) = oval(i as f32 / 200.0);
            let (q, _) = oval((i + 1) as f32 / 200.0);
            assert!((p - q).length() < 4.0, "no jumps at {i}");
        }
    }
}
