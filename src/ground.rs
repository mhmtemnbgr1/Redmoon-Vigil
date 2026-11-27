//! Bölüm zeminleri: kodla üretilen, kendini tekrar ederek döşenebilen piksel sanatı dokular.
//!
//! Doku 256x256 pikseldir ve ekranda 2 kat büyütülür (karakterlerle aynı piksel yoğunluğu).
//! Gürültü periyodik olduğu için kenarlar birbirine dikişsiz bağlanır. Renkler birkaç tonla
//! sınırlıdır ve geçişler noktalı (dither) yapılır: bulanık değil, elle çizilmiş gibi görünür.
//!
//! - Çimen: yumuşak ton dalgaları, tek tek ot sapları, nadir küçük çiçekler.
//! - Mezarlık toprağı: soğuk ve koyu toprak, kuru ot öbekleri, çakıllar.
//! - Taş döşeme: kayık sıralı taş bloklar, harç çizgileri, çatlaklar, bazı kızıl taşlar.

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

pub const SIZE: u32 = 256;
/// Ekranda bir doku pikseli kaç piksel
pub const SCALE: f32 = 2.0;

#[derive(Clone, Copy)]
pub enum GroundKind {
    Grass,
    Grave,
    Stone,
}

#[derive(Clone, Copy)]
pub struct GroundStyle {
    pub kind: GroundKind,
    /// Koyudan açığa dört ana ton
    pub shades: [Color; 4],
    /// Ayrıntı rengi (ot sapı, kuru ot, kızıl taş)
    pub accent: Color,
    /// Koyu ayrıntı (sapın dibi, harç, çatlak)
    pub dark: Color,
    /// Nadir küçük renk (çiçek, çakıl)
    pub rare: Color,
}

