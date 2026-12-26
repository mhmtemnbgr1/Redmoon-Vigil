//! Kahramanlara özel silahların davranışları: Avcı'nın kapanı, Büyücü'nün don halkası,
//! Şövalye'nin kılıcı ve deprem yarığı, Rahip'in güneş sütunu.
//! (Sihirli ok, kalkan, mızrak gibi mermi atan silahlar weapons.rs'tedir.)

use crate::combat::DamageMsg;
use crate::enemy::{Boss, Enemy, HitFlash};
use crate::spatial::EnemyGrid;
use crate::strips::{Art, Strips};
use crate::weapons::{WStats, WeaponKind};
use crate::{GameEntity, GameSet};
use bevy::prelude::*;

/// Kılıcın menzili (alan çarpanıyla büyür)
pub const SWORD_RANGE: f32 = 95.0;
/// Don halkasının yarıçapı
pub const FROST_RADIUS: f32 = 120.0;
/// Kılıç darbesinin yarı açısı (radyan)
const SWORD_HALF_ARC: f32 = 1.35;
/// Don halkasının yavaşlatma süresi
const CHILL_TIME: f32 = 1.5;
/// Deprem yarığı: adım sayısı, adımlar arası mesafe ve süre
const QUAKE_STEPS: u32 = 5;
const QUAKE_GAP: f32 = 48.0;
const QUAKE_DELAY: f32 = 0.08;
const TRAP_RADIUS: f32 = 50.0;
/// Kapan kurulana kadar geçen süre
const TRAP_ARM: f32 = 0.45;

/// Yavaşlamış düşman: kalan süre ve hız çarpanı (0 = kapana kıstırıldı). Bosslar etkilenmez.
#[derive(Component)]
pub struct Chill {
    pub t: f32,
    pub slow: f32,
}

#[derive(Component)]
pub struct Trap {
    pub owner: u8,
    damage: f32,
    radius: f32,
    knockback: f32,
    life: f32,
    arm: f32,
    /// Kapandıysa ekranda kalacağı süre
    snapped: Option<f32>,
}

/// Sırası gelince patlayan deprem adımı
#[derive(Component)]
struct QuakeStep {
    delay: f32,
    radius: f32,
    damage: f32,
    knock: Vec2,
    owner: u8,
    size: f32,
}

/// `radius` içindeki her düşman için hasar mesajı yazar ve vurulanları döndürür
fn strike(
    grid: &EnemyGrid,
    dmg: &mut MessageWriter<DamageMsg>,
    center: Vec2,
    radius: f32,
    amount: f32,
    knockback: f32,
    by: u8,
    weapon: WeaponKind,
) -> Vec<Entity> {
    let mut hit = Vec::new();
    grid.query(center, radius, |o| {
        if o.pos.distance_squared(center) < (radius + o.radius).powi(2) {
            let knock = (o.pos - center).normalize_or_zero() * knockback;
            dmg.write(DamageMsg { target: o.entity, amount, knock, by, weapon: Some(weapon) });
            hit.push(o.entity);
        }
    });
    hit
}

/// Yerde en fazla bu kadar kapan durur, adet ne kadar yükselirse yükselsin
const TRAP_LIMIT: u32 = 6;
/// Tek seferde en fazla bu kadar kapan kurulur
const TRAP_BATCH: u32 = 2;

/// Bu atışta kaç kapan kurulacağı ve hasar çarpanı. Adet yerdeki sınırı artırır (3'ten 6'ya);
/// tek seferde ikiden fazlası kapan yerine hasar olur, ekran kapanla dolmasın.
/// `field`: Kapan Tarlası dalı (3 kapan fazla durur, tek seferde bir fazla kurulur)
pub fn trap_batch(amount: u32, placed: u32, field: bool) -> (u32, f32) {
    let (extra, batch) = if field { (3, TRAP_BATCH + 1) } else { (0, TRAP_BATCH) };
    let limit = (amount + 2).min(TRAP_LIMIT) + extra;
    let count = (amount + field as u32).min(batch).min(limit.saturating_sub(placed));
    (count, 1.0 + 0.2 * amount.saturating_sub(TRAP_BATCH) as f32)
}

