//! Bölüm zeminleri: kodla çizilen piksel sanatı. Peyzajın (landscape.rs) yolları, su
//! birikintileri, döşemeleri, halıları ve lav çatlakları buraya boyanır.
//!
//! Doku bütün dünya adımını kaplar (1280x960 piksel, ekranda 2 kat) ve kendini dikişsiz
//! tekrar eder. Renkler birkaç tonla sınırlıdır: bulanık değil, elle çizilmiş gibi görünür.

use crate::landscape::{Layout, Mat, Paint, Theme, WORLD};
use bevy::asset::RenderAssetUsages;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

/// Ekranda bir doku pikseli kaç piksel
pub const SCALE: f32 = 2.0;
const W: i32 = (WORLD.x / SCALE) as i32;
const H: i32 = (WORLD.y / SCALE) as i32;

type Rgb = [u8; 3];

/// Su: derin, açık, parıltı
const WATER: [Rgb; 3] = [[19, 28, 46], [25, 37, 58], [74, 100, 132]];

fn image(width: u32, height: u32, data: Vec<u8>, usage: RenderAssetUsages) -> Image {
    Image::new(
        Extent3d { width, height, depth_or_array_layers: 1 },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        usage,
    )
}

/// Kızıl ayın rengi: ortası tamamen saydam, kenarlara doğru koyulaşan kızıl karartı
pub fn red_moon() -> Image {
    const N: u32 = 128;
    let mut data = Vec::with_capacity((N * N * 4) as usize);
    for y in 0..N {
        for x in 0..N {
            let p = Vec2::new(x as f32, y as f32) / (N - 1) as f32 * 2.0 - Vec2::ONE;
            let k = ((p.length() - 0.55) / 0.75).clamp(0.0, 1.0);
            data.extend_from_slice(&[70, 6, 20, (k * k * 150.0) as u8]);
        }
    }
    image(N, N, data, RenderAssetUsages::default())
}

fn hash(x: i32, y: i32, seed: u32) -> u32 {
    let mut v = (x as u32).wrapping_mul(0x8DA6_B343) ^ (y as u32).wrapping_mul(0xD816_3841) ^ seed.wrapping_mul(0xCB1A_B31F);
    v ^= v >> 13;
    v = v.wrapping_mul(0x5BD1_E995);
    v ^= v >> 15;
    v
}

fn rand(x: i32, y: i32, seed: u32) -> f32 {
    (hash(x, y, seed) & 0xFFFF) as f32 / 65535.0
}

/// Periyodik değer gürültüsü: `cell` piksellik ızgara (W ve H'yi tam bölmeli), dikişsiz
fn noise(x: i32, y: i32, cell: i32, seed: u32) -> f32 {
    let fx = x as f32 / cell as f32;
    let fy = y as f32 / cell as f32;
    let (x0, y0) = (fx.floor() as i32, fy.floor() as i32);
    let s = |t: f32| t * t * (3.0 - 2.0 * t);
    let (tx, ty) = (s(fx - x0 as f32), s(fy - y0 as f32));
    let g = |a: i32, b: i32| rand(a.rem_euclid(W / cell), b.rem_euclid(H / cell), seed);
    let top = g(x0, y0) + (g(x0 + 1, y0) - g(x0, y0)) * tx;
    let bottom = g(x0, y0 + 1) + (g(x0 + 1, y0 + 1) - g(x0, y0 + 1)) * tx;
    top + (bottom - top) * ty
}

/// 4x4 Bayer matrisi: tonlar arası noktalı geçiş
const BAYER: [[f32; 4]; 4] = [[0.0, 8.0, 2.0, 10.0], [12.0, 4.0, 14.0, 6.0], [3.0, 11.0, 1.0, 9.0], [15.0, 7.0, 13.0, 5.0]];

fn dither(x: i32, y: i32) -> f32 {
    BAYER[(y & 3) as usize][(x & 3) as usize] / 16.0 - 0.5
}

struct Canvas {
    px: Vec<Rgb>,
}

impl Canvas {
    fn index(x: i32, y: i32) -> usize {
        (y.rem_euclid(H) * W + x.rem_euclid(W)) as usize
    }

    fn set(&mut self, x: i32, y: i32, c: Rgb) {
        let i = Self::index(x, y);
        self.px[i] = c;
    }
}

