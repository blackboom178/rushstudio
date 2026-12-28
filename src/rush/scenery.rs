//! What the template worlds are furnished with: ground that rolls, trees,
//! rocks, houses, fences and lamps, all of ordinary parts and smooth terrain.
//!
//! Looks come from Roblox's own materials (brick, planks, leaves, slate), so
//! a published game shows Roblox's textures and nothing has to be uploaded.
//! Part counts matter here: these stand around by the dozen on slow phones.

use glam::{Mat3, Vec3};
use rbx_dom_weak::types::{BinaryString, Color3uint8, MaterialColors, TerrainMaterials, Variant};
use rbx_dom_weak::{InstanceBuilder, WeakDom};

use super::templates::model;
use super::worlds::*;

pub const BRICK: u32 = 848;
pub const COBBLE: u32 = 880;
pub const LEAFY: u32 = 1284;
pub const PLASTER: u32 = 2310;
pub const SHINGLES: u32 = 2308;
pub const CLAY: u32 = 2307;
pub const PAVING: u32 = 836;
pub const ASPHALT: u32 = 1376;
pub const ROCK: u32 = 896;
pub const GROUND: u32 = 1360;
pub const MARBLE: u32 = 784;
pub const TREAD: u32 = 1056;
pub const RUST: u32 = 1040;
pub const FABRIC: u32 = 1312;
pub const SNOW: u32 = 1328;
pub const ICE: u32 = 1536;
pub const BASALT: u32 = 788;
pub const PEBBLE: u32 = 864;
pub const TILES: u32 = 2306;
pub const SANDSTONE: u32 = 912;
pub const LIMESTONE: u32 = 820;
pub const LAVA: u32 = 804;
pub const RUBBER: u32 = 2311;
pub const CORNER: u32 = 4;

pub const TIMBER: Rgb = [142, 100, 68];
pub const DARK_TIMBER: Rgb = [104, 72, 50];
pub const STONE: Rgb = [178, 180, 190];
pub const IRON: Rgb = [62, 66, 78];
pub const WARM: Rgb = [255, 214, 150];

// ── Ground ──────────────────────────────────────────────────────────────────

fn hash(x: i32, z: i32, seed: u32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x9E37_79B1) ^ (z as u32).wrapping_mul(0x85EB_CA77) ^ seed.wrapping_mul(0xC2B2_AE3D);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 13;
    (h >> 8) as f32 / (1u32 << 24) as f32
}

/// Smooth noise, −1..1, a bump about every `step` studs.
pub fn bumps(x: f32, z: f32, step: f32, seed: u32) -> f32 {
    let (x, z) = (x / step, z / step);
    let (ix, iz) = (x.floor(), z.floor());
    let s = |t: f32| t * t * (3.0 - 2.0 * t);
    let (fx, fz) = (s(x - ix), s(z - iz));
    let at = |dx: i32, dz: i32| hash(ix as i32 + dx, iz as i32 + dz, seed);
    let (a, b) = (at(0, 0) + (at(1, 0) - at(0, 0)) * fx, at(0, 1) + (at(1, 1) - at(0, 1)) * fx);
    (a + (b - a) * fz) * 2.0 - 1.0
}

pub fn ease(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// How far (x, z) lies outside a rectangle around `c`, in studs.
pub fn outside(x: f32, z: f32, c: [f32; 2], half: [f32; 2]) -> f32 {
    let (dx, dz) = (((x - c[0]).abs() - half[0]).max(0.0), ((z - c[1]).abs() - half[1]).max(0.0));
    dx.hypot(dz)
}

/// Smooth terrain instead of a flat slab. `height` gives the top in studs and
/// `paint` the material there from (x, z, height, slope over 4 studs).
pub struct Land<'a> {
    /// Half its size in cells of 4 studs, across and deep, and its middle.
    pub half: [i32; 2],
    pub middle: [i32; 2],
    pub height: &'a dyn Fn(f32, f32) -> f32,
    pub paint: &'a dyn Fn(f32, f32, f32, f32) -> &'static str,
    /// Water up to this height, in cells.
    pub sea: Option<i32>,
    pub colors: &'a [(TerrainMaterials, Rgb)],
    /// Blades of grass on the grass.
    pub blades: bool,
}