pub fn place_trap(commands: &mut Commands, strips: &Strips, owner: u8, pos: Vec2, w: &WStats) {
    commands.spawn((
        Trap {
            owner,
            damage: w.damage,
            radius: TRAP_RADIUS * w.area,
            knockback: w.knockback,
            life: w.duration,
            arm: TRAP_ARM,
            snapped: None,
        },
        GameEntity,
        strips.frame(Art::Trap, 0, 1.8),
        Transform::from_translation(pos.extend(1.5)),
    ));
}

pub fn frost_nova(
    commands: &mut Commands,
    strips: &Strips,
    grid: &EnemyGrid,
    dmg: &mut MessageWriter<DamageMsg>,
    owner: u8,
    center: Vec2,
    w: &WStats,
) {
    let radius = FROST_RADIUS * w.area;
    for target in strike(grid, dmg, center, radius, w.damage, w.knockback, owner, WeaponKind::Frost) {
        // Donduran Buz dalı: neredeyse yerine çakar
        let (t, slow) = if w.branch == 1 { (CHILL_TIME * 1.6, 0.15) } else { (CHILL_TIME, 0.65) };
        commands.entity(target).try_insert(Chill { t, slow });
    }
    commands.spawn((
        strips.play(Art::Frost, radius / 55.0),
        GameEntity,
        Transform::from_translation(center.extend(9.2)),
    ));
}

#[allow(clippy::too_many_arguments)]
pub fn sword_slash(
    commands: &mut Commands,
    strips: &Strips,
    grid: &EnemyGrid,
    dmg: &mut MessageWriter<DamageMsg>,
    owner: u8,
    pos: Vec2,
    dir: Vec2,
    w: &WStats,
) {
    let range = SWORD_RANGE * w.area;
    // Adet kadar yöne sırayla savurur: ön, arka, yanlar
    for i in 0..w.amount.min(4) {
        let d = Vec2::from_angle(dir.to_angle() + [0.0, 1.0, 0.5, -0.5][i as usize] * std::f32::consts::PI);
        grid.query(pos, range, |o| {
            let to = o.pos - pos;
            let near = to.length() < 32.0 + o.radius;
            if to.length_squared() < (range + o.radius).powi(2) && (near || d.angle_to(to).abs() < SWORD_HALF_ARC) {
                let knock = to.normalize_or(d) * w.knockback;
                dmg.write(DamageMsg { target: o.entity, amount: w.damage, knock, by: owner, weapon: Some(WeaponKind::Sword) });
            }
        });
        commands.spawn((
            strips.play(Art::Sword, range / 27.0),
            GameEntity,
            Transform::from_translation(pos.extend(9.3)).with_rotation(Quat::from_rotation_z(d.to_angle())),
        ));
    }
}

/// `aim` yönünde (adet kadar kola ayrılan) yer yarığı
pub fn quake(commands: &mut Commands, owner: u8, pos: Vec2, aim: Vec2, w: &WStats) {
    let n = w.amount as f32;
    for i in 0..w.amount {
        let dir = Vec2::from_angle(aim.to_angle() + (i as f32 - (n - 1.0) * 0.5) * 0.8);
        for step in 0..QUAKE_STEPS {
            commands.spawn((
                QuakeStep {
                    delay: step as f32 * QUAKE_DELAY,
                    radius: 36.0 * w.area,
                    damage: w.damage,
                    knock: dir * w.knockback,
                    owner,
                    size: 2.4 * w.area,
                },
                GameEntity,
                Transform::from_translation((pos + dir * (45.0 + step as f32 * QUAKE_GAP)).extend(8.0)),
                Visibility::default(),
            ));
        }
    }
}

pub fn smite(
    commands: &mut Commands,
    strips: &Strips,
    grid: &EnemyGrid,
    dmg: &mut MessageWriter<DamageMsg>,
    owner: u8,
    target: Vec2,
    w: &WStats,
) {
    strike(grid, dmg, target, 42.0 * w.area, w.damage, w.knockback, owner, WeaponKind::Smite);
    commands.spawn((
        strips.play(Art::Pillar, 3.0 * w.area),
        GameEntity,
        Transform::from_translation(target.extend(9.6)),
    ));
}

pub struct ArsenalPlugin;