/// Dört tonlu yumuşak taban
fn base(c: &mut Canvas, shades: [Rgb; 4], seed: u32) {
    for y in 0..H {
        for x in 0..W {
            let v = 0.4 * noise(x, y, 160, seed) + 0.3 * noise(x, y, 64, seed + 1) + 0.18 * noise(x, y, 32, seed + 2) + 0.12 * noise(x, y, 8, seed + 3);
            let v = v + dither(x, y) * 0.07;
            let i = (((v - 0.28) / 0.44) * 4.0).floor().clamp(0.0, 3.0) as usize;
            c.set(x, y, shades[i]);
        }
    }
}

/// Rastgele ama sabit noktalar
fn spots(n: i32, seed: u32) -> impl Iterator<Item = (i32, i32, u32)> {
    (0..n).map(move |i| ((hash(i, 0, seed) % W as u32) as i32, (hash(i, 1, seed) % H as u32) as i32, hash(i, 2, seed)))
}

fn forest_base(c: &mut Canvas) {
    base(c, [[20, 29, 28], [23, 34, 31], [27, 39, 34], [31, 45, 38]], 11);
    // Ot öbekleri: 2-4 sap, açık bölgelerde sık
    for (x, y, r) in spots(9000, 21) {
        if noise(x, y, 64, 5) < 0.45 {
            continue;
        }
        for k in 0..(2 + (r % 3) as i32) {
            let h = 2 + ((r >> (k + 3)) % 3) as i32;
            c.set(x + k * 2, y + 1, [15, 21, 23]);
            for j in 0..h {
                c.set(x + k * 2 + if j == h - 1 && r & 1 == 0 { 1 } else { 0 }, y - j, if j == h - 1 { [56, 80, 54] } else { [42, 62, 46] });
            }
        }
    }
    // Küçük çiçekler ve dökülmüş yapraklar
    for (x, y, r) in spots(420, 22) {
        let col = if r % 3 == 0 { [132, 44, 48] } else { [86, 56, 40] };
        c.set(x, y, col);
        c.set(x + 1, y, col);
        c.set(x, y + 1, [15, 21, 23]);
    }
}

fn grave_base(c: &mut Canvas) {
    base(c, [[21, 23, 31], [25, 27, 37], [30, 32, 43], [35, 37, 49]], 31);
    for (x, y, r) in spots(2600, 41) {
        let n = 3 + (r % 3) as i32;
        for k in 0..n {
            let h = 1 + ((r >> (k * 2)) % 3) as i32;
            for j in 0..h {
                c.set(x + k, y - j, if j == h - 1 { [78, 74, 62] } else { [58, 56, 50] });
            }
        }
    }
    for (x, y, r) in spots(3200, 42) {
        c.set(x, y, [68, 71, 86]);
        if r % 2 == 0 {
            c.set(x + 1, y, [56, 58, 72]);
        }
        c.set(x, y + 1, [13, 13, 18]);
    }
}

/// Zindan: düzensiz boylu büyük taşlar
fn dungeon_base(c: &mut Canvas) {
    const SHADES: [Rgb; 4] = [[38, 29, 32], [45, 34, 37], [52, 39, 41], [60, 46, 47]];
    const MORTAR: Rgb = [27, 20, 23];
    // Sıra yükseklikleri toplamı H, her sıradaki blok genişlikleri toplamı W
    let mut y = 0;
    let mut row = 0;
    while y < H {
        let mut h = 22 + (hash(row, 0, 51) % 4) as i32 * 4;
        if H - y - h < 22 {
            h = H - y;
        }
        let shift = (hash(row, 1, 51) % 64) as i32;
        let mut x = 0;
        let mut col = 0;
        while x < W {
            let mut w = 28 + (hash(row, col + 2, 51) % 6) as i32 * 8;
            if W - x - w < 28 {
                w = W - x;
            }
            let tone = hash(row, col, 52) % 10;
            let shade = match tone {
                0..=2 => 0,
                3..=6 => 1,
                7..=8 => 2,
                _ => 3,
            };
            for ly in 0..h {
                for lx in 0..w {
                    let (px, py) = (x + shift + lx, y + ly);
                    let v = noise(px.rem_euclid(W), py, 8, 53) + dither(px, py) * 0.18;
                    let mut i: i32 = shade + if v > 0.74 { 1 } else if v < 0.26 { -1 } else { 0 };
                    if ly == 1 || lx == 1 {
                        i += 1;
                    } else if ly == h - 1 || lx == w - 1 {
                        i -= 1;
                    }
                    let col = if lx == 0 || ly == 0 { MORTAR } else { SHADES[i.clamp(0, 3) as usize] };
                    c.set(px, py, col);
                }
            }
            x += w;
            col += 1;
        }
        y += h;
        row += 1;
    }
    // Çatlaklar ve taş kırıntıları
    for (mut x, mut y, r) in spots(900, 61) {
        for k in 0..(5 + (r % 10) as i32) {
            c.set(x, y, MORTAR);
            x += 1;
            if (r >> (k % 24)) & 1 == 1 {
                y += if (r >> ((k + 7) % 24)) & 1 == 1 { 1 } else { -1 };
            }
        }
    }
    for (x, y, _) in spots(1800, 62) {
        c.set(x, y, [82, 66, 62]);
        c.set(x, y + 1, MORTAR);
    }
}

