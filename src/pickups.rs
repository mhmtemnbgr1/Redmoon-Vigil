//! XP taşları, mıknatıs, tecrübe eğrisi, altın, sandık ve iksir (rapor bölüm 10 ve 11).

use crate::enemy::Endless;
use crate::hud::ShowBanner;
use crate::items::Inventory;
use crate::player::{Downed, Health, Player, Stats};
use crate::sfx::{PlaySfx, Sfx};
use crate::icons;
use crate::sprites::Art;
use crate::{GameEntity, GameSet, GameState};
use bevy::prelude::*;

/// Yerden toplanan eşyalar (XP taşı dışında).
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Loot {
    /// Elitten düşer: bedava bir seviye atlama seçimi verir.
    Chest,
    /// Nadiren düşer: can yeniler.
    Potion,
    /// Altın (değeriyle); mıknatısla çekilir
    Coin(u32),
    /// Şamdandan: haritadaki bütün tecrübe taşlarını çeker
    Magnet,
    /// Şamdandan: çevredeki bütün düşmanları (boss hariç) yok eder
    Bomb,
}

/// Özel toplananların etkisi
#[derive(Message, Clone, Copy)]
enum Power {
    Vacuum,
    Bomb { pos: Vec2, by: u8 },
}

/// Bu koşuda toplanan altın (koşu bitince kalıcı altına eklenir)
#[derive(Resource, Default)]
pub struct RunGold(pub u32);

#[derive(Message)]
pub struct LootMsg {
    pub pos: Vec2,
    pub kind: Loot,
}

#[derive(Component)]
pub struct LootItem(pub Loot);

#[derive(Resource)]
struct LootArt {
    chest: Art,
    potion: Art,
    coin: Art,
    coin_pile: Art,
    magnet: Art,
    bomb: Art,
}

/// XP taşı görselleri: küçük (mavi), orta (yeşil), büyük (kırmızı)
#[derive(Resource)]
struct GemArt([Art; 3]);

const POTION_HEAL: f32 = 30.0;
const LOOT_PICKUP_RADIUS: f32 = 34.0;

/// Haritada bundan fazla taş varsa yeni taşlar mevcut birine eklenir.
const MAX_GEMS: usize = 400;
const BASE_MAGNET: f32 = 110.0;

#[derive(Message)]
pub struct GemSpawnMsg {
    pub pos: Vec2,
    pub value: u32,
}

#[derive(Component)]
pub struct XpGem {
    pub value: u32,
}

#[derive(Component)]
struct Magnetized(f32);

/// Bir oyuncunun seviyesi ve tecrübesi
#[derive(Clone, Copy)]
pub struct Lv {
    pub level: u32,
    pub xp: u32,
    pub next: u32,
    /// Henüz tam sayıya ulaşmamış tecrübe küsuratı
    pub frac: f32,
    /// Henüz seçim ekranı gösterilmemiş seviye atlamaları
    pub pending: u32,
}

impl Default for Lv {
    fn default() -> Self {
        Self { level: 1, xp: 0, next: xp_for_level(1), pending: 0, frac: 0.0 }
    }
}

impl Lv {
    /// Küsuratı biriktirerek tecrübe ekler ve eklenen tam miktarı döndürür. Yuvarlamak yerine
    /// biriktirilir: 1 değerindeki taşın %40 payı 0'a yuvarlanıp kaybolmasın
    pub fn gain(&mut self, amount: f32) -> u32 {
        self.frac += amount;
        let whole = self.frac.floor();
        self.frac -= whole;
        self.xp += whole as u32;
        whole as u32
    }
}

/// Seviye herkesin kendisine aittir: tecrübe taşını toplayan oyuncu kazanır.
#[derive(Resource, Default)]
pub struct Progress {
    pub p: [Lv; 3],
}

impl Progress {
    pub fn get(&self, id: u8) -> &Lv {
        &self.p[(id as usize).min(2)]
    }

    pub fn get_mut(&mut self, id: u8) -> &mut Lv {
        &mut self.p[(id as usize).min(2)]
    }

    /// Takımdaki en yüksek seviye (düşman güçlenmesi için)
    pub fn top_level(&self) -> u32 {
        self.p.iter().map(|l| l.level).max().unwrap_or(1)
    }
}

/// Her seviyenin bedeli bu kadar katlanır
const LEVEL_COST: f32 = 3.0;

