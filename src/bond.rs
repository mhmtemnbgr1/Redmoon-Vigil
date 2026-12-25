//! Kan Bağı (yalnız ortak oyun): yakın duran iki oyuncu arasında kızıl bir hat oluşur ve hatta
//! değen düşmanlar hasar alır. Hat, uzaklaşınca kopar. Üç kişilik takımda her çift ayrı bağlanır.

use crate::combat::DamageMsg;
use crate::glow::Glow;
use crate::pickups::Progress;
use crate::player::{Downed, Player, Stats};
use crate::sfx::{PlaySfx, Sfx};
use crate::spatial::EnemyGrid;
use crate::{GameEntity, GameSet};
use bevy::prelude::*;

/// Bu uzaklığın altında bağ kurulur
const LINK: f32 = 230.0;
/// Kurulmuş bağ bu uzaklıkta kopar (sınırda titremesin)
const BREAK: f32 = 280.0;
/// Üst üste duranlarda hat yok: işe yaraması için biraz açılmak gerekir
const MIN: f32 = 45.0;
/// Hattın yarı kalınlığı
const WIDTH: f32 = 11.0;
const TICK: f32 = 0.35;
/// Vuruş hasarı = TABAN + SEVİYE × iki oyuncunun ortalama seviyesi (güç statıyla çarpılır)
const BASE_DAMAGE: f32 = 1.5;
const LEVEL_DAMAGE: f32 = 0.2;

/// Oyuncu çiftleri
const PAIRS: [(u8, u8); 3] = [(0, 1), (0, 2), (1, 2)];

#[derive(Component)]
struct Line {
    pair: usize,
}

/// Hattın parlak iç çizgisi
#[derive(Component)]
struct Core;

#[derive(Resource, Default)]
struct Bonds {
    linked: [bool; 3],
    timer: f32,
    /// Vuruşlar iki oyuncuya sırayla yazılır
    turn: bool,
}

pub struct BondPlugin;

impl Plugin for BondPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Bonds>().add_systems(Update, bond.in_set(GameSet::Weapons));
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn bond(
    mut commands: Commands,
    time: Res<Time>,
    clock: Res<crate::RunClock>,
    grid: Res<EnemyGrid>,
    glow: Res<Glow>,
    progress: Res<Progress>,
    mut bonds: ResMut<Bonds>,
    players: Query<(&Player, &Transform, &Stats), Without<Downed>>,
    mut lines: Query<(Entity, &Line, &mut Transform, &mut Sprite, &Children), Without<Player>>,
    mut cores: Query<&mut Sprite, (With<Core>, Without<Line>)>,
    mut dmg: MessageWriter<DamageMsg>,
    mut sfx: MessageWriter<PlaySfx>,
) {
    let mut who: [Option<(Vec2, f32)>; 3] = [None; 3];
    for (p, t, s) in &players {
        who[(p.id as usize).min(2)] = Some((t.translation.truncate(), s.might));
    }
    bonds.timer -= time.delta_secs();
    let strike = bonds.timer <= 0.0;
    if strike {
        bonds.timer = TICK;
        bonds.turn = !bonds.turn;
    }
    let pulse = 0.85 + 0.15 * (clock.elapsed * 9.0).sin();
    let alpha = crate::fx::alpha();

    for (i, &(a, b)) in PAIRS.iter().enumerate() {
        let pair = who[a as usize].zip(who[b as usize]);
        let dist = pair.map(|((pa, _), (pb, _))| pa.distance(pb)).unwrap_or(f32::MAX);
        let linked = dist < if bonds.linked[i] { BREAK } else { LINK } && dist > MIN;
        if linked && !bonds.linked[i] {
            sfx.write(PlaySfx(Sfx::Bond));
        }
        bonds.linked[i] = linked;
        let line = lines.iter_mut().find(|l| l.1.pair == i);
        let Some(((pa, might_a), (pb, might_b))) = pair.filter(|_| linked) else {
            if let Some((e, ..)) = line {
                commands.entity(e).despawn();
            }
            continue;
        };

        let seg = pb - pa;
        let mid = pa + seg * 0.5;
        let transform = Transform::from_translation(mid.extend(8.6)).with_rotation(Quat::from_rotation_z(seg.to_angle()));
        let glow_color = Color::srgba(0.95, 0.08, 0.14, 0.75 * pulse * alpha);
        let core_color = Color::srgba(1.0, 0.55, 0.55, 0.85 * pulse * alpha);
        match line {
            Some((_, _, mut t, mut s, children)) => {
                *t = transform;
                s.custom_size = Some(Vec2::new(dist * 1.15, WIDTH * 2.8));
                s.color = glow_color;
                for c in children.iter() {
                    if let Ok(mut core) = cores.get_mut(c) {
                        core.custom_size = Some(Vec2::new(dist - 20.0, 3.0));
                        core.color = core_color;
                    }
                }
            }
            None => {
                commands
                    .spawn((
                        Line { pair: i },
                        GameEntity,
                        Sprite {
                            image: glow.soft.clone(),
                            color: glow_color,
                            custom_size: Some(Vec2::new(dist * 1.15, WIDTH * 2.8)),
                            ..default()
                        },
                        transform,
                    ))
                    .with_children(|c| {
                        c.spawn((Core, Sprite::from_color(core_color, Vec2::new(dist - 20.0, 3.0)), Transform::from_xyz(0.0, 0.0, 0.05)));
                    });
            }
        }

        if !strike {
            continue;
        }
        let level = (progress.get(a).level + progress.get(b).level) as f32 * 0.5;
        let amount = (BASE_DAMAGE + LEVEL_DAMAGE * level) * (1.0 + (might_a + might_b) * 0.5);
        let by = if bonds.turn { a } else { b };
        let normal = Vec2::new(-seg.y, seg.x).normalize_or_zero();
        grid.query(mid, dist * 0.5 + WIDTH, |o| {
            // Noktanın hatta en yakın yeri
            let k = ((o.pos - pa).dot(seg) / seg.length_squared()).clamp(0.0, 1.0);
            let near = pa + seg * k;
            if o.pos.distance_squared(near) < (o.radius + WIDTH).powi(2) {
                let side = if (o.pos - near).dot(normal) >= 0.0 { 1.0 } else { -1.0 };
                dmg.write(DamageMsg { target: o.entity, amount, knock: normal * side * 60.0, by, weapon: None });
            }
        });
    }
}
