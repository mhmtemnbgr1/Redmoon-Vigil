//! Dünya pikseli ölçeğinde, üç tonlu ışık halkaları ve kesik izi.

use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

#[derive(Resource, Clone)]
pub struct Glow {
    /// Yarıçapa göre üretilmiş, sabit 2× ölçekli piksel halkaları.
    halos: bevy::platform::collections::HashMap<u32, Handle<Image>>,
    /// Hilal biçimli, üç tonlu kesik izi (kırbaç).
    pub slash: Handle<Image>,
}

impl Glow {
    /// Bir doku pikseli iki dünya birimi; dış halka tek hücre (2 dünya px).
    pub fn halo(&mut self, radius: f32, images: &mut Assets<Image>) -> (Handle<Image>, Vec2) {
        let size = radius.ceil().max(2.0) as u32;
        let image = self.halos.entry(size).or_insert_with(|| images.add(pixel_halo(size)));
        (image.clone(), Vec2::splat(size as f32 * crate::ground::SCALE))
    }
}

/// Sabit dolgu %9,4; kenarda iki ayrı ton. Saydam dış bölge dahil ara ton yok.
fn tone(distance: f32) -> u8 {
    let step = crate::ground::SCALE;
    if distance > 0.0 { 0 } else if distance >= -step { 255 } else if distance >= -2.0 * step { 80 } else { 24 }
}

fn pixel_texture(size: UVec2, distance: impl Fn(Vec2) -> f32) -> Image {
    let mut data = Vec::with_capacity((size.x * size.y * 4) as usize);
    for y in 0..size.y {
        for x in 0..size.x {
            let p = (Vec2::new(x as f32 + 0.5, y as f32 + 0.5) - size.as_vec2() * 0.5)
                * crate::ground::SCALE * Vec2::new(1.0, -1.0);
            data.extend_from_slice(&[255, 255, 255, tone(distance(p))]);
        }
    }
    let mut image = Image::new(
        Extent3d { width: size.x, height: size.y, depth_or_array_layers: 1 },
        TextureDimension::D2, data, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::default(),
    );
    image.sampler = ImageSampler::nearest();
    image
}

fn pixel_halo(size: u32) -> Image {
    let radius = size as f32 * crate::ground::SCALE * 0.5;
    pixel_texture(UVec2::splat(size), |p| p.length() - radius)
}

/// Atılma izini dünya ızgarasına doğrudan çizer; döndürülmüş/gerilmiş texel yok.
/// Yalnız görsel kapsül: atılmanın hareketine, süresine ve hasarına dokunmaz.
pub fn streak(length: f32, dir: Vec2, images: &mut Assets<Image>) -> (Handle<Image>, Vec2) {
    let radius = 20.0;
    let half_segment = (length + 60.0) * 0.5 - radius;
    let extent = dir.abs() * half_segment + Vec2::splat(radius);
    let cells = (extent / crate::ground::SCALE).ceil().as_uvec2() * 2;
    let image = pixel_texture(cells, |p| {
        let along = p.dot(dir).clamp(-half_segment, half_segment);
        (p - dir * along).length() - radius
    });
    (images.add(image), cells.as_vec2() * crate::ground::SCALE)
}

pub struct GlowPlugin;

impl Plugin for GlowPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PreStartup, make);
    }
}

fn make(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    commands.insert_resource(Glow { halos: default(), slash: images.add(slash()) });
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
            let a = match band * taper {
                a if a < 0.1 => 0,
                a if a < 0.4 => 24,
                a if a < 0.75 => 80,
                _ => 255,
            };
            data.extend_from_slice(&[255, 255, 255, a]);
        }
    }
    let mut img = Image::new(
        Extent3d { width: W, height: H, depth_or_array_layers: 1 },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    img.sampler = ImageSampler::nearest();
    img
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn halkalarda_gradyan_ve_kesirli_piksel_yok() {
        let mut glow = Glow { halos: default(), slash: default() };
        let mut images = Assets::default();
        for radius in [55.0, 60.0, 72.3, 90.0, 170.0, 290.0] {
            let (handle, size) = glow.halo(radius, &mut images);
            let image = images.get(&handle).unwrap();
            assert_eq!(size, image.size().as_vec2() * crate::ground::SCALE);
            assert_pixel_steps(image);
            let center = image.width() / 2;
            let data = image.data.as_ref().unwrap();
            // Ekvatorun dıştaki tek hücresi = tam 2 dünya px; içerisi sabit dolgu.
            let alpha = |x, y| data[((y * image.width() + x) * 4 + 3) as usize];
            assert_eq!(alpha(image.width() - 1, center), 255);
            assert_eq!(alpha(image.width() - 2, center), 80);
            assert_eq!(alpha(center, center), 24);
            assert!(24.0 / 255.0 <= 0.2);
            assert_eq!(glow.halo(radius, &mut images).0, handle);
        }
        assert_eq!(images.len(), 6);
    }

    fn assert_pixel_steps(image: &Image) {
        let data = image.data.as_ref().unwrap();
        assert!(matches!(image.sampler, ImageSampler::Descriptor(ref s) if s.mag_filter == bevy::image::ImageFilterMode::Nearest && s.min_filter == bevy::image::ImageFilterMode::Nearest));
        for y in 0..image.height() {
            for x in 0..image.width() {
                let i = ((y * image.width() + x) * 4) as usize;
                let p = &data[i..i + 4];
                assert_eq!(&p[..3], &[255, 255, 255]);
                assert!([0, 24, 80, 255].contains(&p[3]));
                for (nx, ny) in [(x + 1, y), (x, y + 1)] {
                    if nx >= image.width() || ny >= image.height() { continue; }
                    let j = ((ny * image.width() + nx) * 4) as usize;
                    // Beyaz RGB'yi siyah üstüne alfa ile bileştir: görünür ΔRGB.
                    let delta_rgb = p[3].abs_diff(data[j + 3]);
                    assert!(delta_rgb == 0 || delta_rgb >= 24, "ara ton: {delta_rgb}");
                }
            }
        }
    }

    #[test]
    fn atilma_ve_kirbac_dokularinda_da_kucuk_ton_gecisi_yok() {
        let mut images = Assets::default();
        for angle in [0.0, 0.31, 1.57, 2.71, 4.2] {
            let dir = Vec2::from_angle(angle);
            let (handle, size) = streak(142.5, dir, &mut images);
            let image = images.get(&handle).unwrap();
            assert_eq!(size, image.size().as_vec2() * crate::ground::SCALE);
            assert_pixel_steps(image);
        }
        assert_pixel_steps(&slash());
    }
}
