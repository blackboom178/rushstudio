//! The three action worlds: Tower Defense, The Manor and Battle Arena.

use glam::{Mat3, Vec3};
use rbx_dom_weak::types::{TerrainMaterials as T, UDim, Variant};
use rbx_dom_weak::{InstanceBuilder, WeakDom};

use super::behaviors::Value;
use super::scenery::*;
use super::templates::{folder, label, model, with_behavior};
use super::worlds::*;

fn shade(c: Rgb, f: f32) -> Rgb {
    c.map(|v| (v as f32 * f).clamp(0.0, 255.0) as u8)
}

/// A place scripts read the position of, unseen in the game.
fn place(name: &str, at: [f32; 3]) -> InstanceBuilder {
    hidden(block(name, at, [1.0, 1.0, 1.0], SKY, SMOOTH)).with_property("CanTouch", false)
}

/// A torch on a bracket: wood, an iron cup, fire.
fn torch(at: [f32; 3], light: Option<f32>) -> InstanceBuilder {
    let [x, y, z] = at;
    let mut fire = tiny(ball("Fire", [x, y + 1.75, z], 1.0, ORANGE, NEON));
    if let Some(range) = light {
        fire = fire.with_child(lamp([255, 176, 96], range, 1.7)).with_child(embers([255, 170, 70], 4.0));
    }
    model("Torch")
        .with_child(tiny(pillar("Stick", [x, y, z], 0.4, 2.6, DARK_TIMBER, WOOD)))
        .with_child(tiny(pillar("Cup", [x, y + 1.3, z], 1.0, 0.5, IRON, METAL)))
        .with_child(fire)
        .with_child(tiny(ball("Fire", [x + 0.1, y + 2.3, z], 0.6, SUN, NEON)))
}

/// Teeth along the top of a wall that runs along x of `m`.
fn teeth(mut b: InstanceBuilder, at: Vec3, m: Mat3, len: f32, c: Rgb, mat: u32) -> InstanceBuilder {
    let n = (len / 3.4).round().max(2.0) as i32;
    for i in 0..n {
        let x = -len * 0.5 + len * (i as f32 + 0.5) / n as f32;
        b = b.with_child(solid("Tooth", BLOCK, at + m * Vec3::new(x, 0.9, 0.0), Vec3::new(1.8, 1.8, 1.5), m, c, mat));
    }
    b
}

/// A round castle tower with a toothed rim, slits and a pointed roof.
fn keep_tower(at: [f32; 3], d: f32, h: f32, stone: Rgb, roof: Option<Rgb>) -> InstanceBuilder {
    let [x, y, z] = at;
    let mut t = model("Tower")
        .with_child(pillar("Foot", [x, y + 1.2, z], d + 2.0, 3.4, shade(stone, 0.86), COBBLE))
        .with_child(pillar("Walls", [x, y + h * 0.5, z], d, h, stone, BRICK))
        .with_child(pillar("Band", [x, y + h * 0.62, z], d + 0.6, 0.9, shade(stone, 1.1), LIMESTONE))
        .with_child(pillar("Rim", [x, y + h + 0.5, z], d + 2.6, 2.4, shade(stone, 1.06), LIMESTONE));
    let n = (d * 0.95) as i32;
    for i in 0..n {
        let a = rot(i as f32 * 360.0 / n as f32, 0.0, 0.0);
        t = t.with_child(solid("Tooth", BLOCK, Vec3::new(x, y + h + 2.6, z) + a * Vec3::Z * (d * 0.5 + 0.7), Vec3::new(1.7, 1.9, 1.2), a, stone, BRICK));
    }
    for (a, k) in [(30.0f32, 0.36f32), (150.0, 0.78), (270.0, 0.36), (205.0, 0.36), (90.0, 0.78)] {
        let m = rot(a, 0.0, 0.0);
        t = t.with_child(tiny(solid("Slit", BLOCK, Vec3::new(x, y + h * k, z) + m * Vec3::Z * d * 0.495, Vec3::new(0.9, 3.0, 0.4), m, [255, 206, 128], NEON)));
    }
    if let Some(c) = roof {
        t = t.with_child(pillar("Loft", [x, y + h + 4.6, z], d * 0.74, 6.0, shade(stone, 0.94), PLASTER));
        for b in pyramid("Roof", Vec3::new(x, y + h + 7.4, z), d * 1.12, d * 1.05, rot(22.0, 0.0, 0.0), c, SHINGLES) {
            t = t.with_child(b);
        }
        for b in pyramid("Roof", Vec3::new(x, y + h + 7.35, z), d * 1.12, d * 1.05, rot(67.0, 0.0, 0.0), shade(c, 0.9), SHINGLES) {
            t = t.with_child(b);
        }
        t = t.with_child(flag([x, y + h + 6.6 + d, z], 7.0, 20.0, c));
    }
    t
}

// ── Tower Defense ────────────────────────────────────────────────────────────

const ROAD: [[f32; 2]; 8] = [[-100.0, -44.0], [-52.0, -44.0], [-52.0, 28.0], [2.0, 28.0], [2.0, -38.0], [54.0, -38.0], [54.0, 14.0], [94.0, 14.0]];

/// How far (x, z) is from the middle of the road.
fn off_road(x: f32, z: f32) -> f32 {
    ROAD.windows(2)
        .map(|w| {
            let (a, b) = (glam::Vec2::from(w[0]), glam::Vec2::from(w[1]));
            let p = glam::Vec2::new(x, z);
            let t = ((p - a).dot(b - a) / (b - a).length_squared()).clamp(0.0, 1.0);
            (p - (a + (b - a) * t)).length()
        })
        .fold(f32::MAX, f32::min)
}