impl Land<'_> {
    pub fn lay(&self, dom: &mut WeakDom) {
        use rustudio_core::terrain::{material_index, Voxels, WATER};
        no_floor(dom);
        let mut v = Voxels::empty();
        let mut cells = Vec::new();
        for cx in self.middle[0] - self.half[0]..self.middle[0] + self.half[0] {
            for cz in self.middle[1] - self.half[1]..self.middle[1] + self.half[1] {
                let (x, z) = (cx as f32 * 4.0 + 2.0, cz as f32 * 4.0 + 2.0);
                let h = (self.height)(x, z);
                let slope = ((self.height)(x + 4.0, z) - h).abs().max(((self.height)(x, z + 4.0) - h).abs());
                let top = material_index((self.paint)(x, z, h, slope)).unwrap_or(2);
                // Ground reaches from the middle of its topmost cell up by that
                // cell's share of 4 studs, so half a cell comes off first.
                let solid = h - 2.0;
                let bed = (solid / 4.0).floor() as i32;
                // Two cells of ground below the top are enough to stand on,
                // more where it is steep, so no hole shows from the side.
                let deep = 2 + (slope / 4.0) as i32;
                for cy in (bed - deep).max(-6)..=bed {
                    let fill = ((solid - cy as f32 * 4.0) / 4.0).clamp(0.0, 1.0);
                    if fill > 0.02 {
                        cells.push(([cx, cy, cz], top, fill));
                    }
                }
                if let Some(sea) = self.sea {
                    for cy in bed..sea {
                        if solid < cy as f32 * 4.0 + 0.1 {
                            cells.push(([cx, cy, cz], WATER, 1.0));
                        }
                    }
                }
            }
        }
        v.set_many(cells);
        let mut palette = MaterialColors::new();
        for (m, c) in self.colors {
            palette.set_color(*m, Color3uint8::new(c[0], c[1], c[2]));
        }
        let t = find(dom, "Terrain");
        set(
            dom,
            t,
            &[
                ("SmoothGrid", Variant::BinaryString(BinaryString::from(v.encode()))),
                ("MaterialColors", Variant::MaterialColors(palette)),
                ("Decoration", self.blades.into()),
                ("WaterColor", rgb([28, 128, 178]).into()),
                ("WaterTransparency", 0.4f32.into()),
                ("WaterWaveSize", 0.12f32.into()),
                ("WaterReflectance", 0.6f32.into()),
            ],
        );
    }
}

/// Greens and browns that suit a sunny day.
pub const MEADOW: [(TerrainMaterials, Rgb); 9] = [
    (TerrainMaterials::Grass, [112, 168, 74]),
    (TerrainMaterials::LeafyGrass, [92, 150, 66]),
    (TerrainMaterials::Sand, [232, 208, 156]),
    (TerrainMaterials::Rock, [168, 164, 168]),
    (TerrainMaterials::Ground, [184, 152, 110]),
    (TerrainMaterials::Snow, [238, 244, 252]),
    (TerrainMaterials::Mud, [116, 92, 68]),
    (TerrainMaterials::Slate, [128, 130, 140]),
    (TerrainMaterials::Sandstone, [206, 162, 112]),
];

/// The usual paint: grass, bare earth where it is steep, rock where steeper.
pub fn meadow_paint(_: f32, _: f32, h: f32, slope: f32) -> &'static str {
    if h < -1.5 {
        "Sand"
    } else if slope > 4.6 {
        "Rock"
    } else if slope > 3.2 {
        "Ground"
    } else {
        "Grass"
    }
}

// ── Plants and stones ───────────────────────────────────────────────────────

pub const GREENS: [Rgb; 4] = [[104, 158, 62], [122, 176, 70], [90, 146, 64], [136, 186, 78]];
pub const PINES: [Rgb; 3] = [[58, 112, 72], [66, 124, 78], [76, 136, 84]];

