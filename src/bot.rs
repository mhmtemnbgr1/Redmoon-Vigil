//! Denge ölçümü (geliştirici aracı): `VAMPIR_TEST=<klasör> VAMPIR_BALANCE=1`.
//!
//! Menüyü ve ekran görüntülerini atlar, pencereyi göstermez. Botlar kaçınır, taş toplar ve atılır.
//! Oyun sabit 1/30 sn adımla, makine ne kadar hızlıysa o kadar hızlı ilerler. Kayıt dosyasına
//! dokunmaz ve kalıcı güçlendirme olmadan (yeni oyuncu) ölçer. Loga her dakika `DK`, biri düşünce
//! `DUSTU`, sonda `DENGE` satırı yazılır (bkz. denge_olcum.ps1).
//! `VAMPIR_SEED=<sayı>` rastgelelik tohumunu seçer.

use crate::abilities::EnemyHazard;
use crate::brazier::Brazier;
use crate::enemy::{Boss, Defanged, Enemy, EnemyBolt};
use crate::items::Inventory;
use crate::pickups::{Loot, LootItem, Progress, XpGem};
use crate::player::{BASE_SPEED, Downed, Health, PLAYER_RADIUS, Player, Stats};
use crate::save::SaveData;
use crate::weapons::WeaponKind;
use crate::{GameSet, GameState, RunClock};
use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use bevy::window::PresentMode;
use bevy::winit::{UpdateMode, WinitSettings};
use std::f32::consts::TAU;
use std::time::Duration;

/// Botun yeniden karar verme aralığı (sn): insan da her karede yön değiştirmez
const THINK: f32 = 0.1;
const DIRS: usize = 16;

pub fn enabled() -> bool {
    std::env::var_os("VAMPIR_TEST").is_some() && std::env::var_os("VAMPIR_BALANCE").is_some()
}

#[derive(Resource, Default)]
pub struct BotBrain {
    /// Oyuncu başına yürüme yönü ve atılma isteği
    pub dirs: [Vec2; 3],
    pub dash: [bool; 3],
    think: f32,
    /// En son raporlanan dakika
    minute: u32,
}

pub struct BotPlugin;

impl Plugin for BotPlugin {
    fn build(&self, app: &mut App) {
        if !enabled() {
            return;
        }
        app.init_resource::<BotBrain>()
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(1.0 / 30.0)))
            .insert_resource(WinitSettings { focused_mode: UpdateMode::Continuous, unfocused_mode: UpdateMode::Continuous })
            .add_systems(Update, think.in_set(GameSet::Input))
            .add_systems(Update, report.after(GameSet::Pickup).run_if(in_state(GameState::Playing)));
        let world = app.world_mut();
        let mut windows = world.query::<&mut Window>();
        for mut w in windows.iter_mut(world) {
            w.visible = false;
            w.focused = false;
            w.present_mode = PresentMode::AutoNoVsync;
        }
        if let Some(mut save) = world.get_resource_mut::<SaveData>() {
            save.skills.clear();
            save.gold = 0;
            save.music_volume = 0;
            save.sfx_volume = 0;
            save.fullscreen = false;
            // VAMPIR_SKILLS=might:5,armor:3 güçlendirmeli karakteri ölçer
            for (id, r) in std::env::var("VAMPIR_SKILLS").unwrap_or_default().split(',').filter_map(|p| p.split_once(':')) {
                save.skills.insert(id.to_string(), r.parse().unwrap_or(0));
            }
        }
        if let Some(seed) = std::env::var("VAMPIR_SEED").ok().and_then(|v| v.parse::<u64>().ok()) {
            app.insert_resource(crate::rng::Rng::new((seed + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15)));
        }
    }
}

/// Yakındaki bir tehdit: konum, temas mesafesi, hız, ağırlık
struct Threat {
    pos: Vec2,
    reach: f32,
    speed: f32,
    weight: f32,
}