pub fn tower_defense(dom: &mut WeakDom) {
    let mut r = Dice(57);
    let hill = |x: f32, z: f32| {
        let away = outside(x, z, [0.0, -6.0], [108.0, 58.0]);
        let ridge = ease(4.0, 46.0, away) * (22.0 + 13.0 * bumps(x, z, 34.0, 5) + 3.5 * bumps(x, z, 13.0, 6));
        ridge.max(0.0)
    };
    let paint = |x: f32, z: f32, h: f32, slope: f32| {
        let d = off_road(x, z) + 1.6 * bumps(x, z, 7.0, 8);
        if h < 1.0 && d < 4.6 {
            "Cobblestone"
        } else if h < 1.0 && d < 7.6 {
            "Ground"
        } else if slope > 4.0 {
            "Rock"
        } else if bumps(x, z, 24.0, 9) > 0.5 {
            "LeafyGrass"
        } else {
            "Grass"
        }
    };
    let mut colors = MEADOW.to_vec();
    colors[0].1 = [122, 178, 80];
    colors[1].1 = [102, 158, 70];
    colors.push((T::Cobblestone, [178, 166, 148]));
    Land { half: [42, 31], middle: [0, -2], height: &hill, paint: &paint, sea: None, colors: &colors, blades: false }.lay(dom);
    spawn(dom, [28.0, 0.25, -4.0], 180.0, 8.0, None);
    music(dom, "Battle");

    let mut map = InstanceBuilder::new("Folder").with_name("Defense");
    let mut path = InstanceBuilder::new("Folder").with_name("Path");
    for (i, [x, z]) in ROAD.into_iter().enumerate() {
        path = path.with_child(place(&format!("{}", i + 1), [x, 0.5, z]));
    }
    map = map.with_child(path);
    let mut pads = InstanceBuilder::new("Folder").with_name("Pads");
    let mut trim = folder("PadStones");
    let spots: [[f32; 2]; 13] = [
        [-78.0, -31.0],
        [-66.0, -57.0],
        [-65.0, -16.0],
        [-39.0, -26.0],
        [-39.0, 8.0],
        [-27.0, 41.0],
        [-14.0, 15.0],
        [-11.0, -14.0],
        [15.0, -24.0],
        [28.0, -51.0],
        [41.0, -12.0],
        [67.0, -20.0],
        [72.0, 27.0],
    ];
    for (i, [x, z]) in spots.into_iter().enumerate() {
        pads = pads.with_child(pillar(&format!("Pad{}", i + 1), [x, 0.45, z], 9.0, 1.1, [198, 192, 182], PAVING));
        trim = trim.with_child(pillar("Rim", [x, 0.25, z], 10.6, 0.8, [150, 146, 142], COBBLE));
        // Four corner stones, so a pad reads as a place to build.
        for k in 0..4 {
            let a = (k as f32 * 90.0 + 45.0).to_radians();
            trim = trim.with_child(tiny(block("Peg", [x + a.sin() * 4.7, 1.2, z + a.cos() * 4.7], [0.8, 1.2, 0.8], SUN, SMOOTH)));
        }
    }
    map = map.with_child(pads).with_child(trim);

    // Where they come from: a ring of old stones around a purple tear.
    let mut portal = model("Portal");
    let c = Vec3::new(-104.0, 7.0, -44.0);
    for i in 0..11 {
        let a = (i as f32 * 27.0 - 135.0).to_radians();
        portal = portal.with_child(solid("Stone", BLOCK, c + Vec3::new(0.0, a.cos() * 9.0, a.sin() * 8.4), Vec3::new(r.range(3.6, 4.8), r.range(3.6, 4.6), 5.0), Mat3::from_rotation_x(a) * rot(r.range(-8.0, 8.0), 0.0, r.range(-8.0, 8.0)), shade([112, 108, 128], r.range(0.86, 1.12)), SLATE));
    }
    portal = portal
        .with_child(tiny(clear(solid("Tear", CYL, c, Vec3::new(0.5, 15.0, 15.0), Mat3::IDENTITY, [142, 72, 255], NEON), 0.15)).with_child(lamp([160, 96, 255], 46.0, 2.6)).with_child(glints([190, 140, 255], 9.0, 2.6)))
        .with_child(tiny(solid("Tear", CYL, c + Vec3::X * 0.25, Vec3::new(0.5, 9.0, 9.0), Mat3::IDENTITY, [214, 176, 255], NEON)))
        .with_child(block("Step", [-101.0, 0.3, -44.0], [7.0, 0.8, 16.0], [120, 116, 134], COBBLE));
    map = map.with_child(portal);

    // The castle at the end of the road, facing the way they come.
    let wall: Rgb = [196, 188, 178];
    let mut castle = folder("Castle");
    castle = castle.with_child(keep_tower([104.0, 0.0, 0.0], 13.0, 27.0, wall, Some([62, 96, 176]))).with_child(keep_tower([104.0, 0.0, 28.0], 13.0, 27.0, wall, Some([62, 96, 176])));
    castle = castle.with_child(keep_tower([110.0, 0.0, -34.0], 10.0, 20.0, wall, None)).with_child(keep_tower([110.0, 0.0, 58.0], 10.0, 20.0, wall, None));
    for (z, len) in [(-17.0f32, 26.0f32), (43.0, 22.0)] {
        castle = castle
            .with_child(block("Wall", [107.0, 8.0, z], [6.0, 17.0, len], wall, BRICK))
            .with_child(block("WallFoot", [106.8, 1.0, z], [7.4, 3.4, len], shade(wall, 0.84), COBBLE))
            .with_child(block("WallTop", [107.0, 16.9, z], [7.2, 1.0, len], shade(wall, 1.06), LIMESTONE));
        castle = teeth(castle, Vec3::new(104.2, 17.4, z), rot(90.0, 0.0, 0.0), len - 2.0, wall, BRICK);
        castle = castle.with_child(tiny(block("Banner", [103.85, 10.6, z], [0.2, 9.0, 4.0], [62, 96, 176], FABRIC))).with_child(tiny(block("Stripe", [103.8, 10.6, z], [0.2, 9.0, 1.1], SUN, FABRIC)));
    }
    castle = castle
        .with_child(block("GateArch", [105.0, 17.4, 14.0], [7.0, 7.4, 16.0], wall, BRICK))
        .with_child(block("GateBand", [101.3, 14.0, 14.0], [0.8, 1.0, 16.0], shade(wall, 1.08), LIMESTONE));
    castle = teeth(castle, Vec3::new(102.4, 21.0, 14.0), rot(90.0, 0.0, 0.0), 14.0, wall, BRICK);
    for k in -3i32..=3 {
        castle = castle.with_child(block("Bar", [105.0, 7.0, 14.0 + k as f32 * 2.0], [0.5, 14.0, 0.5], IRON, METAL));
    }
    for y in [3.0f32, 7.0, 11.0] {
        castle = castle.with_child(block("Bar", [105.0, y, 14.0], [0.45, 0.5, 14.0], IRON, METAL));
    }
    for z in [4.6f32, 23.4] {
        castle = castle.with_child(torch([97.0, 6.4, z], Some(26.0)));
    }
    // The hall behind the wall.
    castle = castle
        .with_child(block("Hall", [136.0, 14.0, 14.0], [28.0, 32.0, 36.0], shade(wall, 0.96), BRICK))
        .with_child(block("HallBand", [121.8, 27.0, 14.0], [0.8, 1.0, 36.6], shade(wall, 1.1), LIMESTONE));
    for b in gable(Vec3::new(136.0, 30.0, 14.0), 40.0, 32.0, 15.0, rot(90.0, 0.0, 0.0), [62, 96, 176], SHINGLES) {
        castle = castle.with_child(b);
    }
    for z in [3.0f32, 14.0, 25.0] {
        castle = window(castle, Vec3::new(121.9, 23.0, z), rot(-90.0, 0.0, 0.0), 3.4, 5.6, true);
    }
    map = map.with_child(castle).with_child(place("Gate", [95.0, 4.0, 14.0]).with_child(label("Castle", 10.0)));
    put(dom, map);

    // A village at the edge, and trees wherever nothing else stands.
    let mut land = folder("Land");
    land = land
        .with_child(cottage([-20.0, 0.0, -56.0], 8.0, [244, 232, 208], [196, 92, 68]))
        .with_child(cottage([-88.0, 0.0, 6.0], 74.0, [236, 226, 210], [110, 126, 158]))
        .with_child(cottage([32.0, 0.0, 42.0], 172.0, [248, 236, 214], [196, 104, 70]))
        .with_child(stall([-84.0, 0.0, 36.0], 9.0, CORAL))
        .with_child(crate_box([-8.0, 0.0, -52.0], 3.0, 14.0))
        .with_child(crate_box([-5.0, 0.0, -54.4], 2.4, 40.0))
        .with_child(barrel([-32.4, 0.0, -52.0], 2.4))
        .with_child(barrel([44.0, 0.0, 38.0], 2.4))
        .with_child(crate_box([84.0, 0.0, 30.0], 3.0, 20.0))
        .with_child(barrel([87.0, 0.0, -2.0], 2.6))
        .with_child(barrel([84.2, 0.0, -4.0], 2.6))
        .with_child(fence([-104.0, 0.0, 22.0], [-104.0, 0.0, 46.0], TIMBER))
        .with_child(fence([-104.0, 0.0, 46.0], [-66.0, 0.0, 46.0], TIMBER))
        .with_child(fence([8.0, 0.0, 48.0], [48.0, 0.0, 52.0], TIMBER))
        .with_child(flag([-60.0, 0.0, 42.0], 15.0, 0.0, CORAL))
        .with_child(flag([10.0, 0.0, 40.0], 15.0, 0.0, CORAL));
    for i in 0..150 {
        let a = i as f32 * 2.399;
        let d = 20.0 + (i as f32 / 150.0).sqrt() * 150.0;
        let (x, z) = (a.sin() * d, a.cos() * d * 0.74 - 6.0);
        let clear_of = |p: &[[f32; 2]], far: f32| p.iter().all(|q| (q[0] - x).hypot(q[1] - z) > far);
        let built: [[f32; 2]; 6] = [[-20.0, -56.0], [-88.0, 6.0], [32.0, 42.0], [-84.0, 36.0], [28.0, -4.0], [28.0, 8.0]];
        if off_road(x, z) < 15.0 || !clear_of(&spots, 13.0) || !clear_of(&built, 17.0) || x.abs() > 158.0 || !(-126.0..108.0).contains(&z) || (x > 88.0 && (-48.0..72.0).contains(&z)) || (z > 62.0 && x.abs() < 70.0) {
            continue;
        }
        let at = [x, hill(x, z) - 0.4, z];
        let k = r.range(1.1, 1.9);
        land = land.with_child(match i % 6 {
            0 | 3 => tree(&mut r, at, k, true),
            1 | 4 => tree(&mut r, at, k * 0.8, false),
            2 => bush(&mut r, at, 1.5),
            _ => {
                let sz = r.range(3.5, 7.0);
                boulder(&mut r, at, sz, [158, 156, 164], ROCK)
            }
        });
    }
    for p in [[-20.0f32, -30.0f32], [22.0, 14.0], [40.0, 20.0], [-70.0, 14.0], [-30.0, -40.0], [18.0, -54.0], [72.0, -34.0]] {
        land = land.with_child(flowers(&mut r, [p[0], 0.0, p[1]], &[CORAL, SUN, WHITE, PLUM]));
    }
    put(dom, land);

    // The towers, kept where every script can copy them from.
    let repl = service(dom, "ReplicatedStorage");
    let designs = InstanceBuilder::new("Folder").with_name("Towers").with_child(arrow_tower()).with_child(cannon_tower()).with_child(frost_tower());
    dom.insert(repl, designs);
    dom.insert(
        repl,
        InstanceBuilder::new("Folder").with_name("DefenseRemotes").with_child(InstanceBuilder::new("RemoteEvent").with_name("Do")).with_child(InstanceBuilder::new("RemoteEvent").with_name("Say")),
    );
    server(
        dom,
        code(
            "Script",
            "TowerDefense",
            include_str!("luau/tower_defense.luau"),
            &[("Waves", n(10.0)), ("BaseHealth", n(20.0)), ("StartCoins", n(150.0)), ("FirstBreak", n(45.0)), ("Break", n(15.0)), ("EnemyHealth", n(1.0)), ("Reward", n(1.0)), ("WaveBonus", n(30.0)), ("SwordDamage", n(18.0))],
        ),
    );
    defense_gui(dom);
    mood(dom, Mood { time: "15:30:00", latitude: 34.0, ambient: [112, 122, 150], sun: 2.4, haze: [198, 216, 240], density: 0.24 });
    camera(dom, [-10.0, 42.0, 84.0], [16.0, 0.0, -8.0]);
}

/// What every tower stands on, with the gold that comes with upgrades.
fn tower_base(name: &str, price: f64, damage: f64, range: f64, seconds: f64, muzzle: f64, stone: Rgb, h: f32) -> InstanceBuilder {
    let gold = |level: i32, y: f32| pillar(&format!("Gold{level}"), [0.0, y, 0.0], 6.6, 0.45, [250, 196, 70], METAL).with_property("Transparency", 1.0f32).with_property("CanCollide", false);
    attrs(model(name), &[("Price", n(price)), ("Damage", n(damage)), ("Range", n(range)), ("Seconds", n(seconds)), ("Muzzle", n(muzzle))])
        .with_child(hidden(block("Root", [0.0, 0.0, 0.0], [1.0, 1.0, 1.0], WHITE, SMOOTH)))
        .with_child(pillar("Foot", [0.0, 0.6, 0.0], 7.6, 1.4, shade(stone, 0.8), COBBLE))
        .with_child(pillar("Walls", [0.0, h * 0.5 + 0.8, 0.0], 6.0, h, stone, BRICK))
        .with_child(gold(2, h * 0.4 + 0.8))
        .with_child(gold(3, h * 0.7 + 0.8))
}

fn arrow_tower() -> InstanceBuilder {
    let mut t = tower_base("Arrow", 60.0, 12.0, 31.0, 0.55, 11.0, [204, 192, 176], 7.4);
    t = t.with_child(pillar("Deck", [0.0, 8.5, 0.0], 8.0, 0.8, TIMBER, PLANKS));
    for i in 0..8 {
        let m = rot(i as f32 * 45.0, 0.0, 0.0);
        t = t.with_child(solid("Tooth", BLOCK, Vec3::Y * 9.6 + m * Vec3::Z * 3.5, Vec3::new(1.5, 1.6, 0.7), m, [204, 192, 176], BRICK));
    }
    let mut head = model("Head").with_child(solid("Stock", BLOCK, Vec3::new(0.0, 11.0, -0.6), Vec3::new(0.7, 0.7, 5.0), Mat3::IDENTITY, DARK_TIMBER, WOOD));
    for k in [-1.0f32, 1.0] {
        head = head
            .with_child(solid("Bow", BLOCK, Vec3::new(k * 1.6, 11.1, -2.4), Vec3::new(3.2, 0.5, 0.5), rot(k * 22.0, 0.0, 0.0), [176, 116, 66], WOOD))
            .with_child(tiny(solid("String", BLOCK, Vec3::new(k * 1.45, 11.1, -0.9), Vec3::new(3.6, 0.12, 0.12), rot(-k * 32.0, 0.0, 0.0), WHITE, SMOOTH)));
    }
    head = head.with_child(pillar("Post", [0.0, 9.9, 0.0], 1.0, 2.0, IRON, METAL)).with_child(tiny(solid("Bolt", BLOCK, Vec3::new(0.0, 11.5, -1.6), Vec3::new(0.25, 0.25, 4.2), Mat3::IDENTITY, [230, 210, 170], WOOD)));
    t.with_child(head)
}