/// `level` → `level+1` için gereken XP.
pub fn xp_for_level(level: u32) -> u32 {
    // Karesel eğri, 10 dakikada ~15-20 seviye. Daha ucuzken 30 seviye geliyor, yetenek ağacı
    // boss gelmeden doluyor ve seçimlerin anlamı kalmıyordu
    let k = level.saturating_sub(1) as f32;
    // İlk seviyeler ucuz: oyuncu 3. dakikadaki ilk Kızıl Ay'a birkaç seçim yapmış girsin
    let early = (0.55 + 0.03 * k).min(1.0);
    (LEVEL_COST * early * (8.0 + 15.0 * k + 1.4 * k * k)).round() as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels_slow_down_steadily() {
        let total = |level: u32| (1..level).map(xp_for_level).sum::<u32>();
        assert!(xp_for_level(1) <= 30, "ilk seviye ilk yarım dakikada gelmeli");
        assert!((1..60).all(|l| xp_for_level(l + 1) > xp_for_level(l)));
        // Ölçülen bir koşuda toplanan tecrübe 13-23 bin: 25. seviye bile zor gelmeli
        assert!(total(25) > 28_000);
    }
}

/// Taşın değerine göre (görsel sırası, ekrandaki boyut). Küçük: yüzlercesi birikince yeri kaplamasın
fn gem_tier(value: u32) -> (usize, f32) {
    match value {
        0..=2 => (0, 16.0),
        3..=15 => (1, 20.0),
        _ => (2, 24.0),
    }
}

pub struct PickupsPlugin;

impl Plugin for PickupsPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<GemSpawnMsg>()
            .add_message::<LootMsg>()
            .add_message::<Power>()
            .init_resource::<Progress>()
            .init_resource::<RunGold>()
            .add_systems(Startup, |mut commands: Commands, server: Res<AssetServer>| {
                let art = |icon| Art::load(icon, &server);
                commands.insert_resource(LootArt {
                    chest: art(icons::CHEST),
                    potion: art(icons::POTION),
                    coin: art(icons::COIN),
                    coin_pile: art(icons::GOLD),
                    magnet: art(icons::MAGNET),
                    bomb: art(icons::BOMB),
                });
                commands.insert_resource(GemArt([icons::GEM_BLUE, icons::GEM_GREEN, icons::GEM_RED].map(art)));
            })
            .add_systems(OnEnter(GameState::Starting), |mut p: ResMut<Progress>, mut g: ResMut<RunGold>| {
                *p = Progress::default();
                g.0 = 0;
            })
            .add_systems(
                Update,
                (spawn_gems, spawn_loot, magnet, collect_loot, powers, check_level_up).chain().in_set(GameSet::Pickup),
            );
    }
}

fn spawn_gems(
    mut commands: Commands,
    art: Res<GemArt>,
    mut reader: MessageReader<GemSpawnMsg>,
    mut gems: Query<(Entity, &mut XpGem, &Transform)>,
) {
    let mut count = gems.iter().count();
    // Bu karede kaldırılanlar (komutlar kare sonunda uygulanır; ikinci kez seçilmesinler)
    let mut removed: Vec<Entity> = Vec::new();
    for msg in reader.read() {
        // Sınır dışında ölen düşmanın taşı da toplanabilsin
        let at = crate::bounds::clamp(msg.pos, 30.0);
        let mut value = msg.value;
        if value == 0 {
            continue;
        }
        if count >= MAX_GEMS {
            // Sınır doldu: en UZAKTAKİ taşı kaldırıp değerini yeni taşa kat. Böylece tecrübe hep
            // savaşın olduğu yerde kalır (eskiden haritadaki ilk taşa ekleniyordu; o taş uzakta
            // kalınca yeni taş hiç düşmüyor gibi görünüyordu)
            let far = gems
                .iter()
                .filter(|(e, ..)| !removed.contains(e))
                .max_by(|a, b| a.2.translation.truncate().distance_squared(msg.pos).total_cmp(&b.2.translation.truncate().distance_squared(msg.pos)))
                .map(|(e, g, _)| (e, g.value));
            if let Some((e, v)) = far {
                if let Ok((_, mut g, _)) = gems.get_mut(e) {
                    g.value = 0;
                }
                commands.entity(e).despawn();
                removed.push(e);
                value += v;
                count -= 1;
            }
        }
        count += 1;
        let (tier, size) = gem_tier(value);
        commands.spawn((
            XpGem { value },
            GameEntity,
            art.0[tier].sprite(size),
            Transform::from_translation(at.extend(3.0)),
        ));
    }
}

