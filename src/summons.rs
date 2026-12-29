//! Çağırıcı'nın yaratıkları. Kendisi vurmaz, çağırdıkları vurur:
//!
//! - Ruh Kurdu: hep yanındadır, yakındaki düşmana koşup ısırır
//! - Kemik Muhafız: bir süre çevresinde dizilir, yaklaşanı biçip iter
//! - Ruh Feneri: yere dikilir, menzilindekilere ruh ateşi atar
//! - Kuzgun Sürüsü: hedefini kendi bulan kuzgunlar
//! - Ruh Ayısı: özel güç (bkz. special.rs), kısa süreliğine gelen dev ayı
//!
//! Yaratıklar düşmanlara hedef olmaz ve can taşımaz. Sahibi düşünce kaybolurlar.

use crate::chars::{CharAnim, CharSet, PlayAttack};
use crate::combat::DamageMsg;
use crate::fx::{Fx, FxArt};
use crate::items::{Inventory, WeaponSlot};
use crate::player::{Downed, Player, Stats};
use crate::rng::Rng;
use crate::sfx::{PlaySfx, Sfx};
use crate::spatial::EnemyGrid;
use crate::strips::{Art, Strips};
use crate::weapons::{Projectile, WStats, WeaponKind, spawn_projectile};
use crate::{GameEntity, GameSet};
use bevy::prelude::*;
use std::f32::consts::TAU;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MinionKind {
    Wolf = 0,
    Guard = 1,
    Bear = 2,
}

impl MinionKind {
    /// (ekrandaki boy, koşu hızı, vuruş menzili)
    fn body(self) -> (f32, f32, f32) {
        match self {
            Self::Wolf => (42.0, 265.0, 34.0),
            Self::Guard => (45.0, 205.0, 48.0),
            Self::Bear => (84.0, 215.0, 95.0),
        }
    }

    /// Vuruş animasyonunun hedefe değdiği an (sn)
    fn windup(self) -> f32 {
        match self {
            Self::Wolf => 0.14,
            Self::Guard => 0.2,
            Self::Bear => 0.36,
        }
    }

    /// Sahibinden bu kadar uzaktaki düşmana kadar koşar
    fn leash(self) -> f32 {
        match self {
            Self::Wolf => 300.0,
            Self::Guard => 125.0,
            Self::Bear => 380.0,
        }
    }
}

#[derive(Component)]
pub struct Minion {
    owner: Entity,
    id: u8,
    kind: MinionKind,
    /// Aynı türden kaçıncısı: çevredeki yeri buna göre
    slot: u32,
    of: u32,
    damage: f32,
    knock: f32,
    /// İki vuruş arası süre
    every: f32,
    area: f32,
    timer: f32,
    /// Başlamış vuruşun hedefe değmesine kalan süre (pençe inene kadar) ve yönü
    strike: Option<(f32, Vec2)>,
    life: f32,
    weapon: Option<WeaponKind>,
}

/// Yaratıkların görselleri (`MinionKind` sırasıyla)
#[derive(Resource)]
pub struct MinionArt([CharSet; 3]);

/// Yere dikilmiş ruh feneri
#[derive(Component)]
struct Lantern {
    id: u8,
    w: WStats,
    timer: f32,
    life: f32,
}

/// Hedefine kıvrılarak uçan kuzgun
#[derive(Component)]
struct Seeker;

/// Kuzgunun saniyede dönebildiği açı ve hedef aradığı uzaklık
const SEEK_TURN: f32 = 7.0;
const SEEK_RANGE: f32 = 300.0;
/// Fenerin menzili ve atış aralığı
const LANTERN_RANGE: f32 = 290.0;
const LANTERN_EVERY: f32 = 0.6;
/// Muhafızın vuruş aralığı
const GUARD_EVERY: f32 = 0.85;
/// Sahibinden bu kadar kopan yaratık yanına ışınlanır
const LOST: f32 = 620.0;
/// Ruh ayısının kalış süresi
pub const BEAR_TIME: f32 = 9.0;

/// Bu silah yaratık mı çağırıyor (weapons.rs bunları ateşlemez)
pub fn summons(kind: WeaponKind) -> bool {
    matches!(kind, WeaponKind::SpiritWolf | WeaponKind::BoneGuard | WeaponKind::SpiritLantern | WeaponKind::RavenFlock)
}

pub struct SummonsPlugin;

impl Plugin for SummonsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, |mut commands: Commands, server: Res<AssetServer>, mut layouts: ResMut<Assets<TextureAtlasLayout>>| {
            commands.insert_resource(MinionArt(crate::chars::minion_sets(&server, &mut layouts)));
        })
        .add_systems(Update, seek.in_set(GameSet::Movement))
        .add_systems(Update, (conduct, march, lanterns).chain().in_set(GameSet::Weapons));
    }
}