fn cannon_tower() -> InstanceBuilder {
    let mut t = tower_base("Cannon", 120.0, 34.0, 27.0, 1.7, 8.6, [150, 146, 156], 4.6);
    t = t.with_child(pillar("Deck", [0.0, 5.7, 0.0], 7.8, 0.9, [128, 126, 138], CONCRETE));
    for i in 0..6 {
        let m = rot(i as f32 * 60.0 + 30.0, 0.0, 0.0);
        t = t.with_child(solid("Tooth", BLOCK, Vec3::Y * 6.8 + m * Vec3::Z * 3.4, Vec3::new(1.9, 1.5, 0.8), m, [150, 146, 156], BRICK));
    }
    let barrel = rot(90.0, 0.0, 14.0);
    let mut head = model("Head")
        .with_child(solid("Barrel", CYL, Vec3::new(0.0, 8.7, -1.4), Vec3::new(5.6, 2.3, 2.3), barrel, [58, 62, 74], METAL))
        .with_child(solid("Mouth", CYL, Vec3::new(0.0, 9.35, -4.0), Vec3::new(0.9, 2.8, 2.8), barrel, [44, 46, 56], METAL))
        .with_child(solid("Breech", BALL, Vec3::new(0.0, 8.0, 1.2), Vec3::splat(2.6), Mat3::IDENTITY, [58, 62, 74], METAL));
    for k in [-1.0f32, 1.0] {
        head = head.with_child(solid("Wheel", CYL, Vec3::new(k * 1.6, 7.5, 0.0), Vec3::new(0.6, 2.8, 2.8), Mat3::IDENTITY, TIMBER, PLANKS)).with_child(tiny(solid("Hub", CYL, Vec3::new(k * 1.6, 7.5, 0.0), Vec3::new(0.8, 0.9, 0.9), Mat3::IDENTITY, SUN, METAL)));
    }
    t.with_child(head)
}

fn frost_tower() -> InstanceBuilder {
    let mut t = tower_base("Frost", 90.0, 5.0, 24.0, 0.9, 11.4, [176, 206, 232], 5.6);
    t = t.with_child(pillar("Snow", [0.0, 6.8, 0.0], 7.4, 1.0, [240, 248, 255], SNOW));
    for i in 0..5 {
        let m = rot(i as f32 * 72.0, 0.0, 0.0) * rot(0.0, 18.0, 0.0);
        for b in pyramid("Ice", Vec3::Y * 7.0 + rot(i as f32 * 72.0, 0.0, 0.0) * Vec3::Z * 2.5, 1.5, 3.6, m, [150, 214, 250], ICE) {
            t = t.with_child(b);
        }
    }
    let mut head = model("Head").with_child(tiny(ball("Heart", [0.0, 11.2, 0.0], 1.7, [214, 244, 255], NEON)).with_child(lamp([140, 214, 255], 18.0, 1.8)).with_child(glints([200, 240, 255], 5.0, 1.4)));
    for b in pyramid("Crystal", Vec3::Y * 11.4, 3.0, 4.2, rot(20.0, 0.0, 0.0), [120, 206, 255], ICE) {
        head = head.with_child(clear(b, 0.12));
    }
    for b in pyramid("Crystal", Vec3::Y * 11.4, 3.0, 3.4, rot(20.0, 180.0, 0.0), [96, 178, 240], ICE) {
        head = head.with_child(clear(b, 0.12));
    }
    t.with_child(head)
}

/// A rounded bar for the top of the screen with `cells` side by side.
fn top_bar(cells: &[(&str, &str, f32)], w: i32) -> InstanceBuilder {
    let mut bar = InstanceBuilder::new("Frame")
        .with_name("Top")
        .with_property("AnchorPoint", rbx_dom_weak::types::Vector2::new(0.5, 0.0))
        .with_property("Position", ud(0.5, 0, 0.0, 12))
        .with_property("Size", ud(0.0, w, 0.0, 40))
        .with_property("BackgroundColor3", rgb([16, 18, 26]))
        .with_property("BackgroundTransparency", 0.2f32)
        .with_property("BorderSizePixel", 0i32)
        .with_child(InstanceBuilder::new("UICorner").with_property("CornerRadius", UDim::new(0.0, 20)));
    let mut x = 0.0;
    for (name, words, share) in cells {
        bar = bar.with_child(text("TextLabel", name, words, [0.0, 0.0], ud(x, 0, 0.0, 0), ud(*share, 0, 1.0, 0), 17.0, None).with_property("TextStrokeTransparency", 1.0f32));
        x += share;
    }
    bar
}

fn message(y: f32) -> InstanceBuilder {
    text("TextLabel", "Message", "", [0.5, 0.0], ud(0.5, 0, y, 0), ud(0.86, 0, 0.0, 44), 26.0, None).with_property("TextWrapped", true)
}

fn row(name: &str, w: i32) -> InstanceBuilder {
    InstanceBuilder::new("Frame")
        .with_name(name)
        .with_property("AnchorPoint", rbx_dom_weak::types::Vector2::new(0.5, 1.0))
        .with_property("Position", ud(0.5, 0, 1.0, -18))
        .with_property("Size", ud(0.0, w, 0.0, 62))
        .with_property("BackgroundTransparency", 1.0f32)
        .with_property("Visible", false)
}

fn defense_gui(dom: &mut WeakDom) {
    let button = |name: &str, i: i32, c: Rgb| text("TextButton", name, name, [0.0, 0.0], ud(0.0, i * 104, 0.0, 0), ud(0.0, 96, 1.0, 0), 16.0, Some(c)).with_property("TextWrapped", true);
    let build = row("Build", 304).with_child(button("Arrow", 0, [178, 108, 52])).with_child(button("Cannon", 1, [88, 94, 116])).with_child(button("Frost", 2, [40, 132, 206]));
    let tower = row("Tower", 200).with_child(button("Upgrade", 0, [28, 150, 90])).with_child(button("Sell", 1, [192, 66, 66]));
    let start = text("TextButton", "Start", "Start", [1.0, 0.0], ud(1.0, -16, 0.0, 62), ud(0.0, 132, 0.0, 52), 16.0, Some(COBALT)).with_property("TextWrapped", true).with_property("Visible", false);
    screen(
        dom,
        gui("DefenseGui")
            .with_child(top_bar(&[("Wave", "Wave 0 of 10", 0.38), ("Base", "Castle 20", 0.31), ("Coins", "150 coins", 0.31)], 380))
            .with_child(message(0.17))
            .with_child(build)
            .with_child(tower)
            .with_child(start)
            .with_child(code("LocalScript", "DefenseHud", include_str!("luau/tower_defense_hud.luau"), &[])),
    );
}

// ── The Manor ────────────────────────────────────────────────────────────────

/// Walls with doorways: a run along x or z with gaps left open.
#[allow(clippy::too_many_arguments)]
fn wall_run(mut b: InstanceBuilder, a: [f32; 2], z: [f32; 2], gaps: &[(f32, f32)], h: f32, thick: f32, c: Rgb, mat: u32) -> InstanceBuilder {
    let (from, to) = (Vec3::new(a[0], 0.0, a[1]), Vec3::new(z[0], 0.0, z[1]));
    let len = (to - from).length();
    let dir = (to - from) / len;
    let along_x = dir.x.abs() > 0.5;
    let size = |l: f32, y: f32| if along_x { [l, y, thick] } else { [thick, y, l] };
    let mut at = 0.0;
    let mut piece = |b: InstanceBuilder, s: f32, e: f32, y0: f32, y1: f32| {
        if e - s < 0.2 {
            return b;
        }
        let p = from + dir * (s + e) * 0.5;
        b.with_child(block("Wall", [p.x, (y0 + y1) * 0.5, p.z], size(e - s, y1 - y0), c, mat))
    };
    for &(mid, w) in gaps {
        b = piece(b, at, mid - w * 0.5, 0.0, h);
        b = piece(b, mid - w * 0.5, mid + w * 0.5, 9.6, h); // over the door
        at = mid + w * 0.5;
        // A dark wooden frame around the opening.
        for s in [-0.5f32, 0.5] {
            let p = from + dir * (mid + s * w);
            b = b.with_child(block("Frame", [p.x, 4.9, p.z], if along_x { [0.6, 9.8, thick + 0.6] } else { [thick + 0.6, 9.8, 0.6] }, [66, 44, 34], WOOD));
        }
        let p = from + dir * mid;
        b = b.with_child(block("Frame", [p.x, 9.8, p.z], if along_x { [w + 0.6, 0.7, thick + 0.6] } else { [thick + 0.6, 0.7, w + 0.6] }, [66, 44, 34], WOOD));
    }
    piece(b, at, len, 0.0, h)
}

/// A bare, crooked tree.
fn dead_tree(r: &mut Dice, at: [f32; 3], k: f32) -> InstanceBuilder {
    let c: Rgb = [74, 64, 62];
    let base = Vec3::from(at);
    let mut m = model("Tree");
    let mut limb = |p: Vec3, q: Mat3, len: f32, d: f32| {
        let end = p + q * Vec3::Y * len;
        let b = solid("Limb", CYL, (p + end) * 0.5, Vec3::new(len + d * 0.5, d, d), q * rot(0.0, 0.0, 90.0), c, WOOD);
        (b, end)
    };
    let turn = r.range(0.0, 360.0);
    let q0 = rot(turn, 0.0, 6.0);
    let (b, top) = limb(base - Vec3::Y * 0.5, q0, 8.0 * k, 1.5 * k);
    m = m.with_child(b);
    let (b, mid) = limb(top, rot(turn, 8.0, -16.0), 6.0 * k, 1.05 * k);
    m = m.with_child(b);
    for (i, (p, tilt, len)) in [(top, 52.0f32, 6.4f32), (top, 40.0, 5.2), (mid, 34.0, 4.6), (mid, 48.0, 5.4), (mid, 12.0, 4.4)].into_iter().enumerate() {
        let q = rot(turn + i as f32 * 137.0, 0.0, 0.0) * rot(0.0, tilt, 0.0);
        let (b, end) = limb(p, q, len * k, 0.6 * k);
        m = m.with_child(ghost(b));
        let (b, _) = limb(end, q * rot(0.0, -36.0, 24.0), len * 0.55 * k, 0.34 * k);
        m = m.with_child(tiny(b));
    }
    m
}

fn flicker(range: f32, bright: f32) -> InstanceBuilder {
    attrs(lamp([255, 186, 110], range, bright), &[("Flicker", Variant::Bool(true))])
}

fn candle(at: [f32; 3], light: Option<InstanceBuilder>) -> InstanceBuilder {
    let mut flame = tiny(ball("Flame", [at[0], at[1] + 1.35, at[2]], 0.42, [255, 196, 110], NEON));
    if let Some(l) = light {
        flame = flame.with_child(l);
    }
    model("Candle").with_child(tiny(pillar("Wax", [at[0], at[1] + 0.55, at[2]], 0.5, 1.1, [236, 226, 200], SMOOTH))).with_child(tiny(pillar("Dish", [at[0], at[1] + 0.08, at[2]], 1.0, 0.16, [176, 140, 74], METAL))).with_child(flame)
}

const OAK: Rgb = [96, 62, 44];

fn table(at: [f32; 3], size: [f32; 2], h: f32) -> InstanceBuilder {
    let [x, y, z] = at;
    let mut t = model("Table").with_child(block("Top", [x, y + h, z], [size[0], 0.5, size[1]], OAK, PLANKS));
    for (sx, sz) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        t = t.with_child(block("Leg", [x + sx * (size[0] * 0.5 - 0.5), y + h * 0.5, z + sz * (size[1] * 0.5 - 0.5)], [0.5, h, 0.5], shade(OAK, 0.8), WOOD));
    }
    t
}