/// Taşlar mıknatıs yarıçapına giren en yakın oyuncuya uçar; tecrübe ortaktır
/// (toplayanın Gelişim bonusu uygulanır).
fn magnet(
    mut commands: Commands,
    time: Res<Time>,
    mut progress: ResMut<Progress>,
    mut sfx: MessageWriter<PlaySfx>,
    players: Query<(&Player, &Transform, &Stats), Without<Downed>>,
    mut gems: Query<(Entity, &mut Transform, &XpGem, Option<&mut Magnetized>), Without<Player>>,
    mut run: ResMut<crate::scoreboard::RunStats>,
    blessings: Res<crate::events::Blessings>,
) {
    let party: Vec<(u8, Vec2, f32, f32)> = players
        .iter()
        .map(|(p, t, s)| (p.id, t.translation.truncate(), BASE_MAGNET * (1.0 + s.magnet) * blessings.magnet_mult(), s.growth))
        .collect();
    if party.is_empty() {
        return;
    }
    let dt = time.delta_secs();

    for (e, mut t, gem, mag) in &mut gems {
        let pos = t.translation.truncate();
        // En yakın oyuncu
        let Some(&(pid, ppos, radius, growth)) =
            party.iter().min_by(|a, b| a.1.distance_squared(pos).total_cmp(&b.1.distance_squared(pos)))
        else {
            continue;
        };
        let d2 = pos.distance_squared(ppos);
        match mag {
            None => {
                if d2 < radius * radius {
                    commands.entity(e).insert(Magnetized(120.0));
                }
            }
            Some(mut m) => {
                m.0 += 1200.0 * dt;
                let step = (ppos - pos).normalize_or_zero() * m.0 * dt;
                t.translation += step.extend(0.0);
                if d2 < 16.0 * 16.0 {
                    let gained = progress.get_mut(pid).gain(gem.value as f32 * (1.0 + growth));
                    // Diğer yaşayan oyuncular da %40'ını alır (seviyeler yine kişisel)
                    for &(other, _, _, other_growth) in &party {
                        if other != pid {
                            progress.get_mut(other).gain(gem.value as f32 * 0.4 * (1.0 + other_growth));
                        }
                    }
                    run.get(pid).xp += gained;
                    commands.entity(e).despawn();
                    sfx.write(PlaySfx(Sfx::Gem));
                }
            }
        }
    }
}

fn spawn_loot(mut commands: Commands, art: Res<LootArt>, mut reader: MessageReader<LootMsg>) {
    for msg in reader.read() {
        let look = match msg.kind {
            Loot::Chest => art.chest.sprite(64.0),
            Loot::Potion => art.potion.sprite(48.0),
            Loot::Coin(v) if v >= 20 => art.coin_pile.sprite(48.0),
            Loot::Coin(_) => art.coin.sprite(32.0),
            Loot::Magnet => art.magnet.sprite(40.0),
            Loot::Bomb => art.bomb.sprite(40.0),
        };
        commands.spawn((
            LootItem(msg.kind),
            GameEntity,
            look,
            Transform::from_translation(crate::bounds::clamp(msg.pos, 30.0).extend(4.0)),
        ));
    }
}

