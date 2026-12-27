//! Sonsuz zemin ve dekor (rapor bölüm 12).
//!
//! Peyzaj planı (landscape.rs) `WORLD` boyunda tekrar eder. Zemin dokusu (ground.rs) bu planın
//! yol, su ve döşemeleriyle boyanır; kamerayı tam adımlarla izleyen 3x3 sprite ile sonsuz görünür.
//! Nesneler, ışık lekeleri ve sis de aynı adımla kamera etrafında sarılır.

use crate::ground;
use crate::glow::Glow;
use crate::landscape::{self, Theme, WORLD};
use crate::props::{PROP_SCALE, Prop};
use crate::rng::Rng;
use crate::stages::Selection;
use crate::{GameEntity, GameSet, GameState};
use bevy::platform::collections::HashMap;
use bevy::prelude::*;

/// Kamerayı izleyen zemin
#[derive(Component)]
struct Ground;

/// İçinden geçilemeyen dekor: dibindeki daire (yarıçap, merkezin dekor merkezine göre y farkı)
#[derive(Component)]
pub struct Obstacle {
    r: f32,
    dy: f32,
}

/// Kamerayla sarılan her şey
#[derive(Component)]
struct Wraps;

/// Kare kare oynayan nesne (kamp ateşi, meşale)
#[derive(Component)]
struct Animated {
    prop: &'static Prop,
    offset: f32,
}

/// Alev ışığının titremesi
#[derive(Component)]
struct Flicker {
    offset: f32,
    alpha: f32,
}

/// Mezarlıkta yavaşça sürüklenen sis
#[derive(Component)]
struct Fog(f32);

pub struct WorldPlugin;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::Starting), spawn_world)
            .add_systems(PostUpdate, (follow_ground, wrap_decor))
            .add_systems(Update, (animate, flicker, drift))
            .add_systems(
                Update,
                collide.after(GameSet::Movement).before(GameSet::Spatial).run_if(in_state(GameState::Playing)),
            );
    }
}

/// Aşağıda (önde) duran öne çizilsin
fn depth(base: f32, pos: Vec2) -> f32 {
    base - pos.y * 0.0001
}

fn spawn_world(
    mut commands: Commands,
    server: Res<AssetServer>,
    sel: Res<Selection>,
    glow: Res<Glow>,
    mut images: ResMut<Assets<Image>>,
    mut rng: ResMut<Rng>,
    mut clear: ResMut<ClearColor>,
) {
    let stage = sel.stage();
    clear.0 = stage.ground_tint;
    let layout = landscape::build(stage.theme, &mut rng);

    // ----- Zemin: bir adımlık doku, çevresinde sekiz kopyası -----
    let texture = images.add(ground::make(stage.theme, &layout));
    commands
        .spawn((Ground, GameEntity, Transform::from_xyz(0.0, 0.0, -10.0), Visibility::default()))
        .with_children(|c| {
            for x in -1..=1 {
                for y in -1..=1 {
                    c.spawn((
                        Sprite { image: texture.clone(), custom_size: Some(WORLD), ..default() },
                        Transform::from_translation((Vec2::new(x as f32, y as f32) * WORLD).extend(0.0)),
                    ));
                }
            }
        });

    // ----- Nesneler -----
    // Zemine uysun diye bölümün rengine boyanır (alevler boyanmaz)
    let tint = match stage.theme {
        Theme::Forest => Color::WHITE,
        Theme::Graveyard => Color::srgb(0.84, 0.86, 0.96),
        Theme::Dungeon => Color::srgb(0.74, 0.63, 0.66),
    };
    for item in &layout.items {
        let prop = item.prop;
        let base = if item.solid { -5.0 } else { -6.0 };
        let (mut sprite, anchor) = prop.sprite(&server);
        // Ayağı ortada olmayan nesne çevrilince kaymasın diye yalnız hareketsizler çevrilir
        sprite.flip_x = item.flip && prop.frames == 1 && (prop.pivot[0] * 2.0 - prop.size[0]).abs() < 1.5;
        if prop.frames == 1 {
            sprite.color = tint;
        }
        let mut e = commands.spawn((Wraps, GameEntity, sprite, anchor, Transform::from_translation(item.pos.extend(depth(base, item.pos)))));
        let [_, y, w, h] = prop.hit;
        if item.solid && w > 0.0 {
            e.insert(Obstacle { r: w * 0.45 * PROP_SCALE, dy: (prop.pivot[1] - (y + h * 0.5)) * PROP_SCALE });
        }
        if prop.frames > 1 {
            e.insert(Animated { prop, offset: rng.f32() * 6.0 });
        }
        if let Some((shade, shade_anchor)) = prop.shadow(&server) {
            e.with_children(|c| {
                c.spawn((shade, shade_anchor, Transform::from_xyz(0.0, 0.0, -0.6)));
            });
        }
    }

    // ----- Işık lekeleri: zeminin üstünde, nesnelerin altında -----
    for light in &layout.lights {
        let alpha = if light.flicker { 0.09 } else { 0.06 };
        let mut e = commands.spawn((
            Wraps,
            GameEntity,
            Sprite {
                image: glow.soft.clone(),
                color: light.color.with_alpha(alpha),
                custom_size: Some(Vec2::new(light.size, light.size * 0.7)),
                ..default()
            },
            Transform::from_translation(light.at.extend(-7.0)),
        ));
        if light.flicker {
            e.insert(Flicker { offset: rng.f32() * 6.0, alpha });
        }
    }

    // ----- Mezarlıkta sis -----
    if stage.theme == Theme::Graveyard {
        for _ in 0..26 {
            let pos = Vec2::new(rng.range(-0.5, 0.5) * WORLD.x, rng.range(-0.5, 0.5) * WORLD.y);
            commands.spawn((
                Wraps,
                Fog(rng.range(6.0, 16.0)),
                GameEntity,
                Sprite {
                    image: glow.soft.clone(),
                    color: Color::srgba(0.62, 0.68, 0.85, 0.035),
                    custom_size: Some(Vec2::new(rng.range(260.0, 460.0), rng.range(90.0, 160.0))),
                    ..default()
                },
                Transform::from_translation(pos.extend(-2.0)),
            ));
        }
    }

    commands.spawn((
        GameEntity,
        ImageNode { image_mode: NodeImageMode::Stretch, ..ImageNode::new(images.add(ground::red_moon())) },
        Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() },
        GlobalZIndex(-1),
    ));
}