fn chair(at: [f32; 3], yaw: f32) -> InstanceBuilder {
    let m = rot(yaw, 0.0, 0.0);
    let p = |x: f32, y: f32, z: f32| Vec3::from(at) + m * Vec3::new(x, y, z);
    model("Chair")
        .with_child(solid("Seat", BLOCK, p(0.0, 2.0, 0.0), Vec3::new(2.2, 0.5, 2.2), m, [120, 40, 44], FABRIC))
        .with_child(solid("Back", BLOCK, p(0.0, 3.9, 1.0), Vec3::new(2.2, 3.6, 0.35), m, OAK, WOOD))
        .with_child(solid("Legs", BLOCK, p(0.0, 0.9, 0.0), Vec3::new(1.7, 1.8, 1.7), m, shade(OAK, 0.7), WOOD))
}

/// Shelves full of old books, facing +z of its turn.
fn bookcase(r: &mut Dice, at: [f32; 3], yaw: f32, w: f32) -> InstanceBuilder {
    let m = rot(yaw, 0.0, 0.0);
    let p = |x: f32, y: f32, z: f32| Vec3::from(at) + m * Vec3::new(x, y, z);
    let mut b = model("Bookcase").with_child(solid("Case", BLOCK, p(0.0, 5.0, -0.7), Vec3::new(w, 10.0, 0.5), m, shade(OAK, 0.7), PLANKS));
    for k in [-0.5f32, 0.5] {
        b = b.with_child(solid("Side", BLOCK, p(k * w, 5.0, 0.0), Vec3::new(0.4, 10.0, 1.8), m, OAK, WOOD));
    }
    for y in [0.3f32, 2.7, 5.1, 7.5, 9.9] {
        b = b.with_child(solid("Shelf", BLOCK, p(0.0, y, 0.0), Vec3::new(w, 0.3, 1.8), m, OAK, WOOD));
    }
    let covers: [Rgb; 6] = [[122, 44, 42], [44, 70, 96], [62, 84, 54], [150, 118, 66], [84, 54, 86], [58, 48, 46]];
    for y in [0.45f32, 2.85, 5.25, 7.65] {
        let mut x = -w * 0.5 + 0.3;
        while x < w * 0.5 - 1.4 {
            let (bw, bh) = (r.range(1.0, 2.6), r.range(1.4, 2.0));
            let bw = bw.min(w * 0.5 - 0.3 - x);
            b = b.with_child(tiny(solid("Books", BLOCK, p(x + bw * 0.5, y + bh * 0.5, 0.05), Vec3::new(bw, bh, 1.2), m, r.pick(&covers), FABRIC)));
            x += bw + if r.range(0.0, 1.0) > 0.72 { 1.2 } else { 0.1 };
        }
    }
    b
}

/// A wardrobe you can hide in; opens towards -z of its turn.
fn wardrobe(at: [f32; 3], yaw: f32) -> InstanceBuilder {
    let m = rot(yaw, 0.0, 0.0);
    let p = |x: f32, y: f32, z: f32| Vec3::from(at) + m * Vec3::new(x, y, z);
    let part = |name: &str, q: Vec3, s: [f32; 3], c: Rgb| solid(name, BLOCK, q, Vec3::from(s), m, c, PLANKS);
    InstanceBuilder::new("Model")
        .with_name("Wardrobe")
        .with_child(part("Back", p(0.0, 5.0, 2.0), [6.4, 10.0, 0.4], shade(OAK, 0.8)))
        .with_child(part("Side", p(-3.1, 5.0, 0.0), [0.4, 10.0, 4.0], OAK))
        .with_child(part("Side", p(3.1, 5.0, 0.0), [0.4, 10.0, 4.0], OAK))
        .with_child(part("Top", p(0.0, 10.1, 0.0), [7.0, 0.5, 4.6], shade(OAK, 1.15)))
        .with_child(part("DoorL", p(-1.55, 5.0, -2.0), [2.9, 9.4, 0.3], shade(OAK, 1.1)))
        .with_child(part("DoorR", p(1.55, 5.0, -2.0), [2.9, 9.4, 0.3], shade(OAK, 1.1)))
        .with_child(tiny(solid("Knob", BALL, p(-0.4, 5.0, -2.3), Vec3::splat(0.4), m, SUN, METAL)))
        .with_child(tiny(solid("Knob", BALL, p(0.4, 5.0, -2.3), Vec3::splat(0.4), m, SUN, METAL)))
        .with_child(hidden(solid("Inside", BLOCK, p(0.0, 3.4, 0.0), Vec3::new(1.0, 1.0, 1.0), m, WHITE, SMOOTH)))
}

fn grave(r: &mut Dice, at: [f32; 3]) -> InstanceBuilder {
    let lean = rot(r.range(-14.0, 14.0), r.range(-7.0, 7.0), r.range(-7.0, 7.0));
    let c = shade([134, 138, 146], r.range(0.82, 1.1));
    let b = Vec3::from(at);
    model("Grave")
        .with_child(solid("Stone", BLOCK, b + lean * Vec3::Y * 1.6, Vec3::new(2.8, 3.4, 0.7), lean, c, SLATE))
        .with_child(solid("Round", CYL, b + lean * Vec3::Y * 3.3, Vec3::new(0.7, 2.8, 2.8), lean * rot(90.0, 0.0, 0.0), c, SLATE))
        .with_child(solid("Mound", BLOCK, b + Vec3::new(0.0, 0.1, 3.0), Vec3::new(3.0, 0.7, 5.4), lean, [84, 70, 58], GROUND))
}

fn key() -> InstanceBuilder {
    let gold: Rgb = [255, 206, 84];
    let part = |name: &str, at: Vec3, size: Vec3, shape: u32, m: Mat3| solid(name, shape, at, size, m, gold, METAL).with_property("CanCollide", false);
    model("Key")
        .with_child(part("Bow", Vec3::ZERO, Vec3::new(0.35, 1.5, 1.5), CYL, rot(90.0, 0.0, 0.0)).with_child(lamp([255, 214, 120], 9.0, 1.6)).with_child(glints([255, 226, 140], 3.0, 1.1)))
        .with_child(part("Shaft", Vec3::new(0.0, -1.4, 0.0), Vec3::new(0.32, 2.2, 0.32), BLOCK, Mat3::IDENTITY))
        .with_child(part("Bit", Vec3::new(0.42, -2.2, 0.0), Vec3::new(0.6, 0.35, 0.28), BLOCK, Mat3::IDENTITY))
        .with_child(part("Bit", Vec3::new(0.36, -1.6, 0.0), Vec3::new(0.5, 0.3, 0.28), BLOCK, Mat3::IDENTITY))
}

fn flashlight() -> InstanceBuilder {
    let part = |name: &str, at: Vec3, size: Vec3, c: Rgb, mat: u32| {
        solid(name, BLOCK, at + Vec3::Y * 20.0, size, Mat3::IDENTITY, c, mat).with_property("Anchored", false).with_property("CanCollide", false).with_property("Massless", true)
    };
    let handle = part("Handle", Vec3::ZERO, Vec3::new(0.5, 0.5, 1.7), [40, 44, 54], METAL);
    let hr = handle.referent();
    let lens = part("Lens", Vec3::new(0.0, 0.0, -1.35), Vec3::new(0.7, 0.7, 0.2), [255, 244, 214], NEON).with_child(
        InstanceBuilder::new("SpotLight")
            .with_name("Beam")
            .with_property("Angle", 62.0f32)
            .with_property("Range", 60.0f32)
            .with_property("Brightness", 4.5f32)
            .with_property("Color", rgb([255, 242, 214]))
            .with_property("Shadows", true)
            .with_property("Face", rbx_dom_weak::types::Enum::from_u32(5)),
    );
    let mut tool = InstanceBuilder::new("Tool")
        .with_name("Flashlight")
        .with_property("ToolTip", "Tap to switch it on and off".to_string())
        .with_property("CanBeDropped", false)
        .with_child(handle);
    for b in [part("Cup", Vec3::new(0.0, 0.0, -1.05), Vec3::new(0.85, 0.85, 0.5), [58, 62, 74], METAL), lens] {
        let joint = InstanceBuilder::new("WeldConstraint").with_property("Part0", Variant::Ref(hr)).with_property("Part1", Variant::Ref(b.referent()));
        tool = tool.with_child(b.with_child(joint));
    }
    tool.with_child(code("LocalScript", "FlashlightScript", include_str!("luau/flashlight.luau"), &[]))
}

