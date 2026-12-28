//! RushStudio's own material pictures, worked out from noise when Roblox's
//! can't be had: no internet, a filter in the way, or a first start that
//! hasn't got them yet. They stand in for the packs in `matpack`, so brick
//! looks like brick and planks like planks in the editor either way.
//! A published game always shows Roblox's own.
//!
//! Every picture tiles, and its mean is the table's own average colour, so
//! switching from one to the other doesn't change how a place is lit.

use rustudio_core::texture_pack::ACR_BIT;

/// One texel before the maps are packed. `h`, `rough` and `metal` are 0..1;
/// `tone` multiplies the material's average colour.
#[derive(Clone, Copy)]
struct Texel {
    h: f32,
    tone: [f32; 3],
    rough: f32,
    metal: f32,
}

/// Which look a pack stands for, by the material it belongs to.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Look {
    Brick,
    Cobble,
    Blocks,
    Planks,
    Wood,
    Grass,
    LeafyGrass,
    Ground,
    Sand,
    Snow,
    Rock,
    Slate,
    Concrete,
    Marble,
    Pebble,
    Metal,
    Tread,
    Rust,
    Fabric,
    Ice,
    Asphalt,
    Paving,
    Tiles,
    ClayRoof,
    Shingles,
    Plaster,
    Lava,
    Plain,
}

fn look(material: u32) -> Look {
    match material {
        848 => Look::Brick,
        880 => Look::Cobble,
        528 => Look::Planks,
        512 => Look::Wood,
        1280 => Look::Grass,
        1284 => Look::LeafyGrass,
        1360 | 1344 => Look::Ground,
        1296 | 912 => Look::Sand,
        1328 | 1392 => Look::Snow,
        896 | 788 => Look::Rock,
        820 => Look::Blocks,
        800 => Look::Slate,
        816 => Look::Concrete,
        784 | 832 => Look::Marble,
        864 => Look::Pebble,
        1088 | 1072 => Look::Metal,
        1056 => Look::Tread,
        1040 => Look::Rust,
        1312 | 2305 | 2309 => Look::Fabric,
        1536 | 1552 => Look::Ice,
        1376 => Look::Asphalt,
        836 => Look::Paving,
        2306 => Look::Tiles,
        2307 => Look::ClayRoof,
        2308 => Look::Shingles,
        2310 | 2304 => Look::Plaster,
        804 => Look::Lava,
        _ => Look::Plain,
    }
}

/// The part or terrain material a pack id belongs to.
fn material_of(pack: u64) -> Option<u32> {
    let id = pack & !ACR_BIT;
    for table in [&super::matpack::Y2022_4K, &super::matpack::Y2022, &super::matpack::PRE_2022] {
        if let Some(e) = table.iter().find(|e| e.pack == id && id != 0) {
            return Some(e.material);
        }
    }
    rustudio_core::terrain_mat::part_material_of_pack(id)
}

// ── Noise that tiles ────────────────────────────────────────────────────────

fn hash(x: i32, y: i32, seed: u32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77) ^ seed.wrapping_mul(0xC2B2_AE3D);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^= h >> 15;
    (h >> 8) as f32 / (1u32 << 24) as f32
}