/// Silahın statları, Çağrı Tılsımı ve kahramanın seviye bonusu dahil
fn tuned(slot: &WeaponSlot, stats: &Stats) -> WStats {
    let mut w = slot.stats(stats);
    w.damage *= 1.0 + stats.summon;
    w.duration *= 1.0 + stats.summon * 0.6;
    w
}

/// Ruhların saydamlığı: efekt ayarına uyar ama yaratıklar hep seçilir
fn ghostly() -> f32 {
    (crate::fx::alpha() + 0.25).clamp(0.4, 0.95)
}

fn circle(commands: &mut Commands, strips: &Strips, pos: Vec2, scale: f32) {
    let (look, anchor, anim) = strips.play(Art::CallSpirit, scale);
    commands.spawn((look, anchor, anim, GameEntity, Transform::from_translation(pos.extend(4.5))));
}

/// Yaratığın sahibinin çevresindeki yeri
fn station(kind: MinionKind, slot: u32, of: u32) -> Vec2 {
    let a = (slot as f32 + 0.5) / of.max(1) as f32 * TAU;
    let r = match kind {
        MinionKind::Wolf => 58.0,
        MinionKind::Guard => 68.0,
        MinionKind::Bear => 90.0,
    };
    Vec2::from_angle(a) * r
}

#[allow(clippy::too_many_arguments)]
fn spawn_minion(commands: &mut Commands, art: &MinionArt, strips: &Strips, at: Vec2, m: Minion) {
    let big = if m.area > 1.4 { 1.35 } else { 1.0 };
    let anim = CharAnim::new(&art.0[m.kind as usize], m.kind.body().0 * big, 0.0);
    let (mut sprite, anchor) = anim.sprite();
    sprite.color = Color::WHITE.with_alpha(ghostly());
    let pos = at + station(m.kind, m.slot, m.of);
    circle(commands, strips, pos - Vec2::new(0.0, 14.0), if m.kind == MinionKind::Bear { 3.0 } else { 1.4 });
    commands.spawn((m, GameEntity, sprite, anchor, anim, Transform::from_translation(pos.extend(6.0))));
}

/// Özel güç: dev ruh ayısı
pub fn call_bear(commands: &mut Commands, art: &MinionArt, strips: &Strips, owner: Entity, id: u8, at: Vec2, damage: f32) {
    let m = Minion { owner, id, kind: MinionKind::Bear, slot: 0, of: 1, damage, knock: 260.0, every: 0.75, area: 1.0, timer: 0.3, strike: None, life: BEAR_TIME, weapon: None };
    spawn_minion(commands, art, strips, at, m);
}

