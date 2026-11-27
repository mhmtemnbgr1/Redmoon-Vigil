//! Sonsuz zemin ve dekor (rapor bölüm 12).
//!
//! Zemin: bölümün kodla üretilen piksel sanatı dokusu (bkz. ground.rs), tek bir döşemeli
//! sprite olarak kamerayı izler. Doku kendini dikişsiz tekrar ettiği için sonsuz görünür.
//!
//! Dekor iki katmandır, ikisi de kamera etrafında sarılır:
//! - Büyük dekor (ağaç, çalı, mezar taşı, tabut): kümeler hâlinde (koru, mezar sırası), altında gölge.
//!   Kümelerin arasında açık alanlar kalır.
//! - Küçük dekor (ot öbeği, kemik, moloz): seyrek, çoğu kümelerin kenarında.

use crate::ground::{self, SCALE, SIZE};
use crate::rng::Rng;
use crate::sprites::Art;
use crate::stages::Selection;
use crate::{GameEntity, GameSet, GameState};
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy::sprite::SpriteImageMode;

/// Büyük dekor ekranda 48 px (16 × 3), ağaçlar 64 px (16 × 4); küçük dekor 32 px
const PROP: f32 = 48.0;
const TREE: f32 = 64.0;
const SMALL: f32 = 32.0;
const DECOR_AREA: Vec2 = Vec2::new(2400.0, 1600.0);
/// Zemin döşemesinin bir karesi ekranda kaç piksel
const TILE_PX: f32 = SIZE as f32 * SCALE;

/// Kamerayı izleyen zemin
#[derive(Component)]
struct Ground;

/// İçinden geçilemeyen dekor: dibindeki daire (yarıçap, merkezin dekor merkezine göre y farkı)
#[derive(Component)]
pub struct Obstacle {
    r: f32,
    dy: f32,
}

/// Kamerayla sarılan dekor; `z` taban derinliği (aşağıdakiler öne çizilsin diye y'ye göre kayar)
#[derive(Component)]
struct Decor {
    z: f32,
}

pub struct WorldPlugin;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::Starting), spawn_world)
            .add_systems(PostUpdate, (follow_ground, wrap_decor))
            .add_systems(
                Update,
                collide.after(GameSet::Movement).before(GameSet::Spatial).run_if(in_state(GameState::Playing)),
            );
    }
}

/// Dekor alanında rastgele bir nokta
fn anywhere(rng: &mut Rng) -> Vec2 {
    Vec2::new(rng.range(-0.5, 0.5) * DECOR_AREA.x, rng.range(-0.5, 0.5) * DECOR_AREA.y)
}

/// Aşağıda (önde) duran öne çizilsin
fn depth(base: f32, pos: Vec2) -> f32 {
    base - pos.y * 0.0001
}

fn spawn_world(
    mut commands: Commands,
    server: Res<AssetServer>,
    sel: Res<Selection>,
    mut images: ResMut<Assets<Image>>,
    mut rng: ResMut<Rng>,
    mut clear: ResMut<ClearColor>,
) {
    let stage = sel.stage();
    clear.0 = stage.ground_tint;

    // ----- Zemin: ekranı rahatça kaplayan tek döşemeli sprite -----
    let texture = images.add(ground::make(&stage.ground_style));
    commands.spawn((
        Ground,
        GameEntity,
        Sprite {
            image: texture,
            custom_size: Some(Vec2::new(TILE_PX * 10.0, TILE_PX * 7.0)),
            image_mode: SpriteImageMode::Tiled { tile_x: true, tile_y: true, stretch_value: SCALE },
            ..default()
        },
        Transform::from_xyz(0.0, 0.0, -10.0),
    ));
    let shadow = images.add(ground::shadow());

    // ----- Büyük dekor: kümeler -----
    let props: Vec<(Art, bool)> =
        stage.decor.iter().map(|c| (Art::load(*c, &server), c.sheet.starts_with("Objects/Tree"))).collect();
    let mut centers: Vec<Vec2> = Vec::new();
    let mut placed = 0;
    while placed < stage.decor_count && !props.is_empty() {
        let center = anywhere(&mut rng);
        // Kümeler birbirine çok yakın olmasın: arada açık alan kalsın
        if centers.iter().any(|c| c.distance_squared(center) < 260.0 * 260.0) && rng.f32() < 0.8 {
            continue;
        }
        centers.push(center);
        // Bir küme çoğunlukla aynı türden birkaç parçadır (koru, mezar sırası)
        let main = rng.index(props.len());
        let n = 3 + rng.index(6);
        let spread = 40.0 + n as f32 * 16.0;
        let mut here: Vec<Vec2> = Vec::new();
        for _ in 0..n {
            let pos = center + rng.unit_vec() * rng.range(0.0, spread);
            // Üst üste binmesin; oyuncunun başladığı yere de dekor koyma
            if pos.length() < 150.0 || here.iter().any(|p| p.distance_squared(pos) < 34.0 * 34.0) {
                continue;
            }
            here.push(pos);
            let pick = if rng.f32() < 0.75 { main } else { rng.index(props.len()) };
            let (art, tree) = &props[pick];
            let size = if *tree { TREE } else { PROP };
            commands
                .spawn((
                    Decor { z: -5.0 },
                    // Ağacın gövdesi, mezar taşının dibi: küçük bir daire
                    Obstacle { r: size * if *tree { 0.2 } else { 0.28 }, dy: -size * if *tree { 0.3 } else { 0.18 } },
                    GameEntity,
                    Sprite { color: stage.decor_tint, flip_x: rng.f32() < 0.5, ..art.sprite(size) },
                    Transform::from_translation(pos.extend(depth(-5.0, pos))),
                ))
                .with_children(|c| {
                    // Zemine oturtan gölge
                    c.spawn((
                        Sprite { image: shadow.clone(), custom_size: Some(Vec2::new(size * 0.8, size * 0.27)), ..default() },
                        Transform::from_xyz(0.0, -size * 0.42, -0.6),
                    ));
                });
            placed += 1;
        }
    }

    // ----- Küçük dekor: seyrek, çoğu kümelerin kenarında -----
    let scatter: Vec<Art> = stage.scatter.iter().map(|c| Art::load(*c, &server)).collect();
    for _ in 0..stage.scatter_count {
        if scatter.is_empty() {
            break;
        }
        let pos = if !centers.is_empty() && rng.f32() < 0.75 {
            centers[rng.index(centers.len())] + rng.unit_vec() * rng.range(70.0, 200.0)
        } else {
            anywhere(&mut rng)
        };
        if pos.length() < 100.0 {
            continue;
        }
        commands.spawn((
            Decor { z: -6.0 },
            GameEntity,
            Sprite { color: stage.decor_tint, flip_x: rng.f32() < 0.5, ..scatter[rng.index(scatter.len())].sprite(SMALL) },
            Transform::from_translation(pos.extend(-6.0)),
        ));
    }
}