pub fn horror(dom: &mut WeakDom) {
    let mut r = Dice(13);
    let hill = |x: f32, z: f32| {
        let away = outside(x, z, [0.0, -20.0], [70.0, 90.0]);
        ease(2.0, 60.0, away) * (18.0 + 12.0 * bumps(x, z, 30.0, 5) + 4.0 * bumps(x, z, 12.0, 6))
    };
    let paint = |x: f32, z: f32, h: f32, slope: f32| {
        let w = 1.4 * bumps(x, z, 8.0, 3);
        if x.abs() + w < 5.4 && (-22.0..96.0).contains(&z) || (x.hypot(z - 14.0) + w < 15.0) {
            "Cobblestone"
        } else if slope > 4.4 {
            "Rock"
        } else if h < 1.0 && bumps(x, z, 16.0, 7) > 0.25 {
            "Mud"
        } else {
            "LeafyGrass"
        }
    };
    let gloom: [(T, Rgb); 4] = [(T::LeafyGrass, [92, 104, 78]), (T::Mud, [96, 82, 70]), (T::Rock, [108, 110, 124]), (T::Cobblestone, [128, 126, 134])];
    Land { half: [36, 41], middle: [0, -4], height: &hill, paint: &paint, sea: None, colors: &gloom, blades: false }.lay(dom);
    spawn(dom, [0.0, 0.25, 46.0], 0.0, 8.0, None);
    music(dom, "Spooky");
    let mut manor = InstanceBuilder::new("Folder").with_name("Manor");

    // ── The house: six rooms joined in a ring.
    let brick: Rgb = [126, 104, 104];
    let paper: Rgb = [112, 92, 84];
    let h = 14.0;
    let mut house = folder("House")
        .with_child(block("Floor", [0.0, -0.1, -52.0], [88.0, 1.0, 64.0], [104, 74, 54], PLANKS))
        .with_child(block("GalleryFloor", [0.0, 0.44, -67.0], [27.0, 0.12, 33.0], [178, 172, 176], TILES))
        .with_child(block("KitchenFloor", [29.0, 0.44, -67.0], [29.0, 0.12, 33.0], [150, 158, 160], TILES))
        .with_child(block("Rug", [0.0, 0.46, -35.0], [10.0, 0.12, 24.0], [118, 34, 40], FABRIC))
        .with_child(block("Rug", [-29.0, 0.46, -66.0], [16.0, 0.12, 14.0], [58, 66, 104], FABRIC))
        .with_child(block("Ceiling", [0.0, 14.5, -52.0], [89.0, 1.0, 65.0], [86, 68, 56], PLANKS));
    let door = 7.0;
    house = wall_run(house, [-44.5, -20.0], [44.5, -20.0], &[(44.5, 8.0)], h, 1.4, brick, BRICK);
    house = wall_run(house, [-44.5, -84.0], [44.5, -84.0], &[], h, 1.4, brick, BRICK);
    house = wall_run(house, [-44.0, -84.0], [-44.0, -20.0], &[], h, 1.4, brick, BRICK);
    house = wall_run(house, [44.0, -84.0], [44.0, -20.0], &[(17.0, door)], h, 1.4, brick, BRICK);
    house = wall_run(house, [-14.0, -83.5], [-14.0, -20.5], &[(16.5, door), (48.5, door)], h, 0.9, paper, PLASTER);
    house = wall_run(house, [14.0, -83.5], [14.0, -20.5], &[(16.5, door), (48.5, door)], h, 0.9, paper, PLASTER);
    house = wall_run(house, [-43.5, -50.0], [43.5, -50.0], &[(14.5, door), (43.5, door), (72.5, door)], h, 0.9, paper, PLASTER);
    // Upstairs, seen from outside: brick, lit windows, steep roofs, a tower.
    let roof: Rgb = [70, 72, 92];
    house = house
        .with_child(block("Upstairs", [0.0, 21.0, -52.0], [84.0, 12.0, 60.0], brick, BRICK))
        .with_child(block("Belt", [0.0, 14.9, -52.0], [91.0, 0.9, 67.0], [150, 144, 146], LIMESTONE))
        .with_child(block("Belt", [0.0, 27.2, -52.0], [87.0, 0.9, 63.0], [150, 144, 146], LIMESTONE));
    for b in gable(Vec3::new(0.0, 27.6, -52.0), 88.0, 64.0, 21.0, Mat3::IDENTITY, roof, SHINGLES) {
        house = house.with_child(b);
    }
    for x in [-29.0f32, 29.0] {
        // A gabled bay at each end of the front.
        house = house.with_child(block("Bay", [x, 14.0, -18.6], [20.0, 28.0, 4.4], shade(brick, 1.05), BRICK));
        for b in gable(Vec3::new(x, 27.8, -26.0), 24.0, 23.0, 15.0, rot(90.0, 0.0, 0.0), roof, SHINGLES) {
            house = house.with_child(b);
        }
        for (dx, y, lit) in [(-5.0f32, 6.8f32, x < 0.0), (5.0, 6.8, false), (-5.0, 21.0, false), (5.0, 21.0, x > 0.0)] {
            house = window(house, Vec3::new(x + dx, y, -16.3), Mat3::IDENTITY, 4.0, 6.4, lit);
        }
        house = window(house, Vec3::new(x, 33.0, -13.5), Mat3::IDENTITY, 3.4, 4.6, true);
    }
    for x in [-9.0f32, 0.0, 9.0] {
        house = window(house, Vec3::new(x, 21.4, -21.9), Mat3::IDENTITY, 3.8, 6.4, x == 0.0);
    }
    for (x, yaw) in [(-44.8f32, -90.0f32), (44.8, 90.0)] {
        for z in [-34.0f32, -76.0] {
            house = window(house, Vec3::new(x, 6.8, z), rot(yaw, 0.0, 0.0), 4.0, 6.0, z < -50.0);
        }
    }
    house = house
        .with_child(block("Turret", [0.0, 36.0, -36.0], [15.0, 26.0, 15.0], shade(brick, 0.94), BRICK))
        .with_child(block("TurretBelt", [0.0, 48.6, -36.0], [17.0, 1.0, 17.0], [150, 144, 146], LIMESTONE));
    for b in pyramid("TurretRoof", Vec3::new(0.0, 49.0, -36.0), 19.0, 22.0, Mat3::IDENTITY, roof, SHINGLES) {
        house = house.with_child(b);
    }
    house = window(house, Vec3::new(0.0, 41.0, -28.3), Mat3::IDENTITY, 4.6, 7.6, true);
    for (x, z) in [(-24.0f32, -64.0f32), (22.0, -66.0)] {
        house = house.with_child(block("Chimney", [x, 44.0, z], [5.0, 26.0, 4.0], [116, 88, 84], BRICK)).with_child(block("ChimneyCap", [x, 57.2, z], [6.4, 1.0, 5.4], [150, 144, 146], CONCRETE));
    }
    // The porch.
    house = house.with_child(block("Step", [0.0, 0.0, -15.0], [20.0, 0.8, 9.0], [142, 140, 148], SLATE)).with_child(block("PorchRoof", [0.0, 12.4, -15.4], [22.0, 1.0, 10.0], [150, 144, 146], LIMESTONE));
    for b in gable(Vec3::new(0.0, 12.8, -15.4), 11.0, 22.0, 6.0, rot(90.0, 0.0, 0.0), roof, SHINGLES) {
        house = house.with_child(b);
    }
    for x in [-9.0f32, -5.6, 5.6, 9.0] {
        house = house.with_child(pillar("Column", [x, 6.2, -11.6], 1.5, 11.6, [164, 160, 164], LIMESTONE)).with_child(block("Plinth", [x, 0.9, -11.6], [2.4, 1.2, 2.4], [164, 160, 164], LIMESTONE));
    }
    // Both front doors stand open.
    for k in [-1.0f32, 1.0] {
        house = house.with_child(turned("Door", [k * 4.4, 4.9, -17.4], [0.4, 9.2, 4.0], k * 12.0, [78, 40, 34], PLANKS));
    }
    manor = manor.with_child(house);

    // ── Rooms.
    let mut rooms = folder("Furniture");
    let floor = 0.4;
    // The hall: a staircase that has fallen in, a clock, a chandelier.
    for i in 0..5 {
        rooms = rooms.with_child(block("Stair", [-10.5, floor + 0.7 + i as f32 * 1.3, -26.0 - i as f32 * 2.0], [5.6, 1.4 + i as f32 * 2.6, 2.0], OAK, PLANKS));
    }
    rooms = rooms
        .with_child(solid("Beam", BLOCK, Vec3::new(-10.0, 9.0, -40.0), Vec3::new(1.4, 14.0, 1.4), rot(0.0, 40.0, 14.0), shade(OAK, 0.7), WOOD))
        .with_child(block("Clock", [11.8, 5.2, -26.0], [2.4, 9.6, 2.4], shade(OAK, 0.8), WOOD))
        .with_child(tiny(solid("ClockFace", CYL, Vec3::new(10.5, 8.0, -26.0), Vec3::new(0.2, 1.8, 1.8), Mat3::IDENTITY, [236, 226, 200], SMOOTH)))
        .with_child(table([10.6, floor, -40.0], [5.0, 3.0], 3.0))
        .with_child(candle([9.4, floor + 3.2, -40.0], Some(flicker(26.0, 1.5))));
    let mut chandelier = model("Chandelier").with_child(tiny(pillar("Chain", [0.0, 12.4, -35.0], 0.2, 3.6, IRON, METAL))).with_child(tiny(pillar("Ring", [0.0, 10.6, -35.0], 5.6, 0.35, [150, 116, 60], METAL)));
    for i in 0..6 {
        let a = (i as f32 * 60.0).to_radians();
        chandelier = chandelier.with_child(tiny(pillar("Wax", [a.sin() * 2.6, 11.2, -35.0 + a.cos() * 2.6], 0.36, 0.9, [236, 226, 200], SMOOTH)));
        chandelier = chandelier.with_child(tiny(ball("Flame", [a.sin() * 2.6, 11.9, -35.0 + a.cos() * 2.6], 0.36, [255, 196, 110], NEON)));
    }
    rooms = rooms.with_child(chandelier.with_child(tiny(hidden(block("Light", [0.0, 10.0, -35.0], [0.5, 0.5, 0.5], WHITE, SMOOTH))).with_child(flicker(40.0, 1.5))));
    // The library.
    for (x, z, yaw, w) in [(-42.4f32, -35.0f32, 90.0f32, 26.0f32), (-32.0, -22.2, 180.0, 16.0), (-22.0, -48.0, 0.0, 8.0), (-37.0, -48.0, 0.0, 6.0)] {
        rooms = rooms.with_child(bookcase(&mut r, [x, floor, z], yaw, w));
    }
    rooms = rooms
        .with_child(table([-35.0, floor, -30.0], [8.0, 4.4], 3.1))
        .with_child(chair([-35.0, floor, -26.4], 0.0))
        .with_child(candle([-37.6, floor + 3.3, -30.6], Some(flicker(24.0, 1.4))))
        .with_child(tiny(turned("Book", [-34.0, floor + 3.6, -30.0], [1.6, 0.4, 2.2], 20.0, [122, 44, 42], FABRIC)))
        .with_child(ball("Globe", [-18.0, floor + 3.2, -24.0], 3.0, [96, 120, 126], SMOOTH))
        .with_child(pillar("GlobeFoot", [-18.0, floor + 0.9, -24.0], 1.6, 1.8, OAK, WOOD));
    // The dining room.
    rooms = rooms.with_child(table([34.0, floor, -32.0], [6.0, 17.0], 3.1)).with_child(tiny(block("Cloth", [34.0, floor + 3.4, -32.0], [3.0, 0.1, 17.4], [150, 132, 118], FABRIC)));
    for z in [-38.0f32, -32.0, -26.0] {
        rooms = rooms.with_child(chair([38.6, floor, z], 90.0)).with_child(tiny(pillar("Plate", [35.8, floor + 3.5, z], 1.6, 0.14, WHITE, SMOOTH)));
        if z != -32.0 {
            rooms = rooms.with_child(chair([29.6, floor, z], -90.0));
        }
    }
    rooms = rooms.with_child(turned("Fallen", [24.0, floor + 0.9, -26.0], [2.2, 1.8, 3.6], 40.0, OAK, WOOD));
    rooms = rooms.with_child(candle([34.0, floor + 3.4, -35.0], None)).with_child(candle([34.0, floor + 3.4, -29.0], Some(flicker(26.0, 1.4))));
    // The gallery: pictures, a dry pedestal, a broken pillar.
    for (x, w, c) in [(-8.0f32, 6.0f32, [92, 58, 48] as Rgb), (0.0, 7.0, [52, 66, 78]), (8.0, 6.0, [78, 74, 50])] {
        rooms = rooms.with_child(tiny(block("PictureFrame", [x, 7.6, -83.0], [w, 7.0, 0.4], [158, 122, 62], METAL))).with_child(tiny(block("Picture", [x, 7.6, -82.8], [w - 1.0, 6.0, 0.3], c, FABRIC)));
        rooms = rooms.with_child(tiny(ball("Face", [x, 8.4, -82.75], 1.5, [196, 176, 150], SMOOTH))).with_child(tiny(block("Coat", [x, 6.1, -82.68], [2.6, 2.6, 0.14], [34, 32, 40], FABRIC)));
    }
    rooms = rooms
        .with_child(block("Pedestal", [0.0, floor + 1.8, -77.0], [3.0, 3.6, 3.0], [186, 182, 188], MARBLE))
        .with_child(block("PedestalTop", [0.0, floor + 3.8, -77.0], [3.8, 0.5, 3.8], [186, 182, 188], MARBLE))
        .with_child(pillar("Pillar", [-10.8, 7.2, -54.0], 2.0, 13.6, [176, 172, 178], MARBLE))
        .with_child(pillar("Pillar", [10.8, 7.2, -54.0], 2.0, 13.6, [176, 172, 178], MARBLE))
        .with_child(candle([-10.8, floor, -80.0], Some(flicker(30.0, 1.5))));
    // The bedroom.
    rooms = rooms
        .with_child(block("Bed", [-37.0, floor + 1.2, -76.0], [8.0, 2.0, 13.0], OAK, PLANKS))
        .with_child(block("Mattress", [-37.0, floor + 2.6, -75.6], [7.4, 1.2, 12.0], [178, 170, 158], FABRIC))
        .with_child(block("Blanket", [-37.0, floor + 2.8, -72.8], [7.8, 1.2, 6.8], [92, 36, 42], FABRIC))
        .with_child(block("Pillow", [-37.0, floor + 3.4, -80.0], [5.6, 0.9, 2.4], [212, 206, 194], FABRIC))
        .with_child(block("Headboard", [-37.0, floor + 4.0, -82.6], [8.6, 7.6, 0.6], shade(OAK, 0.8), WOOD))
        .with_child(table([-28.6, floor, -81.0], [3.6, 3.0], 2.6))
        .with_child(candle([-29.4, floor + 2.8, -81.4], Some(flicker(26.0, 1.4))))
        .with_child(block("Chest", [-19.0, floor + 1.2, -80.6], [5.4, 2.4, 3.4], [112, 78, 48], PLANKS))
        .with_child(block("ChestLid", [-19.0, floor + 2.7, -80.6], [5.8, 0.7, 3.8], [84, 56, 40], WOOD));
    // The kitchen.
    rooms = rooms
        .with_child(block("Counter", [30.0, floor + 1.6, -81.8], [22.0, 3.2, 3.2], [116, 92, 76], PLANKS))
        .with_child(block("CounterTop", [30.0, floor + 3.4, -81.6], [22.6, 0.5, 3.8], [148, 146, 152], SLATE))
        .with_child(block("Stove", [41.0, floor + 2.0, -73.5], [4.4, 4.0, 5.6], [48, 50, 58], METAL))
        .with_child(tiny(block("Embers", [38.75, floor + 1.4, -73.5], [0.2, 1.6, 3.4], [255, 104, 44], NEON)).with_child(flicker(22.0, 1.7)))
        .with_child(pillar("Flue", [41.6, 9.4, -73.5], 1.2, 10.0, [48, 50, 58], METAL))
        .with_child(table([24.0, floor, -72.5], [6.4, 4.4], 3.0))
        .with_child(barrel([17.4, floor, -80.4], 2.6))
        .with_child(crate_box([17.6, floor, -55.0], 3.2, 12.0))
        .with_child(tiny(pillar("Pot", [34.0, floor + 4.3, -81.6], 1.8, 1.4, [120, 84, 58], METAL)));
    manor = manor.with_child(rooms);

    let mut wardrobes = InstanceBuilder::new("Folder").with_name("Wardrobes");
    for (at, yaw) in [([-17.4f32, floor, -40.6f32], 90.0f32), ([-41.2, floor, -56.0], -90.0), ([40.9, floor, -44.0], 90.0), ([10.8, floor, -60.6], 90.0), ([17.4, floor, -34.4 - 2.0], -90.0)] {
        wardrobes = wardrobes.with_child(wardrobe(at, yaw));
    }
    manor = manor.with_child(wardrobes);

    // ── The grounds.
    let mut grounds = folder("Grounds");
    // A dry fountain.
    grounds = grounds
        .with_child(pillar("Basin", [0.0, 0.7, 14.0], 15.0, 1.6, [132, 132, 142], COBBLE))
        .with_child(pillar("Water", [0.0, 1.0, 14.0], 13.0, 1.4, [38, 48, 54], SLATE))
        .with_child(pillar("Stem", [0.0, 3.0, 14.0], 2.2, 5.0, [146, 146, 154], LIMESTONE))
        .with_child(pillar("Bowl", [0.0, 5.6, 14.0], 6.4, 0.9, [146, 146, 154], LIMESTONE))
        .with_child(pillar("Robe", [0.0, 8.0, 14.0], 1.9, 4.4, [128, 130, 138], SLATE))
        .with_child(ball("StatueHead", [0.0, 11.0, 14.0], 1.7, [128, 130, 138], SLATE));
    for i in 0..11 {
        let (x, z) = (-32.0 - (i % 4) as f32 * 7.6, 4.0 + (i / 4) as f32 * 13.0);
        let off = r.range(-1.0, 1.0);
        grounds = grounds.with_child(grave(&mut r, [x + off, 0.0, z]));
    }
    // A crypt and a garden shed, both open.
    let crypt = [-48.0f32, 0.0f32, 52.0f32];
    grounds = grounds
        .with_child(block("Crypt", [crypt[0], 5.0, crypt[2] + 6.6], [15.0, 10.0, 1.2], [126, 128, 138], LIMESTONE))
        .with_child(block("Crypt", [crypt[0] - 7.0, 5.0, crypt[2]], [1.2, 10.0, 14.0], [126, 128, 138], LIMESTONE))
        .with_child(block("Crypt", [crypt[0] + 7.0, 5.0, crypt[2]], [1.2, 10.0, 14.0], [126, 128, 138], LIMESTONE))
        .with_child(block("Tomb", [crypt[0], 1.7, crypt[2] + 2.0], [4.4, 3.4, 8.0], [146, 146, 154], MARBLE))
        .with_child(block("TombLid", [crypt[0] + 0.6, 3.7, crypt[2] + 2.0], [5.2, 0.7, 8.8], [160, 160, 168], MARBLE));
    for b in gable(Vec3::new(crypt[0], 10.0, crypt[2]), 18.0, 18.0, 5.0, rot(90.0, 0.0, 0.0), [98, 100, 114], SLATE) {
        grounds = grounds.with_child(b);
    }
    for x in [-5.4f32, 5.4] {
        grounds = grounds.with_child(pillar("Column", [crypt[0] + x, 5.0, crypt[2] - 7.6], 1.6, 10.0, [146, 146, 154], LIMESTONE));
    }
    let shed = [48.0f32, 0.0f32, 46.0f32];
    grounds = grounds
        .with_child(block("Shed", [shed[0], 4.0, shed[2] + 6.0], [14.0, 8.0, 0.8], [104, 80, 62], PLANKS))
        .with_child(block("Shed", [shed[0] + 6.8, 4.0, shed[2]], [0.8, 8.0, 12.4], [104, 80, 62], PLANKS))
        .with_child(block("Shed", [shed[0] - 6.8, 4.0, shed[2] + 2.4], [0.8, 8.0, 7.6], [104, 80, 62], PLANKS))
        .with_child(table([shed[0] + 2.4, 0.0, shed[2] + 3.4], [7.0, 3.6], 3.0))
        .with_child(crate_box([shed[0] - 3.8, 0.0, shed[2] + 3.4], 3.0, 10.0))
        .with_child(candle([shed[0] + 5.0, 3.3, shed[2] + 3.6], Some(flicker(22.0, 1.5))));
    for b in gable(Vec3::new(shed[0], 8.0, shed[2]), 17.0, 15.0, 4.6, Mat3::IDENTITY, [84, 74, 70], SHINGLES) {
        grounds = grounds.with_child(b);
    }
    for (x, z, lit) in [(-9.0f32, 34.0f32, true), (9.0, 34.0, false), (-10.0, -3.0, false), (10.0, -3.0, true), (-9.0, 58.0, false), (9.0, 58.0, true)] {
        grounds = grounds.with_child(street_lamp([x, 0.0, z], 10.0, lit.then_some(34.0)));
    }
    for (x, z, k) in [(-27.0f32, 0.0f32, 1.7f32), (26.0, 6.0, 1.9), (56.0, 10.0, 1.6), (-58.0, 30.0, 1.8), (34.0, 28.0, 1.3), (57.0, -30.0, 1.9), (-57.0, -20.0, 1.9), (-57.0, -70.0, 1.7), (56.0, -86.0, 1.8), (20.0, -96.0, 1.6), (-24.0, -96.0, 1.5)] {
        grounds = grounds.with_child(dead_tree(&mut r, [x, 0.0, z], k));
    }
    for i in 0..44 {
        let a = i as f32 * 2.399;
        let (x, z) = (a.sin() * (84.0 + (i % 5) as f32 * 11.0), -20.0 + a.cos() * (106.0 + (i % 4) as f32 * 10.0));
        if x.abs() > 138.0 || !(-172.0..138.0).contains(&z) || (z > 60.0 && x.abs() < 26.0) {
            continue;
        }
        let at = [x, hill(x, z) - 0.6, z];
        let k = r.range(1.7, 2.7);
        grounds = grounds.with_child(if i % 3 == 0 { dead_tree(&mut r, at, k * 0.8) } else { pine_tree(&mut r, at, k, false) });
    }
    // The wall around it all, with a gate of iron at the front.
    let wall: Rgb = [118, 110, 116];
    for (a, z) in [([-66.0f32, 72.0f32], [-12.0f32, 72.0f32]), ([12.0, 72.0], [66.0, 72.0]), ([-66.0, -108.0], [66.0, -108.0]), ([-66.0, -108.0], [-66.0, 72.0]), ([66.0, -108.0], [66.0, 72.0])] {
        let (p, q) = (Vec3::new(a[0], 0.0, a[1]), Vec3::new(z[0], 0.0, z[1]));
        let len = (q - p).length();
        let mid = (p + q) * 0.5;
        let along_x = (q - p).x.abs() > 1.0;
        let s = |t: f32, y: f32| if along_x { [len, y, t] } else { [t, y, len] };
        grounds = grounds.with_child(block("GardenWall", [mid.x, 4.0, mid.z], s(1.8, 9.0), wall, BRICK)).with_child(block("Cap", [mid.x, 8.8, mid.z], s(2.8, 0.7), [142, 140, 148], SLATE));
        let n = (len / 22.0).round() as i32;
        for i in 0..=n {
            let c = p + (q - p) * (i as f32 / n as f32);
            grounds = grounds.with_child(block("Pier", [c.x, 5.0, c.z], [3.4, 11.0, 3.4], shade(wall, 0.92), BRICK)).with_child(block("PierCap", [c.x, 10.8, c.z], [4.4, 0.8, 4.4], [142, 140, 148], SLATE));
        }
    }
    manor = manor.with_child(grounds);
    let mut gate = InstanceBuilder::new("Folder").with_name("Gate");
    for (name, k) in [("Left", -1.0f32), ("Right", 1.0)] {
        let mut half = model(name);
        for i in 0..5 {
            half = half.with_child(block("Bar", [k * (1.0 + i as f32 * 2.0), 6.0, 72.0], [0.45, 12.0, 0.45], IRON, METAL)).with_child(tiny(ball("Tip", [k * (1.0 + i as f32 * 2.0), 12.2, 72.0], 0.8, IRON, METAL)));
        }
        for y in [1.2f32, 6.0, 10.6] {
            half = half.with_child(block("Rail", [k * 5.0, y, 72.0], [9.6, 0.5, 0.5], IRON, METAL));
        }
        gate = gate.with_child(half);
    }
    for k in [-1.0f32, 1.0] {
        gate = gate.with_child(block("Post", [k * 11.6, 7.0, 72.0], [4.0, 15.0, 4.0], shade(wall, 0.9), BRICK)).with_child(block("PostCap", [k * 11.6, 14.8, 72.0], [5.2, 0.9, 5.2], [142, 140, 148], SLATE)).with_child(tiny(ball("Orb", [k * 11.6, 16.6, 72.0], 2.8, [142, 140, 148], SLATE)));
    }
    gate = gate.with_child(tiny(block("Lock", [0.0, 5.4, 71.6], [1.4, 1.8, 0.6], [176, 140, 74], METAL))).with_child(hidden(block("Exit", [0.0, 5.0, 82.0], [22.0, 12.0, 8.0], MINT, SMOOTH)));
    manor = manor.with_child(gate);

    // Where the keys can turn up, and the places the Watcher walks between.
    let mut spots = InstanceBuilder::new("Folder").with_name("KeySpots");
    for (name, at) in [
        ("Library", [-32.4f32, 6.4f32, -30.0f32]),
        ("Hall", [11.6, 6.0, -40.0]),
        ("Dining room", [34.0, 6.2, -24.6]),
        ("Gallery", [0.0, 7.4, -77.0]),
        ("Bedside", [-27.8, 5.8, -80.6]),
        ("Chest", [-19.0, 5.8, -80.6]),
        ("Kitchen", [27.0, 6.8, -81.0]),
        ("Kitchen table", [24.0, 6.4, -72.5]),
        ("Crypt", [-48.0, 6.8, 54.0]),
        ("Shed", [49.0, 6.0, 49.4]),
    ] {
        spots = spots.with_child(place(name, at));
    }
    manor = manor.with_child(spots);
    let mut nodes = InstanceBuilder::new("Folder").with_name("Nodes");
    for (name, x, z) in [
        ("Hall", 1.0f32, -35.0f32),
        ("HallFront", 0.0, -24.0),
        ("Library", -26.0, -35.0),
        ("Dining", 24.0, -35.0),
        ("Start", 0.0, -67.0),
        ("Bedroom", -26.0, -67.0),
        ("Kitchen", 29.0, -65.0),
        ("Door1", -14.0, -35.0),
        ("Door2", 14.0, -35.0),
        ("Door3", 0.0, -50.0),
        ("Door4", -29.0, -50.0),
        ("Door5", 29.0, -50.0),
        ("Door6", -14.0, -67.0),
        ("Door7", 14.0, -67.0),
        ("Door8", 44.0, -67.0),
        ("Door9", 0.0, -19.5),
        ("Porch", 0.0, -9.0),
        ("East", 53.0, -60.0),
        ("EastFront", 50.0, -6.0),
        ("West", -52.0, -6.0),
        ("Yard1", 22.0, 14.0),
        ("Yard2", -20.0, 14.0),
        ("Yard3", 0.0, 32.0),
        ("Yard4", 40.0, 36.0),
        ("Yard5", -44.0, 40.0),
        ("NorthEast", 52.0, -97.0),
        ("NorthWest", -52.0, -97.0),
        ("WestWall", -54.0, -46.0),
    ] {
        nodes = nodes.with_child(place(name, [x, 3.4, z]));
    }
    manor = manor.with_child(nodes);
    put(dom, manor);
    put(dom, drift([0.0, 5.0, 10.0], [130.0, 8.0, 120.0], [150, 160, 190], 7.0));

    let store = service(dom, "ServerStorage");
    dom.insert(store, key());
    let pack = service(dom, "StarterPack");
    dom.insert(pack, flashlight());
    server(
        dom,
        code(
            "Script",
            "Manor",
            include_str!("luau/horror.luau"),
            &[("Keys", n(5.0)), ("WalkSpeed", n(8.0)), ("RunSpeed", n(14.5)), ("Sight", n(48.0)), ("Damage", n(60.0)), ("Forgets", n(5.0)), ("GateHalf", n(4.8))],
        ),
    );
    // Four red edges the heartbeat fades in.
    let mut edges = InstanceBuilder::new("Folder").with_name("Edges");
    for (name, pos, size, turn) in [
        ("Left", ud(0.0, 0, 0.0, 0), ud(0.2, 0, 1.0, 0), 0.0f32),
        ("Right", ud(0.8, 0, 0.0, 0), ud(0.2, 0, 1.0, 0), 180.0),
        ("Top", ud(0.0, 0, 0.0, 0), ud(1.0, 0, 0.28, 0), 90.0),
        ("Bottom", ud(0.0, 0, 0.72, 0), ud(1.0, 0, 0.28, 0), 270.0),
    ] {
        edges = edges.with_child(
            InstanceBuilder::new("Frame")
                .with_name(name)
                .with_property("Position", pos)
                .with_property("Size", size)
                .with_property("BackgroundColor3", rgb([150, 8, 12]))
                .with_property("BackgroundTransparency", 1.0f32)
                .with_property("BorderSizePixel", 0i32)
                .with_property("Active", false)
                .with_child(InstanceBuilder::new("UIGradient").with_property("Rotation", turn).with_property("Transparency", curve(&[0.0, 0.55, 1.0]))),
        );
    }
    screen(
        dom,
        gui("ManorGui")
            .with_child(edges)
            .with_child(text("TextLabel", "Goal", "Keys 0 of 5", [0.5, 0.0], ud(0.5, 0, 0.0, 12), ud(0.0, 210, 0.0, 40), 18.0, Some([16, 16, 22])).with_property("BackgroundTransparency", 0.25f32))
            .with_child(message(0.18))
            .with_child(code("LocalScript", "ManorHud", include_str!("luau/horror_hud.luau"), &[])),
    );
    mood(dom, Mood { time: "23:20:00", latitude: 28.0, ambient: [88, 98, 142], sun: 1.6, haze: [72, 82, 120], density: 0.34 });
    camera(dom, [-15.0, 9.0, 52.0], [5.0, 17.0, -26.0]);
}

