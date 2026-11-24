//! DawnLike görselleri: sayfa + 16x16 hücre seçimi, 2 kareli animasyon ve yürürken yalpalama.
//!
//! DawnLike'ta karakter sayfaları iki dosyadır: `Undead0.png` (1. kare) ve `Undead1.png` (2. kare).
//! Eşya ve zemin sayfaları ise tek dosyadır (`Items/Potion.png`, `Objects/Floor.png`).
//! Bir görseli (sayfa, sütun, satır) üçlüsüyle seçiyoruz.

use crate::{GameSet, GameState};
use bevy::prelude::*;

const ROOT: &str = "vendor/dawnlike";
pub const TILE: f32 = 16.0;
const FRAME_TIME: f32 = 0.3;

/// DawnLike'taki bir 16x16 hücre.
#[derive(Clone, Copy)]
pub struct Cell {
    /// Uzantısız sayfa yolu, ör. "Characters/Undead" veya "Items/Potion"
    pub sheet: &'static str,
    pub col: u32,
    pub row: u32,
    /// true: sayfanın 0/1 diye iki animasyon dosyası var
    pub animated: bool,
}

impl Cell {
    /// İki kareli karakter hücresi (Characters/*)
    pub const fn anim(sheet: &'static str, col: u32, row: u32) -> Self {
        Self { sheet, col, row, animated: true }
    }

    /// Tek kareli hücre (eşya, zemin, dekor)
    pub const fn still(sheet: &'static str, col: u32, row: u32) -> Self {
        Self { sheet, col, row, animated: false }
    }

    pub fn rect(self) -> Rect {
        let x = self.col as f32 * TILE;
        let y = self.row as f32 * TILE;
        Rect::new(x, y, x + TILE, y + TILE)
    }

    fn paths(self) -> [String; 2] {
        if self.animated {
            [0, 1].map(|i| format!("{ROOT}/{}{i}.png", self.sheet))
        } else {
            let p = format!("{ROOT}/{}.png", self.sheet);
            [p.clone(), p]
        }
    }
}

/// Yüklenmiş görsel: iki kare (tek kareliyse ikisi aynı) + hücre dikdörtgeni.
#[derive(Clone)]
pub struct Art {
    pub frames: [Handle<Image>; 2],
    pub rect: Rect,
}

impl Art {
    pub fn load(cell: Cell, server: &AssetServer) -> Self {
        let [a, b] = cell.paths();
        let first: Handle<Image> = server.load(a);
        let second = if cell.animated { server.load(b) } else { first.clone() };
        Self { frames: [first, second], rect: cell.rect() }
    }

    /// `size` ekrandaki boyut (piksel). 16'nın katları en keskin sonucu verir.
    pub fn sprite(&self, size: f32) -> Sprite {
        Sprite {
            image: self.frames[0].clone(),
            rect: Some(self.rect),
            custom_size: Some(Vec2::splat(size)),
            ..default()
        }
    }

    /// Menüde göstermek için UI görseli
    pub fn ui(&self) -> ImageNode {
        ImageNode { rect: Some(self.rect), ..ImageNode::new(self.frames[0].clone()) }
    }
}

/// İki kare arasında gidip gelen animasyon.
#[derive(Component)]
pub struct Anim2 {
    frames: [Handle<Image>; 2],
    timer: f32,
    frame: usize,
}

impl Anim2 {
    /// `phase` 0..1: kalabalıkta herkes aynı anda kıpırdamasın diye başlangıç kayması.
    pub fn new(art: &Art, phase: f32) -> Self {
        Self { frames: art.frames.clone(), timer: phase * FRAME_TIME, frame: 0 }
    }
}

/// Hareket ederken yalpalayan karakter.
#[derive(Component)]
pub struct Waddle {
    phase: f32,
    last: Option<Vec2>,
    /// 0 = duruyor, 1 = tam hızda yürüyor (yumuşak geçiş için)
    amount: f32,
}

impl Waddle {
    pub fn new(phase: f32) -> Self {
        Self { phase: phase * std::f32::consts::TAU, last: None, amount: 0.0 }
    }
}

const WADDLE_SPEED: f32 = 12.0;
const WADDLE_TILT: f32 = 0.10;
const WADDLE_STRETCH: f32 = 0.05;

pub struct SpritesPlugin;

impl Plugin for SpritesPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (animate, waddle)
                .after(GameSet::Movement)
                .before(GameSet::Spatial)
                .run_if(in_state(GameState::Playing)),
        );
    }
}

fn animate(time: Res<Time>, mut q: Query<(&mut Anim2, &mut Sprite)>) {
    let dt = time.delta_secs();
    for (mut a, mut sprite) in &mut q {
        a.timer += dt;
        if a.timer >= FRAME_TIME {
            a.timer -= FRAME_TIME;
            a.frame = 1 - a.frame;
            sprite.image = a.frames[a.frame].clone();
        }
    }
}

fn waddle(time: Res<Time>, mut q: Query<(&mut Transform, &mut Waddle)>) {
    let dt = time.delta_secs();
    for (mut t, mut w) in &mut q {
        let pos = t.translation.truncate();
        let moving = w.last.is_some_and(|l| l.distance_squared(pos) > 0.0001);
        w.last = Some(pos);
        let target = if moving { 1.0 } else { 0.0 };
        w.amount += (target - w.amount) * (dt * 10.0).min(1.0);
        w.phase += dt * WADDLE_SPEED;

        let s = w.phase.sin();
        t.rotation = Quat::from_rotation_z(s * WADDLE_TILT * w.amount);
        let stretch = 1.0 + s.abs() * WADDLE_STRETCH * w.amount;
        t.scale = Vec3::new(1.0 / stretch.sqrt(), stretch, 1.0);
    }
}
