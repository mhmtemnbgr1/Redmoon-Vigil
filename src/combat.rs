//! Hasar uygulama hattı (rapor bölüm 7): HP düşür → flash → knockback → hasar sayısı → ölüm.

use crate::enemy::{Boss, Elite, Enemy, HitFlash, Knockback};
use crate::pickups::{GemSpawnMsg, Loot, LootMsg};
use crate::rng::Rng;
use crate::secret::{MoonFox, MoonFoxCaught};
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
    /// Silah dışı hasarda (Kan Bağı, bomba) boş
    pub weapon: Option<crate::weapons::WeaponKind>,
}

#[derive(Resource, Default)]
pub struct KillCount(pub u32);

#[derive(Component)]
struct DamageNumber {
    life: f32,
}

/// Aynı anda ekranda en fazla bu kadar hasar sayısı (performans).
const MAX_DAMAGE_NUMBERS: usize = 24;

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
const POTION_CHANCE: f32 = 0.006;
/// Normal düşmanın ölünce altın düşürme ihtimali
const COIN_CHANCE: f32 = 0.028;
/// Altın kesesi (20 altın) düşürme ihtimali
const GOLD_BAG_CHANCE: f32 = 0.003;

#[allow(clippy::too_many_arguments)]
fn apply_damage(
    mut commands: Commands,
    mut reader: MessageReader<DamageMsg>,
    mut gems: MessageWriter<GemSpawnMsg>,
    mut drops: MessageWriter<LootMsg>,
    mut puffs: MessageWriter<SpawnPuff>,
    mut bursts: MessageWriter<crate::fx::BurstMsg>,
    mut sfx: MessageWriter<PlaySfx>,
    mut caught: MessageWriter<MoonFoxCaught>,
    mut kills: ResMut<KillCount>,
    mut run: ResMut<crate::scoreboard::RunStats>,
    mut rng: ResMut<Rng>,
    save: Res<crate::save::SaveData>,
    mut next: ResMut<NextState<GameState>>,
    mut enemies: Query<(&mut Enemy, &Transform, &mut Knockback, Has<MoonFox>, Has<Elite>, Has<Boss>, Option<&crate::abilities::Reanimate>, Option<&crate::chars::CharAnim>, Has<crate::brazier::Brazier>, Has<crate::enemy::MidBoss>, Option<&crate::enemy::Splits>, Option<&crate::bosses::Guard>, Has<crate::bosses::Untouchable>)>,
    numbers: Query<(), With<DamageNumber>>,
    (mut endless, mut music, sel, mut banner, corpses, mut killers, blessings, mut juice, view): (
        ResMut<crate::enemy::Endless>,
        MessageWriter<crate::sfx::PlayMusic>,
        Res<crate::stages::Selection>,
        MessageWriter<crate::hud::ShowBanner>,
        crate::chars::CorpseQuery,
        Query<(&crate::player::Player, &crate::player::Stats, &mut crate::player::PlayerState, &mut crate::player::Health), Without<crate::player::Downed>>,
        Res<crate::events::Blessings>,
        MessageWriter<crate::juice::Juice>,
        Res<crate::player::View>,
    ),
) {
    let mut dead: HashSet<Entity> = HashSet::default();
    let mut number_count = numbers.iter().count();
    let mut corpse_count = corpses.iter().count();

    for msg in reader.read() {
        if dead.contains(&msg.target) {
            continue;
        }
        let Ok((mut e, t, mut kb, is_fox, is_elite, is_boss, reanimate, anim, is_brazier, is_mid, splits, guard, untouchable)) = enemies.get_mut(msg.target) else { continue };
        // Ekranda görünmeyen düşman vurulmaz (hangi silah olursa olsun)
        if untouchable || !view.shows(t.translation.truncate()) {
            continue;
        }
        // Taşan hasar sayılmaz
        // Güç Sunağı etkinse oyuncu hasarı artar
        let mut amount = msg.amount * blessings.damage_mult() * guard.map_or(1.0, |g| g.0);
        // Kritik vuruş yalnız silah hasarında
        let mut crit = false;
        if msg.weapon.is_some() {
            if let Some((_, st, ..)) = killers.iter().find(|(pl, ..)| pl.id == msg.by) {
                crit = st.crit > 0.0 && rng.f32() < st.crit;
            }
            if crit {
                amount *= 2.0;
            }
        }
        let dealt = amount.min(e.hp.max(0.0));
        {
            let ps = run.get(msg.by);
            ps.damage += dealt;
            if let Some(w) = msg.weapon {
                ps.by_weapon[crate::scoreboard::weapon_index(w)] += dealt;
            }
        }
        e.hp -= amount;
        kb.0 += msg.knock * (1.0 - e.kb_resist);
        commands.entity(msg.target).insert(HitFlash(0.08));
        sfx.write(PlaySfx(Sfx::Hit));

        let pos = t.translation.truncate();
        // Yalnız kritik, elit ve boss vuruşları yazılır: her vuruş yazılınca ekran sayıyla doluyordu
        if save.damage_numbers && (crit || is_elite || is_boss) && number_count < MAX_DAMAGE_NUMBERS {
            number_count += 1;
            commands.spawn((
                DamageNumber { life: 0.6 },
                GameEntity,
                Text2d(format!("{}", amount.round() as i32)),
                TextFont::from_font_size(if crit { 22.0 } else { 14.0 }),
                TextColor(if crit { Color::srgb(1.0, 0.8, 0.25) } else { Color::WHITE }),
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
        if e.hp <= 0.0 && is_brazier {
            // Şamdan kırıldı: ödül düşer
            dead.insert(msg.target);
            commands.entity(msg.target).despawn();
            puffs.write(SpawnPuff { pos, size: 48.0 });
            run.get(msg.by).lanterns += 1;
            let roll = rng.f32();
            // Mıknatıs ve bomba bütün taşları bir anda verir (peş peşe seviye): seyrek olsunlar
            let kind = if roll < 0.35 {
                Loot::Potion
            } else if roll < 0.45 {
                Loot::Magnet
            } else if roll < 0.52 {
                Loot::Bomb
            } else {
                Loot::Coin(12)
            };
            drops.write(LootMsg { pos, kind });
            continue;
        }
        if e.hp <= 0.0 {
            dead.insert(msg.target);
            // Yerinde ölüm animasyonu kalır; ceset sınırı doluysa eskisi gibi duman çıkar
            let corpse = anim.is_some() && corpse_count < crate::chars::MAX_CORPSES;
            if let Some(anim) = anim {
                crate::chars::spawn_corpse(&mut commands, anim, t, corpse_count);
                corpse_count += 1;
            }
            commands.entity(msg.target).despawn();
            kills.0 += 1;
            if let Some(s) = splits {
                commands.spawn((crate::enemy::SplitAt { pos, scale: s.0 }, GameEntity));
            }
            // Vampir Dişi: öldüren oyuncu can kazanır
            for (pl, st, mut state, mut hp) in &mut killers {
                if pl.id == msg.by && st.lifesteal > 0.0 {
                    let heal = st.lifesteal.min(state.leech);
                    state.leech -= heal;
                    hp.cur = (hp.cur + heal).min(hp.max);
                }
            }
            {
                let ps = run.get(msg.by);
                ps.kills += 1;
                if is_elite || is_boss {
                    ps.elites += 1;
                }
            }
            gems.write(GemSpawnMsg { pos, value: e.xp });
            if !corpse {
                puffs.write(SpawnPuff { pos, size: (e.radius * 4.0).max(48.0) });
            }
            sfx.write(PlaySfx(Sfx::Death));
            if is_fox {
                caught.write(MoonFoxCaught);
            }
            if is_elite || is_boss {
                // Elit ve boss büyük bir patlamayla ölür
                bursts.write(crate::fx::BurstMsg { fx: crate::fx::Fx::BlastFire, pos, size: if is_boss { 220.0 } else { 130.0 } });
                sfx.write(PlaySfx(Sfx::Blast));
                juice.write(if is_boss { crate::juice::Juice::BossDown } else { crate::juice::Juice::BigBlast });
            }
            juice.write(crate::juice::Juice::Kill(pos));
            if is_boss {
                commands.write_message(crate::roster::BossDown);
            }
            if is_boss && !is_mid && !endless.cleared {
                // İlk boss: bölüm kazanıldı. Altın zafer ödülü olarak verilir (bkz. hud::record_victory);
                // zafer ekranından sonra oyun sürer
                endless.cleared = true;
                endless.victory_now = true;
                next.set(GameState::Victory);
            } else if is_boss {
                // Ara boss ya da sonsuz mod bossu: sandık ve altın düşürür, bölüm müziği geri gelir
                drops.write(LootMsg { pos, kind: Loot::Chest });
                if !is_mid {
                    drops.write(LootMsg { pos: pos + Vec2::new(-40.0, 0.0), kind: Loot::Chest });
                }
                drops.write(LootMsg { pos: pos + Vec2::new(40.0, 0.0), kind: Loot::Coin(40) });
                // Zor dövüşten sonra toparlanma payı: herkese bir, bir de fazladan iksir
                for i in 0..=sel.party.len() {
                    drops.write(LootMsg { pos: pos + Vec2::new(-30.0 + 30.0 * i as f32, -44.0), kind: Loot::Potion });
                }
                music.write(crate::sfx::PlayMusic(Some(sel.stage().music)));
                banner.write(crate::hud::ShowBanner(crate::lang::t("BOSS YENİLDİ!", "BOSS DEFEATED!").into(), Color::srgb(1.0, 0.85, 0.3)));
            } else if is_elite {
                drops.write(LootMsg { pos, kind: Loot::Chest });
                drops.write(LootMsg { pos: pos + Vec2::new(30.0, 0.0), kind: Loot::Coin(20) });
            } else {
                let roll = rng.f32();
                // Sonsuz modda altın yarı sıklıkta düşer: uzun bir koşu bütün dükkânı almasın.
                // Kızıl Ay'da kalabalık artar ama altın artmasın
                let gold = if endless.cleared { 0.5 } else if blessings.moon > 0.0 { 0.6 } else { 1.0 };
                if roll < POTION_CHANCE {
                    drops.write(LootMsg { pos, kind: Loot::Potion });
                } else if roll < POTION_CHANCE + GOLD_BAG_CHANCE * gold {
                    drops.write(LootMsg { pos, kind: Loot::Coin(20) });
                } else if roll < POTION_CHANCE + (GOLD_BAG_CHANCE + COIN_CHANCE) * gold {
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