fn rgb(c: Color) -> [u8; 3] {
    let s = c.to_srgba();
    [(s.red * 255.0) as u8, (s.green * 255.0) as u8, (s.blue * 255.0) as u8]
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

/// Periyodik değer gürültüsü: `cell` piksellik ızgara, doku boyunca dikişsiz
fn noise(x: i32, y: i32, cell: i32, seed: u32) -> f32 {
    let period = SIZE as i32 / cell;
    let fx = x as f32 / cell as f32;
    let fy = y as f32 / cell as f32;
    let (x0, y0) = (fx.floor() as i32, fy.floor() as i32);
    let s = |t: f32| t * t * (3.0 - 2.0 * t);
    let (tx, ty) = (s(fx - x0 as f32), s(fy - y0 as f32));
    let g = |a: i32, b: i32| rand(a.rem_euclid(period), b.rem_euclid(period), seed);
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
    px: Vec<[u8; 3]>,
}

impl Canvas {
    fn set(&mut self, x: i32, y: i32, c: [u8; 3]) {
        let (x, y) = (x.rem_euclid(SIZE as i32), y.rem_euclid(SIZE as i32));
        self.px[(y as u32 * SIZE + x as u32) as usize] = c;
    }
}

/// Yumuşak dalgalı, dört tonlu taban (çimen ve toprak için)
fn base(c: &mut Canvas, st: &GroundStyle, seed: u32) {
    let shades = st.shades.map(rgb);
    for y in 0..SIZE as i32 {
        for x in 0..SIZE as i32 {
            let v = 0.55 * noise(x, y, 64, seed) + 0.3 * noise(x, y, 32, seed + 1) + 0.15 * noise(x, y, 8, seed + 2);
            let v = v + dither(x, y) * 0.12;
            let i = (((v - 0.25) / 0.5) * 4.0).floor().clamp(0.0, 3.0) as usize;
            c.set(x, y, shades[i]);
        }
    }
}

fn grass(c: &mut Canvas, st: &GroundStyle) {
    base(c, st, 11);
    let (accent, dark, rare) = (rgb(st.accent), rgb(st.dark), rgb(st.rare));
    // Ot sapları: 1 piksel genişlik, 2-3 piksel boy, dibinde koyu piksel; açık bölgelerde daha sık
    for i in 0..1400 {
        let x = (hash(i, 0, 21) % SIZE) as i32;
        let y = (hash(i, 1, 21) % SIZE) as i32;
        if noise(x, y, 32, 5) < 0.42 {
            continue;
        }
        let h = 2 + (hash(i, 2, 21) % 2) as i32;
        c.set(x, y + 1, dark);
        for k in 0..h {
            c.set(x + if k == h - 1 && i % 3 == 0 { 1 } else { 0 }, y - k, accent);
        }
    }
    // Nadir küçük çiçekler
    for i in 0..40 {
        let x = (hash(i, 3, 22) % SIZE) as i32;
        let y = (hash(i, 4, 22) % SIZE) as i32;
        c.set(x, y, rare);
        c.set(x, y + 1, dark);
    }
}

fn grave(c: &mut Canvas, st: &GroundStyle) {
    base(c, st, 31);
    let (accent, dark, rare) = (rgb(st.accent), rgb(st.dark), rgb(st.rare));
    // Kuru ot öbekleri: 3-5 sap yan yana
    for i in 0..170 {
        let x = (hash(i, 0, 41) % SIZE) as i32;
        let y = (hash(i, 1, 41) % SIZE) as i32;
        let n = 3 + (hash(i, 2, 41) % 3) as i32;
        for k in 0..n {
            let h = 1 + (hash(i, k + 3, 41) % 3) as i32;
            for j in 0..h {
                c.set(x + k, y - j, accent);
            }
        }
    }
    // Çakıllar: açık üst, koyu alt
    for i in 0..220 {
        let x = (hash(i, 5, 42) % SIZE) as i32;
        let y = (hash(i, 6, 42) % SIZE) as i32;
        c.set(x, y, rare);
        if i % 2 == 0 {
            c.set(x + 1, y, rare);
        }
        c.set(x, y + 1, dark);
    }
}

fn stone(c: &mut Canvas, st: &GroundStyle) {
    let shades = st.shades.map(rgb);
    let (accent, dark, rare) = (rgb(st.accent), rgb(st.dark), rgb(st.rare));
    const BW: i32 = 32;
    const BH: i32 = 16;
    for y in 0..SIZE as i32 {
        let row = y / BH;
        let off = if row % 2 == 1 { BW / 2 } else { 0 };
        for x in 0..SIZE as i32 {
            let bx = (x + off).div_euclid(BW);
            let (lx, ly) = ((x + off).rem_euclid(BW), y.rem_euclid(BH));
            // Harç çizgisi
            if lx == 0 || ly == 0 {
                c.set(x, y, dark);
                continue;
            }
            // Her blok kendi tonunda; bazı bloklar kızıl
            let b = rand(bx.rem_euclid(SIZE as i32 / BW), row, 51);
            let mut i = 1 + (b * 3.0) as i32;
            let v = noise(x, y, 8, 52) + dither(x, y) * 0.3;
            if v > 0.72 {
                i += 1;
            } else if v < 0.28 {
                i -= 1;
            }
            // Blokların üst ve sol kenarı biraz açık, alt kenarı koyu: hafif kabartma
            if ly == 1 || lx == 1 {
                i += 1;
            } else if ly == BH - 1 {
                i -= 1;
            }
            let color = if b > 0.9 && i >= 1 { accent } else { shades[i.clamp(0, 3) as usize] };
            c.set(x, y, color);
        }
    }
    // Çatlaklar: kısa kırık çizgiler
    for i in 0..70 {
        let mut x = (hash(i, 0, 61) % SIZE) as i32;
        let mut y = (hash(i, 1, 61) % SIZE) as i32;
        for k in 0..(4 + (hash(i, 2, 61) % 6) as i32) {
            c.set(x, y, dark);
            x += 1;
            if hash(i, k + 3, 61) % 2 == 0 {
                y += if hash(i, k + 9, 61) % 2 == 0 { 1 } else { -1 };
            }
        }
    }
    // Ufak taş kırıntıları
    for i in 0..120 {
        let x = (hash(i, 5, 62) % SIZE) as i32;
        let y = (hash(i, 6, 62) % SIZE) as i32;
        c.set(x, y, rare);
    }
}

/// Bölümün zemin dokusunu üretir
pub fn make(style: &GroundStyle) -> Image {
    let mut c = Canvas { px: vec![[0, 0, 0]; (SIZE * SIZE) as usize] };
    match style.kind {
        GroundKind::Grass => grass(&mut c, style),
        GroundKind::Grave => grave(&mut c, style),
        GroundKind::Stone => stone(&mut c, style),
    }
    let data = c.px.iter().flat_map(|p| [p[0], p[1], p[2], 255]).collect();
    // Piksel piksel çizilir (varsayılan örnekleyici en yakın komşu)
    Image::new(
        Extent3d { width: SIZE, height: SIZE, depth_or_array_layers: 1 },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}

/// Dekorların altındaki gölge: noktalı kenarlı elips (piksel sanatı)
pub fn shadow() -> Image {
    const W: u32 = 24;
    const H: u32 = 8;
    let mut data = Vec::with_capacity((W * H * 4) as usize);
    for y in 0..H {
        for x in 0..W {
            let dx = (x as f32 + 0.5 - W as f32 / 2.0) / (W as f32 / 2.0);
            let dy = (y as f32 + 0.5 - H as f32 / 2.0) / (H as f32 / 2.0);
            let r = dx * dx + dy * dy;
            let a = if r < 0.55 { 110 } else if r < 1.0 && (x + y) % 2 == 0 { 110 } else { 0 };
            data.extend_from_slice(&[10, 8, 14, a]);
        }
    }
    Image::new(
        Extent3d { width: W, height: H, depth_or_array_layers: 1 },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}