/// Çağrı silahlarının zamanlayıcıları: eksik kurdu tamamlar, muhafız, fener ve kuzgun çıkarır
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn conduct(
    mut commands: Commands,
    time: Res<Time>,
    (art, strips): (Res<MinionArt>, Res<Strips>),
    grid: Res<EnemyGrid>,
    view: Res<crate::player::View>,
    mut rng: ResMut<Rng>,
    mut players: Query<(Entity, &Player, &Transform, &Stats, &mut Inventory), Without<Downed>>,
    mut minions: Query<(Entity, &mut Minion)>,
    mut sfx: MessageWriter<PlaySfx>,
) {
    let dt = time.delta_secs();
    for (owner, p, t, stats, mut inv) in &mut players {
        let ppos = t.translation.truncate();
        for slot in inv.weapons.iter_mut().filter(|s| summons(s.kind)) {
            let w = tuned(slot, stats);
            slot.timer -= dt;
            match slot.kind {
                WeaponKind::SpiritWolf => {
                    // Kurtlar kalıcıdır: seviye atlayınca var olanlar da güçlenir
                    let mut have = 0;
                    for (e, mut m) in &mut minions {
                        if m.owner != owner || m.kind != MinionKind::Wolf {
                            continue;
                        }
                        // Dal seçilince sürü baştan çağrılır (Alfa daha iri çizilir)
                        if have >= w.amount || (m.area > 1.4) != (w.area > 1.4) {
                            commands.entity(e).despawn();
                            continue;
                        }
                        (m.slot, m.of) = (have, w.amount);
                        (m.damage, m.knock, m.every, m.area) = (w.damage, w.knockback, w.cooldown, w.area);
                        have += 1;
                    }
                    for i in have..w.amount {
                        let m = Minion { owner, id: p.id, kind: MinionKind::Wolf, slot: i, of: w.amount, damage: w.damage, knock: w.knockback, every: w.cooldown, area: w.area, timer: 0.2, strike: None, life: f32::INFINITY, weapon: Some(slot.kind) };
                        spawn_minion(&mut commands, &art, &strips, ppos, m);
                    }
                }
                WeaponKind::BoneGuard if slot.timer <= 0.0 => {
                    slot.timer = w.cooldown;
                    // Süre uzayınca iki nöbet üst üste binebilir, üçüncüsü binmez
                    let live = minions.iter().filter(|(_, m)| m.owner == owner && m.kind == MinionKind::Guard).count() as u32;
                    if live > w.amount {
                        continue;
                    }
                    for i in 0..w.amount {
                        let m = Minion { owner, id: p.id, kind: MinionKind::Guard, slot: i, of: w.amount, damage: w.damage, knock: w.knockback, every: GUARD_EVERY, area: w.area, timer: 0.35, strike: None, life: w.duration, weapon: Some(slot.kind) };
                        spawn_minion(&mut commands, &art, &strips, ppos, m);
                    }
                    sfx.write(PlaySfx(Sfx::Orbit));
                }
                WeaponKind::SpiritLantern if slot.timer <= 0.0 => {
                    slot.timer = w.cooldown;
                    for i in 0..w.amount {
                        let off = if i == 0 { Vec2::new(0.0, 10.0) } else { rng.unit_vec() * rng.range(70.0, 130.0) };
                        let at = crate::bounds::clamp(ppos + off, 20.0);
                        circle(&mut commands, &strips, at - Vec2::new(0.0, 4.0), 1.4);
                        commands.spawn((
                            Lantern { id: p.id, w, timer: 0.3 + i as f32 * 0.15, life: w.duration },
                            GameEntity,
                            strips.play(Art::Lantern, 1.9),
                            Transform::from_translation(at.extend(4.8)),
                        ));
                    }
                    sfx.write(PlaySfx(Sfx::Flask));
                }
                WeaponKind::RavenFlock if slot.timer <= 0.0 => {
                    let mut near = Vec::new();
                    grid.query(ppos, 480.0, |o| {
                        if view.shows(o.pos) {
                            near.push(o.pos);
                        }
                    });
                    if near.is_empty() {
                        slot.timer = 0.2;
                        continue;
                    }
                    slot.timer = w.cooldown;
                    for i in 0..w.amount {
                        // Yelpaze gibi dağılır, sonra her biri kendi hedefine döner
                        let aim = (near[rng.index(near.len())] - ppos).to_angle() + (i as f32 - (w.amount as f32 - 1.0) * 0.5) * 0.45;
                        let (look, anchor, anim) = strips.play(Art::Raven, 1.8);
                        let id = spawn_projectile(&mut commands, ppos, Vec2::from_angle(aim), &w, 14.0, look, 0.0, p.id, slot.kind);
                        commands.entity(id).insert((anchor, anim, Seeker));
                    }
                    sfx.write(PlaySfx(Sfx::Boomerang));
                }
                _ => {}
            }
        }
    }
}

/// Yaratıkların koşması ve vurması
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn march(
    mut commands: Commands,
    time: Res<Time>,
    clock: Res<crate::RunClock>,
    grid: Res<EnemyGrid>,
    view: Res<crate::player::View>,
    owners: Query<&Transform, (With<Player>, Without<Downed>, Without<Minion>)>,
    mut q: Query<(Entity, &mut Minion, &mut Transform, &mut Sprite, &CharAnim)>,
    corpses: crate::chars::CorpseQuery,
    mut dmg: MessageWriter<DamageMsg>,
) {
    let dt = time.delta_secs();
    let mut corpse_count = corpses.iter().count();
    // Bir düşmana bir yaratık: sürü dağılarak saldırır
    let mut claimed: Vec<Entity> = Vec::new();
    for (e, mut m, mut t, mut sprite, anim) in &mut q {
        m.life -= dt;
        m.timer -= dt;
        let home = owners.get(m.owner).map(|t| t.translation.truncate());
        if m.life <= 0.0 || home.is_err() {
            crate::chars::spawn_corpse(&mut commands, anim, &t, corpse_count);
            corpse_count += 1;
            commands.entity(e).despawn();
            continue;
        }
        let home = home.unwrap_or_default();
        let (_, speed, reach) = m.kind.body();
        let reach = reach * m.area;
        // Son yarım saniyede solar
        sprite.color = Color::WHITE.with_alpha(ghostly() * (m.life * 2.0).min(1.0));

        let pos = t.translation.truncate();
        // Başlamış vuruş: yerinde durur, süre dolunca hedefin çevresine de değer
        if let Some((left, dir)) = m.strike {
            if left > dt {
                m.strike = Some((left - dt, dir));
                continue;
            }
            m.strike = None;
            let center = pos + dir * reach * 0.6;
            grid.query(center, reach, |o| {
                if o.pos.distance_squared(center) < (reach * 0.8 + o.radius).powi(2) {
                    let knock = (o.pos - home).normalize_or(dir) * m.knock;
                    dmg.write(DamageMsg { target: o.entity, amount: m.damage, knock, by: m.id, weapon: m.weapon });
                }
            });
        }
        if pos.distance(home) > LOST {
            t.translation = (home + station(m.kind, m.slot, m.of)).extend(6.0);
            continue;
        }

        let leash = m.kind.leash();
        let mut best: Option<(f32, Entity, Vec2, f32)> = None;
        grid.query(home, leash, |o| {
            if o.pos.distance_squared(home) > leash * leash || !view.shows(o.pos) {
                return;
            }
            let score = o.pos.distance(pos) - o.radius + if claimed.contains(&o.entity) { 140.0 } else { 0.0 };
            if best.is_none_or(|b| score < b.0) {
                best = Some((score, o.entity, o.pos, o.radius));
            }
        });

        let Some((_, target, at, radius)) = best else {
            // Hedef yok: yerine döner; kurtlar sahibinin çevresinde ağır ağır dolanır
            let sway = if m.kind == MinionKind::Wolf { clock.elapsed * 0.35 } else { 0.0 };
            let spot = home + Vec2::from_angle(sway).rotate(station(m.kind, m.slot, m.of));
            let to = spot - pos;
            if to.length() > 14.0 {
                t.translation += (to.normalize() * (speed * (to.length() / 60.0).clamp(0.35, 1.0)) * dt).extend(0.0);
            }
            continue;
        };
        claimed.push(target);
        let to = at - pos;
        let dir = to.normalize_or(Vec2::X);
        if to.length() > reach * 0.75 + radius {
            t.translation += (dir * speed * dt).extend(0.0);
            continue;
        }
        if m.timer > 0.0 {
            continue;
        }
        m.timer = m.every;
        m.strike = Some((m.kind.windup(), dir));
        commands.entity(e).insert(PlayAttack(dir));
    }
}