/// Bir malzemenin (x, y) pikselindeki rengi. `e`: merkezden kenara uzaklık (0..1).
/// `None`: alttaki zemin görünsün.
fn shade(mat: Mat, theme: Theme, x: i32, y: i32, e: f32) -> Option<Rgb> {
    let n = noise(x.rem_euclid(W), y.rem_euclid(H), 16, 71) + dither(x, y) * 0.12;
    let r = rand(x.rem_euclid(W), y.rem_euclid(H), 72);
    Some(match mat {
        Mat::Dirt => {
            let tones: [Rgb; 3] = match theme {
                Theme::Forest => [[38, 30, 32], [46, 36, 35], [54, 42, 39]],
                Theme::Graveyard => [[30, 25, 31], [37, 30, 35], [44, 36, 40]],
                Theme::Dungeon => [[34, 24, 26], [42, 29, 29], [50, 34, 32]],
            };
            if r > 0.985 {
                [88, 76, 70]
            } else if r < 0.02 {
                [22, 17, 20]
            } else if e > 0.86 && dither(x, y) > 0.0 {
                return None;
            } else {
                tones[if n < 0.4 { 0 } else if n < 0.64 { 1 } else { 2 }]
            }
        }
        Mat::Moss => {
            if e > 0.72 && dither(x, y) > 0.72 - e {
                return None;
            }
            if r > 0.965 {
                [66, 96, 52]
            } else if n < 0.42 {
                [25, 42, 34]
            } else if n < 0.66 {
                [30, 51, 38]
            } else {
                [38, 62, 42]
            }
        }
        Mat::Water => {
            if e > 0.93 {
                [15, 17, 20]
            } else if e > 0.86 {
                [44, 40, 46]
            } else if y.rem_euclid(7) == 0 && noise(x.rem_euclid(W), y.rem_euclid(H), 8, 73) > 0.68 {
                WATER[2]
            } else if n < 0.5 {
                WATER[0]
            } else {
                WATER[1]
            }
        }
        Mat::Leaves => {
            let dense = 0.16 * (1.0 - e * 0.7);
            if r > dense {
                return None;
            }
            if r < dense * 0.3 {
                [104, 50, 38]
            } else if r < dense * 0.65 {
                [82, 58, 40]
            } else {
                [44, 34, 34]
            }
        }
        Mat::Cobble => {
            let row = y.div_euclid(8);
            let off = (hash(row.rem_euclid(H / 8), 0, 74) % 10) as i32;
            let col = (x + off).div_euclid(10);
            let (lx, ly) = ((x + off).rem_euclid(10), y.rem_euclid(8));
            let k = hash(col.rem_euclid(W / 10), row.rem_euclid(H / 8), 75) % 9;
            // Bazı taşlar eksik, kenarda daha çok
            if k == 8 || (e > 0.55 && k < 4) || (e > 0.8 && k < 7) {
                return None;
            }
            let corner = (lx <= 1 || lx >= 9) && (ly <= 1 || ly >= 7);
            if lx == 0 || ly == 0 || corner {
                return None;
            }
            let t: [Rgb; 3] = match theme {
                Theme::Forest => [[50, 47, 50], [57, 53, 56], [44, 42, 46]],
                _ => [[41, 43, 56], [47, 49, 64], [36, 38, 50]],
            };
            let c = t[(k % 3) as usize];
            if ly == 1 {
                [c[0] + 9, c[1] + 9, c[2] + 10]
            } else if ly == 7 || lx == 9 {
                [c[0] - 10, c[1] - 10, c[2] - 10]
            } else {
                c
            }
        }
        Mat::Slab => {
            let row = y.div_euclid(24);
            let off = if row % 2 == 0 { 0 } else { 16 };
            let col = (x + off).div_euclid(32);
            let (lx, ly) = ((x + off).rem_euclid(32), y.rem_euclid(24));
            let k = hash(col.rem_euclid(W / 32), row.rem_euclid(H / 24), 76) % 3;
            let tones: [Rgb; 3] = match theme {
                Theme::Dungeon => [[58, 46, 50], [65, 52, 55], [52, 41, 45]],
                _ => [[48, 51, 67], [55, 58, 75], [43, 46, 61]],
            };
            let c = tones[k as usize];
            if e > 0.92 && hash(col, row, 77) % 2 == 0 {
                return None;
            }
            if lx == 0 || ly == 0 {
                [22, 18, 24]
            } else if ly == 1 || lx == 1 {
                [c[0] + 12, c[1] + 11, c[2] + 12]
            } else if r > 0.99 {
                [30, 25, 30]
            } else {
                c
            }
        }
        Mat::Mound => {
            if e > 0.78 && dither(x, y) > 0.0 {
                return None;
            } else if r > 0.95 {
                [66, 55, 56]
            } else if n < 0.5 {
                [36, 29, 36]
            } else {
                [43, 35, 41]
            }
        }
        Mat::Blood => {
            if e > 0.8 && dither(x, y) > 0.0 {
                return None;
            }
            if n < 0.55 { [58, 10, 16] } else { [76, 14, 20] }
        }
        // Halı, rün ve lav kendi biçimleriyle çizilir
        Mat::Carpet | Mat::Rune | Mat::Lava => return None,
    })
}