/// A round tree: a leaning trunk and a crown of leafy clumps, dark
/// underneath and bright on top.
pub fn leafy_tree(r: &mut Dice, at: [f32; 3], k: f32, leaf: Rgb) -> InstanceBuilder {
    let [x, y, z] = at;
    let h = 7.4 * k;
    let shade = |f: f32| -> Rgb { leaf.map(|c| (c as f32 * f).clamp(0.0, 255.0) as u8) };
    let turn = r.range(0.0, 360.0);
    let lean = rot(turn, 0.0, r.range(-4.0, 4.0));
    let base = Vec3::new(x, y, z);
    let top = base + lean * Vec3::new(0.0, h, 0.0);
    let mut m = model("Tree")
        .with_child(solid("Trunk", CYL, base + lean * Vec3::new(0.0, h * 0.5 - 0.4 * k, 0.0), Vec3::new(h + 0.8 * k, 1.5 * k, 1.5 * k), lean * rot(0.0, 0.0, 90.0), BARK, WOOD))
        .with_child(solid("Root", CYL, base + Vec3::Y * 0.5 * k, Vec3::new(1.2 * k, 2.3 * k, 2.3 * k), lean * rot(0.0, 0.0, 90.0), BARK, WOOD));
    let mut clump = |off: Vec3, d: f32, c: Rgb| {
        ghost(solid("Leaves", BALL, top + lean * off, Vec3::splat(d), rot(r.range(0.0, 360.0), r.range(-30.0, 30.0), 0.0), c, LEAFY))
    };
    let mut crown = vec![clump(Vec3::new(0.0, 1.0 * k, 0.0), 7.4 * k, shade(0.86)), clump(Vec3::new(0.5 * k, 3.6 * k, 0.4 * k), 5.6 * k, shade(1.12))];
    for i in 0..4 {
        let a = (i as f32 * 90.0 + 20.0).to_radians();
        let d = [5.6, 4.8, 5.2, 4.4][i] * k;
        crown.push(clump(Vec3::new(a.cos() * 2.9 * k, (0.5 + 0.45 * i as f32) * k, a.sin() * 2.9 * k), d, shade(0.92 + 0.06 * i as f32)));
    }
    for c in crown {
        m = m.with_child(c);
    }
    m
}

/// Four corners that meet in a point.
pub fn pyramid(name: &str, base: Vec3, w: f32, h: f32, m: Mat3, c: Rgb, mat: u32) -> Vec<InstanceBuilder> {
    (0..4)
        .map(|i| {
            let q = m * rot(i as f32 * 90.0, 0.0, 0.0);
            ghost(solid(name, CORNER, base + q * Vec3::new(-w * 0.25, h * 0.5, w * 0.25), Vec3::new(w * 0.5, h, w * 0.5), q, c, mat))
        })
        .collect()
}

/// A pine of three pointed skirts, each turned a little.
pub fn pine_tree(r: &mut Dice, at: [f32; 3], k: f32, snowy: bool) -> InstanceBuilder {
    let base = Vec3::from(at);
    let turn = r.range(0.0, 90.0);
    let c = r.pick(&PINES);
    let mut m = model("Tree").with_child(pillar("Trunk", [at[0], at[1] + 2.4 * k, at[2]], 1.3 * k, 5.6 * k, BARK, WOOD));
    for (i, (w, h, up)) in [(9.2, 6.0, 2.6), (7.2, 5.4, 6.0), (5.0, 5.4, 9.2)].into_iter().enumerate() {
        let f = 0.9 + i as f32 * 0.12;
        let green = if snowy && i > 0 { [214, 226, 236] } else { c.map(|v| (v as f32 * f) as u8) };
        for b in pyramid("Leaves", base + Vec3::Y * up * k, w * k, h * k, rot(turn + i as f32 * 31.0, 0.0, 0.0), green, if snowy && i > 0 { SNOW } else { LEAFY }) {
            m = m.with_child(b);
        }
    }
    m
}

/// A low bush of three clumps.
pub fn bush(r: &mut Dice, at: [f32; 3], k: f32) -> InstanceBuilder {
    let c = r.pick(&GREENS);
    let mut m = model("Bush");
    for (dx, dz, d, f) in [(0.0, 0.0, 3.4, 1.0), (1.7, 0.6, 2.6, 0.88), (-1.4, 0.9, 2.4, 1.12)] {
        let turn = rot(r.range(0.0, 360.0), 0.0, 0.0);
        let p = Vec3::from(at) + turn * Vec3::new(dx, 0.0, dz) * k + Vec3::Y * d * 0.26 * k;
        m = m.with_child(ghost(solid("Leaves", BALL, p, Vec3::splat(d * k), turn, c.map(|v| (v as f32 * f).min(255.0) as u8), LEAFY)));
    }
    m
}

