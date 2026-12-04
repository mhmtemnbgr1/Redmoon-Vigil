//! Pixlender karolarından sabit tohumla hazırlanan 32×32 karoluk zemin dokusu.
//! JSON ve PNG çalışma anında okunur; paket değişimi yeniden derleme gerektirmez.

use bevy::asset::RenderAssetUsages;
use bevy::image::{CompressedImageFormats, ImageSampler, ImageType};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use serde::Deserialize;

pub const SCALE: f32 = 2.0;
const TILES: usize = 32;
pub const SIZE: u32 = TILES as u32 * 32;

#[derive(Clone, Copy)]
pub enum GroundKind {
    Grass,
    Grave,
    Stone,
}

#[derive(Clone, Copy)]
pub struct GroundStyle {
    pub kind: GroundKind,
}

#[derive(Deserialize)]
struct TileSheet {
    tile_meta: TileMeta,
}

#[derive(Deserialize)]
struct TileMeta {
    tile_size: [u32; 2],
    variants: usize,
    weights: Vec<u32>,
    seamless: bool,
}

fn hash(x: i32, y: i32, seed: u32) -> u32 {
    let mut v = (x as u32).wrapping_mul(0x8DA6_B343)
        ^ (y as u32).wrapping_mul(0xD816_3841)
        ^ seed.wrapping_mul(0xCB1A_B31F);
    v ^= v >> 13;
    v = v.wrapping_mul(0x5BD1_E995);
    v ^= v >> 15;
    v
}

impl TileMeta {
    fn validate(&self) {
        assert_eq!(self.tile_size, [32, 32], "Zemin karoları 32×32 olmalı");
        assert!(self.seamless, "Zemin karoları dikişsiz olmalı");
        assert_eq!(
            self.variants,
            self.weights.len(),
            "Varyant/ağırlık sayısı uyuşmuyor"
        );
        assert!(
            self.weights.iter().filter(|&&w| w > 0).count() >= 2,
            "Tekrar sınırı için en az iki ağırlıklı varyant gerekli"
        );
    }

    /// Yalnız dört aynı karodan oluşacak yatay/dikey dizileri ele.
    /// Sarılan kenarlar da hesaba katılır; seçim kamera ve oyun RNG'sinden bağımsızdır.
    fn cells(&self) -> Vec<usize> {
        self.validate();
        let mut cells = vec![usize::MAX; TILES * TILES];
        let variants: Vec<_> = (0..self.variants)
            .filter(|&v| self.weights[v] > 0)
            .collect();
        let mut choices = vec![variants.clone(); cells.len()];
        let mut index = 0;
        while index < cells.len() {
            let (x, y) = (index % TILES, index / TILES);
            let allowed = |variant: usize| {
                [(1, 0), (0, 1)].into_iter().all(|(dx, dy)| {
                    (0..4).all(|start| {
                        (0..4).filter(|&i| i != start).any(|i| {
                            let nx =
                                (x as i32 + (i - start) * dx).rem_euclid(TILES as i32) as usize;
                            let ny =
                                (y as i32 + (i - start) * dy).rem_euclid(TILES as i32) as usize;
                            cells[ny * TILES + nx] != variant
                        })
                    })
                })
            };
            let total: u64 = choices[index]
                .iter()
                .copied()
                .filter(|&v| allowed(v))
                .map(|v| self.weights[v] as u64)
                .sum();
            if total == 0 {
                // Az varyantlı paketlerde köşe kısıtları çakışabilir. Önceki hücrenin
                // kalan ağırlıklı seçeneklerini dene; tüm haritayı yeniden üretme.
                cells[index] = usize::MAX;
                assert!(index > 0, "Zemin döşenemedi");
                index -= 1;
                cells[index] = usize::MAX;
                continue;
            }
            let seed = 0x524D_5638 + (variants.len() - choices[index].len()) as u32;
            let mut pick = hash(x as i32, y as i32, seed) as u64 % total;
            let variant = choices[index]
                .iter()
                .copied()
                .find(|&v| {
                    if !allowed(v) {
                        return false;
                    }
                    if pick < self.weights[v] as u64 {
                        true
                    } else {
                        pick -= self.weights[v] as u64;
                        false
                    }
                })
                .unwrap();
            choices[index].retain(|&v| v != variant);
            cells[index] = variant;
            index += 1;
            if index < cells.len() {
                choices[index] = variants.clone();
            }
        }
        cells
    }
}