/// Dünya noktasının dokudaki pikseli
fn pixel(p: Vec2) -> Vec2 {
    Vec2::new((p.x + WORLD.x * 0.5) / SCALE, (WORLD.y * 0.5 - p.y) / SCALE)
}

fn blob(c: &mut Canvas, theme: Theme, at: Vec2, rx: f32, ry: f32, mat: Mat) {
    let m = pixel(at);
    let (rx, ry) = (rx / SCALE, ry / SCALE);
    for y in (m.y - ry * 1.3) as i32..=(m.y + ry * 1.3) as i32 {
        for x in (m.x - rx * 1.3) as i32..=(m.x + rx * 1.3) as i32 {
            let d = Vec2::new((x as f32 - m.x) / rx, (y as f32 - m.y) / ry).length();
            if mat == Mat::Rune {
                rune(c, x, y, d, (y as f32 - m.y).atan2(x as f32 - m.x));
                continue;
            }
            let rough = (noise(x.rem_euclid(W), y.rem_euclid(H), 32, 81) - 0.5) * 0.42
                + (noise(x.rem_euclid(W), y.rem_euclid(H), 8, 82) - 0.5) * 0.16;
            let e = d + rough;
            if e < 1.0 {
                if mat == Mat::Water && e > 0.86 && WATER.contains(&c.px[Canvas::index(x, y)]) {
                    continue;
                }
                if let Some(col) = shade(mat, theme, x, y, e) {
                    c.set(x, y, col);
                }
            }
        }
    }
}

/// Yere kazınmış halkalar ve çentikler
fn rune(c: &mut Canvas, x: i32, y: i32, d: f32, angle: f32) {
    let ring = |r: f32, w: f32| (d - r).abs() < w;
    let tick = d > 0.76 && d < 0.93 && (angle * 12.0 / std::f32::consts::TAU).fract().abs() < 0.12;
    let spoke = d < 0.55 && (angle * 3.0 / std::f32::consts::TAU + 0.25).fract().abs() < 0.025;
    if ring(0.96, 0.022) || ring(0.73, 0.016) || ring(0.55, 0.012) || tick || spoke {
        let worn = rand(x, y, 83);
        if worn < 0.86 {
            c.set(x, y, if worn < 0.3 { [150, 44, 46] } else { [112, 30, 36] });
        }
    }
}

fn block(c: &mut Canvas, theme: Theme, at: Vec2, half: Vec2, mat: Mat) {
    let m = pixel(at);
    let (hx, hy) = ((half.x / SCALE) as i32, (half.y / SCALE) as i32);
    let (cx, cy) = (m.x as i32, m.y as i32);
    for ly in -hy..=hy {
        for lx in -hx..=hx {
            let (x, y) = (cx + lx, cy + ly);
            let edge = (hx - lx.abs()).min(hy - ly.abs());
            if mat == Mat::Carpet {
                let worn = noise(x.rem_euclid(W), y.rem_euclid(H), 8, 84);
                // Uçlarda saçak
                if ly.abs() > hy - 4 && lx.rem_euclid(3) != 0 {
                    continue;
                }
                let diamond = (lx.abs() + (ly.rem_euclid(24) - 12).abs()) % 12;
                let col = if edge == 0 {
                    [30, 8, 12]
                } else if (hx - lx.abs()) >= 3 && (hx - lx.abs()) <= 4 {
                    [142, 104, 48]
                } else if diamond == 0 {
                    [104, 34, 38]
                } else if worn < 0.25 {
                    [62, 16, 24]
                } else {
                    [76, 20, 28]
                };
                c.set(x, y, col);
                continue;
            }
            // Döşeme: kenara yaklaştıkça dökülen taşlar
            let e = 1.0 - (edge as f32 / 14.0).min(1.0) * 0.4 - if edge >= 14 { 0.4 } else { 0.0 };
            if let Some(col) = shade(mat, theme, x, y, e) {
                c.set(x, y, col);
            }
        }
    }
}

