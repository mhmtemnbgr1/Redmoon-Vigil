//! Yumuşak ışık dokuları: kenarları sert çizgiler yerine yavaşça sönen, saydam daireler.
//!
//! Oyun açılırken kodla üretilir (dosya gerekmez). Hale, şifa alanı ve zemin lekelerinde
//! kullanılır; sprite rengiyle boyanır, `custom_size` ile boyutlanır.

use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

#[derive(Resource, Clone)]
pub struct Glow {
    /// Ortası dolu, kenara doğru sönen leke
    pub soft: Handle<Image>,
    /// İçi çok hafif, kenarında yumuşak parlak bir halka olan alan
    pub halo: Handle<Image>,
}

pub struct GlowPlugin;

impl Plugin for GlowPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PreStartup, make);
    }
}

const SIZE: u32 = 128;

fn texture(alpha: impl Fn(f32) -> f32) -> Image {
    let mut data = Vec::with_capacity((SIZE * SIZE * 4) as usize);
    let c = (SIZE as f32 - 1.0) * 0.5;
    for y in 0..SIZE {
        for x in 0..SIZE {
            let dx = (x as f32 - c) / c;
            let dy = (y as f32 - c) / c;
            let r = (dx * dx + dy * dy).sqrt();
            let a = if r >= 1.0 { 0.0 } else { alpha(r).clamp(0.0, 1.0) };
            data.extend_from_slice(&[255, 255, 255, (a * 255.0) as u8]);
        }
    }
    let mut img = Image::new(
        Extent3d { width: SIZE, height: SIZE, depth_or_array_layers: 1 },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    // Büyütülünce pürüzsüz kalsın (oyunun geri kalanı piksel piksel çizilir)
    img.sampler = ImageSampler::linear();
    img
}

fn make(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    // Leke: merkezden kenara yumuşak düşüş
    let soft = images.add(texture(|r| {
        let t = 1.0 - r;
        t * t * (3.0 - 2.0 * t)
    }));
    // Hale: içi hafif dolgu, kenara yakın yumuşak bir parıltı, en dışta sıfır
    let halo = images.add(texture(|r| {
        let fill = 0.22 * (1.0 - r * 0.6);
        let edge = (-((r - 0.86) / 0.08).powi(2)).exp() * 0.75;
        let fade = ((1.0 - r) / 0.08).clamp(0.0, 1.0);
        (fill + edge) * fade
    }));
    commands.insert_resource(Glow { soft, halo });
}