/// Zemin kamerayı döşeme adımlarıyla izler: doku hep aynı dünya konumunda kalır
fn follow_ground(cam: Query<&Transform, With<Camera2d>>, mut ground: Query<&mut Transform, (With<Ground>, Without<Camera2d>)>) {
    let Ok(c) = cam.single() else { return };
    for mut t in &mut ground {
        t.translation.x = (c.translation.x / TILE_PX).round() * TILE_PX;
        t.translation.y = (c.translation.y / TILE_PX).round() * TILE_PX;
    }
}

fn wrap_decor(cam: Query<&Transform, With<Camera2d>>, mut decor: Query<(&Decor, &mut Transform), Without<Camera2d>>) {
    let Ok(c) = cam.single() else { return };
    let center = c.translation.truncate();
    for (d, mut t) in &mut decor {
        let off = t.translation.truncate() - center;
        let mut moved = false;
        if off.x > DECOR_AREA.x * 0.5 {
            t.translation.x -= DECOR_AREA.x;
            moved = true;
        } else if off.x < -DECOR_AREA.x * 0.5 {
            t.translation.x += DECOR_AREA.x;
            moved = true;
        }
        if off.y > DECOR_AREA.y * 0.5 {
            t.translation.y -= DECOR_AREA.y;
            moved = true;
        } else if off.y < -DECOR_AREA.y * 0.5 {
            t.translation.y += DECOR_AREA.y;
            moved = true;
        }
        if moved && d.z == -5.0 {
            t.translation.z = depth(d.z, t.translation.truncate());
        }
    }
}

/// Oyuncuları ve yürüyen düşmanları engellerin dışına iter (uçanlar ve şamdanlar hariç).
#[allow(clippy::type_complexity)]
fn collide(
    obstacles: Query<(&Obstacle, &Transform)>,
    mut movers: Query<
        (&mut Transform, Option<&crate::enemy::Enemy>),
        (
            Or<(With<crate::player::Player>, With<crate::enemy::Enemy>)>,
            Without<Obstacle>,
            Without<crate::enemy::Flying>,
            Without<crate::brazier::Brazier>,
        ),
    >,
) {
    const CELL: f32 = 128.0;
    let key = |p: Vec2| ((p.x / CELL).floor() as i32, (p.y / CELL).floor() as i32);
    let mut grid: HashMap<(i32, i32), Vec<(Vec2, f32)>> = HashMap::default();
    for (o, t) in &obstacles {
        let c = t.translation.truncate() + Vec2::new(0.0, o.dy);
        grid.entry(key(c)).or_default().push((c, o.r));
    }
    if grid.is_empty() {
        return;
    }
    for (mut t, enemy) in &mut movers {
        let r = enemy.map_or(11.0, |e| e.radius * 0.7);
        let mut p = t.translation.truncate();
        let (cx, cy) = key(p);
        for dx in -1..=1 {
            for dy in -1..=1 {
                let Some(list) = grid.get(&(cx + dx, cy + dy)) else { continue };
                for &(c, or) in list {
                    let d = p - c;
                    let min = r + or;
                    if d.length_squared() < min * min {
                        p = c + d.normalize_or(Vec2::Y) * min;
                    }
                }
            }
        }
        t.translation.x = p.x;
        t.translation.y = p.y;
    }
}