/// Kırık çizgi boyunca şerit. Önce her pikselin çizgiye en yakın uzaklığı bulunur, sonra bir
/// kez boyanır: parça ek yerlerinde kenar süsleri halka halka görünmez.
fn road(c: &mut Canvas, theme: Theme, pts: &[Vec2], width: f32, mat: Mat) {
    let half = width / SCALE * 0.5;
    let mut near: HashMap<(i32, i32), f32> = HashMap::default();
    for seg in pts.windows(2) {
        let (a, b) = (pixel(seg[0]), pixel(seg[1]));
        let lo = a.min(b) - Vec2::splat(half + 10.0);
        let hi = a.max(b) + Vec2::splat(half + 10.0);
        let ab = b - a;
        for y in lo.y as i32..=hi.y as i32 {
            for x in lo.x as i32..=hi.x as i32 {
                let p = Vec2::new(x as f32, y as f32);
                let t = ((p - a).dot(ab) / ab.length_squared().max(1.0)).clamp(0.0, 1.0);
                let d = p.distance(a + ab * t);
                if d < half + 10.0 {
                    // Sarılan anahtar: yolun iki ucu dikişte birbirini tamamlar
                    let best = near.entry((x.rem_euclid(W), y.rem_euclid(H))).or_insert(d);
                    *best = best.min(d);
                }
            }
        }
    }
    for ((x, y), d) in near {
        let rough = noise(x, y, 16, 85) - 0.5;
        let col = match mat {
            Mat::Carpet => {
                let e = d / half;
                // Yer yer yırtık
                if e >= 1.0 || (noise(x.rem_euclid(W), y.rem_euclid(H), 32, 86) > 0.8 && e > 0.35) {
                    None
                } else if e > 0.9 {
                    Some([28, 10, 14])
                } else if e > 0.74 && e < 0.82 {
                    Some([102, 76, 40])
                } else if noise(x.rem_euclid(W), y.rem_euclid(H), 8, 84) < 0.3 {
                    Some([50, 19, 25])
                } else {
                    Some([61, 23, 30])
                }
            }
            Mat::Lava => {
                let e = d / half + rough * 0.9;
                if e < 0.22 {
                    Some([236, 138, 42])
                } else if e < 0.45 {
                    Some([170, 56, 30])
                } else if e < 0.75 {
                    Some([74, 22, 20])
                } else if e < 1.0 && dither(x, y) > 0.0 {
                    Some([40, 14, 16])
                } else {
                    None
                }
            }
            _ => {
                let e = d / half + rough * 0.6;
                if e < 1.0 { shade(mat, theme, x, y, e * 0.92) } else { None }
            }
        };
        if let Some(col) = col {
            c.set(x, y, col);
        }
    }
}

/// Bölümün zemin dokusunu peyzaj planına göre üretir
pub fn make(theme: Theme, layout: &Layout) -> Image {
    let mut c = Canvas { px: vec![[0, 0, 0]; (W * H) as usize] };
    match theme {
        Theme::Forest => forest_base(&mut c),
        Theme::Graveyard => grave_base(&mut c),
        Theme::Dungeon => dungeon_base(&mut c),
    }
    for p in &layout.paint {
        match p {
            Paint::Blob { at, rx, ry, mat } => blob(&mut c, theme, *at, *rx, *ry, *mat),
            Paint::Block { at, half, mat } => block(&mut c, theme, *at, *half, *mat),
            Paint::Road { pts, width, mat } => road(&mut c, theme, pts, *width, *mat),
        }
    }
    let data = c.px.iter().flat_map(|p| [p[0], p[1], p[2], 255]).collect();
    // Piksel piksel çizilir (varsayılan örnekleyici en yakın komşu)
    image(W as u32, H as u32, data, RenderAssetUsages::RENDER_WORLD)
}
