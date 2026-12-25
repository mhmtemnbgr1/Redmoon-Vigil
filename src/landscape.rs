//! Bölümlerin peyzajı: yollarla ayrılmış sahneler (kamp, bataklık, mezar sırası, sütunlu koridor...).
//!
//! Dünya `WORLD` boyunda kendini tekrar eder: zemin dokusu da nesneler de aynı adımla sarılır,
//! böylece boyanan yol, su, taş döşeme ve üstündeki nesneler hep üst üste kalır.
//! Dünya 4x3 bölmeye ayrılır; her bölmeye bir sahne gelir (sıra her oyunda karışır), yollar
//! bölme sınırlarından geçer. Başlangıç bölmesi (0, 0) açık bırakılır.

use crate::props::*;
use crate::rng::Rng;
use bevy::prelude::*;
use std::f32::consts::TAU;

/// Peyzajın tekrar adımı (dünya pikseli)
pub const WORLD: Vec2 = Vec2::new(2560.0, 1920.0);
/// Bölme boyu
const CELL: f32 = 640.0;

#[derive(Clone, Copy, PartialEq)]
pub enum Theme {
    Forest,
    Graveyard,
    Dungeon,
}

/// Zemine boyanan malzeme
#[derive(Clone, Copy, PartialEq)]
pub enum Mat {
    Dirt,
    Moss,
    Water,
    Leaves,
    Cobble,
    Slab,
    Mound,
    Carpet,
    Rune,
    Lava,
    Blood,
}

pub enum Paint {
    /// Kenarı pürüzlü elips
    Blob { at: Vec2, rx: f32, ry: f32, mat: Mat },
    /// Dikdörtgen (döşeme, halı)
    Block { at: Vec2, half: Vec2, mat: Mat },
    /// Kırık çizgi boyunca şerit (yol, lav çatlağı)
    Road { pts: Vec<Vec2>, width: f32, mat: Mat },
}

pub struct Item {
    pub prop: &'static Prop,
    pub pos: Vec2,
    pub solid: bool,
    pub flip: bool,
}

/// Zemine vuran ışık lekesi
pub struct Light {
    pub at: Vec2,
    pub color: Color,
    pub size: f32,
    /// Alev gibi titrer
    pub flicker: bool,
}

#[derive(Default)]
pub struct Layout {
    /// Sırayla boyanır (sonra gelen üste)
    pub paint: Vec<Paint>,
    pub items: Vec<Item>,
    pub lights: Vec<Light>,
}

const FIRE: Color = Color::srgb(1.0, 0.55, 0.2);
const CANDLE: Color = Color::srgb(1.0, 0.7, 0.35);
const MOON: Color = Color::srgb(0.35, 0.7, 1.0);
const BLOOD: Color = Color::srgb(1.0, 0.2, 0.2);

const TREES: [&Prop; 4] = [&KURU_AGAC_1, &KURU_AGAC_2, &KURU_AGAC_3, &KURU_AGAC_4];
const PINE: [&Prop; 1] = [&LANET_CAMI_1];
const BUSH: [&Prop; 3] = [&CALI_1, &CALI_2, &CALI_3];
const ROCK: [&Prop; 3] = [&KAYA_1, &KAYA_2, &KAYA_3];
const SHROOM: [&Prop; 3] = [&MANTAR_1, &MANTAR_2, &MANTAR_3];
const GRAVE: [&Prop; 3] = [&MEZAR_TASI_1, &MEZAR_TASI_2, &MEZAR_TASI_3];

struct Build<'a> {
    rng: &'a mut Rng,
    out: Layout,
    /// Kurulan sahnenin ortası
    c: Vec2,
}