fn animate(clock: Res<crate::RunClock>, mut q: Query<(&Animated, &mut Sprite)>) {
    for (a, mut s) in &mut q {
        s.rect = Some(a.prop.frame(((clock.elapsed * 10.0 + a.offset) as u32) % a.prop.frames));
    }
}

fn flicker(clock: Res<crate::RunClock>, mut q: Query<(&Flicker, &mut Sprite)>) {
    for (f, mut s) in &mut q {
        let t = clock.elapsed * 7.0 + f.offset;
        s.color.set_alpha(f.alpha + t.sin() * 0.025 + (t * 2.3).sin() * 0.018);
    }
}

fn drift(time: Res<Time>, mut q: Query<(&Fog, &mut Transform)>) {
    for (f, mut t) in &mut q {
        t.translation.x += f.0 * time.delta_secs();
    }
}

/// Zemin kamerayı döşeme adımlarıyla izler: doku hep aynı dünya konumunda kalır
fn follow_ground(cam: Query<&Transform, With<Camera2d>>, mut ground: Query<&mut Transform, (With<Ground>, Without<Camera2d>)>) {
    let Ok(c) = cam.single() else { return };
    for mut t in &mut ground {
        t.translation.x = (c.translation.x / WORLD.x).round() * WORLD.x;
        t.translation.y = (c.translation.y / WORLD.y).round() * WORLD.y;
    }
}

fn wrap_decor(cam: Query<&Transform, With<Camera2d>>, mut decor: Query<&mut Transform, (With<Wraps>, Without<Camera2d>)>) {
    let Ok(c) = cam.single() else { return };
    let center = c.translation.truncate();
    for mut t in &mut decor {
        let off = t.translation.truncate() - center;
        // Derinlik ilk yerine göre kalır: komşu nesneler birlikte sarıldığı için sıraları bozulmaz
        if off.x.abs() > WORLD.x * 0.5 {
            t.translation.x -= WORLD.x * off.x.signum();
        }
        if off.y.abs() > WORLD.y * 0.5 {
            t.translation.y -= WORLD.y * off.y.signum();
        }
    }
}

/// Yürüyen düşmanları engellerin dışına iter (uçanlar ve şamdanlar hariç). Oyuncu engellere takılmaz:
/// akış kesilmesin, ağaçlar yalnızca düşman sürüsünü böler.
#[allow(clippy::type_complexity)]
fn collide(
    obstacles: Query<(&Obstacle, &Transform)>,
    mut movers: Query<
        (&mut Transform, &crate::enemy::Enemy),
        (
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
        let r = enemy.radius * 0.7;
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