// ── Battle Arena ─────────────────────────────────────────────────────────────

pub fn arena(dom: &mut WeakDom) {
    let mut r = Dice(23);
    const R: f32 = 62.0;
    let hill = |x: f32, z: f32| {
        let d = x.hypot(z);
        ease(R + 34.0, R + 74.0, d) * (12.0 + 12.0 * bumps(x, z, 36.0, 5) + 3.0 * bumps(x, z, 13.0, 6))
    };
    let paint = |x: f32, z: f32, _: f32, slope: f32| {
        let d = x.hypot(z) + 2.0 * bumps(x, z, 9.0, 3);
        if d < R + 6.0 {
            "Sand"
        } else if slope > 3.4 {
            "Sandstone"
        } else if bumps(x, z, 22.0, 9) > 0.1 {
            "Ground"
        } else {
            "Grass"
        }
    };
    let colors: [(T, Rgb); 4] = [(T::Sand, [226, 200, 158]), (T::Sandstone, [204, 158, 112]), (T::Ground, [188, 156, 112]), (T::Grass, [148, 164, 84])];
    Land { half: [35, 35], middle: [0, 0], height: &hill, paint: &paint, sea: None, colors: &colors, blades: false }.lay(dom);
    spawn(dom, [0.0, 0.2, 50.0], 0.0, 8.0, None);
    music(dom, "Battle");
    let mut arena = InstanceBuilder::new("Folder").with_name("Arena").with_child(place("Middle", [0.0, 5.0, 0.0]));

    // ── The ring: wall, three rows of seats, an arcade on top.
    let stone: Rgb = [218, 192, 152];
    let pale: Rgb = [238, 220, 186];
    let mut ring = folder("Stands");
    let segs = 28;
    let banners: [Rgb; 4] = [[196, 48, 48], [48, 92, 196], [226, 164, 48], [52, 138, 84]];
    let cloth: [Rgb; 6] = [[206, 70, 62], [70, 112, 200], [236, 186, 72], [92, 160, 96], [150, 96, 180], [236, 226, 208]];
    for i in 0..segs {
        let yaw = i as f32 * 360.0 / segs as f32;
        let m = rot(yaw, 0.0, 0.0);
        let at = |d: f32, x: f32, y: f32| m * Vec3::new(x, y, d);
        let w = |d: f32| 2.0 * d * (std::f32::consts::PI / segs as f32).tan() + 0.25;
        let gate = i % 7 == 0;
        let b = |name: &str, d: f32, x: f32, y: f32, s: [f32; 3], c: Rgb, mat: u32| solid(name, BLOCK, at(d, x, y), Vec3::from(s), m, c, mat);
        let f = r.range(0.95, 1.05);
        if gate {
            // A dark gateway with a portcullis.
            for k in [-1.0f32, 1.0] {
                ring = ring.with_child(b("GatePost", R + 1.6, k * 5.8, 6.0, [3.4, 13.0, 5.0], pale, LIMESTONE));
            }
            ring = ring
                .with_child(b("GateTop", R + 1.6, 0.0, 11.4, [15.4, 2.6, 5.2], pale, LIMESTONE))
                .with_child(b("GateDark", R + 3.4, 0.0, 5.0, [8.6, 10.4, 0.6], [40, 32, 30], SLATE));
            for k in -2i32..=2 {
                ring = ring.with_child(b("Bar", R + 1.4, k as f32 * 1.9, 5.0, [0.45, 10.4, 0.45], IRON, METAL));
            }
            for y in [2.6f32, 6.0] {
                ring = ring.with_child(b("Bar", R + 1.4, 0.0, y, [8.6, 0.45, 0.4], IRON, METAL));
            }
        } else {
            ring = ring.with_child(b("Wall", R + 1.0, 0.0, 4.6, [w(R + 1.0), 10.0, 2.0], shade(stone, f), SANDSTONE));
        }
        ring = ring.with_child(b("Ledge", R + 1.2, 0.0, 10.0, [w(R + 2.0), 0.9, 3.4], pale, LIMESTONE));
        for t in 0..3 {
            let (d, y) = (R + 5.0 + t as f32 * 5.0, 9.6 + t as f32 * 3.0);
            ring = ring.with_child(b("Seats", d, 0.0, y * 0.5 + if t == 0 { 3.0 } else { 4.4 }, [w(d + 2.5), if t == 0 { 3.6 } else { 5.0 }, 5.2], shade(stone, 1.02 - t as f32 * 0.05), SANDSTONE));
        }
        // The arcade behind the last row.
        let d = R + 19.0;
        ring = ring
            .with_child(b("BackWall", d + 1.6, 0.0, 10.0, [w(d + 2.4), 21.0, 1.6], shade(stone, 0.88 * f), SANDSTONE))
            .with_child(b("Pillar", d, 0.0, 21.0, [2.6, 11.0, 2.6], pale, LIMESTONE))
            .with_child(b("Beam", d + 0.4, 0.0, 27.4, [w(d + 1.8), 2.4, 3.6], pale, LIMESTONE))
            .with_child(b("Cornice", d + 0.4, 0.0, 29.0, [w(d + 2.4), 0.8, 4.8], shade(pale, 0.94), LIMESTONE));
        if i % 2 == 1 {
            let c = banners[(i / 2 % 4) as usize];
            ring = ring
                .with_child(tiny(b("Banner", R - 0.1, 0.0, 5.2, [4.4, 7.2, 0.2], c, FABRIC)))
                .with_child(tiny(b("Stripe", R - 0.22, 0.0, 5.2, [1.2, 7.2, 0.16], WHITE, FABRIC)))
                .with_child(flag(at(d + 0.4, 0.0, 29.2).into(), 8.0, yaw + 40.0, c));
        } else if !gate {
            ring = ring.with_child(torch(at(R - 0.6, 0.0, 5.6).into(), None));
        }
        // People in the seats: a body and a head each.
        for t in 0..3 {
            for k in 0..2 {
                if r.range(0.0, 1.0) < 0.46 {
                    continue;
                }
                let (d, y) = (R + 5.0 + t as f32 * 5.0, [11.2f32, 13.2, 14.7][t as usize]);
                let x = (k as f32 - 0.5) * w(d) * 0.5 + r.range(-1.6, 1.6);
                let p = at(d, x, y);
                ring = ring
                    .with_child(tiny(solid("Fan", BLOCK, p + Vec3::Y * 1.3, Vec3::new(1.7, 2.6, 1.1), m, r.pick(&cloth), FABRIC)))
                    .with_child(tiny(ball("Head", (p + Vec3::Y * 3.2).into(), 1.3, r.pick(&[[240, 200, 166], [196, 140, 104], [128, 88, 66]]), SMOOTH)));
            }
        }
    }
    arena = arena.with_child(ring);

    // ── The floor: a round stage in the middle with four ramps.
    let mut stage = folder("Stage")
        .with_child(pillar("Stage", [0.0, 2.0, 0.0], 30.0, 4.2, stone, BRICK))
        .with_child(pillar("StageTop", [0.0, 4.2, 0.0], 31.4, 0.6, pale, LIMESTONE))
        .with_child(pillar("Mosaic", [0.0, 4.56, 0.0], 20.0, 0.14, [176, 72, 58], MARBLE))
        .with_child(pillar("Mosaic", [0.0, 4.62, 0.0], 15.0, 0.14, pale, MARBLE))
        .with_child(pillar("Mosaic", [0.0, 4.68, 0.0], 7.0, 0.14, [222, 168, 72], MARBLE));
    for i in 0..4 {
        let yaw = i as f32 * 90.0;
        let m = rot(yaw, 0.0, 0.0);
        // A wedge climbs towards its +z.
        stage = stage.with_child(solid("Ramp", WEDGE, m * Vec3::new(0.0, 2.2, -20.6), Vec3::new(9.0, 4.5, 12.6), m, shade(stone, 0.95), SANDSTONE));
        let q = rot(yaw + 45.0, 0.0, 0.0);
        let p = q * Vec3::new(0.0, 0.0, 12.6);
        stage = stage
            .with_child(block("Plinth", [p.x, 5.2, p.z], [3.0, 1.6, 3.0], pale, LIMESTONE))
            .with_child(pillar("Column", [p.x, 11.0, p.z], 2.0, if i == 2 { 6.0 } else { 10.4 }, pale, MARBLE));
        if i != 2 {
            stage = stage.with_child(block("Capital", [p.x, 16.6, p.z], [3.2, 1.0, 3.2], pale, LIMESTONE)).with_child(torch([p.x, 18.2, p.z], (i % 2 == 0).then_some(30.0)));
        }
    }
    stage = stage.with_child(solid("Fallen", CYL, Vec3::new(-8.0, 1.0, -24.0), Vec3::new(9.0, 2.0, 2.0), rot(28.0, 0.0, 3.0), pale, MARBLE));
    // Cover to fight around: broken walls, crates, barrels.
    for i in 0..6 {
        let yaw = i as f32 * 60.0 + 30.0;
        let m = rot(yaw, 0.0, 0.0);
        let p = m * Vec3::new(0.0, 0.0, 39.0);
        let f = m * rot(if i % 2 == 0 { 0.0 } else { 70.0 }, 0.0, 0.0);
        stage = stage
            .with_child(solid("Ruin", BLOCK, p + Vec3::Y * 2.8, Vec3::new(11.0, 6.4, 1.8), f, shade(stone, 0.96), BRICK))
            .with_child(solid("Ruin", BLOCK, p + f * Vec3::new(-3.6, 7.0, 0.0), Vec3::new(3.6, 2.6, 1.8), f, stone, BRICK))
            .with_child(solid("Ruin", BLOCK, p + f * Vec3::new(5.8, 0.6, 1.6), Vec3::new(2.4, 1.8, 2.0), f * rot(24.0, 8.0, 10.0), shade(stone, 0.9), BRICK));
    }
    for (x, z) in [(20.0f32, 47.0f32), (-48.0, 14.0), (46.0, -18.0), (-22.0, -46.0)] {
        stage = stage.with_child(crate_box([x, 0.0, z], 4.0, x * 3.0)).with_child(crate_box([x + 3.6, 0.0, z + 2.0], 2.8, z)).with_child(barrel([x - 3.4, 0.0, z + 1.4], 2.8));
    }
    // Two pools of lava to be knocked into.
    for (x, z) in [(-30.0f32, -4.0f32), (30.0, 4.0)] {
        stage = stage
            .with_child(pillar("PoolRim", [x, 0.25, z], 12.4, 1.0, [96, 82, 78], BASALT))
            .with_child(
                pillar("Lava", [x, 0.5, z], 10.4, 0.8, [255, 106, 38], LAVA)
                    .with_child(lamp([255, 120, 50], 15.0, 1.5))
                    .with_child(with_behavior("damage_block", &[("Damage", Value::Num(25.0))])),
            );
    }
    for (x, z) in [(0.0f32, -48.0f32), (0.0, 34.0), (-38.0, 34.0), (38.0, -36.0)] {
        let at = [x, 1.9, z];
        stage = stage.with_child(pillar("Dais", [x, 0.2, z], 5.0, 0.7, pale, LIMESTONE)).with_child(
            block("Health", at, [0.8, 2.4, 0.8], [240, 64, 74], NEON)
                .with_property("CanCollide", false)
                .with_child(with_behavior("health_pack", &[("Heal", Value::Num(50.0)), ("RespawnTime", Value::Num(14.0))]))
                .with_child(ghost(block("Cross", at, [2.4, 0.8, 0.8], [240, 64, 74], NEON)))
                .with_child(glints([255, 150, 150], 2.0, 1.2)),
        );
    }
    // Better weapons to run for, up on the stage and across the sand.
    for (x, y, z, kind, dmg, c) in [(0.0f32, 4.6f32, 0.0f32, "Hammer", 48.0f64, SUN), (-46.0, 0.0, -28.0, "Blaster", 17.0, SKY), (46.0, 0.0, 28.0, "Blaster", 17.0, SKY)] {
        stage = stage.with_child(pillar("Stand", [x, y + 0.5, z], 6.0, 1.2, shade(pale, 0.9), LIMESTONE)).with_child(
            pillar("Pick", [x, y + 1.2, z], 4.6, 0.4, c, NEON)
                .with_child(with_behavior("weapon", &[("Weapon", Value::Text(kind.into())), ("Damage", Value::Num(dmg)), ("Keep", Value::Bool(false)), ("HitPlayers", Value::Bool(true))]))
                .with_child(label(kind, 5.4))
                .with_child(glints(c, 3.0, 1.4)),
        );
        for b in weapon_statue(kind, Vec3::new(x, y + 3.4, z)) {
            stage = stage.with_child(b);
        }
    }
    let mut spots = InstanceBuilder::new("Folder").with_name("Spots");
    for i in 0..12 {
        let a = (i as f32 * 30.0 + 12.0).to_radians();
        spots = spots.with_child(place(&format!("Spot{}", i + 1), [a.sin() * 53.0, 0.6, a.cos() * 53.0]));
    }
    arena = arena.with_child(stage).with_child(spots);
    put(dom, arena);
    // Dry hills outside with cypresses and a few houses of the town.
    let mut town = folder("Town");
    for i in 0..26 {
        let a = i as f32 * 2.399;
        let d = R + 36.0 + (i % 5) as f32 * 8.0;
        let (x, z) = (a.sin() * d, a.cos() * d);
        let at = [x, hill(x, z) - 0.6, z];
        let k = r.range(1.5, 2.4);
        town = town.with_child(if i % 5 == 0 { boulder(&mut r, at, 8.0, [206, 168, 122], SANDSTONE) } else { tree(&mut r, at, k, i % 2 == 0) });
    }
    put(dom, town);
    put(dom, drift([0.0, 8.0, 0.0], [110.0, 12.0, 110.0], [255, 236, 190], 6.0));
    server(
        dom,
        attrs(
            code("Script", "BattleArena", include_str!("luau/arena.luau"), &[]),
            &[("Goal", n(10.0)), ("RoundTime", n(150.0)), ("Break", n(8.0)), ("Fighters", n(5.0)), ("HitPlayers", Variant::Bool(true)), ("SwordDamage", n(34.0)), ("KnightHealth", n(80.0)), ("KnightDamage", n(12.0)), ("KnightSpeed", n(12.0))],
        ),
    );
    screen(
        dom,
        gui("ArenaGui")
            .with_child(top_bar(&[("Clock", "", 0.5), ("Points", "0 of 10 points", 0.5)], 330))
            .with_child(message(0.17))
            .with_child(code("LocalScript", "ArenaHud", include_str!("luau/arena_hud.luau"), &[])),
    );
    mood(dom, Mood { time: "13:20:00", latitude: 30.0, ambient: [122, 116, 134], sun: 2.4, haze: [240, 214, 178], density: 0.24 });
    camera(dom, [30.0, 26.0, 56.0], [-6.0, 6.0, -16.0]);
}