fn load(kind: GroundKind) -> (TileMeta, Image) {
    let name = match kind {
        GroundKind::Grass => "orman",
        GroundKind::Grave => "mezarlik",
        GroundKind::Stone => "zindan",
    };
    let path = std::path::Path::new(&crate::asset_root()).join(format!("chars/zemin/{name}_32"));
    let json = std::fs::read(path.with_extension("json")).expect("Zemin JSON'u okunamadı");
    let sheet: TileSheet = serde_json::from_slice(&json).expect("Zemin JSON'u geçersiz");
    sheet.tile_meta.validate();
    let png = std::fs::read(path.with_extension("png")).expect("Zemin PNG'si okunamadı");
    let image = Image::from_buffer(
        &png,
        ImageType::Extension("png"),
        CompressedImageFormats::NONE,
        true,
        ImageSampler::nearest(),
        RenderAssetUsages::default(),
    )
    .expect("Zemin PNG'si çözülemedi");
    assert_eq!(
        image.size(),
        UVec2::new(32, 32 * sheet.tile_meta.variants as u32),
        "Zemin PNG boyutu JSON varyant sayısıyla uyuşmuyor"
    );
    (sheet.tile_meta, image)
}

pub fn make(style: &GroundStyle) -> Image {
    let (meta, source) = load(style.kind);
    let cells = meta.cells();
    let mut data = Vec::with_capacity((SIZE * SIZE * 4) as usize);
    for y in 0..SIZE {
        for x in 0..SIZE {
            let variant = cells[y as usize / 32 * TILES + x as usize / 32];
            let color = source
                .get_color_at(x % 32, variant as u32 * 32 + y % 32)
                .unwrap()
                .to_srgba();
            data.extend_from_slice(&color.to_u8_array());
        }
    }
    let mut image = Image::new(
        Extent3d {
            width: SIZE,
            height: SIZE,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::nearest();
    image
}

/// Gölge sanat pikseli ekranda daima üç pikseldir; zemin karo ölçeğinden bağımsızdır.
pub const SHADOW_SCALE: f32 = 3.0;
pub const SHADOW_RGBA: [u8; 4] = [1, 1, 2, 251];

/// Dekorlar için varsayılan dolu elips.
pub fn shadow() -> Image {
    shadow_sized(UVec2::new(24, 8))
}

/// Bir texel bir sanat pikselidir. Boyuta özel raster, kesirli doku büyütmesini önler.
pub fn shadow_sized(size: UVec2) -> Image {
    shadow_image(size, |x, y| {
        let dx = (x as f32 + 0.5 - size.x as f32 / 2.0) / (size.x as f32 / 2.0);
        let dy = (y as f32 + 0.5 - size.y as f32 / 2.0) / (size.y as f32 / 2.0);
        dx * dx + dy * dy < 1.0
    })
}

/// Ayak elipsinde tepe tek satırdır; her iki yanda her satır bir basamak daralır.
pub fn foot_shadow(size: UVec2) -> Image {
    assert!(size.y >= 3 && size.x >= 2 * (size.y / 2) + 1);
    let peak = size.y / 2;
    let mut widths = vec![size.x; size.y as usize];
    for rows in [
        (0..peak).rev().collect::<Vec<_>>(),
        (peak + 1..size.y).collect(),
    ] {
        let mut previous = size.x;
        for y in rows {
            let dy = (y as f32 + 0.5 - size.y as f32 / 2.0) / (size.y as f32 / 2.0);
            let ideal = size.x as f32 * (1.0 - dy * dy).sqrt();
            // Enle aynı tek/çiftlik, yatay ağırlık merkezini tam pivotta tutar.
            let width = ((ideal - (size.x % 2) as f32) / 2.0).round() as u32 * 2 + size.x % 2;
            widths[y as usize] = width.min(previous - 2);
            previous = widths[y as usize];
        }
    }
    shadow_image(size, |x, y| {
        let width = widths[y as usize];
        let left = (size.x - width) / 2;
        x >= left && x < left + width
    })
}

fn shadow_image(size: UVec2, opaque: impl Fn(u32, u32) -> bool) -> Image {
    let mut data = Vec::with_capacity((size.x * size.y * 4) as usize);
    for y in 0..size.y {
        for x in 0..size.x {
            let mut color = SHADOW_RGBA;
            if !opaque(x, y) {
                color[3] = 0;
            }
            data.extend_from_slice(&color);
        }
    }
    let mut image = Image::new(
        Extent3d {
            width: size.x,
            height: size.y,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::nearest();
    image
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ayak_elipsinin_satirlari_kesin_tek_tepeli_ve_doludur() {
        for width in 3..=120 {
            let size = UVec2::new(width, (width as f32 / 3.0).round().max(3.0) as u32);
            let image = foot_shadow(size);
            let widths: Vec<_> = (0..size.y)
                .map(|y| {
                    let row: Vec<_> = (0..size.x)
                        .filter(|&x| image.get_color_at(x, y).unwrap().alpha() > 0.0)
                        .collect();
                    assert_eq!(row.len() as u32, row.last().unwrap() - row[0] + 1);
                    assert_eq!(row[0] + row.last().unwrap() + 1, size.x);
                    for x in row.iter().copied() {
                        assert_eq!(
                            image.get_color_at(x, y).unwrap().to_srgba().to_u8_array(),
                            SHADOW_RGBA
                        );
                    }
                    row.len() as u32
                })
                .collect();
            let peak = size.y as usize / 2;
            assert_eq!(widths[peak], width);
            assert_eq!(widths.iter().filter(|&&w| w == width).count(), 1);
            assert!(
                widths[..=peak].windows(2).all(|r| r[0] < r[1]),
                "{widths:?}"
            );
            assert!(widths[peak..].windows(2).all(|r| r[0] > r[1]), "{widths:?}");
            let ImageSampler::Descriptor(sampler) = &image.sampler else {
                panic!("Örnekleyici")
            };
            assert_eq!(sampler.mag_filter, bevy::image::ImageFilterMode::Nearest);
        }
        assert_eq!(SHADOW_RGBA, [1, 1, 2, 251]);
    }

    #[test]
    fn golge_dolu_elips_ve_her_texel_bir_sanat_pikselidir() {
        for size in [UVec2::new(10, 4), UVec2::new(24, 8), UVec2::new(40, 14)] {
            let image = shadow_sized(size);
            assert_eq!(image.size(), size);
            let ImageSampler::Descriptor(sampler) = &image.sampler else {
                panic!("Örnekleyici")
            };
            assert_eq!(sampler.mag_filter, bevy::image::ImageFilterMode::Nearest);
            for y in 0..size.y {
                for x in 0..size.x {
                    let dx = (x as f32 + 0.5) / size.x as f32 * 2.0 - 1.0;
                    let dy = (y as f32 + 0.5) / size.y as f32 * 2.0 - 1.0;
                    let rgba = image.get_color_at(x, y).unwrap().to_srgba().to_u8_array();
                    assert_eq!(
                        rgba[3],
                        if dx * dx + dy * dy < 1.0 {
                            SHADOW_RGBA[3]
                        } else {
                            0
                        }
                    );
                }
            }
        }
        assert_eq!(SHADOW_SCALE, 3.0);
    }

    #[test]
    fn golge_uc_bolumde_ton_esigini_ve_en_koyu_lekeleri_gecer() {
        fn light(rgb: [f32; 3]) -> f32 {
            let [r, g, b] = rgb;
            let l = (0.41222147 * r + 0.53633255 * g + 0.051445995 * b).cbrt();
            let m = (0.2119035 * r + 0.6806995 * g + 0.10739696 * b).cbrt();
            let s = (0.08830246 * r + 0.28171885 * g + 0.6299787 * b).cbrt();
            0.21045426 * l + 0.7936178 * m - 0.004072047 * s
        }
        fn rgb(color: Color) -> [f32; 3] {
            let c = color.to_linear();
            [c.red, c.green, c.blue]
        }
        let ink = rgb(Color::srgba_u8(
            SHADOW_RGBA[0],
            SHADOW_RGBA[1],
            SHADOW_RGBA[2],
            255,
        ));
        let alpha = SHADOW_RGBA[3] as f32 / 255.0;
        for (kind, required) in [
            (GroundKind::Grass, 0.20),
            (GroundKind::Grave, 0.12),
            (GroundKind::Stone, 0.12),
        ] {
            let (meta, source) = load(kind);
            let cells = meta.cells();
            let mut ground = 0.0;
            let mut shadow = 0.0;
            let mut darkest = Vec::new();
            let mut shadow_max = 0.0_f32;
            for variant in 0..meta.variants {
                let count = cells.iter().filter(|&&v| v == variant).count();
                let weight = count as f32 / cells.len() as f32 / 1024.0;
                for y in 0..32 {
                    for x in 0..32 {
                        let color = rgb(source.get_color_at(x, variant as u32 * 32 + y).unwrap());
                        let blended =
                            std::array::from_fn(|i| color[i] * (1.0 - alpha) + ink[i] * alpha);
                        darkest.push(light(color));
                        ground += light(color) * weight;
                        shadow += light(blended) * weight;
                        shadow_max = shadow_max.max(light(blended));
                    }
                }
            }
            darkest.sort_by(f32::total_cmp);
            let n = darkest.len() / 20;
            let dark = darkest[..n].iter().sum::<f32>() / n as f32;
            assert!(shadow <= ground - required, "{shadow} / {ground}");
            assert!(shadow_max < dark, "{shadow_max} / {dark}");
            assert!(shadow_max < darkest[0], "En koyu tek piksel de geçilmeli");
        }
    }

    fn check_runs(cells: &[usize]) {
        for y in 0..TILES {
            for x in 0..TILES {
                let v = cells[y * TILES + x];
                assert!((1..4).any(|i| cells[y * TILES + (x + i) % TILES] != v));
                assert!((1..4).any(|i| cells[(y + i) % TILES * TILES + x] != v));
            }
        }
    }

    #[test]
    fn paketler_jsondan_okunur_agirliklar_ve_sarilan_tekrar_siniri_korunur() {
        for kind in [GroundKind::Grass, GroundKind::Grave, GroundKind::Stone] {
            let (meta, _) = load(kind);
            let cells = meta.cells();
            assert_eq!(cells, meta.cells());
            check_runs(&cells);
            let total = meta.weights.iter().sum::<u32>() as f64;
            for (variant, &weight) in meta.weights.iter().enumerate() {
                let ratio =
                    cells.iter().filter(|&&v| v == variant).count() as f64 / cells.len() as f64;
                assert!(
                    (ratio - weight as f64 / total).abs() < 0.05,
                    "varyant {variant}: {ratio} / {}",
                    weight as f64 / total
                );
            }
        }
    }

    #[test]
    fn degisen_varyant_sayisi_ve_sifir_agirlik_kod_degistirmeden_kullanilir() {
        for weights in [
            vec![1, 1],
            vec![10, 0, 2],
            vec![0, 0, 1, 0, 5, 2, 1, 3, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
        ] {
            let json = serde_json::json!({"tile_meta": {
                "tile_size": [32, 32], "variants": weights.len(), "weights": weights, "seamless": true
            }});
            let sheet: TileSheet = serde_json::from_value(json).unwrap();
            let cells = sheet.tile_meta.cells();
            check_runs(&cells);
            assert!(cells.iter().all(|&v| weights[v] > 0));
        }
    }

    #[test]
    fn doku_kaynak_pikselleri_iki_kat_olcekte_aynen_doser() {
        for kind in [GroundKind::Grass, GroundKind::Grave, GroundKind::Stone] {
            let (meta, source) = load(kind);
            let cells = meta.cells();
            let image = make(&GroundStyle { kind });
            assert_eq!(image.size(), UVec2::splat(SIZE));
            let ImageSampler::Descriptor(sampler) = &image.sampler else {
                panic!("Zemin örnekleyicisi açıkça tanımlanmalı")
            };
            for filter in [
                sampler.min_filter,
                sampler.mag_filter,
                sampler.mipmap_filter,
            ] {
                assert_eq!(filter, bevy::image::ImageFilterMode::Nearest);
            }
            assert_eq!(32.0 * SCALE, 64.0);
            for y in 0..SIZE {
                for x in 0..SIZE {
                    let variant = cells[y as usize / 32 * TILES + x as usize / 32];
                    assert_eq!(
                        image.get_color_at(x, y).unwrap(),
                        source
                            .get_color_at(x % 32, variant as u32 * 32 + y % 32)
                            .unwrap()
                    );
                }
            }
        }
    }
}
