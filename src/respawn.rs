//! Ortak oyunda düşen oyuncunun geri dönmesi.
//!
//! Bir oyuncu düşünce 45 saniyelik geri sayım başlar (başının üstünde görünür). Takım arkadaşı
//! bu sürede hayatta kalırsa, düşen oyuncu canının yarısıyla arkadaşının yanında geri döner ve
//! birkaç saniye dokunulmaz olur. Herkes düşerse oyun biter (bkz. player::contact_damage).

use crate::hud::ShowBanner;
use crate::player::{Downed, Health, PLAYER_COLORS, Player, PlayerState, centroid};
use crate::{GameEntity, GameSet};
use bevy::prelude::*;

pub const RESPAWN_TIME: f32 = 45.0;

/// Geri dönmeye kalan süre
#[derive(Component)]
pub struct Respawn(pub f32);

/// Düşen oyuncunun üstündeki geri sayım
#[derive(Component)]
struct RespawnLabel(Entity);

pub struct RespawnPlugin;

impl Plugin for RespawnPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, tick.in_set(GameSet::Pickup));
    }
}

#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn tick(
    sel: Res<crate::stages::Selection>,
    mut commands: Commands,
    time: Res<Time>,
    mut downed: Query<(Entity, &Player, &mut Respawn, &mut Transform, &mut Health, &mut PlayerState), With<Downed>>,
    alive: Query<&Transform, (With<Player>, Without<Downed>)>,
    mut labels: Query<(Entity, &RespawnLabel, &mut Text2d, &mut Transform), Without<Player>>,
    mut banner: MessageWriter<ShowBanner>,
    mut buzz: MessageWriter<crate::rumble::RumbleMsg>,
) {
    let Some(center) = centroid(alive.iter().map(|t| t.translation.truncate())) else { return };
    let dt = time.delta_secs();
    for (e, p, mut r, mut t, mut hp, mut state) in &mut downed {
        r.0 -= dt;
        let label = labels.iter_mut().find(|(_, l, ..)| l.0 == e);
        if r.0 > 0.0 {
            let text = format!("{:.0}", r.0.ceil());
            let pos = t.translation.truncate() + Vec2::new(0.0, 42.0);
            match label {
                Some((_, _, mut txt, mut lt)) => {
                    txt.0 = text;
                    lt.translation = pos.extend(13.0);
                }
                None => {
                    commands.spawn((
                        RespawnLabel(e),
                        GameEntity,
                        Text2d(text),
                        TextFont::from_font_size(20.0),
                        TextColor(PLAYER_COLORS[p.id as usize % 3]),
                        Transform::from_translation(pos.extend(13.0)),
                    ));
                }
            }
            continue;
        }
        // Geri dön: arkadaşının yanında, canın yarısıyla, kısa süre dokunulmaz
        if let Some((le, ..)) = label {
            commands.entity(le).despawn();
        }
        commands.entity(e).remove::<(Downed, Respawn)>();
        let spot = center + Vec2::new(if p.id % 2 == 0 { -50.0 } else { 50.0 }, 0.0);
        t.translation.x = spot.x;
        t.translation.y = spot.y;
        hp.cur = hp.max * 0.5;
        info!("DIRILDI P{}", p.id + 1);
        state.invuln = 3.0;
        buzz.write(crate::rumble::RumbleMsg::to(p.id, crate::rumble::Buzz::Revive));
        banner.write(ShowBanner(
            format!("{} {}", sel.name(p.id), crate::lang::t("GERİ DÖNDÜ!", "IS BACK!")),
            PLAYER_COLORS[p.id as usize % 3],
        ));
    }
}
