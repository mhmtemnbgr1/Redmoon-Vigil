//! Rahip'in kahraman yeteneği: Şifa Alanı.
//!
//! Rahip'in çevresinde şeffaf, hafifçe nefes alan bir ışık alanı vardır. Alanın içinde duran
//! bütün oyuncular (Rahip dahil) sürekli iyileşir. İyileştirme Rahip'in seviyesiyle artar,
//! alanın boyu Alan statıyla büyür. Rahip düşerse alan kaybolur.

use crate::pickups::Progress;
use crate::player::{Downed, Health, Player, Stats};
use crate::GameEntity;
use crate::GameSet;
use bevy::prelude::*;

/// Hangi kahraman (HEROES dizisindeki sıra)
#[derive(Component, Clone, Copy)]
pub struct Hero(pub usize);

/// Rahip'in sırası
pub const PRIEST: usize = 3;

/// Şifa alanı olan oyuncu (Rahip)
#[derive(Component)]
pub struct HealField {
    tick: f32,
    /// Görsel efekt sayacı
    pulse: u8,
}

/// Şifa alanının görseli: kenarı yumuşakça parlayan saydam yeşil ışık (bkz. glow.rs)
#[derive(Component)]
struct FieldVisual {
    owner: Entity,
}

const RADIUS: f32 = 120.0;
/// İyileştirme bu aralıklarla uygulanır (sn)
const TICK: f32 = 0.5;
const COLOR: Color = Color::srgb(0.55, 1.0, 0.6);

/// Saniyede iyileştirme: 1. seviyede 1.2, 10. seviyede 3
fn heal_per_sec(level: f32) -> f32 {
    1.0 + level * 0.2
}

pub struct HolyPlugin;

impl Plugin for HolyPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(|trigger: On<Add<Hero>>, heroes: Query<&Hero>, mut commands: Commands| {
            let e = trigger.event().entity;
            if heroes.get(e).is_ok_and(|h| h.0 == PRIEST) {
                commands.entity(e).insert(HealField { tick: TICK, pulse: 0 });
            }
        })
        .add_systems(Update, heal_field.in_set(GameSet::Weapons));
    }
}

#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn heal_field(
    mut commands: Commands,
    time: Res<Time>,
    clock: Res<crate::RunClock>,
    progress: Res<Progress>,
    glow: Res<crate::glow::Glow>,
    mut priests: Query<(Entity, &Player, &Transform, &Stats, &mut HealField, Has<Downed>)>,
    mut party: Query<(Entity, &Transform, &mut Health), (With<Player>, Without<Downed>)>,
    fx: Res<crate::fx::FxArt>,
    mut visuals: Query<(Entity, &FieldVisual, &mut Transform, &mut Sprite, &mut Visibility), Without<Player>>,
) {
    let dt = time.delta_secs();
    for (owner, p, t, stats, mut field, down) in &mut priests {
        let pos = t.translation.truncate();
        // Alan statı şifa alanını en fazla %40 büyütür
        let radius = RADIUS * (1.0 + stats.area).min(1.4);

        // Görsel: kenarı yumuşakça parlayan saydam yeşil ışık, yavaşça nefes alır
        let wave = (clock.elapsed * 1.8).sin();
        let size = Vec2::splat(radius * 2.0 * (1.0 + wave * 0.03));
        let color = COLOR.with_alpha((0.28 + (wave * 0.5 + 0.5) * 0.08) * crate::fx::alpha());
        match visuals.iter_mut().find(|(_, v, ..)| v.owner == owner) {
            Some((_, _, mut vt, mut sprite, mut vis)) => {
                *vis = if down { Visibility::Hidden } else { Visibility::Inherited };
                vt.translation = pos.extend(0.9);
                sprite.custom_size = Some(size);
                sprite.color = color;
            }
            None => {
                commands.spawn((
                    FieldVisual { owner },
                    GameEntity,
                    Sprite { image: glow.halo.clone(), color, custom_size: Some(size), ..default() },
                    Transform::from_translation(pos.extend(0.9)),
                ));
            }
        }
        if down {
            continue;
        }

        // Alanın içindekileri sürekli iyileştir
        field.tick -= dt;
        if field.tick > 0.0 {
            continue;
        }
        field.tick = TICK;
        let heal = heal_per_sec(progress.get(p.id).level as f32) * TICK;
        // Efekt her 3 tikte bir (1.5 sn): sürekli yanıp sönmesin
        field.pulse = (field.pulse + 1) % 3;
        for (ally, ot, mut hp) in &mut party {
            if ot.translation.truncate().distance_squared(pos) < radius * radius {
                if field.pulse == 0 && hp.cur < hp.max {
                    crate::fx::spawn_heal(&mut commands, &fx, ally);
                }
                hp.cur = (hp.cur + heal).min(hp.max);
            }
        }
    }
}