/// A few flowers on stems.
pub fn flowers(r: &mut Dice, at: [f32; 3], colors: &[Rgb]) -> InstanceBuilder {
    let mut m = model("Flowers");
    for _ in 0..4 {
        let (dx, dz, h) = (r.range(-1.8, 1.8), r.range(-1.8, 1.8), r.range(0.9, 1.7));
        let c = r.pick(colors);
        m = m
            .with_child(tiny(pillar("Stem", [at[0] + dx, at[1] + h * 0.5, at[2] + dz], 0.14, h, [92, 150, 62], SMOOTH)))
            .with_child(tiny(ball("Bloom", [at[0] + dx, at[1] + h, at[2] + dz], 0.7, c, SMOOTH)));
    }
    m
}

/// Something too small to stop anyone or to need a shadow.
pub fn tiny(b: InstanceBuilder) -> InstanceBuilder {
    ghost(b).with_property("CastShadow", false)
}

/// Two or three rough blocks leaning on each other.
pub fn boulder(r: &mut Dice, at: [f32; 3], size: f32, color: Rgb, mat: u32) -> InstanceBuilder {
    let mut m = model("Rock");
    let turn = r.range(0.0, 360.0);
    for (i, (dx, dz, s, h)) in [(0.0, 0.0, 1.0, 0.8), (0.62, 0.3, 0.62, 0.5), (-0.5, 0.45, 0.46, 0.34)].into_iter().enumerate() {
        let t = rot(turn, 0.0, 0.0);
        let f = 0.9 + i as f32 * 0.09;
        let p = Vec3::from(at) + t * Vec3::new(dx, 0.0, dz) * size + Vec3::Y * size * h * 0.32;
        m = m.with_child(solid(
            "Stone",
            BLOCK,
            p,
            Vec3::new(size * s * r.range(0.9, 1.2), size * h, size * s * r.range(0.85, 1.1)),
            rot(turn + r.range(-40.0, 40.0), r.range(-14.0, 14.0), r.range(-14.0, 14.0)),
            color.map(|c| (c as f32 * f).min(255.0) as u8),
            mat,
        ));
    }
    m
}

// ── Things people made ──────────────────────────────────────────────────────

/// A post and rail fence from `a` to `b`.
pub fn fence(a: [f32; 3], b: [f32; 3], color: Rgb) -> InstanceBuilder {
    let (a, b) = (Vec3::from(a), Vec3::from(b));
    let d = b - a;
    let len = d.length();
    let yaw = d.x.atan2(d.z).to_degrees();
    let m = rot(yaw, 0.0, 0.0);
    let n = (len / 7.0).ceil().max(1.0) as i32;
    let mut f = model("Fence");
    for i in 0..=n {
        let p = a + d * (i as f32 / n as f32);
        f = f
            .with_child(solid("Post", BLOCK, p + Vec3::Y * 1.7, Vec3::new(0.7, 3.4, 0.7), m, color, WOOD))
            .with_child(tiny(solid("Cap", BLOCK, p + Vec3::Y * 3.5, Vec3::new(0.95, 0.24, 0.95), m, color, WOOD)));
    }
    for y in [1.2f32, 2.6] {
        f = f.with_child(solid("Rail", BLOCK, (a + b) * 0.5 + Vec3::Y * y, Vec3::new(0.3, 0.55, len), m, color, PLANKS));
    }
    f
}

/// A street lamp: iron post, glowing glass, a little roof.
pub fn street_lamp(at: [f32; 3], h: f32, light: Option<f32>) -> InstanceBuilder {
    let [x, y, z] = at;
    let mut glow = ghost(block("Glow", [x, y + h + 0.7, z], [0.95, 1.3, 0.95], WARM, NEON)).with_property("CastShadow", false);
    if let Some(range) = light {
        glow = glow.with_child(lamp([255, 206, 140], range, 1.6));
    }
    let mut m = model("Lamp")
        .with_child(pillar("Foot", [x, y + 0.5, z], 1.5, 1.0, IRON, METAL))
        .with_child(pillar("Post", [x, y + h * 0.5, z], 0.45, h, IRON, METAL))
        .with_child(block("Plate", [x, y + h, z], [1.5, 0.2, 1.5], IRON, METAL))
        .with_child(glow);
    for b in pyramid("Roof", Vec3::new(x, y + h + 1.35, z), 2.0, 0.9, Mat3::IDENTITY, IRON, METAL) {
        m = m.with_child(b);
    }
    m
}