fn lanterns(
    mut commands: Commands,
    time: Res<Time>,
    grid: Res<EnemyGrid>,
    view: Res<crate::player::View>,
    fx: Res<FxArt>,
    mut q: Query<(Entity, &mut Lantern, &Transform, &mut Sprite)>,
) {
    let dt = time.delta_secs();
    for (e, mut l, t, mut sprite) in &mut q {
        l.life -= dt;
        l.timer -= dt;
        if l.life <= 0.0 {
            commands.entity(e).despawn();
            continue;
        }
        sprite.color.set_alpha(ghostly() * (l.life * 2.0).min(1.0));
        if l.timer > 0.0 {
            continue;
        }
        // Alevin hizasından ateş eder
        let from = t.translation.truncate() + Vec2::new(0.0, 40.0);
        let range = LANTERN_RANGE * l.w.area.min(1.5);
        let mut best: Option<(f32, Vec2)> = None;
        grid.query(from, range, |o| {
            let d = o.pos.distance(from);
            if d < range && view.shows(o.pos) && best.is_none_or(|b| d < b.0) {
                best = Some((d, o.pos));
            }
        });
        let Some((_, at)) = best else {
            l.timer = 0.15;
            continue;
        };
        l.timer = LANTERN_EVERY;
        let mut w = l.w;
        (w.duration, w.area) = (1.1, 1.0);
        let ((look, anchor), anim) = fx.sprite(Fx::Spirit, 1.0);
        let id = spawn_projectile(&mut commands, from, (at - from).normalize_or(Vec2::X), &w, 11.0, look, 0.0, l.id, WeaponKind::SpiritLantern);
        commands.entity(id).insert((anchor, anim));
    }
}

fn seek(time: Res<Time>, grid: Res<EnemyGrid>, view: Res<crate::player::View>, mut q: Query<(&mut Projectile, &mut Transform, &mut Sprite), With<Seeker>>) {
    let dt = time.delta_secs();
    for (mut p, mut t, mut sprite) in &mut q {
        let pos = t.translation.truncate();
        let mut best: Option<(f32, Vec2)> = None;
        grid.query(pos, SEEK_RANGE, |o| {
            let d = o.pos.distance_squared(pos);
            if d < SEEK_RANGE * SEEK_RANGE && !p.hits.contains(&o.entity) && view.shows(o.pos) && best.is_none_or(|b| d < b.0) {
                best = Some((d, o.pos));
            }
        });
        if let Some((_, at)) = best {
            let turn = p.vel.angle_to(at - pos).clamp(-SEEK_TURN * dt, SEEK_TURN * dt);
            p.vel = Vec2::from_angle(turn).rotate(p.vel);
        }
        t.rotation = Quat::from_rotation_z(p.vel.to_angle());
        // Sola uçarken sırtüstü görünmesin
        sprite.flip_y = p.vel.x < 0.0;
    }
}