/// `p` noktasında `t` saniye sonra ne kadar sıkışık olunur (düşmanlar o noktaya yürür).
/// `comfort`: düşmanı bundan yakına sokmak istemediği boşluk
fn crowd(threats: &[Threat], p: Vec2, t: f32, comfort: f32) -> f32 {
    threats
        .iter()
        .map(|e| {
            let gap = p.distance(e.pos) - e.speed * t - e.reach;
            if gap < 0.0 {
                e.weight * (1.0 + (-gap / 30.0).min(1.0))
            } else if gap < comfort {
                let k = 1.0 - gap / comfort;
                e.weight * k * k
            } else {
                0.0
            }
        })
        .sum()
}

#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn think(
    time: Res<Time>,
    clock: Res<RunClock>,
    mut brain: ResMut<BotBrain>,
    players: Query<(&Player, &Transform, &Health, &Stats, &Inventory), Without<Downed>>,
    enemies: Query<(&Transform, &Enemy, Has<Boss>), (Without<Brazier>, Without<Defanged>)>,
    bolts: Query<(&Transform, &EnemyBolt)>,
    hazards: Query<(&Transform, &EnemyHazard)>,
    gems: Query<(&Transform, &XpGem)>,
    loot: Query<(&Transform, &LootItem)>,
) {
    brain.think -= time.delta_secs();
    if brain.think > 0.0 {
        return;
    }
    brain.think = THINK;
    let n = players.iter().count();
    let center = crate::player::centroid(players.iter().map(|p| p.1.translation.truncate())).unwrap_or_default();

    for (p, t, hp, stats, inv) in &players {
        let id = (p.id as usize).min(2);
        let pos = t.translation.truncate();
        let speed = BASE_SPEED * (1.0 + stats.move_speed);
        let threats: Vec<Threat> = enemies
            .iter()
            .filter(|(et, ..)| et.translation.truncate().distance_squared(pos) < 320.0 * 320.0)
            .map(|(et, e, boss)| Threat {
                pos: et.translation.truncate(),
                reach: e.radius + PLAYER_RADIUS,
                speed: e.speed,
                weight: e.damage / 10.0 * if boss { 3.0 } else { 1.0 },
            })
            .collect();

        // Hale ve baltalar yalnız yakındakine vurur: böyle bir silahı olan düşmana sokulur
        let reach = inv
            .weapons
            .iter()
            .filter_map(|w| match w.kind {
                WeaponKind::Orbit => Some(75.0 * w.stats(stats).area),
                WeaponKind::Aura => Some(60.0 * w.stats(stats).area.min(1.5)),
                WeaponKind::Sword => Some(crate::arsenal::SWORD_RANGE * w.stats(stats).area),
                WeaponKind::Frost => Some(crate::arsenal::FROST_RADIUS * w.stats(stats).area),
                _ => None,
            })
            .fold(0.0f32, f32::max);
        let melee_only = inv.weapons.iter().all(|w| matches!(w.kind, WeaponKind::Orbit | WeaponKind::Aura | WeaponKind::Whip | WeaponKind::Sword | WeaponKind::Frost));
        let comfort = if melee_only { 30.0 } else if reach > 0.0 { 55.0 } else { 90.0 };

        // Yakındaki taşlar: çok ve yakın olanın çektiği yön
        let mut pull = Vec2::ZERO;
        for (gt, gem) in &gems {
            let to = gt.translation.truncate() - pos;
            let d = to.length();
            if d < 700.0 {
                pull += to / d.max(1.0) * (gem.value.min(20) as f32 / (d + 60.0));
            }
        }
        // Yerdeki altın da insan gibi toplanır (yakındaysa)
        for (lt, l) in &loot {
            if let Loot::Coin(v) = l.0 {
                let to = lt.translation.truncate() - pos;
                let d = to.length();
                if d < 450.0 {
                    pull += to / d.max(1.0) * (v.min(20) as f32 / (d + 60.0));
                }
            }
        }
        let pull = pull.normalize_or_zero();
        // Sandık ve iksir (iksir yalnız can eksikken)
        let item = loot
            .iter()
            .filter(|(_, l)| matches!(l.0, Loot::Chest) || (matches!(l.0, Loot::Potion) && hp.cur < hp.max * 0.75))
            .map(|(lt, _)| lt.translation.truncate() - pos)
            .filter(|to| to.length() < 600.0)
            .min_by(|a, b| a.length_squared().total_cmp(&b.length_squared()))
            .map_or(Vec2::ZERO, |to| to.normalize_or_zero());
        let to_team = center - pos;
        let team = if n > 1 && to_team.length() > 220.0 { to_team.normalize_or_zero() } else { Vec2::ZERO };

        let nearest = threats
            .iter()
            .map(|e| e.pos - pos)
            .min_by(|a, b| a.length_squared().total_cmp(&b.length_squared()))
            .map_or(Vec2::ZERO, |to| to.normalize_or_zero());
        let prev = brain.dirs[id];
        let mut best = (f32::MIN, Vec2::ZERO);
        for i in 0..=DIRS {
            let d = if i == DIRS { Vec2::ZERO } else { Vec2::from_angle(i as f32 / DIRS as f32 * TAU) };
            let near = pos + d * speed * 0.25;
            let far = pos + d * speed * 0.7;
            let mut score = d.dot(pull) * 0.6 + d.dot(item) * 0.9 + d.dot(team) * 1.5 + d.dot(prev) * 0.15;
            score -= crowd(&threats, near, 0.25, comfort) + 0.6 * crowd(&threats, far, 0.7, comfort);
            if crate::bounds::clamp(far, 60.0) != far {
                score -= 2.0;
            }
            // Yakın dövüş: silahın yetiştiği ama değmeyen düşman sayısı (en fazla 8'i sayılır)
            if reach > 0.0 {
                let inside = threats
                    .iter()
                    .filter(|e| {
                        let dist = near.distance(e.pos) - e.speed * 0.25;
                        dist > e.reach + 6.0 && dist < reach + e.reach - PLAYER_RADIUS
                    })
                    .count();
                score += inside.min(8) as f32 * if melee_only { 0.3 } else { 0.1 };
                // Menzilde kimse yoksa en yakın düşmana yürü
                if melee_only && inside == 0 {
                    score += d.dot(nearest) * 0.8;
                }
            }
            // Uyarı ve yanan alanlar
            for (ht, h) in &hazards {
                let hp = ht.translation.truncate();
                for q in [near, far] {
                    let depth = h.radius + PLAYER_RADIUS - q.distance(hp);
                    if depth > 0.0 {
                        score -= (3.0 + depth / 20.0) * h.damage / 10.0;
                    }
                }
            }
            // Mermiler
            for (bt, b) in &bolts {
                let bp = bt.translation.truncate();
                if [0.15, 0.3, 0.45].iter().any(|&s| (pos + d * speed * s).distance(bp + b.vel * s) < PLAYER_RADIUS + 12.0) {
                    score -= 2.0 * b.damage / 10.0;
                }
            }
            if score > best.0 {
                best = (score, d);
            }
        }
        brain.dirs[id] = best.1;
        brain.dash[id] = crowd(&threats, pos + best.1 * speed * 0.15, 0.15, comfort) > 1.2;
        // VAMPIR_STILL=<sn>: bu andan sonra hiç kıpırdamayan oyuncu (0 = baştan).
        // Dengeli oyunda duran oyuncu kazanamamalı
        let still = std::env::var("VAMPIR_STILL").ok().and_then(|v| v.parse::<f32>().ok());
        if still.is_some_and(|at| clock.elapsed >= at) {
            brain.dirs[id] = Vec2::ZERO;
            brain.dash[id] = false;
        }
    }
}

/// Dakika başı özeti
fn report(
    clock: Res<RunClock>,
    mut brain: ResMut<BotBrain>,
    progress: Res<Progress>,
    run: Res<crate::scoreboard::RunStats>,
    players: Query<(&Player, &Health, Has<Downed>)>,
    enemies: Query<(), With<Enemy>>,
) {
    let minute = clock.minute();
    if minute <= brain.minute {
        return;
    }
    brain.minute = minute;
    for (p, hp, down) in &players {
        let s = &run.0[(p.id as usize).min(2)];
        info!(
            "DK {minute} P{} sv{} oldurme{} hasar{:.0} alinan{:.0} can{:.0} canli{} {}",
            p.id + 1,
            progress.get(p.id).level,
            s.kills,
            s.damage,
            s.taken,
            hp.cur / hp.max * 100.0,
            enemies.iter().count(),
            if down { "yerde" } else { "" }
        );
    }
}
