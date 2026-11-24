//! Hasar uygulama hattı (rapor bölüm 7): HP düşür → flash → knockback → hasar sayısı → ölüm.

use crate::enemy::{Boss, Elite, Enemy, HitFlash, Knockback};
use crate::pickups::{GemSpawnMsg, Loot, LootMsg};
use crate::rng::Rng;
use crate::secret::{Platino, PlatinoCaught};
use crate::sfx::{PlaySfx, Sfx};
use crate::vfx::SpawnPuff;
use crate::{GameEntity, GameSet, GameState};
use bevy::platform::collections::HashSet;
use bevy::prelude::*;

#[derive(Message)]
pub struct DamageMsg {
    pub target: Entity,
    pub amount: f32,
    pub knock: Vec2,
    /// Vuran oyuncu (0-2) ve silahı (istatistik için)
    pub by: u8,
    pub weapon: crate::weapons::WeaponKind,
}

#[derive(Resource, Default)]
pub struct KillCount(pub u32);

#[derive(Component)]
struct DamageNumber {
    life: f32,
}

/// Aynı anda ekranda en fazla bu kadar hasar sayısı (performans).
const MAX_DAMAGE_NUMBERS: usize = 80;

pub struct CombatPlugin;

impl Plugin for CombatPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<DamageMsg>()
            .init_resource::<KillCount>()
            .add_systems(OnEnter(GameState::Starting), |mut k: ResMut<KillCount>| k.0 = 0)
            .add_systems(Update, apply_damage.in_set(GameSet::Damage))
            .add_systems(Update, float_numbers.run_if(in_state(GameState::Playing)));
    }
}

/// Normal düşmanın ölünce iksir düşürme ihtimali
const POTION_CHANCE: f32 = 0.012;
/// Normal düşmanın ölünce altın düşürme ihtimali
const COIN_CHANCE: f32 = 0.2;
/// Altın kesesi (20 altın) düşürme ihtimali
const GOLD_BAG_CHANCE: f32 = 0.01;

#[allow(clippy::too_many_arguments)]
fn apply_damage(
    mut commands: Commands,
    mut reader: MessageReader<DamageMsg>,
    mut gems: MessageWriter<GemSpawnMsg>,
    mut drops: MessageWriter<LootMsg>,
    mut puffs: MessageWriter<SpawnPuff>,
    mut bursts: MessageWriter<crate::fx::BurstMsg>,
    mut sfx: MessageWriter<PlaySfx>,
    mut caught: MessageWriter<PlatinoCaught>,
    mut kills: ResMut<KillCount>,
    mut run: ResMut<crate::scoreboard::RunStats>,
    mut rng: ResMut<Rng>,
    save: Res<crate::save::SaveData>,
    mut next: ResMut<NextState<GameState>>,
    mut enemies: Query<(&mut Enemy, &Transform, &mut Knockback, Has<Platino>, Has<Elite>, Has<Boss>, Option<&crate::abilities::Reanimate>)>,
    numbers: Query<(), With<DamageNumber>>,
) {
    let mut dead: HashSet<Entity> = HashSet::default();
    let mut number_count = numbers.iter().count();

    for msg in reader.read() {
        if dead.contains(&msg.target) {
            continue;
        }
        let Ok((mut e, t, mut kb, is_platino, is_elite, is_boss, reanimate)) = enemies.get_mut(msg.target) else { continue };
        // Taşan hasar sayılmaz
        let dealt = msg.amount.min(e.hp.max(0.0));
        {
            let ps = run.get(msg.by);
            ps.damage += dealt;
            ps.by_weapon[crate::scoreboard::weapon_index(msg.weapon)] += dealt;
        }
        e.hp -= msg.amount;
        kb.0 += msg.knock * (1.0 - e.kb_resist);
        commands.entity(msg.target).insert(HitFlash(0.08));
        sfx.write(PlaySfx(Sfx::Hit));

        let pos = t.translation.truncate();
        if save.damage_numbers && number_count < MAX_DAMAGE_NUMBERS {
            number_count += 1;
            commands.spawn((
                DamageNumber { life: 0.6 },
                GameEntity,
                Text2d(format!("{}", msg.amount.round() as i32)),
                TextFont::from_font_size(14.0),
                TextColor(Color::WHITE),
                Transform::from_translation((pos + Vec2::new(0.0, e.radius + 6.0)).extend(50.0)),
            ));
        }

        // Zombi: %40 ihtimalle bir kez yarı canla ayağa kalkar
        if e.hp <= 0.0 {
            if let Some(r) = reanimate {
                let back = r.0;
                commands.entity(msg.target).remove::<crate::abilities::Reanimate>();
                if rng.f32() < 0.4 {
                    e.hp = back;
                    puffs.write(SpawnPuff { pos, size: 48.0 });
                    commands.entity(msg.target).insert(crate::abilities::MoveOverride { vel: Vec2::ZERO, t: 0.8 });
                    continue;
                }
            }
        }
        if e.hp <= 0.0 {
            dead.insert(msg.target);
            commands.entity(msg.target).despawn();
            kills.0 += 1;
            {
                let ps = run.get(msg.by);
                ps.kills += 1;
                if is_elite || is_boss {
                    ps.elites += 1;
                }
            }
            gems.write(GemSpawnMsg { pos, value: e.xp });
            puffs.write(SpawnPuff { pos, size: (e.radius * 4.0).max(48.0) });
            sfx.write(PlaySfx(Sfx::Death));
            if is_platino {
                caught.write(PlatinoCaught);
            }
            if is_elite || is_boss {
                // Elit ve boss büyük bir patlamayla ölür
                bursts.write(crate::fx::BurstMsg { fx: crate::fx::Fx::BlastFire, pos, size: if is_boss { 220.0 } else { 130.0 } });
            }
            if is_boss {
                // Boss altını zafer ödülü olarak doğrudan verilir (bkz. hud::record_victory)
                next.set(GameState::Victory);
            } else if is_elite {
                drops.write(LootMsg { pos, kind: Loot::Chest });
                drops.write(LootMsg { pos: pos + Vec2::new(30.0, 0.0), kind: Loot::Coin(60) });
            } else {
                let roll = rng.f32();
                if roll < POTION_CHANCE {
                    drops.write(LootMsg { pos, kind: Loot::Potion });
                } else if roll < POTION_CHANCE + GOLD_BAG_CHANCE {
                    drops.write(LootMsg { pos, kind: Loot::Coin(20) });
                } else if roll < POTION_CHANCE + GOLD_BAG_CHANCE + COIN_CHANCE {
                    drops.write(LootMsg { pos, kind: Loot::Coin(2) });
                }
            }
        }
    }
}

fn float_numbers(
    mut commands: Commands,
    time: Res<Time>,
    mut q: Query<(Entity, &mut DamageNumber, &mut Transform, &mut TextColor)>,
) {
    let dt = time.delta_secs();
    for (e, mut n, mut t, mut c) in &mut q {
        n.life -= dt;
        t.translation.y += 40.0 * dt;
        c.0.set_alpha((n.life / 0.6).clamp(0.0, 1.0));
        if n.life <= 0.0 {
            commands.entity(e).despawn();
        }
    }
}
