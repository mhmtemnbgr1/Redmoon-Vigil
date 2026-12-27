//! Simgeler, sprite sayfaları ve kare animasyonu.
//!
//! Simgeler (silah, eşya, güçlendirme, toplanabilirler) Movix ile çizildi ve tek bir
//! sayfada durur: `assets/ui/simgeler.png`, alt alta 16x16 hücreler (bkz. `icons.rs`).

use crate::sheets::SheetInfo;
use crate::{GameSet, GameState};
use bevy::prelude::*;
use bevy::sprite::Anchor;

pub const ICON_SHEET: &str = "ui/simgeler.png";
/// Simge hücresinin kenarı (piksel)
pub const ICON_SIZE: f32 = 16.0;

/// Simge sayfasındaki bir satır
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Icon(pub u32);

impl Icon {
    pub fn rect(self) -> Rect {
        let y = self.0 as f32 * ICON_SIZE;
        Rect::new(0.0, y, ICON_SIZE, y + ICON_SIZE)
    }
}

/// Yüklenmiş simge: sayfa + hücre dikdörtgeni.
#[derive(Clone)]
pub struct Art {
    pub image: Handle<Image>,
    pub rect: Rect,
}

impl Art {
    pub fn load(icon: Icon, server: &AssetServer) -> Self {
        Self { image: server.load(ICON_SHEET), rect: icon.rect() }
    }

    /// `size` ekrandaki boyut (piksel). 16'nın katları en keskin sonucu verir.
    pub fn sprite(&self, size: f32) -> Sprite {
        Sprite {
            image: self.image.clone(),
            rect: Some(self.rect),
            custom_size: Some(Vec2::splat(size)),
            ..default()
        }
    }

    /// Menüde göstermek için UI görseli
    pub fn ui(&self) -> ImageNode {
        ImageNode { rect: Some(self.rect), ..ImageNode::new(self.image.clone()) }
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

/// Sayfa animasyonu: atlas karelerini sayfadaki sürelerle oynatır; döngü değilse son karede kalır.
#[derive(Component)]
pub struct Anim2 {
    timer: f32,
    frame: usize,
    info: &'static SheetInfo,
    row: u32,
}

impl Anim2 {
    /// `row` yön satırı
    pub fn sheet(clip: &Clip, row: u32) -> Self {
        Self { timer: 0.0, frame: 0, info: clip.info, row }
    }
}

pub struct SpritesPlugin;

impl Plugin for SpritesPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            animate
                .after(GameSet::Movement)
                .before(GameSet::Spatial)
                .run_if(in_state(GameState::Playing)),
        );
    }
}

fn animate(time: Res<Time>, mut q: Query<(&mut Anim2, &mut Sprite)>) {
    let dt = time.delta_secs();
    for (mut a, mut sprite) in &mut q {
        let info = a.info;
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
            at.index = (a.row.min(info.dirs - 1) * info.frames) as usize + a.frame;
        }
    }
}