pub fn bench(at: [f32; 3], yaw: f32) -> InstanceBuilder {
    let m = rot(yaw, 0.0, 0.0);
    let p = |x: f32, y: f32, z: f32| Vec3::from(at) + m * Vec3::new(x, y, z);
    let mut b = model("Bench");
    for z in [-0.75f32, 0.0, 0.75] {
        b = b.with_child(solid("Slat", BLOCK, p(0.0, 1.6, z), Vec3::new(6.0, 0.25, 0.6), m, TIMBER, PLANKS));
    }
    for y in [2.5f32, 3.3] {
        b = b.with_child(solid("Slat", BLOCK, p(0.0, y, 1.25), Vec3::new(6.0, 0.6, 0.22), m * rot(0.0, 12.0, 0.0), TIMBER, PLANKS));
    }
    for x in [-2.4f32, 2.4] {
        b = b.with_child(solid("Leg", BLOCK, p(x, 0.8, 0.1), Vec3::new(0.35, 1.6, 2.0), m, IRON, METAL));
    }
    b
}

/// A wooden box with a frame, so the light catches its edges.
pub fn crate_box(at: [f32; 3], s: f32, yaw: f32) -> InstanceBuilder {
    let m = rot(yaw, 0.0, 0.0);
    let c = Vec3::from(at) + Vec3::Y * s * 0.5;
    let mut b = model("Crate").with_child(solid("Box", BLOCK, c, Vec3::splat(s * 0.94), m, [176, 132, 88], PLANKS));
    for y in [-1.0f32, 1.0] {
        b = b
            .with_child(solid("Frame", BLOCK, c + Vec3::Y * y * s * 0.43, Vec3::new(s, s * 0.14, s), m, TIMBER, WOOD));
    }
    for (x, z) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        b = b.with_child(tiny(solid("Frame", BLOCK, c + m * Vec3::new(x * s * 0.43, 0.0, z * s * 0.43), Vec3::new(s * 0.14, s * 0.8, s * 0.14), m, TIMBER, WOOD)));
    }
    b
}

pub fn barrel(at: [f32; 3], s: f32) -> InstanceBuilder {
    let [x, y, z] = at;
    let mut b = model("Barrel").with_child(pillar("Staves", [x, y + s * 0.65, z], s, s * 1.3, [156, 108, 70], PLANKS));
    for k in [0.24f32, 1.06] {
        b = b.with_child(tiny(pillar("Hoop", [x, y + s * k, z], s * 1.05, s * 0.12, IRON, METAL)));
    }
    b
}

/// A flag on a pole.
pub fn flag(at: [f32; 3], h: f32, yaw: f32, c: Rgb) -> InstanceBuilder {
    let m = rot(yaw, 0.0, 0.0);
    let p = Vec3::from(at);
    model("Flag")
        .with_child(pillar("Pole", [at[0], at[1] + h * 0.5, at[2]], 0.4, h, [226, 230, 238], METAL))
        .with_child(tiny(ball("Knob", [at[0], at[1] + h + 0.2, at[2]], 0.8, SUN, METAL)))
        .with_child(tiny(solid("Cloth", BLOCK, p + m * Vec3::new(1.5, h - 1.5, 0.12), Vec3::new(2.8, 2.6, 0.12), m * rot(8.0, 0.0, 0.0), c, FABRIC)))
        .with_child(tiny(solid("Cloth", BLOCK, p + m * Vec3::new(4.0, h - 1.62, -0.05), Vec3::new(2.4, 2.4, 0.12), m * rot(-9.0, 0.0, -3.0), c, FABRIC)))
}