impl Plugin for ArsenalPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (traps, quakes).in_set(GameSet::Weapons))
            .add_systems(Update, chill.in_set(GameSet::Pickup));
    }
}

fn traps(
    mut commands: Commands,
    time: Res<Time>,
    grid: Res<EnemyGrid>,
    strips: Res<Strips>,
    mut dmg: MessageWriter<DamageMsg>,
    mut q: Query<(Entity, &mut Trap, &Transform, &mut Sprite)>,
) {
    let dt = time.delta_secs();
    for (e, mut trap, t, mut sprite) in &mut q {
        if let Some(left) = trap.snapped {
            if left <= 0.0 {
                commands.entity(e).despawn();
            } else {
                sprite.color = Color::WHITE.with_alpha((left / 0.3).min(1.0) * crate::fx::alpha());
                trap.snapped = Some(left - dt);
            }
            continue;
        }
        trap.life -= dt;
        trap.arm -= dt;
        if trap.life <= 0.0 {
            commands.entity(e).despawn();
            continue;
        }
        if trap.arm > 0.0 {
            continue;
        }
        let pos = t.translation.truncate();
        let mut stepped = false;
        grid.query(pos, 14.0, |o| stepped |= o.pos.distance_squared(pos) < (14.0 + o.radius).powi(2));
        if !stepped {
            continue;
        }
        // Kapandı: çevredekilere vurur ve bir süre yerinde tutar
        for target in strike(&grid, &mut dmg, pos, trap.radius, trap.damage, trap.knockback * 0.2, trap.owner, WeaponKind::Trap) {
            commands.entity(target).try_insert(Chill { t: 1.0, slow: 0.0 });
        }
        trap.snapped = Some(0.5);
        *sprite = strips.frame(Art::Trap, 1, 1.8 * (trap.radius / TRAP_RADIUS)).0;
        commands.spawn((
            strips.play(Art::Quake, 2.0),
            GameEntity,
            Transform::from_translation(pos.extend(1.6)),
        ));
    }
}

fn quakes(
    mut commands: Commands,
    time: Res<Time>,
    grid: Res<EnemyGrid>,
    strips: Res<Strips>,
    mut dmg: MessageWriter<DamageMsg>,
    mut q: Query<(Entity, &mut QuakeStep, &Transform)>,
) {
    for (e, mut step, t) in &mut q {
        step.delay -= time.delta_secs();
        if step.delay > 0.0 {
            continue;
        }
        let pos = t.translation.truncate();
        let knock = step.knock;
        grid.query(pos, step.radius, |o| {
            if o.pos.distance_squared(pos) < (step.radius + o.radius).powi(2) {
                dmg.write(DamageMsg { target: o.entity, amount: step.damage, knock, by: step.owner, weapon: Some(WeaponKind::Quake) });
            }
        });
        commands.spawn((strips.play(Art::Quake, step.size), GameEntity, Transform::from_translation(pos.extend(8.0))));
        commands.entity(e).despawn();
    }
}

/// Üşüyen düşman mavileşir; süre bitince eski rengine döner (yavaşlama enemy::move_enemies'te)
fn chill(
    mut commands: Commands,
    time: Res<Time>,
    mut q: Query<(Entity, &mut Chill, &mut Sprite, &Enemy, Has<HitFlash>, Has<Boss>)>,
) {
    for (e, mut c, mut sprite, enemy, flashing, boss) in &mut q {
        c.t -= time.delta_secs();
        if c.t <= 0.0 {
            sprite.color = enemy.base_color;
            commands.entity(e).remove::<Chill>();
        } else if !flashing && !boss {
            sprite.color = Color::srgb(0.55, 0.8, 1.0).with_alpha(enemy.base_color.alpha());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn traps_on_the_ground_stay_limited() {
        for amount in 1..=8 {
            let mut placed = 0;
            for _ in 0..20 {
                placed += trap_batch(amount, placed, false).0;
            }
            assert_eq!(placed, (amount + 2).min(TRAP_LIMIT));
        }
        assert_eq!(trap_batch(1, 0, false), (1, 1.0));
        assert_eq!(trap_batch(5, 0, false).0, TRAP_BATCH);
    }
}
