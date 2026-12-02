//! Kodla üretilen ışık dokuları: hale ve kutsal su için üç tonlu piksel halkası;
//! kıvılcım ve diğer ışıklar için yumuşak leke ve kesik izi.

use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

#[derive(Resource, Clone)]
pub struct Glow {
    /// Ortası dolu, kenara doğru sönen leke
    pub soft: Handle<Image>,
    /// Dünya sunağının eski ışığı; Rahip halkalarında kullanılmaz.
    pub halo: Handle<Image>,
    /// Yarıçapa göre üretilmiş, 2× ve üç tonlu piksel halkaları.
    halos: bevy::platform::collections::HashMap<u32, Handle<Image>>,
    /// Hilal biçimli kesik izi (kırbaç)
    pub slash: Handle<Image>,
}

impl Glow {
    /// Dokunun her pikseli daima iki dünya birimi; yarıçap değişince yeni doku seçilir.
    pub fn halo(&mut self, radius: f32, images: &mut Assets<Image>) -> (Handle<Image>, Vec2) {
        let size = radius.ceil().max(2.0) as u32;
        let image = self.halos.entry(size).or_insert_with(|| images.add(pixel_halo(size)));
        (image.clone(), Vec2::splat(size as f32 * crate::ground::SCALE))
    }
}

fn pixel_halo(size: u32) -> Image {
    let mut data = Vec::with_capacity((size * size * 4) as usize);
    let center = size as f32 * 0.5;
    for y in 0..size {
        for x in 0..size {
            let r = Vec2::new(x as f32 + 0.5 - center, y as f32 + 0.5 - center).length();
            let alpha = if r > center { 0 } else if r >= center - 2.0 { 255 } else if r >= center - 4.0 { 80 } else { 24 };
            data.extend_from_slice(&[255, 255, 255, alpha]);
        }
    }
    let mut image = Image::new(
        Extent3d { width: size, height: size, depth_or_array_layers: 1 },
        TextureDimension::D2, data, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::default(),
    );
    image.sampler = ImageSampler::nearest();
    image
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
    let halo = images.add(texture(|r| {
        let fill = 0.22 * (1.0 - r * 0.6);
        let edge = (-((r - 0.86) / 0.08).powi(2)).exp() * 0.75;
        let fade = ((1.0 - r) / 0.08).clamp(0.0, 1.0);
        (fill + edge) * fade
    }));
    commands.insert_resource(Glow { soft, halo, halos: default(), slash: images.add(slash()) });
}

/// Hilal biçimli kesik: iki dairenin arasında kalan, uçlara doğru incelen parlak bant
fn slash() -> Image {
    const W: u32 = 160;
    const H: u32 = 64;
    let mut data = Vec::with_capacity((W * H * 4) as usize);
    for y in 0..H {
        for x in 0..W {
            let u = x as f32 / (W - 1) as f32 * 2.0 - 1.0;
            let v = 1.0 - y as f32 / (H - 1) as f32;
            let outer = 1.25 - ((u * u) + (v + 0.45).powi(2)).sqrt();
            let inner = ((u * u) + (v + 0.75).powi(2)).sqrt() - 1.2;
            let band = (outer / 0.08).clamp(0.0, 1.0) * (inner / 0.1).clamp(0.0, 1.0);
            let taper = (1.0 - u.abs()).clamp(0.0, 1.0).sqrt();
            let a = (band * taper).clamp(0.0, 1.0);
            data.extend_from_slice(&[255, 255, 255, (a * 255.0) as u8]);
        }
    }
    let mut img = Image::new(
        Extent3d { width: W, height: H, depth_or_array_layers: 1 },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    img.sampler = ImageSampler::linear();
    img
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rahibin_ek_halkalarinda_gradyan_ve_kesirli_piksel_yok() {
        let mut glow = Glow { soft: default(), halo: default(), halos: default(), slash: default() };
        let mut images = Assets::default();
        for radius in [60.0, 72.3, 90.0] {
            let (handle, size) = glow.halo(radius, &mut images);
            let image = images.get(&handle).unwrap();
            assert_eq!(size, image.size().as_vec2() * 2.0);
            assert!(image.data.as_ref().unwrap().chunks_exact(4).all(|p| [0, 24, 80, 255].contains(&p[3])));
            assert_eq!(glow.halo(radius, &mut images).0, handle);
        }
        assert_eq!(images.len(), 3);
    }
}