/// A gable roof with its ridge along x: two slopes that hang over the walls.
pub fn gable(at: Vec3, w: f32, d: f32, h: f32, m: Mat3, c: Rgb, mat: u32) -> Vec<InstanceBuilder> {
    let slope = (h / (d * 0.5)).atan();
    let long = (d * 0.5).hypot(h) + 0.9;
    let mut v = Vec::new();
    for s in [-1.0f32, 1.0] {
        let tilt = m * Mat3::from_rotation_x(slope * s);
        let mid = at + m * Vec3::new(0.0, h * 0.5, d * 0.25 * s) + tilt * Vec3::new(0.0, 0.25, 0.3 * s);
        v.push(solid("Roof", BLOCK, mid, Vec3::new(w, 0.6, long), tilt, c, mat));
        // The gable ends under it.
        let end = m * rot(if s > 0.0 { 180.0 } else { 0.0 }, 0.0, 0.0);
        v.push(solid("Gable", WEDGE, at + m * Vec3::new(0.0, h * 0.5 - 0.15, d * 0.25 * s), Vec3::new(w - 2.4, h - 0.3, d * 0.5 - 0.3), end, [232, 218, 196], PLASTER));
    }
    v.push(solid("Ridge", BLOCK, at + m * Vec3::new(0.0, h + 0.45, 0.0), Vec3::new(w + 0.3, 0.6, 1.1), m, c.map(|v| (v as f32 * 0.8) as u8), WOOD));
    v
}

/// A cottage: stone footing, plastered walls with timbers, tiled roof,
/// framed windows that glow, a door with a step.
pub fn cottage(at: [f32; 3], yaw: f32, wall: Rgb, roof: Rgb) -> InstanceBuilder {
    let m = rot(yaw, 0.0, 0.0);
    let o = Vec3::from(at);
    let p = |x: f32, y: f32, z: f32| o + m * Vec3::new(x, y, z);
    let mut h = model("House")
        .with_child(solid("Base", BLOCK, p(0.0, 0.7, 0.0), Vec3::new(17.0, 2.6, 13.0), m, STONE, COBBLE))
        .with_child(solid("Walls", BLOCK, p(0.0, 6.0, 0.0), Vec3::new(16.0, 8.4, 12.0), m, wall, PLASTER));
    for b in gable(p(0.0, 10.2, 0.0), 18.6, 14.4, 6.2, m, roof, CLAY) {
        h = h.with_child(b);
    }
    for (x, z) in [(-7.9f32, 5.9f32), (7.9, 5.9), (-7.9, -5.9), (7.9, -5.9), (-2.4, 6.0), (2.4, 6.0)] {
        h = h.with_child(solid("Beam", BLOCK, p(x, 6.0, z), Vec3::new(0.8, 8.4, 0.8), m, DARK_TIMBER, WOOD));
    }
    for (y, z) in [(9.9f32, 6.0f32), (9.9, -6.0)] {
        h = h.with_child(solid("Beam", BLOCK, p(0.0, y, z), Vec3::new(16.6, 0.8, 0.7), m, DARK_TIMBER, WOOD));
    }
    h = h
        .with_child(solid("Door", BLOCK, p(0.0, 4.7, 6.1), Vec3::new(3.2, 6.0, 0.4), m, [132, 74, 52], PLANKS))
        .with_child(tiny(solid("Knob", BALL, p(1.1, 4.6, 6.4), Vec3::splat(0.4), m, SUN, METAL)))
        .with_child(solid("Step", BLOCK, p(0.0, 1.2, 7.4), Vec3::new(4.6, 1.0, 2.4), m, STONE, COBBLE));
    for x in [-5.1f32, 5.1] {
        h = window(h, p(x, 6.4, 6.05), m, 2.8, 3.0, true);
    }
    for (x, yaw) in [(8.05f32, 90.0f32), (-8.05, -90.0)] {
        h = window(h, p(x, 6.4, 0.0), m * rot(yaw, 0.0, 0.0), 2.8, 3.0, true);
    }
    h.with_child(solid("Chimney", BLOCK, p(5.2, 15.4, -3.0), Vec3::new(2.2, 7.4, 2.2), m, [176, 120, 100], BRICK))
        .with_child(solid("ChimneyCap", BLOCK, p(5.2, 19.2, -3.0), Vec3::new(2.8, 0.5, 2.8), m, STONE, CONCRETE))
}

