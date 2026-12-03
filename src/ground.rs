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
            let a = if r < 0.55 {
                110
            } else if r < 1.0 && (x + y) % 2 == 0 {
                110
            } else {
                0
            };
            data.extend_from_slice(&[10, 8, 14, a]);
        }
    }
    let mut image = Image::new(
        Extent3d {
            width: W,
            height: H,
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