/// Sandık ve iksir mıknatısla gelmez, oyuncunun üstüne yürümesi gerekir; altın mıknatısla çekilir.
#[allow(clippy::too_many_arguments)]
fn collect_loot(
    sel: Res<crate::stages::Selection>,
    mut commands: Commands,
    time: Res<Time>,
    mut progress: ResMut<Progress>,
    mut gold: ResMut<RunGold>,
    mut sfx: MessageWriter<PlaySfx>,
    mut banner: MessageWriter<ShowBanner>,
    mut run: ResMut<crate::scoreboard::RunStats>,
    mut buzz: MessageWriter<crate::rumble::RumbleMsg>,
    mut rng: ResMut<crate::rng::Rng>,
    mut power: MessageWriter<Power>,
    mut juice: MessageWriter<crate::juice::Juice>,
    mut players: Query<(&Player, &Transform, &mut Stats, &mut Health, &mut Inventory, &crate::player::HeroBase), Without<Downed>>,
    mut loot: Query<(Entity, &mut Transform, &LootItem), Without<Player>>,
) {
    let solo = players.iter().count() < 2;
    for (e, mut t, item) in &mut loot {
        let pos = t.translation.truncate();
        // Eşyaya en yakın oyuncu toplar
        let Some((p, pt, mut stats, mut hp, mut inv, base)) = players
            .iter_mut()
            .min_by(|a, b| a.1.translation.truncate().distance_squared(pos).total_cmp(&b.1.translation.truncate().distance_squared(pos)))
        else {
            return;
        };
        let ppos = pt.translation.truncate();
        let magnet = BASE_MAGNET * (1.0 + stats.magnet);
        let d2 = pos.distance_squared(ppos);
        // Altın mıknatıs yarıçapına girince oyuncuya doğru uçar
        if matches!(item.0, Loot::Coin(_)) && d2 < magnet * magnet {
            let step = (ppos - pos).normalize_or_zero() * 600.0 * time.delta_secs();
            t.translation += step.extend(0.0);
        }
        if d2 > LOOT_PICKUP_RADIUS * LOOT_PICKUP_RADIUS {
            continue;
        }
        commands.entity(e).despawn();
        match item.0 {
            Loot::Chest => {
                // Evrim ya da lütuf (bkz. chest.rs)
                let r = crate::chest::open(&mut inv, &mut rng, stats.greed);
                let rumble = if r.evolved { crate::rumble::Buzz::Evolve } else { crate::rumble::Buzz::Chest };
                buzz.write(crate::rumble::RumbleMsg::to(p.id, rumble));
                if r.level_up {
                    progress.get_mut(p.id).pending += 1;
                }
                if r.gold > 0 {
                    gold.0 += r.gold;
                    run.get(p.id).gold += r.gold;
                }
                let who = if solo { String::new() } else { format!("{} ", sel.name(p.id)) };
                banner.write(ShowBanner(format!("{who}{}", r.text), r.color));
                let fresh = inv.stats_at(&base.0, progress.get(p.id).level);
                let diff = fresh.max_hp - hp.max;
                hp.max = fresh.max_hp;
                hp.cur = (hp.cur + diff.max(0.0)).min(hp.max);
                *stats = fresh;
                sfx.write(PlaySfx(if r.evolved { Sfx::Evolve } else { Sfx::Chest }));
            }
            Loot::Coin(v) => {
                let g = ((v as f32) * (1.0 + stats.greed)).round() as u32;
                gold.0 += g;
                run.get(p.id).gold += g;
                sfx.write(PlaySfx(Sfx::Coin));
            }
            Loot::Potion => {
                run.get(p.id).potions += 1;
                hp.cur = (hp.cur + POTION_HEAL * stats.potion).min(hp.max);
                sfx.write(PlaySfx(Sfx::Heal));
            }
            Loot::Magnet => {
                power.write(Power::Vacuum);
                banner.write(ShowBanner(crate::lang::t("MIKNATIS!", "VACUUM!").into(), Color::srgb(0.6, 0.85, 1.0)));
                sfx.write(PlaySfx(Sfx::Chest));
            }
            Loot::Bomb => {
                power.write(Power::Bomb { pos: ppos, by: p.id });
                banner.write(ShowBanner(crate::lang::t("KUTSAL PATLAMA!", "HOLY BLAST!").into(), Color::srgb(1.0, 0.9, 0.5)));
                sfx.write(PlaySfx(Sfx::Blast));
                juice.write(crate::juice::Juice::BigBlast);
            }
        }
    }
}

fn check_level_up(
    mut progress: ResMut<Progress>,
    player: Query<(&Player, &Health), Without<Downed>>,
    endless: Res<Endless>,
    clock: Res<crate::RunClock>,
    mut next: ResMut<NextState<GameState>>,
) {
    // Boss bu karede öldüyse zafer ekranı öncelikli
    if endless.victory_now {
        return;
    }
    let mut any = false;
    for (p, hp) in &player {
        let lv = progress.get_mut(p.id);
        while lv.xp >= lv.next {
            lv.xp -= lv.next;
            lv.level += 1;
            lv.next = xp_for_level(lv.level);
            lv.pending += 1;
            info!("SEVIYE P{} {} {:.0}", p.id + 1, lv.level, clock.elapsed);
        }
        if lv.pending > 0 && hp.cur > 0.0 {
            any = true;
        }
    }
    if any {
        next.set(GameState::LevelUp);
    }
}

/// Mıknatıs: bütün taşlar oyunculara uçar. Kutsal bomba: çevredeki düşmanlar (boss hariç) yok olur.
fn powers(
    mut commands: Commands,
    mut reader: MessageReader<Power>,
    gems: Query<Entity, (With<XpGem>, Without<Magnetized>)>,
    enemies: Query<(Entity, &Transform), (With<crate::enemy::Enemy>, Without<crate::enemy::Boss>, Without<crate::brazier::Brazier>)>,
    mut dmg: MessageWriter<crate::combat::DamageMsg>,
    mut bursts: MessageWriter<crate::fx::BurstMsg>,
) {
    for p in reader.read() {
        match *p {
            Power::Vacuum => {
                for e in &gems {
                    commands.entity(e).insert(Magnetized(300.0));
                }
            }
            Power::Bomb { pos, by } => {
                for (e, t) in &enemies {
                    let ep = t.translation.truncate();
                    if ep.distance_squared(pos) < 1000.0 * 1000.0 {
                        dmg.write(crate::combat::DamageMsg {
                            target: e,
                            amount: 99_999.0,
                            knock: Vec2::ZERO,
                            by,
                            weapon: None,
                        });
                    }
                }
                bursts.write(crate::fx::BurstMsg { fx: crate::fx::Fx::Holy, pos, size: 260.0 });
            }
        }
    }
}