/// Value noise with `nx` × `ny` cells across the tile, 0..1.
fn noise(u: f32, v: f32, nx: i32, ny: i32, seed: u32) -> f32 {
    let (x, y) = (u * nx as f32, v * ny as f32);
    let (ix, iy) = (x.floor(), y.floor());
    let (fx, fy) = (x - ix, y - iy);
    let (sx, sy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
    let at = |dx: i32, dy: i32| hash((ix as i32 + dx).rem_euclid(nx), (iy as i32 + dy).rem_euclid(ny), seed);
    let (a, b) = (at(0, 0) + (at(1, 0) - at(0, 0)) * sx, at(0, 1) + (at(1, 1) - at(0, 1)) * sx);
    a + (b - a) * sy
}

/// Layers of `noise`, each twice as fine and half as strong, 0..1.
fn fbm(u: f32, v: f32, nx: i32, ny: i32, layers: u32, seed: u32) -> f32 {
    let (mut sum, mut amp, mut total) = (0.0, 1.0, 0.0);
    for i in 0..layers {
        sum += noise(u, v, nx << i, ny << i, seed + i * 17) * amp;
        total += amp;
        amp *= 0.5;
    }
    sum / total
}

/// Cells: distance to the nearest point, to the border between the two
/// nearest, and the nearest one's own number.
fn cells(u: f32, v: f32, n: i32, seed: u32) -> (f32, f32, f32) {
    let (x, y) = (u * n as f32, v * n as f32);
    let (ix, iy) = (x.floor() as i32, y.floor() as i32);
    let (mut d1, mut d2, mut id) = (9.0f32, 9.0f32, 0.0);
    for dy in -1..=1 {
        for dx in -1..=1 {
            let (cx, cy) = ((ix + dx).rem_euclid(n), (iy + dy).rem_euclid(n));
            let px = (ix + dx) as f32 + 0.15 + hash(cx, cy, seed) * 0.7;
            let py = (iy + dy) as f32 + 0.15 + hash(cx, cy, seed + 1) * 0.7;
            let d = (px - x).hypot(py - y);
            if d < d1 {
                d2 = d1;
                d1 = d;
                id = hash(cx, cy, seed + 2);
            } else if d < d2 {
                d2 = d;
            }
        }
    }
    (d1, d2 - d1, id)
}

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn grey(t: f32) -> [f32; 3] {
    [t, t, t]
}

fn blend(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

/// Rows of blocks with a joint between them: how far inside a block (0 in the
/// joint, 1 inside), and the block's own number.
fn courses(u: f32, v: f32, across: i32, rows: i32, shift: f32, joint: f32, soft: f32) -> (f32, f32) {
    let y = v * rows as f32;
    let row = y.floor() as i32;
    let x = u * across as f32 + (row.rem_euclid(2)) as f32 * shift;
    let col = x.floor() as i32;
    let (fx, fy) = (x - x.floor(), y - y.floor());
    // Distances in the same unit, so every joint is as wide.
    let ax = fx.min(1.0 - fx) * rows as f32 / across as f32;
    let ay = fy.min(1.0 - fy);
    (smooth(joint, joint + soft, ax.min(ay)), hash(col.rem_euclid(across), row.rem_euclid(rows), 5))
}

fn texel(look: Look, u: f32, v: f32) -> Texel {
    let t = |h: f32, tone: [f32; 3], rough: f32, metal: f32| Texel { h, tone, rough, metal };
    match look {
        Look::Brick => {
            let wob = (fbm(u, v, 12, 12, 2, 9) - 0.5) * 0.012;
            let (inside, id) = courses(u + wob, v + wob, 4, 8, 0.5, 0.05, 0.07);
            let grain = fbm(u, v, 24, 24, 4, 3);
            let brick = 0.86 + id * 0.26 + (grain - 0.5) * 0.4;
            let tone = blend([1.12, 1.16, 1.2], [brick * 1.02, brick * 0.98, brick * 0.96], inside);
            t(inside * (0.72 + grain * 0.28 + id * 0.08), tone, 0.94 - inside * 0.1, 0.0)
        }
        Look::Cobble => {
            let (d, edge, id) = cells(u, v, 6, 21);
            let grain = fbm(u, v, 20, 20, 4, 4);
            let stone = smooth(0.04, 0.3, edge);
            let dome = stone * (1.0 - d * 0.5);
            t(dome * 0.9 + grain * 0.1, grey((0.52 + stone * 0.5) * (0.8 + id * 0.34) * (0.86 + grain * 0.3)), 0.92 - stone * 0.14, 0.0)
        }
        Look::Blocks => {
            let (inside, id) = courses(u, v, 2, 4, 0.5, 0.012, 0.03);
            let a = fbm(u, v, 8, 24, 4, 24);
            t(inside * (0.7 + a * 0.3), grey((0.74 + inside * 0.26) * (0.92 + id * 0.14) * (0.88 + a * 0.24)), 0.86, 0.0)
        }
        Look::Planks => {
            let row = (v * 6.0).floor();
            let shift = hash(row as i32, 3, 8);
            let y = v * 6.0 - row;
            let x = (u * 2.0 + shift * 2.0).rem_euclid(2.0);
            let end = (x - x.floor()).min(1.0 - (x - x.floor())) * 3.0;
            let gap = smooth(0.0, 0.07, y.min(1.0 - y).min(end));
            let id = hash(row as i32, x.floor() as i32, 12);
            let bend = fbm(u, v, 3, 12, 3, 40 + row as u32) * 2.4;
            let line = noise(u, v, 4, 96, 31) * 0.6 + ((v * 48.0 + bend * 6.0) * std::f32::consts::TAU / 2.0).sin() * 0.12 + 0.2;
            let tone = (0.82 + id * 0.24 + line * 0.24) * (0.45 + gap * 0.55);
            t(gap * (0.8 + line * 0.2), [tone * 1.02, tone, tone * 0.96], 0.82 - line * 0.12, 0.0)
        }
        Look::Wood => {
            let bend = fbm(u, v, 2, 3, 3, 14);
            let ring = ((v * 14.0 + bend * 5.0) * std::f32::consts::TAU / 2.0).sin().abs();
            let fibre = noise(u, v, 6, 128, 15);
            let tone = 0.78 + ring * 0.22 + fibre * 0.2;
            t(ring * 0.4 + fibre * 0.5, [tone * 1.02, tone, tone * 0.95], 0.78 - ring * 0.1, 0.0)
        }
        Look::Grass | Look::LeafyGrass => {
            // Short blades at three angles, over a patchy bed.
            let bed = fbm(u, v, 5, 5, 4, 50);
            let sway = (fbm(u, v, 6, 6, 2, 60) - 0.5) * 0.09;
            let blade = |across: i32, along: i32, lean: f32, seed: u32| smooth(0.5, 0.95, noise((u + sway * lean).rem_euclid(1.0), v, across, along, seed));
            if look == Look::Grass {
                let b = blade(96, 14, 1.0, 61).max(blade(72, 18, -1.4, 62) * 0.85).max(blade(120, 24, 0.4, 63) * 0.7);
                let tone = 0.62 + bed * 0.36 + b * 0.36;
                t(bed * 0.35 + b * 0.65, [tone * (0.94 + bed * 0.12), tone * 1.03, tone * 0.86], 0.95, 0.0)
            } else {
                // Leaves lying over each other: the topmost of a few layers of
                // pointed ovals, each with a vein and a shadow at its edge.
                let (mut h, mut tone, mut own) = (bed * 0.25, 0.42 + bed * 0.16, 0.5);
                for layer in 0..5u32 {
                    let n = [9, 11, 13, 12, 10][layer as usize];
                    let (x, y) = (u * n as f32, v * n as f32);
                    for dy in -1..=1 {
                        for dx in -1..=1 {
                            let (cx, cy) = (x.floor() as i32 + dx, y.floor() as i32 + dy);
                            let k = |s: u32| hash(cx.rem_euclid(n), cy.rem_euclid(n), 700 + layer * 9 + s);
                            if k(0) < 0.2 {
                                continue;
                            }
                            let (px, py) = (x - (cx as f32 + 0.2 + k(1) * 0.6), y - (cy as f32 + 0.2 + k(2) * 0.6));
                            let (sn, cs) = (k(3) * std::f32::consts::TAU).sin_cos();
                            let (along, across) = ((px * cs + py * sn) / 0.78, (py * cs - px * sn) / 0.36);
                            let inside = 1.0 - (along * along + across.abs() * (1.0 + along * along));
                            if inside > 0.0 {
                                let level = 0.3 + layer as f32 * 0.12 + k(4) * 0.1;
                                if level > h {
                                    own = k(5);
                                    let vein = 1.0 - smooth(0.02, 0.1, across.abs());
                                    tone = (0.66 + own * 0.4) * (0.74 + smooth(0.0, 0.3, inside) * 0.26) * (0.94 + along * 0.1) + vein * 0.05;
                                    h = level;
                                }
                            }
                        }
                    }
                }
                t(h, [tone * (0.86 + own * 0.24), tone * 1.02, tone * 0.78], 0.9, 0.0)
            }
        }
        Look::Ground => {
            let a = fbm(u, v, 6, 6, 5, 80);
            let (d, _, id) = cells(u, v, 18, 81);
            let stone = if id > 0.78 { 1.0 - smooth(0.14, 0.34, d) } else { 0.0 };
            let tone = 0.7 + a * 0.6;
            t(a * 0.6 + stone * 0.4, blend([tone * 1.04, tone, tone * 0.92], grey(1.12), stone * 0.6), 0.95, 0.0)
        }
        Look::Sand => {
            let warp = fbm(u, v, 4, 4, 3, 90);
            let ripple = ((v * 14.0 + warp * 4.0) * std::f32::consts::TAU / 2.0).sin() * 0.5 + 0.5;
            let grain = hash((u * 512.0) as i32, (v * 512.0) as i32, 91);
            let tone = 0.9 + ripple * 0.09 + (grain - 0.5) * 0.12 + (warp - 0.5) * 0.16;
            t(ripple * 0.5 + grain * 0.1 + warp * 0.3, [tone * 1.01, tone, tone * 0.97], 0.92, 0.0)
        }
        Look::Snow => {
            let a = fbm(u, v, 4, 4, 5, 100);
            let g = hash((u * 512.0) as i32, (v * 512.0) as i32, 101);
            t(a * 0.7 + g * 0.05, [0.96 + a * 0.06, 0.97 + a * 0.05, 1.0 + a * 0.02], 0.72 - g * 0.12, 0.0)
        }
        Look::Rock => {
            let a = fbm(u, v, 3, 3, 6, 110);
            let ridge = 1.0 - (fbm(u, v, 5, 5, 4, 111) - 0.5).abs() * 5.0;
            let crack = smooth(0.7, 1.0, ridge);
            t(a * 0.8 + (1.0 - crack) * 0.2, grey((0.66 + a * 0.68) * (1.0 - crack * 0.32)), 0.9, 0.0)
        }
        Look::Slate => {
            let warp = fbm(u, v, 3, 3, 3, 120) * 0.18;
            let layer = fbm(u + warp, v, 3, 18, 4, 121);
            let step = (layer * 7.0).floor() / 7.0;
            let grain = fbm(u, v, 30, 30, 3, 122);
            t(step * 0.8 + grain * 0.2, grey(0.76 + step * 0.36 + grain * 0.14), 0.82, 0.0)
        }
        Look::Concrete => {
            let a = fbm(u, v, 4, 4, 5, 130);
            let (d, _, id) = cells(u, v, 26, 131);
            let pore = if id > 0.72 { 1.0 - smooth(0.05, 0.16, d) } else { 0.0 };
            t(a * 0.3 + (1.0 - pore) * 0.5, grey(0.88 + a * 0.22 - pore * 0.24), 0.88, 0.0)
        }
        Look::Marble => {
            let warp = fbm(u, v, 3, 3, 5, 140);
            let vein = 1.0 - ((fbm(u, v, 4, 4, 5, 141) + warp * 0.5 - 0.75).abs() * 9.0).min(1.0);
            t(0.5, blend(grey(0.95 + warp * 0.12), [0.62, 0.64, 0.7], vein * vein * 0.7), 0.32 + vein * 0.1, 0.0)
        }
        Look::Pebble => {
            let (d, edge, id) = cells(u, v, 14, 150);
            let stone = smooth(0.03, 0.26, edge);
            let warm = hash((id * 991.0) as i32, 1, 151);
            let tone = (0.55 + stone * 0.45) * (0.8 + id * 0.42);
            t(stone * (1.0 - d * 0.6), [tone * (0.96 + warm * 0.1), tone, tone * (1.04 - warm * 0.1)], 0.8 - stone * 0.2, 0.0)
        }
        Look::Metal => {
            let brush = noise(u, v, 3, 256, 160) * 0.6 + noise(u, v, 7, 128, 161) * 0.4;
            t(brush * 0.4, grey(0.93 + brush * 0.12), 0.34 + brush * 0.18, 0.9)
        }
        Look::Tread => {
            // Raised bars, turned a quarter from one to the next.
            let (x, y) = (u * 8.0, v * 8.0);
            let odd = (x.floor() as i32 + y.floor() as i32).rem_euclid(2) == 1;
            let (fx, fy) = (x - x.floor() - 0.5, y - y.floor() - 0.5);
            let (a, b) = if odd { (fx + fy, fx - fy) } else { (fx - fy, fx + fy) };
            let bar = 1.0 - smooth(0.7, 1.0, (a / 0.17).powi(2) + (b / 0.62).powi(2));
            let wear = fbm(u, v, 6, 6, 4, 170);
            t(bar * 0.9, grey(0.84 + bar * 0.18 + wear * 0.12), 0.5 - bar * 0.16 + wear * 0.1, 0.85)
        }
        Look::Rust => {
            let a = fbm(u, v, 5, 5, 5, 180);
            let rust = smooth(0.42, 0.6, a);
            t(a * 0.6 + rust * 0.3, blend(grey(1.06), [1.12, 0.72, 0.5], rust), 0.5 + rust * 0.42, 0.7 - rust * 0.6)
        }
        Look::Fabric => {
            let (x, y) = (u * 64.0, v * 64.0);
            let over = (x.floor() as i32 + y.floor() as i32).rem_euclid(2) == 0;
            let (fx, fy) = (x - x.floor() - 0.5, y - y.floor() - 0.5);
            let thread = 1.0 - if over { fy.abs() } else { fx.abs() } * 1.8;
            let a = fbm(u, v, 6, 6, 3, 190);
            t(thread, grey(0.76 + thread * 0.24 + a * 0.12), 0.96, 0.0)
        }
        Look::Ice => {
            let a = fbm(u, v, 3, 3, 4, 200);
            let (_, edge, _) = cells(u, v, 5, 201);
            let crack = 1.0 - smooth(0.0, 0.05, edge);
            t(0.6 - crack * 0.2, [0.92 + a * 0.12 + crack * 0.1, 0.97 + a * 0.06 + crack * 0.06, 1.0], 0.16 + crack * 0.3 + a * 0.1, 0.0)
        }
        Look::Asphalt => {
            let (d, _, id) = cells(u, v, 40, 210);
            let chip = (1.0 - smooth(0.12, 0.5, d)) * id;
            let a = fbm(u, v, 4, 4, 4, 211);
            t(chip * 0.8 + a * 0.2, grey(0.76 + chip * 0.42 + a * 0.2), 0.93, 0.0)
        }
        Look::Paving => {
            let (inside, id) = courses(u, v, 4, 4, 0.0, 0.03, 0.05);
            let a = fbm(u, v, 10, 10, 4, 220);
            t(inside * (0.8 + a * 0.2), grey((0.5 + inside * 0.5) * (0.88 + id * 0.18) * (0.88 + a * 0.24)), 0.9, 0.0)
        }
        Look::Tiles => {
            let (inside, id) = courses(u, v, 4, 4, 0.0, 0.025, 0.03);
            t(inside, grey((0.74 + inside * 0.26) * (0.97 + id * 0.06)), 0.86 - inside * 0.62, 0.0)
        }
        Look::ClayRoof => {
            // Rounded tiles in rows that lap over each other.
            let y = v * 5.0;
            let row = y.floor() as i32;
            let fy = y - y.floor();
            let x = u * 8.0;
            let fx = (x - x.floor() - 0.5) * 2.0;
            let round = (1.0 - fx * fx).max(0.0).sqrt();
            let id = hash((x.floor() as i32).rem_euclid(8), row.rem_euclid(5), 230);
            let lap = smooth(0.0, 0.1, 1.0 - fy);
            let a = fbm(u, v, 20, 20, 3, 231);
            t(round * 0.7 + fy * 0.3 * lap, grey((0.42 + round * 0.6) * (0.55 + lap * 0.45) * (0.88 + id * 0.24) * (0.92 + a * 0.16)), 0.82, 0.0)
        }
        Look::Shingles => {
            let y = v * 6.0;
            let row = y.floor() as i32;
            let fy = y - y.floor();
            let x = u * 8.0 + (row.rem_euclid(2)) as f32 * 0.5;
            let fx = x - x.floor();
            let id = hash((x.floor() as i32).rem_euclid(8), row.rem_euclid(6), 240);
            let slit = smooth(0.0, 0.05, fx.min(1.0 - fx));
            let lap = smooth(0.0, 0.09, 1.0 - fy);
            let a = fbm(u, v, 40, 40, 2, 241);
            t((0.3 + fy * 0.7) * slit * lap, grey((0.5 + slit * lap * 0.5) * (0.8 + id * 0.36) * (0.84 + a * 0.32)), 0.95, 0.0)
        }
        Look::Plaster => {
            let a = fbm(u, v, 7, 7, 5, 250);
            t(a * 0.5, grey(0.93 + a * 0.14), 0.92, 0.0)
        }
        Look::Lava => {
            let (_, edge, id) = cells(u, v, 5, 260);
            let crust = smooth(0.02, 0.2, edge);
            let a = fbm(u, v, 10, 10, 4, 261);
            t(crust * (0.7 + a * 0.3), blend([2.6, 1.0, 0.25], grey(0.5 + id * 0.2 + a * 0.3), crust), 0.9, 0.0)
        }
        Look::Plain => {
            let a = fbm(u, v, 8, 8, 4, 270);
            t(a * 0.2, grey(0.96 + a * 0.08), 0.8, 0.0)
        }
    }
}

/// How far the bumps stand out, in texels of a 512 picture.
fn relief(look: Look) -> f32 {
    match look {
        Look::Cobble | Look::ClayRoof => 9.0,
        Look::Brick | Look::Pebble | Look::Rock | Look::Shingles | Look::Lava => 6.0,
        Look::Slate | Look::Planks | Look::Blocks | Look::Paving | Look::Tread | Look::Ground | Look::LeafyGrass => 4.5,
        Look::Grass | Look::Sand | Look::Snow | Look::Rust => 3.0,
        Look::Fabric | Look::Asphalt | Look::Concrete | Look::Wood | Look::Tiles => 2.0,
        _ => 0.8,
    }
}

/// The level 0 maps of a stand-in, RGBA8 each except `height`.
pub(crate) struct Maps {
    pub albedo: Vec<u8>,
    pub surface: Vec<u8>,
    pub height: Vec<u8>,
    pub glow: Vec<u8>,
}

/// Pictures for the material `pack` belongs to, `size` texels square, or
/// `None` when the pack isn't one of Studio's own materials.
pub(crate) fn maps(pack: u64, color: u32, size: u32) -> Option<Maps> {
    let look = look(material_of(pack)?);
    let n = size as usize;
    let mut texels = Vec::with_capacity(n * n);
    for y in 0..n {
        for x in 0..n {
            texels.push(texel(look, (x as f32 + 0.5) / size as f32, (y as f32 + 0.5) / size as f32));
        }
    }
    // The mean of the squares is what the eye gets (texels are squared), and
    // it has to come out as the table's colour.
    let mut mean = [0.0f64; 3];
    for t in &texels {
        for c in 0..3 {
            mean[c] += (t.tone[c] as f64).powi(2);
        }
    }
    let mean = mean.map(|m| (m / texels.len() as f64).sqrt().max(1e-3) as f32);
    let base = super::matpack::rgb(color).map(f32::from);
    let mut out = Maps { albedo: Vec::with_capacity(n * n * 4), surface: Vec::with_capacity(n * n * 4), height: Vec::with_capacity(n * n), glow: Vec::with_capacity(n * n) };
    let bump = relief(look) * size as f32 / 512.0;
    for y in 0..n {
        for x in 0..n {
            let t = texels[y * n + x];
            for c in 0..3 {
                out.albedo.push((base[c] * t.tone[c] / mean[c]).clamp(0.0, 255.0) as u8);
            }
            out.albedo.push(255);
            let h = |dx: usize, dy: usize| texels[(y + dy) % n * n + (x + dx) % n].h;
            // The slope over a texel each way, green up (OpenGL's way round).
            let (sx, sy) = ((h(n - 1, 0) - h(1, 0)) * bump, (h(0, 1) - h(0, n - 1)) * bump);
            let len = (sx * sx + sy * sy + 1.0).sqrt();
            out.surface.push(((sx / len) * 127.0 + 128.0) as u8);
            out.surface.push(((sy / len) * 127.0 + 128.0) as u8);
            out.surface.push((t.rough.clamp(0.0, 1.0) * 255.0) as u8);
            out.surface.push((t.metal.clamp(0.0, 1.0) * 255.0) as u8);
            out.height.push((t.h.clamp(0.0, 1.0) * 255.0) as u8);
            out.glow.push(if look == Look::Lava { ((1.0 - t.h * 2.5).clamp(0.0, 1.0) * 255.0) as u8 } else { 0 });
        }
    }
    Some(out)
}

/// RushStudio's own sky for when Studio's default one can't be had: deep blue
/// overhead, pale at the horizon, with a few bright clouds. Six square RGBA8
/// faces in cube order (+X, −X, +Y, −Y, +Z, −Z).
pub fn sky(size: u32) -> [Vec<u8>; 6] {
    // Noise on a plane high above, so clouds get small and flat far away.
    let cloud = |x: f32, z: f32| -> f32 {
        let wrap = |v: f32| (v * 0.05).rem_euclid(1.0);
        let (warp, high) = (fbm(wrap(x), wrap(z), 5, 5, 3, 310), fbm(wrap(x * 0.6), wrap(z * 1.9), 5, 5, 4, 311));
        let body = fbm(wrap(x + warp * 1.6), wrap(z + warp * 1.1), 6, 6, 6, 312);
        smooth(0.53, 0.74, body) + smooth(0.56, 0.9, high) * 0.32
    };
    std::array::from_fn(|f| {
        let mut px = Vec::with_capacity((size * size * 4) as usize);
        for y in 0..size {
            let v = (2 * y + 1) as f32 / size as f32 - 1.0;
            for x in 0..size {
                let u = (2 * x + 1) as f32 / size as f32 - 1.0;
                let d = match f {
                    0 => [1.0, -v, -u],
                    1 => [-1.0, -v, u],
                    2 => [u, 1.0, v],
                    3 => [u, -1.0, -v],
                    4 => [u, -v, 1.0],
                    _ => [-u, -v, -1.0],
                };
                let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
                let up = d[1] / len;
                let t = up.max(0.0).powf(0.55);
                let mut c = blend([0.80, 0.90, 0.98], [0.20, 0.45, 0.80], t);
                if up < 0.0 {
                    c = blend(c, [0.52, 0.64, 0.76], smooth(0.0, 0.35, -up));
                }
                if up > 0.02 {
                    let k = 1.0 / (up + 0.10);
                    let (px, pz) = (d[0] / len * k * 1.6, d[2] / len * k * 1.6);
                    let here = cloud(px, pz);
                    // Towards the light a cloud is bright, away from it blue-grey.
                    let shade = (here - cloud(px + 0.16, pz + 0.12) * 0.8).clamp(-0.4, 0.5);
                    let white = blend([0.84, 0.89, 0.95], [1.0, 1.0, 1.0], (0.62 + shade).clamp(0.0, 1.0));
                    c = blend(c, white, here.min(1.0) * smooth(0.02, 0.14, up) * 0.94);
                }
                px_push(&mut px, c);
            }
        }
        px
    })
}

fn px_push(out: &mut Vec<u8>, c: [f32; 3]) {
    out.extend(c.map(|v| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8));
    out.push(255);
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Look; 28] = [
        Look::Brick, Look::Cobble, Look::Blocks, Look::Planks, Look::Wood, Look::Grass, Look::LeafyGrass, Look::Ground, Look::Sand, Look::Snow, Look::Rock, Look::Slate, Look::Concrete, Look::Marble, Look::Pebble,
        Look::Metal, Look::Tread, Look::Rust, Look::Fabric, Look::Ice, Look::Asphalt, Look::Paving, Look::Tiles, Look::ClayRoof, Look::Shingles, Look::Plaster, Look::Lava, Look::Plain,
    ];

    #[test]
    fn every_picture_tiles() {
        // (Not what is laid in whole rows, like cloth and tiles: from one row to
        // the next is a step anywhere.)
        for look in ALL.into_iter().filter(|l| !matches!(l, Look::Fabric | Look::ClayRoof | Look::Shingles | Look::Planks | Look::Tiles | Look::Paving | Look::Brick | Look::Blocks | Look::Tread)) {
            for i in 0..48 {
                let k = (i as f32 + 0.5) / 48.0;
                for (a, b) in [(texel(look, 0.0, k), texel(look, 0.99999, k)), (texel(look, k, 0.0), texel(look, k, 0.99999))] {
                    assert!((a.h - b.h).abs() < 0.2 && (a.tone[1] - b.tone[1]).abs() < 0.25, "{look:?} has a seam at {k}: {} {} / {} {}", a.h, b.h, a.tone[1], b.tone[1]);
                }
            }
        }
    }

    #[test]
    fn a_stand_in_is_as_bright_as_the_table_says() {
        for e in super::super::matpack::table(true).iter().filter(|e| e.pack != 0) {
            let m = maps(e.pack, e.color, 64).expect("one of the table's own");
            let want = super::super::matpack::rgb(e.color);
            for c in 0..3 {
                let mean = (m.albedo.chunks_exact(4).map(|p| (p[c] as f64).powi(2)).sum::<f64>() / (64.0 * 64.0)).sqrt();
                assert!((mean - want[c] as f64).abs() < 14.0, "{}: {mean} for {}", e.material, want[c]);
            }
        }
        assert!(maps(123, 0xffff_ffff, 8).is_none(), "somebody's own picture has no stand-in");
    }
}
