//! DawnLike görselleri: sayfa + 16x16 hücre seçimi, 2 kareli animasyon ve yürürken yalpalama.
//!
//! DawnLike'ta karakter sayfaları iki dosyadır: `Undead0.png` (1. kare) ve `Undead1.png` (2. kare).
//! Eşya ve zemin sayfaları ise tek dosyadır (`Items/Potion.png`, `Objects/Floor.png`).
//! Bir görseli (sayfa, sütun, satır) üçlüsüyle seçiyoruz.

use crate::sheets::SheetInfo;
use crate::{GameSet, GameState};
use bevy::prelude::*;
use bevy::sprite::Anchor;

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

/// Pixlender sprite sayfası (`assets/chars`): satır = yön, sütun = kare.
#[derive(Clone)]
pub struct Clip {
    pub image: Handle<Image>,
    pub layout: Handle<TextureAtlasLayout>,
    pub info: &'static SheetInfo,
}

impl Clip {
    pub fn load(info: &'static SheetInfo, server: &AssetServer, layouts: &mut Assets<TextureAtlasLayout>) -> Self {
        let layout = TextureAtlasLayout::from_grid(UVec2::new(info.frame[0], info.frame[1]), info.frames, info.dirs, None, None);
        Self { image: server.load(format!("chars/{}.png", info.key)), layout: layouts.add(layout), info }
    }

    /// Yön satırı ve kareden atlas indeksi (tek yönlü sayfada satır hep 0)
    pub fn row_index(&self, dir: u32, frame: u32) -> usize {
        let row = if self.info.dirs > 1 { dir % self.info.dirs } else { 0 };
        (row * self.info.frames + frame.min(self.info.frames - 1)) as usize
    }

    /// Karakterde gövdenin ortası, efektte pivot (merkez) entity'nin konumuna gelir
    pub fn anchor(&self) -> Anchor {
        let [fw, fh] = self.info.frame.map(|v| v as f32);
        let [px, py] = self.info.pivot;
        let cy = if self.info.effect { py } else { py - self.info.res * 0.5 };
        Anchor(Vec2::new(px / fw - 0.5, 0.5 - cy / fh))
    }

    fn size(&self, scale: f32) -> Vec2 {
        Vec2::new(self.info.frame[0] as f32, self.info.frame[1] as f32) * scale
    }

    pub fn sprite(&self, scale: f32, index: usize) -> (Sprite, Anchor) {
        let sprite = Sprite {
            image: self.image.clone(),
            texture_atlas: Some(TextureAtlas { layout: self.layout.clone(), index }),
            custom_size: Some(self.size(scale)),
            ..default()
        };
        (sprite, self.anchor())
    }

    /// Var olan sprite'ı bu klibin `index` karesine çevirir
    pub fn apply(&self, sprite: &mut Sprite, anchor: &mut Anchor, scale: f32, index: usize) {
        if sprite.image != self.image {
            sprite.image = self.image.clone();
        }
        match &mut sprite.texture_atlas {
            Some(at) => {
                if at.layout != self.layout {
                    at.layout = self.layout.clone();
                }
                at.index = index;
            }
            None => sprite.texture_atlas = Some(TextureAtlas { layout: self.layout.clone(), index }),
        }
        sprite.custom_size = Some(self.size(scale));
        let a = self.anchor();
        if *anchor != a {
            *anchor = a;
        }
    }

    /// Menüde gösterilecek tek kare
    pub fn ui(&self, index: usize) -> ImageNode {
        ImageNode::from_atlas_image(self.image.clone(), TextureAtlas { layout: self.layout.clone(), index })
    }
}

/// İki kare arasında gidip gelen animasyon. Sayfa modunda (`sheet`) atlas karelerini
/// sayfadaki sürelerle oynatır; döngü değilse son karede kalır.
#[derive(Component)]
pub struct Anim2 {
    frames: [Handle<Image>; 2],
    timer: f32,
    frame: usize,
    sheet: Option<(&'static SheetInfo, u32)>,
}

impl Anim2 {
    /// `phase` 0..1: kalabalıkta herkes aynı anda kıpırdamasın diye başlangıç kayması.
    pub fn new(art: &Art, phase: f32) -> Self {
        Self { frames: art.frames.clone(), timer: phase * FRAME_TIME, frame: 0, sheet: None }
    }

    /// Sayfa animasyonu, `row` yön satırı
    pub fn sheet(clip: &Clip, row: u32) -> Self {
        Self { frames: [clip.image.clone(), clip.image.clone()], timer: 0.0, frame: 0, sheet: Some((clip.info, row)) }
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
        if let Some((info, row)) = a.sheet {
            a.timer += dt;
            while a.timer >= info.durations[a.frame] {
                a.timer -= info.durations[a.frame];
                if a.frame + 1 < info.frames as usize {
                    a.frame += 1;
                } else if info.looping {
                    a.frame = 0;
                } else {
                    a.timer = 0.0;
                    break;
                }
            }
            if let Some(at) = &mut sprite.texture_atlas {
                at.index = (row.min(info.dirs - 1) * info.frames) as usize + a.frame;
            }
            continue;
        }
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