/// A window on a wall that faces +Z of `m`: a frame, a cross and a sill.
pub fn window(mut b: InstanceBuilder, at: Vec3, m: Mat3, w: f32, h: f32, lit: bool) -> InstanceBuilder {
    let p = |x: f32, y: f32, z: f32| at + m * Vec3::new(x, y, z);
    let pane = if lit { solid("Pane", BLOCK, at, Vec3::new(w, h, 0.2), m, [255, 222, 160], NEON) } else { solid("Pane", BLOCK, at, Vec3::new(w, h, 0.2), m, [120, 168, 204], GLASS) };
    b = b.with_child(tiny(pane));
    let frame: Rgb = [244, 240, 230];
    for (x, y, sx, sy) in [(0.0, h * 0.5, w + 0.6, 0.35), (-w * 0.5, 0.0, 0.35, h), (w * 0.5, 0.0, 0.35, h), (0.0, 0.0, 0.2, h), (0.0, 0.0, w, 0.2)] {
        b = b.with_child(tiny(solid("Frame", BLOCK, p(x, y, 0.12), Vec3::new(sx, sy, 0.3), m, frame, SMOOTH)));
    }
    b.with_child(tiny(solid("Sill", BLOCK, p(0.0, -h * 0.5 - 0.15, 0.35), Vec3::new(w + 0.9, 0.35, 0.9), m, frame, SMOOTH)))
}

/// A market stall: counter, posts, a striped awning with a scalloped edge.
pub fn stall(at: [f32; 3], w: f32, c: Rgb) -> InstanceBuilder {
    let [x, y, z] = at;
    let mut s = model("Stall")
        .with_child(block("Counter", [x, y + 1.7, z], [w, 3.2, 2.4], [182, 134, 92], PLANKS))
        .with_child(block("Top", [x, y + 3.45, z - 0.2], [w + 0.8, 0.35, 3.2], DARK_TIMBER, WOOD));
    for px in [-0.5f32, 0.5] {
        s = s
            .with_child(block("Post", [x + px * (w - 0.6), y + 4.9, z - 3.6], [0.7, 9.8, 0.7], TIMBER, WOOD))
            .with_child(block("Post", [x + px * (w - 0.6), y + 5.4, z + 1.4], [0.7, 10.8, 0.7], TIMBER, WOOD));
    }
    let n = (w / 1.7).round().max(3.0) as i32;
    let sw = (w + 1.2) / n as f32;
    for i in 0..n {
        let px = x - (w + 1.2) * 0.5 + sw * (i as f32 + 0.5);
        let c = if i % 2 == 0 { c } else { WHITE };
        s = s
            .with_child(solid("Awning", BLOCK, Vec3::new(px, y + 10.9, z - 1.3), Vec3::new(sw, 0.3, 7.6), rot(0.0, -12.0, 0.0), c, FABRIC))
            .with_child(tiny(solid("Scallop", CYL, Vec3::new(px, y + 10.0, z - 5.0), Vec3::new(0.2, sw, sw), rot(90.0, 0.0, 0.0), c, FABRIC)));
    }
    // Something on the counter.
    for (i, k) in [-0.32f32, 0.0, 0.32].into_iter().enumerate() {
        s = s.with_child(tiny(ball("Goods", [x + k * w, y + 4.2, z], 1.1, [c, SUN, CORAL][i], SMOOTH)));
    }
    s
}

/// A path of flat stones along a line of points.
pub fn stones(r: &mut Dice, points: &[[f32; 3]], w: f32, color: Rgb) -> InstanceBuilder {
    let mut f = super::templates::folder("Path");
    for pair in points.windows(2) {
        let (a, b) = (Vec3::from(pair[0]), Vec3::from(pair[1]));
        let len = (b - a).length();
        let n = (len / (w * 0.72)).round().max(1.0) as i32;
        for i in 0..n {
            let p = a + (b - a) * ((i as f32 + 0.5) / n as f32) + Vec3::new(r.range(-0.5, 0.5), 0.0, r.range(-0.3, 0.3));
            let f8 = r.range(0.9, 1.08);
            f = f.with_child(turned("Stone", [p.x, p.y, p.z], [w * r.range(0.8, 1.05), 0.4, w * r.range(0.5, 0.66)], r.range(-12.0, 12.0) + (b - a).x.atan2((b - a).z).to_degrees(), color.map(|c| (c as f32 * f8).min(255.0) as u8), SLATE));
        }
    }
    f
}
