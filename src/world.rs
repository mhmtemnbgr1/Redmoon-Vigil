//! Sonsuz zemin ve dekor (rapor bölüm 12).
//!
//! Zemin: ekranı biraz aşan sabit bir karo ızgarası. Kamera ilerledikçe ekrandan çıkan karo
//! öbür tarafa taşınır ve yeni dünya konumuna göre görseli seçilir. Görsel, konumun
//! "hash"inden seçildiği için aynı yere dönünce aynı zemin görülür (rastgele ama sabit desen).
//! Dekor (ağaç, mezar taşı...) da aynı şekilde kamera etrafında sarılır.

use crate::rng::Rng;
use crate::sprites::Art;
use crate::stages::Selection;
use crate::{GameEntity, GameState};
use bevy::prelude::*;

/// 16 px karo × 3 = ekranda 48 px (karakterlerle aynı ölçek)
const TILE: f32 = 48.0;
const COLS: i32 = 32;
const ROWS: i32 = 20;
const DECOR_AREA: Vec2 = Vec2::new(2200.0, 1500.0);

#[derive(Component)]
struct Ground {
    gx: i32,
    gy: i32,
}

#[derive(Component)]
struct Decor;

#[derive(Resource)]
struct GroundArt {
    /// (görsel, kümülatif ağırlık)
    tiles: Vec<(Art, u32)>,
    total: u32,
}

impl GroundArt {
    fn pick(&self, gx: i32, gy: i32) -> &Art {
        let r = hash(gx, gy) % self.total.max(1);
        self.tiles.iter().find(|(_, c)| r < *c).map(|(a, _)| a).unwrap_or(&self.tiles[0].0)
    }
}

fn hash(x: i32, y: i32) -> u32 {
    let mut h = (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77);
    h ^= h >> 15;
    h = h.wrapping_mul(0xC2B2_AE3D);
    h ^= h >> 13;
    h
}

pub struct WorldPlugin;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::Starting), spawn_world)
            .add_systems(PostUpdate, (wrap_ground, wrap_decor));
    }
}

fn spawn_world(
    mut commands: Commands,
    server: Res<AssetServer>,
    sel: Res<Selection>,
    mut rng: ResMut<Rng>,
    mut clear: ResMut<ClearColor>,
) {
    let stage = sel.stage();
    clear.0 = Color::srgb(0.05, 0.05, 0.07);
    if stage.ground.is_empty() {
        // Düz renkli zemin: karo yok, sadece dekor
        clear.0 = stage.ground_tint;
        commands.remove_resource::<GroundArt>();
    }

    let mut acc = 0;
    let tiles: Vec<(Art, u32)> = stage
        .ground
        .iter()
        .map(|(cell, w)| {
            acc += w;
            (Art::load(*cell, &server), acc)
        })
        .collect();
    let art = GroundArt { tiles, total: acc };

    for gy in (-ROWS / 2..ROWS / 2).filter(|_| !art.tiles.is_empty()) {
        for gx in -COLS / 2..COLS / 2 {
            commands.spawn((
                Ground { gx, gy },
                GameEntity,
                Sprite { color: stage.ground_tint, ..art.pick(gx, gy).sprite(TILE) },
                Transform::from_xyz(gx as f32 * TILE, gy as f32 * TILE, -10.0),
            ));
        }
    }
    if !art.tiles.is_empty() {
        commands.insert_resource(art);
    }

    let decor: Vec<Art> = stage.decor.iter().map(|c| Art::load(*c, &server)).collect();
    for _ in 0..stage.decor_count {
        let pos = Vec2::new(rng.range(-0.5, 0.5) * DECOR_AREA.x, rng.range(-0.5, 0.5) * DECOR_AREA.y);
        // Oyuncunun başladığı yerin hemen üstüne dekor koyma
        if pos.length() < 120.0 {
            continue;
        }
        commands.spawn((
            Decor,
            GameEntity,
            Sprite {
                color: stage.decor_tint,
                flip_x: rng.f32() < 0.5,
                ..decor[rng.index(decor.len())].sprite(TILE)
            },
            // Dekor zeminin üstünde, karakterlerin altında
            Transform::from_translation(pos.extend(-5.0)),
        ));
    }
}

fn wrap_ground(
    art: Option<Res<GroundArt>>,
    cam: Query<&Transform, With<Camera2d>>,
    mut tiles: Query<(&mut Ground, &mut Transform, &mut Sprite), Without<Camera2d>>,
) {
    let (Some(art), Ok(c)) = (art, cam.single()) else { return };
    let w = COLS as f32 * TILE;
    let h = ROWS as f32 * TILE;
    for (mut g, mut t, mut s) in &mut tiles {
        let mut moved = false;
        let dx = t.translation.x - c.translation.x;
        if dx > w * 0.5 {
            g.gx -= COLS;
            moved = true;
        } else if dx < -w * 0.5 {
            g.gx += COLS;
            moved = true;
        }
        let dy = t.translation.y - c.translation.y;
        if dy > h * 0.5 {
            g.gy -= ROWS;
            moved = true;
        } else if dy < -h * 0.5 {
            g.gy += ROWS;
            moved = true;
        }
        if moved {
            t.translation.x = g.gx as f32 * TILE;
            t.translation.y = g.gy as f32 * TILE;
            let a = art.pick(g.gx, g.gy);
            s.image = a.frames[0].clone();
            s.rect = Some(a.rect);
        }
    }
}

fn wrap_decor(
    cam: Query<&Transform, With<Camera2d>>,
    mut decor: Query<&mut Transform, (With<Decor>, Without<Camera2d>)>,
) {
    let Ok(c) = cam.single() else { return };
    let center = c.translation.truncate();
    for mut t in &mut decor {
        let d = t.translation.truncate() - center;
        if d.x > DECOR_AREA.x * 0.5 {
            t.translation.x -= DECOR_AREA.x;
        } else if d.x < -DECOR_AREA.x * 0.5 {
            t.translation.x += DECOR_AREA.x;
        }
        if d.y > DECOR_AREA.y * 0.5 {
            t.translation.y -= DECOR_AREA.y;
        } else if d.y < -DECOR_AREA.y * 0.5 {
            t.translation.y += DECOR_AREA.y;
        }
    }
}