/// The weapon on show over its stand.
fn weapon_statue(kind: &str, at: Vec3) -> Vec<InstanceBuilder> {
    let m = rot(30.0, 0.0, 24.0);
    let p = |x: f32, y: f32, z: f32| at + m * Vec3::new(x, y, z);
    let list: Vec<(Vec3, Vec3, Rgb, u32)> = if kind == "Hammer" {
        vec![(p(0.0, 0.0, 0.0), Vec3::new(0.4, 4.2, 0.4), TIMBER, WOOD), (p(0.0, 2.3, 0.0), Vec3::new(1.7, 1.6, 2.9), [132, 140, 158], METAL), (p(0.0, 2.3, 0.0), Vec3::new(1.85, 0.5, 0.7), SUN, METAL)]
    } else {
        vec![(p(0.0, -0.6, 0.0), Vec3::new(0.6, 1.5, 0.6), TIMBER, WOOD), (p(0.0, 0.5, -0.8), Vec3::new(0.8, 1.0, 3.2), [52, 58, 74], METAL), (p(0.0, 0.5, -2.5), Vec3::new(0.5, 0.5, 0.6), SKY, NEON), (p(0.0, 1.15, -0.4), Vec3::new(0.4, 0.4, 1.0), SKY, NEON)]
    };
    list.into_iter().map(|(q, s, c, mat)| tiny(solid("Show", BLOCK, q, s, m, c, mat))).collect()
}
