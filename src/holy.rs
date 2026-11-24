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
}

/// Şifa alanının görseli: dolgu + çember
#[derive(Component)]
struct FieldVisual {
    owner: Entity,
    fill: Handle<ColorMaterial>,
    ring: Handle<ColorMaterial>,
}

const RADIUS: f32 = 150.0;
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
                commands.entity(e).insert(HealField { tick: TICK });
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
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut priests: Query<(Entity, &Player, &Transform, &Stats, &mut HealField, Has<Downed>)>,
    mut party: Query<(&Transform, &mut Health), (With<Player>, Without<Downed>)>,
    mut visuals: Query<(Entity, &FieldVisual, &mut Transform, &mut Visibility), Without<Player>>,
) {
    let dt = time.delta_secs();
    for (owner, p, t, stats, mut field, down) in &mut priests {
        let pos = t.translation.truncate();
        let radius = RADIUS * (1.0 + stats.area);

        // Görsel: çok şeffaf yeşil dolgu ve ince çember, yavaşça nefes alır
        let breathe = 1.0 + (clock.elapsed * 1.8).sin() * 0.03;
        match visuals.iter_mut().find(|(_, v, ..)| v.owner == owner) {
            Some((_, v, mut vt, mut vis)) => {
                *vis = if down { Visibility::Hidden } else { Visibility::Inherited };
                vt.translation = pos.extend(0.9);
                vt.scale = Vec3::splat(radius * breathe);
                let glow = 0.5 + (clock.elapsed * 1.8).sin() * 0.5;
                if let Some(mut m) = materials.get_mut(&v.fill) {
                    m.color = COLOR.with_alpha(0.05 + glow * 0.02);
                }
                if let Some(mut m) = materials.get_mut(&v.ring) {
                    m.color = COLOR.with_alpha(0.18 + glow * 0.08);
                }
            }
            None => {
                let fill = materials.add(COLOR.with_alpha(0.05));
                let ring = materials.add(COLOR.with_alpha(0.2));
                commands
                    .spawn((
                        FieldVisual { owner, fill: fill.clone(), ring: ring.clone() },
                        GameEntity,
                        Mesh2d(meshes.add(Circle::new(1.0))),
                        MeshMaterial2d(fill),
                        Transform::from_translation(pos.extend(0.9)).with_scale(Vec3::splat(radius)),
                    ))
                    .with_children(|c| {
                        c.spawn((
                            Mesh2d(meshes.add(Annulus::new(0.96, 1.0).mesh().resolution(48))),
                            MeshMaterial2d(ring),
                            Transform::from_xyz(0.0, 0.0, 0.05),
                        ));
                    });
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
        for (ot, mut hp) in &mut party {
            if ot.translation.truncate().distance_squared(pos) < radius * radius {
                hp.cur = (hp.cur + heal).min(hp.max);
            }
        }
    }
}