impl Build<'_> {
    fn pick(&mut self, list: &[&'static Prop]) -> &'static Prop {
        list[self.rng.index(list.len())]
    }

    fn jit(&mut self, r: f32) -> Vec2 {
        Vec2::new(self.rng.range(-r, r), self.rng.range(-r, r))
    }

    /// Sahne ortasına göre (x, y) noktasına nesne
    fn put(&mut self, prop: &'static Prop, x: f32, y: f32) {
        let flip = self.rng.f32() < 0.5;
        let pos = self.c + Vec2::new(x, y);
        self.out.items.push(Item { prop, pos, solid: true, flip });
    }

    /// İçinden geçilebilen nesne (mezar taşı, çit, ot...)
    fn deco(&mut self, prop: &'static Prop, x: f32, y: f32) {
        let flip = self.rng.f32() < 0.5;
        let pos = self.c + Vec2::new(x, y);
        self.out.items.push(Item { prop, pos, solid: false, flip });
    }

    /// Bir çember üzerine serpilmiş küçük nesneler
    fn ring(&mut self, list: &[&'static Prop], n: usize, rx: f32, ry: f32) {
        let start = self.rng.range(0.0, TAU);
        for i in 0..n {
            let a = start + i as f32 / n as f32 * TAU + self.rng.range(-0.25, 0.25);
            let p = Vec2::new(a.cos() * rx, a.sin() * ry) + self.jit(14.0);
            let prop = self.pick(list);
            self.deco(prop, p.x, p.y);
        }
    }

    /// Dağınık ama birbirine binmeyen büyük nesneler
    fn cluster(&mut self, list: &[&'static Prop], n: usize, radius: f32, gap: f32) {
        let mut taken: Vec<Vec2> = Vec::new();
        for _ in 0..n * 12 {
            if taken.len() >= n {
                break;
            }
            let p = self.rng.unit_vec() * self.rng.range(0.0, radius);
            if taken.iter().any(|q| q.distance(p) < gap) {
                continue;
            }
            taken.push(p);
            let prop = self.pick(list);
            self.put(prop, p.x, p.y);
        }
    }

    fn blob(&mut self, x: f32, y: f32, rx: f32, ry: f32, mat: Mat) {
        let at = self.c + Vec2::new(x, y);
        self.out.paint.push(Paint::Blob { at, rx, ry, mat });
    }

    fn block(&mut self, x: f32, y: f32, hx: f32, hy: f32, mat: Mat) {
        let at = self.c + Vec2::new(x, y);
        self.out.paint.push(Paint::Block { at, half: Vec2::new(hx, hy), mat });
    }

    fn light(&mut self, x: f32, y: f32, color: Color, size: f32, flicker: bool) {
        let at = self.c + Vec2::new(x, y);
        self.out.lights.push(Light { at, color, size, flicker });
    }

    fn fire(&mut self, x: f32, y: f32) {
        self.deco(&MESALE, x, y);
        self.light(x, y + 24.0, FIRE, 190.0, true);
    }

    fn candles(&mut self, x: f32, y: f32) {
        self.deco(&MUM, x, y);
        self.light(x, y + 6.0, CANDLE, 90.0, true);
    }

    fn lamp(&mut self, x: f32, y: f32) {
        self.put(&LAMBA, x, y);
        self.light(x + 14.0, y + 22.0, MOON, 220.0, false);
    }
}

// ------------------------------------------------------------------ Orman

#[derive(Clone, Copy)]
enum Piece {
    Camp,
    GreatTree,
    DeadGrove,
    Pines,
    Swamp,
    Ruins,
    Graves,
    Well,
    Face,
    Gate,
    Plot,
    Mausoleum,
    DeadWood,
    Digging,
    Statues,
    Crypt,
    Entrance,
    Colonnade,
    Ritual,
    Cells,
    Storage,
    Crystals,
    Rubble,
}

fn scene(b: &mut Build, s: Piece) {
    match s {
        Piece::Camp => {
            b.blob(0.0, 0.0, 190.0, 140.0, Mat::Dirt);
            b.put(&CADIR, -150.0, 80.0);
            b.put(&KAMP_ATESI, 100.0, 55.0);
            b.light(100.0, 62.0, FIRE, 300.0, true);
            b.put(&DEVRIK_KUTUK, 165.0, 20.0);
            b.put(&KUTUK_1, 70.0, 105.0);
            b.put(&VARIL, -215.0, 20.0);
            b.put(&SANDIK_TAHTA, -190.0, -5.0);
            b.put(&ARABA, -40.0, 170.0);
            for (x, y) in [(-235.0, 180.0), (215.0, 185.0), (240.0, -160.0), (-225.0, -175.0), (-180.0, -215.0)] {
                let p = Vec2::new(x, y) + b.jit(16.0);
                b.put(&LANET_CAMI_1, p.x, p.y);
            }
            b.ring(&BUSH, 7, 240.0, 215.0);
        }
        Piece::GreatTree => {
            b.blob(0.0, 0.0, 210.0, 170.0, Mat::Moss);
            b.put(&ULU_AGAC, 0.0, 20.0);
            b.ring(&SHROOM, 7, 95.0, 70.0);
            b.ring(&BUSH, 6, 185.0, 150.0);
            b.put(&KUTUK_2, 150.0, -110.0);
            b.put(&KAYA_1, -175.0, 90.0);
        }
        Piece::DeadGrove => {
            b.blob(10.0, -10.0, 220.0, 180.0, Mat::Dirt);
            b.blob(-30.0, 20.0, 150.0, 120.0, Mat::Leaves);
            b.cluster(&TREES, 6, 215.0, 110.0);
            b.ring(&[&DIKEN_1], 6, 190.0, 160.0);
            b.ring(&[&KEMIK_1, &KURUKAFA_YIGINI], 2, 70.0, 60.0);
            b.put(&KAYA_3, 40.0, -30.0);
        }
        Piece::Pines => {
            b.blob(0.0, 0.0, 250.0, 200.0, Mat::Leaves);
            b.cluster(&PINE, 9, 225.0, 82.0);
            b.ring(&BUSH, 5, 160.0, 130.0);
            b.ring(&SHROOM, 3, 100.0, 80.0);
        }
        Piece::Swamp => {
            b.blob(0.0, 0.0, 215.0, 155.0, Mat::Moss);
            b.blob(-45.0, 10.0, 130.0, 92.0, Mat::Water);
            b.blob(60.0, -25.0, 115.0, 80.0, Mat::Water);
            b.blob(20.0, 45.0, 90.0, 58.0, Mat::Water);
            b.ring(&[&SAZLIK], 14, 180.0, 120.0);
            b.put(&DEVRIK_KUTUK, 130.0, 105.0);
            b.put(&KAYA_2, -185.0, -60.0);
            b.put(&KAYA_1, 185.0, -80.0);
            b.put(&KURU_AGAC_2, -170.0, 140.0);
            b.ring(&SHROOM, 3, 215.0, 170.0);
        }
        Piece::Ruins => {
            b.blob(0.0, 0.0, 200.0, 160.0, Mat::Dirt);
            b.block(0.0, 10.0, 110.0, 80.0, Mat::Cobble);
            b.put(&HARABE_DUVAR, -90.0, 105.0);
            b.put(&HARABE_DUVAR, 75.0, 105.0);
            b.put(&HEYKEL, 0.0, 15.0);
            b.put(&KIRIK_SUTUN, -150.0, -40.0);
            b.put(&KIRIK_SUTUN, 140.0, -65.0);
            b.put(&SUTUN, 155.0, 55.0);
            b.ring(&BUSH, 5, 210.0, 165.0);
            b.put(&KAYA_3, -60.0, -100.0);
        }
        Piece::Graves => {
            b.blob(0.0, -10.0, 190.0, 150.0, Mat::Dirt);
            for row in 0..2 {
                for col in 0..4 {
                    let x = -120.0 + col as f32 * 80.0 + b.rng.range(-8.0, 8.0);
                    let y = 40.0 - row as f32 * 100.0 + b.rng.range(-8.0, 8.0);
                    b.blob(x, y - 24.0, 24.0, 30.0, Mat::Mound);
                    let g = b.pick(&GRAVE);
                    b.deco(g, x, y);
                }
            }
            for x in [-130.0, -45.0, 85.0] {
                b.deco(&KIRIK_CIT_1, x, 110.0);
            }
            b.candles(-95.0, 10.0);
            b.put(&KURU_AGAC_4, 190.0, 80.0);
            b.put(&KURU_AGAC_1, -200.0, -130.0);
        }
        Piece::Well => {
            b.blob(0.0, -20.0, 150.0, 115.0, Mat::Dirt);
            b.put(&KUYU, 0.0, 0.0);
            b.put(&ARABA, 135.0, -55.0);
            b.put(&SANDIK_TAHTA, -95.0, 20.0);
            b.put(&VARIL, -80.0, -5.0);
            b.put(&VARIL, -108.0, -16.0);
            b.ring(&BUSH, 6, 215.0, 175.0);
            for (x, y) in [(-180.0, 120.0), (150.0, 140.0), (200.0, 60.0), (-190.0, -150.0)] {
                b.put(&LANET_CAMI_1, x, y);
            }
        }
        Piece::Face => {
            b.blob(0.0, 0.0, 180.0, 145.0, Mat::Moss);
            b.put(&YUZLU_AGAC_1, 0.0, 40.0);
            b.ring(&SHROOM, 10, 125.0, 95.0);
            b.candles(-60.0, -30.0);
            b.candles(65.0, -35.0);
            b.candles(0.0, -70.0);
            b.deco(&KURUKAFA_YIGINI, 32.0, -20.0);
            b.cluster(&TREES, 2, 230.0, 200.0);
        }

        // ------------------------------------------------------------ Mezarlık
        Piece::Gate => {
            b.block(0.0, 0.0, 200.0, 150.0, Mat::Cobble);
            for sx in [-1.0, 1.0] {
                b.lamp(sx * 180.0, 130.0);
                b.lamp(sx * 180.0, -130.0);
                b.put(&HEYKEL, sx * 230.0, 10.0);
                for i in 0..2 {
                    b.deco(&DEMIR_CIT, sx * (85.0 + i as f32 * 56.0), 195.0);
                    b.deco(&DEMIR_CIT, sx * (85.0 + i as f32 * 56.0), -200.0);
                }
            }
        }
        Piece::Plot => {
            b.blob(0.0, 0.0, 240.0, 190.0, Mat::Dirt);
            for row in 0..3 {
                for col in 0..4 {
                    let x = -141.0 + col as f32 * 94.0 + b.rng.range(-6.0, 6.0);
                    let y = 105.0 - row as f32 * 108.0 + b.rng.range(-6.0, 6.0);
                    let roll = b.rng.f32();
                    if roll < 0.1 {
                        b.deco(&ACIK_MEZAR, x, y - 24.0);
                        continue;
                    }
                    if roll < 0.22 {
                        b.put(&LAHIT, x, y - 18.0);
                        continue;
                    }
                    b.blob(x, y - 30.0, 24.0, 36.0, Mat::Mound);
                    let g = b.pick(&GRAVE);
                    b.deco(g, x, y);
                    if b.rng.f32() < 0.14 {
                        b.candles(x + 26.0, y - 14.0);
                    }
                }
            }
            for i in 0..8 {
                let x = -200.0 + i as f32 * 57.0;
                if i != 3 && i != 4 {
                    b.deco(&DEMIR_CIT, x, 172.0);
                }
                if i != 1 && b.rng.f32() < 0.8 {
                    b.deco(&DEMIR_CIT, x, -185.0);
                }
            }
        }
        Piece::Mausoleum => {
            b.block(0.0, -20.0, 180.0, 150.0, Mat::Slab);
            b.put(&ANIT_MEZAR, 0.0, 55.0);
            b.put(&HEYKEL, -115.0, 10.0);
            b.put(&HEYKEL, 115.0, 10.0);
            b.lamp(-105.0, -110.0);
            b.lamp(80.0, -110.0);
            b.candles(-28.0, 30.0);
            b.candles(30.0, 30.0);
            b.ring(&BUSH, 6, 215.0, 180.0);
            b.put(&KURU_AGAC_2, -200.0, 130.0);
            b.put(&KURU_AGAC_3, 200.0, 135.0);
        }
        Piece::DeadWood => {
            b.blob(20.0, -30.0, 110.0, 66.0, Mat::Water);
            b.cluster(&TREES, 6, 225.0, 115.0);
            b.ring(&BUSH, 5, 150.0, 120.0);
            b.ring(&[&KURUKAFA_YIGINI, &KEMIK_1], 4, 100.0, 80.0);
            b.put(&KAYA_2, -110.0, -60.0);
        }
        Piece::Digging => {
            b.blob(0.0, 0.0, 210.0, 160.0, Mat::Dirt);
            for i in 0..3 {
                let x = -110.0 + i as f32 * 100.0;
                b.deco(&ACIK_MEZAR, x, 10.0);
                let g = b.pick(&GRAVE);
                b.deco(g, x - 12.0, 55.0);
            }
            b.put(&ARABA, 120.0, -90.0);
            b.put(&SANDIK_TAHTA, -150.0, -80.0);
            b.deco(&KEMIK_1, -40.0, -75.0);
            b.deco(&KURUKAFA_YIGINI, 30.0, -100.0);
            b.lamp(-190.0, 60.0);
            b.put(&KURU_AGAC_1, 190.0, 110.0);
        }
        Piece::Statues => {
            b.blob(0.0, 0.0, 190.0, 150.0, Mat::Slab);
            for (x, y) in [(-105.0, 75.0), (105.0, 75.0), (-105.0, -75.0), (105.0, -75.0)] {
                b.put(&HEYKEL, x, y);
            }
            b.put(&KIRIK_SUTUN, 0.0, 20.0);
            for (x, y) in [(-45.0, -30.0), (50.0, -25.0), (0.0, -55.0)] {
                b.candles(x, y);
            }
            b.ring(&BUSH, 6, 230.0, 190.0);
        }
        Piece::Crypt => {
            b.block(0.0, 0.0, 150.0, 110.0, Mat::Slab);
            b.put(&HARABE_DUVAR, -110.0, 120.0);
            b.put(&HARABE_DUVAR, 100.0, 120.0);
            b.put(&LAHIT, -60.0, 20.0);
            b.put(&LAHIT, 60.0, 20.0);
            b.put(&KIRIK_SUTUN, -150.0, -80.0);
            b.put(&KIRIK_SUTUN, 140.0, -90.0);
            b.ring(&[&KURUKAFA_YIGINI], 3, 110.0, 80.0);
            b.candles(0.0, 40.0);
            b.put(&KURU_AGAC_3, 210.0, 90.0);
        }

        // ------------------------------------------------------------ Zindan
        Piece::Entrance => {
            b.block(0.0, 0.0, 170.0, 130.0, Mat::Slab);
            b.blob(0.0, 0.0, 95.0, 95.0, Mat::Rune);
            for sx in [-1.0, 1.0] {
                b.fire(sx * 150.0, 110.0);
                b.fire(sx * 150.0, -110.0);
                b.put(&SUTUN, sx * 215.0, 0.0);
            }
            b.put(&VARIL, -235.0, 170.0);
            b.put(&SANDIK_TAHTA, 230.0, -180.0);
        }
        Piece::Colonnade => {
            b.block(0.0, 0.0, 56.0, 250.0, Mat::Carpet);
            for i in 0..4 {
                let y = -190.0 + i as f32 * 126.0;
                b.put(&SUTUN, -112.0, y);
                b.put(&SUTUN, 112.0, y);
            }
            for y in [-126.0, 126.0] {
                b.fire(-175.0, y);
                b.fire(175.0, y);
            }
        }
        Piece::Ritual => {
            b.blob(0.0, 0.0, 175.0, 175.0, Mat::Slab);
            b.blob(0.0, 0.0, 130.0, 130.0, Mat::Rune);
            b.put(&KRISTAL, 0.0, 0.0);
            b.light(0.0, 10.0, BLOOD, 260.0, false);
            for i in 0..8 {
                let a = i as f32 / 8.0 * TAU + 0.39;
                b.candles(a.cos() * 138.0, a.sin() * 138.0);
            }
            b.ring(&[&KURUKAFA_YIGINI], 4, 205.0, 185.0);
        }
        Piece::Cells => {
            for x in [-160.0, -55.0, 55.0, 160.0] {
                b.put(&HARABE_DUVAR, x, 170.0);
            }
            b.blob(30.0, -20.0, 74.0, 46.0, Mat::Blood);
            for (x, y) in [(-150.0, 80.0), (-55.0, 90.0), (110.0, 75.0), (175.0, -60.0)] {
                b.put(&KAFES, x, y);
            }
            b.ring(&[&KEMIK_1, &KURUKAFA_YIGINI], 5, 150.0, 110.0);
            b.fire(-205.0, -20.0);
            b.fire(205.0, 60.0);
        }
        Piece::Storage => {
            for (x, y) in [(-150.0, 110.0), (-122.0, 118.0), (-137.0, 90.0), (140.0, -100.0), (168.0, -92.0), (-30.0, 150.0)] {
                b.put(&VARIL, x, y);
            }
            for (x, y) in [(-175.0, 75.0), (-92.0, 122.0), (150.0, -130.0), (185.0, -122.0), (2.0, 152.0), (110.0, 120.0)] {
                b.put(&SANDIK_TAHTA, x, y);
            }
            b.put(&ARABA, -110.0, -100.0);
            b.blob(40.0, -10.0, 90.0, 60.0, Mat::Dirt);
            b.fire(-40.0, 115.0);
            b.fire(180.0, 50.0);
        }
        Piece::Crystals => {
            let mut x = -220.0;
            let mut y = b.rng.range(-60.0, 60.0);
            let mut pts = vec![b.c + Vec2::new(x, y)];
            while x < 210.0 {
                x += b.rng.range(40.0, 70.0);
                y = (y + b.rng.range(-55.0, 55.0)).clamp(-110.0, 110.0);
                pts.push(b.c + Vec2::new(x, y));
                b.light(x, y, FIRE, 130.0, true);
            }
            let side = vec![pts[2], pts[2] + Vec2::new(20.0, 70.0), pts[2] + Vec2::new(65.0, 120.0)];
            b.out.paint.push(Paint::Road { pts, width: 20.0, mat: Mat::Lava });
            b.out.paint.push(Paint::Road { pts: side, width: 14.0, mat: Mat::Lava });
            for (x, y) in [(-150.0, 120.0), (-95.0, 150.0), (130.0, -130.0), (185.0, 110.0), (-30.0, -155.0)] {
                b.put(&KRISTAL, x, y);
                b.light(x, y + 8.0, BLOOD, 120.0, false);
            }
            b.ring(&ROCK, 6, 215.0, 180.0);
        }
        Piece::Rubble => {
            b.blob(0.0, 0.0, 190.0, 150.0, Mat::Dirt);
            b.cluster(&[&KIRIK_SUTUN], 4, 190.0, 110.0);
            b.put(&SUTUN, -40.0, 150.0);
            b.put(&HARABE_DUVAR, 120.0, 160.0);
            b.ring(&ROCK, 4, 130.0, 100.0);
            b.ring(&[&KEMIK_1, &KURUKAFA_YIGINI], 3, 90.0, 70.0);
            b.fire(-190.0, -90.0);
        }
    }
}

/// Başlangıç sahnesi ve diğer 11 bölmenin sahneleri
fn scenes(theme: Theme) -> (Piece, [Piece; 11]) {
    use Piece::*;
    match theme {
        Theme::Forest => (Camp, [GreatTree, DeadGrove, Pines, Swamp, Ruins, Graves, Well, Face, Pines, Swamp, DeadGrove]),
        Theme::Graveyard => (Gate, [Plot, Plot, Mausoleum, DeadWood, Digging, Plot, Statues, Crypt, Plot, Mausoleum, DeadWood]),
        Theme::Dungeon => (Entrance, [Colonnade, Ritual, Cells, Storage, Crystals, Rubble, Colonnade, Crystals, Ritual, Cells, Storage]),
    }
}

/// Bölme sınırından geçen, hafif kıvrılan yol; `vertical` ise x = `base`
fn road(theme: Theme, base: f32, vertical: bool, phase: f32) -> Vec<Vec2> {
    let (len, wob) = if vertical { (WORLD.y, 34.0) } else { (WORLD.x, 34.0) };
    // Zindan koridorları ve mezarlık yolları düz, orman patikası kıvrımlı
    let wob = match theme {
        Theme::Forest => wob,
        Theme::Graveyard => 10.0,
        Theme::Dungeon => 0.0,
    };
    let n = 24;
    (0..=n)
        .map(|i| {
            let t = i as f32 / n as f32;
            let along = -len * 0.5 + t * len;
            let side = base + wob * ((t * TAU * 3.0 + phase).sin() * 0.7 + (t * TAU * 7.0 + phase * 2.0).sin() * 0.3);
            if vertical { Vec2::new(side, along) } else { Vec2::new(along, side) }
        })
        .collect()
}

fn segment_distance(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_squared().max(1.0)).clamp(0.0, 1.0);
    p.distance(a + ab * t)
}

/// Sarılan dünyada iki nokta arasındaki en kısa fark
fn wrapped(mut d: Vec2) -> Vec2 {
    d.x -= (d.x / WORLD.x).round() * WORLD.x;
    d.y -= (d.y / WORLD.y).round() * WORLD.y;
    d
}

pub fn build(theme: Theme, rng: &mut Rng) -> Layout {
    let mut b = Build { rng, out: Layout::default(), c: Vec2::ZERO };

    // Yollar en altta
    let (road_mat, road_width) = match theme {
        Theme::Forest => (Mat::Dirt, 66.0),
        Theme::Graveyard => (Mat::Cobble, 72.0),
        Theme::Dungeon => (Mat::Carpet, 66.0),
    };
    let phase = b.rng.range(0.0, TAU);
    let roads = [road(theme, -320.0, true, phase), road(theme, 960.0, true, phase + 2.0), road(theme, -320.0, false, phase + 4.0)];
    for pts in &roads {
        b.out.paint.push(Paint::Road { pts: pts.clone(), width: road_width, mat: road_mat });
    }

    // Sahneler: başlangıç bölmesi sabit, diğerleri karışık
    let (start, mut rest) = scenes(theme);
    for i in (1..rest.len()).rev() {
        rest.swap(i, b.rng.index(i + 1));
    }
    let mut next = 0;
    for row in [0.0, CELL, -CELL] {
        for col in [0.0, CELL, -CELL, 2.0 * CELL] {
            let home = row == 0.0 && col == 0.0;
            b.c = Vec2::new(col, row);
            if home {
                scene(&mut b, start);
            } else {
                let shift = b.jit(20.0);
                b.c += shift;
                scene(&mut b, rest[next]);
                next += 1;
            }
        }
    }

    // Koridor meşaleleri / mezarlık fenerleri yol kenarında
    b.c = Vec2::ZERO;
    for (r, pts) in roads.iter().enumerate() {
        for (i, p) in pts.iter().enumerate().take(pts.len() - 1) {
            if (i + r) % 4 != 2 {
                continue;
            }
            let side = if r == 2 { Vec2::new(0.0, road_width * 0.75) } else { Vec2::new(road_width * 0.75, 0.0) };
            let q = *p + side;
            match theme {
                Theme::Graveyard => b.lamp(q.x, q.y),
                Theme::Dungeon => b.fire(q.x, q.y),
                Theme::Forest => b.deco(&KAYA_1, q.x, q.y),
            }
        }
    }

    // Sahnelerin arasına seyrek küçük ayrıntılar (yola, suya ve nesnelerin üstüne değil)
    let small: &[&'static Prop] = match theme {
        Theme::Forest => &[&CALI_1, &CALI_2, &CALI_3, &CALI_1, &DIKEN_1, &DIKEN_1, &DIKEN_1, &MANTAR_1, &KUTUK_1, &KAYA_2, &CALI_2],
        Theme::Graveyard => &[&DIKEN_1, &DIKEN_1, &KEMIK_1, &CALI_1, &CALI_2, &KURUKAFA_YIGINI, &KAYA_3],
        Theme::Dungeon => &[&KEMIK_1, &KEMIK_1, &KEMIK_1, &KURUKAFA_YIGINI, &KAYA_1],
    };
    let count = if theme == Theme::Forest { 170 } else { 90 };
    let mut placed = 0;
    for _ in 0..count * 6 {
        if placed >= count {
            break;
        }
        let p = Vec2::new(b.rng.range(-0.5, 0.5) * WORLD.x, b.rng.range(-0.5, 0.5) * WORLD.y);
        let near_road = roads.iter().any(|r| r.windows(2).any(|s| segment_distance(p, s[0], s[1]) < road_width * 0.7));
        let in_paint = b.out.paint.iter().any(|paint| match paint {
            Paint::Blob { at, rx, ry, mat: Mat::Water | Mat::Rune | Mat::Blood } => (wrapped(p - *at) / Vec2::new(*rx, *ry)).length() < 1.1,
            Paint::Block { at, half, .. } => wrapped(p - *at).abs().cmplt(*half).all(),
            _ => false,
        });
        if near_road || in_paint || p.length() < 150.0 || b.out.items.iter().any(|i| wrapped(i.pos - p).length() < 56.0) {
            continue;
        }
        let prop = b.pick(small);
        b.deco(prop, p.x, p.y);
        placed += 1;
    }
    b.out
}
