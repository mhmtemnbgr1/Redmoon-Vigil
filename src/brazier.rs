//! Kırılabilir şamdanlar (Vampire Survivors'taki ışık kaynakları gibi).
//!
//! Oyuncuların çevresinde, ekranın biraz dışında belirir; yanında hafif bir ışık titrer.
//! Silahla vurulunca kırılır ve ödül düşürür: iksir, mıknatıs (bütün taşları çeker),
//! kutsal bomba (ekrandaki düşmanları yok eder) ya da altın. Düşman sayılır ama
//! hareket etmez, saldırmaz ve tecrübe vermez (bkz. combat.rs).

use crate::enemy::{Enemy, Knockback};
use crate::glow::Glow;
use crate::player::{Downed, Player, centroid};
use crate::rng::Rng;
use crate::sprites::{Art, Cell};
use crate::{GameEntity, GameSet, GameState};
use bevy::prelude::*;

#[derive(Component)]
pub struct Brazier;

/// Şamdanın titreyen ışığı
#[derive(Component)]
struct Flicker(f32);

#[derive(Resource)]
struct BrazierArt(Art);

#[derive(Resource)]
struct BrazierTimer(f32);

/// Aynı anda en fazla
const MAX: usize = 5;
/// Bu kadar saniyede bir yenisi (sınır dolmadıysa)
const EVERY: f32 = 14.0;
/// Oyunculardan bu kadar uzaklaşan şamdan kaldırılır
const FAR: f32 = 1500.0;

pub struct BrazierPlugin;

impl Plugin for BrazierPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(BrazierTimer(60.0))
            .add_systems(Startup, |mut commands: Commands, server: Res<AssetServer>| {
                commands.insert_resource(BrazierArt(Art::load(Cell::still("Objects/Decor0", 3, 8), &server)));
            })
            .add_systems(OnEnter(GameState::Starting), |mut t: ResMut<BrazierTimer>| t.0 = 60.0)
            .add_systems(Update, (spawn, flicker).in_set(GameSet::Pickup));
    }
}

#[allow(clippy::too_many_arguments)]
fn spawn(
    mut commands: Commands,
    time: Res<Time>,
    mut timer: ResMut<BrazierTimer>,
    art: Res<BrazierArt>,
    mut glow: ResMut<Glow>,
    mut images: ResMut<Assets<Image>>,
    mut rng: ResMut<Rng>,
    party: Query<&Transform, (With<Player>, Without<Downed>)>,
    braziers: Query<(Entity, &Transform), With<Brazier>>,
) {
    let Some(center) = centroid(party.iter().map(|t| t.translation.truncate())) else { return };
    let mut count = 0;
    for (e, t) in &braziers {
        if t.translation.truncate().distance(center) > FAR {
            commands.entity(e).despawn();
        } else {
            count += 1;
        }
    }
    timer.0 -= time.delta_secs();
    if timer.0 > 0.0 {
        return;
    }
    timer.0 = EVERY;
    if count >= MAX {
        return;
    }
    let pos = center + rng.unit_vec() * rng.range(450.0, 750.0);
    let (image, size) = glow.halo(60.0, &mut images);
    commands
        .spawn((
            Brazier,
            Enemy { hp: 1.0, damage: 0.0, speed: 0.0, radius: 14.0, xp: 0, kb_resist: 1.0, base_color: Color::WHITE },
            Knockback::default(),
            GameEntity,
            art.0.sprite(48.0),
            Transform::from_translation(pos.extend(4.0)),
        ))
        .with_children(|c| {
            c.spawn((
                Flicker(rng.f32() * 6.0),
                Sprite { image, color: Color::srgba(1.0, 0.65, 0.3, 0.3), custom_size: Some(size), ..default() },
                Transform::from_xyz(0.0, 6.0, -0.5),
            ));
        });
}

fn flicker(clock: Res<crate::RunClock>, mut q: Query<(&Flicker, &mut Sprite)>) {
    for (f, mut s) in &mut q {
        let t = clock.elapsed * 7.0 + f.0;
        s.color.set_alpha(0.26 + t.sin() * 0.05 + (t * 2.3).sin() * 0.03);
    }
}
