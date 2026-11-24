//! Silahlar. Her silah bir *arketip* (davranış) + seviye tablosu (veri).
//! Rapor bölüm 4.

use crate::combat::DamageMsg;
use crate::enemy::Enemy;
use crate::items::{Inventory, PassiveKind, WeaponSlot};
use crate::player::{Downed, Player, PlayerState, Stats};
use crate::spatial::EnemyGrid;
use crate::sprites::{Art, Cell};
use crate::{GameEntity, GameSet, GameState};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_4, TAU};

pub const WEAPON_MAX_LEVEL: u8 = 8;
/// Otomatik nişan menzili (ekranın yarısından biraz fazla)
const AIM_RANGE: f32 = 650.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WeaponKind {
    /// En yakın düşmana mermi
    MagicBolt,
    /// Bakış yönüne hızlı bıçaklar
    Knife,
    /// Oyuncu etrafında hasar alanı
    Aura,
    /// Oyuncunun etrafında dönen kalkanlar
    Orbit,
}

pub const ALL_WEAPONS: [WeaponKind; 4] =
    [WeaponKind::MagicBolt, WeaponKind::Knife, WeaponKind::Aura, WeaponKind::Orbit];

/// Seviye başına bonus türleri.
#[derive(Clone, Copy)]
pub enum Bonus {
    Damage(f32),
    Cooldown(f32),
    Amount(u32),
    Pierce(i32),
    Area(f32),
    Speed(f32),
}

impl Bonus {
    pub fn describe(self) -> String {
        match self {
            Bonus::Damage(v) => format!("+{v} {}", crate::lang::t("hasar", "damage")),
            Bonus::Cooldown(v) => format!("-{v}{}", crate::lang::t(" sn bekleme", "s cooldown")),
            Bonus::Amount(v) => format!("+{v} {}", crate::lang::t("adet", "projectile")),
            Bonus::Pierce(v) => format!("+{v} {}", crate::lang::t("delme", "pierce")),
            Bonus::Area(v) => if crate::lang::en() { format!("+{}% area", (v * 100.0) as i32) } else { format!("+%{} alan", (v * 100.0) as i32) },
            Bonus::Speed(v) => if crate::lang::en() { format!("+{}% speed", (v * 100.0) as i32) } else { format!("+%{} hız", (v * 100.0) as i32) },
        }
    }
}

/// Hesaplanmış silah değerleri (oyuncu statları dahil).
#[derive(Clone, Copy)]
pub struct WStats {
    pub damage: f32,
    pub cooldown: f32,
    pub amount: u32,
    pub pierce: i32,
    pub speed: f32,
    pub duration: f32,
    pub area: f32,
    pub knockback: f32,
}

impl WeaponKind {
    pub fn name(self) -> &'static str {
        match self {
            Self::MagicBolt => crate::lang::tx("Sihirli Ok"),
            Self::Knife => crate::lang::tx("Fırlatma Bıçağı"),
            Self::Aura => crate::lang::tx("Kutsal Hale"),
            Self::Orbit => crate::lang::tx("Dönen Baltalar"),
        }
    }

    pub fn desc(self) -> &'static str {
        match self {
            Self::MagicBolt => crate::lang::tx("En yakın düşmana sihirli mermi atar"),
            Self::Knife => crate::lang::tx("Baktığın yöne hızlı bıçaklar fırlatır"),
            Self::Aura => crate::lang::tx("Etrafındaki düşmanlara sürekli hasar verir"),
            Self::Orbit => crate::lang::tx("Etrafında dönen baltalar düşmanları biçer"),
        }
    }

    fn base(self) -> WStats {
        match self {
            Self::MagicBolt => WStats { damage: 10.0, cooldown: 1.0, amount: 1, pierce: 1, speed: 450.0, duration: 2.0, area: 1.0, knockback: 120.0 },
            Self::Knife => WStats { damage: 8.0, cooldown: 0.8, amount: 1, pierce: 1, speed: 650.0, duration: 1.5, area: 1.0, knockback: 60.0 },
            // Aura: cooldown = hasar tik aralığı, area = yarıçap çarpanı (taban 60px)
            Self::Aura => WStats { damage: 4.5, cooldown: 1.1, amount: 0, pierce: 0, speed: 0.0, duration: 0.0, area: 1.0, knockback: 40.0 },
            // Orbit: speed = dönüş hızı (rad/sn), cooldown = aynı düşmana tekrar vurma süresi
            Self::Orbit => WStats { damage: 14.0, cooldown: 0.5, amount: 2, pierce: 0, speed: 3.5, duration: 0.0, area: 1.0, knockback: 200.0 },
        }
    }

    /// levels()[i] = seviye (i+2)'ye geçerken alınan bonuslar.
    pub fn levels(self) -> &'static [&'static [Bonus]] {
        use Bonus::*;
        match self {
            Self::MagicBolt => &[&[Amount(1)], &[Cooldown(0.2)], &[Amount(1)], &[Damage(10.0)], &[Amount(1)], &[Pierce(1)], &[Damage(10.0)]],
            Self::Knife => &[&[Amount(1)], &[Amount(1), Damage(5.0)], &[Amount(1)], &[Pierce(1)], &[Amount(1)], &[Amount(1), Damage(5.0)], &[Pierce(1)]],
            Self::Aura => &[&[Area(0.2), Damage(1.0)], &[Cooldown(0.1), Damage(0.5)], &[Area(0.15), Damage(0.5)], &[Cooldown(0.1), Damage(1.0)], &[Area(0.15), Damage(0.5)], &[Cooldown(0.1), Damage(0.5)], &[Area(0.15), Damage(1.0)]],
            Self::Orbit => &[&[Amount(1)], &[Speed(0.3)], &[Damage(10.0)], &[Amount(1)], &[Area(0.25)], &[Speed(0.3)], &[Amount(1), Damage(10.0)]],
        }
    }

    pub fn level_desc(self, next_level: u8) -> String {
        if next_level <= 1 {
            return self.desc().to_string();
        }
        self.levels()[(next_level - 2) as usize]
            .iter()
            .map(|b| b.describe())
            .collect::<Vec<_>>()
            .join(", ")
    }

    pub fn stats(self, level: u8, evolved: bool, p: &Stats) -> WStats {
        let mut s = self.base();
        let mut speed_mult = 1.0;
        for bonuses in self.levels().iter().take(level.saturating_sub(1) as usize) {
            for b in bonuses.iter() {
                match *b {
                    Bonus::Damage(v) => s.damage += v,
                    Bonus::Cooldown(v) => s.cooldown -= v,
                    Bonus::Amount(v) => s.amount += v,
                    Bonus::Pierce(v) => s.pierce += v,
                    Bonus::Area(v) => s.area += v,
                    Bonus::Speed(v) => speed_mult += v,
                }
            }
        }
        if evolved {
            // Evrim: belirgin şekilde güçlü bir sürüm
            s.damage *= 1.6;
            s.cooldown *= 0.7;
            s.area *= 1.25;
            s.pierce += 3;
            if s.amount > 0 {
                s.amount += 2;
            }
            speed_mult += 0.2;
        }
        s.speed *= speed_mult * (1.0 + p.speed);
        s.damage *= 1.0 + p.might;
        s.cooldown *= (1.0 - p.cooldown).max(0.1);
        s.area *= 1.0 + p.area;
        s.duration *= 1.0 + p.duration;
        if s.amount > 0 {
            s.amount += p.amount;
        }
        s
    }
}

/// Silah evrimi: maksimum seviyedeki silah + bu pasif varken sandık açılınca dönüşür.
pub struct Evolution {
    pub weapon: WeaponKind,
    pub passive: PassiveKind,
    pub name: &'static str,
}

pub const EVOLUTIONS: [Evolution; 4] = [
    Evolution { weapon: WeaponKind::MagicBolt, passive: PassiveKind::Growth, name: "Arkan Fırtına" },
    Evolution { weapon: WeaponKind::Knife, passive: PassiveKind::MoveSpeed, name: "Hançer Kasırgası" },
    Evolution { weapon: WeaponKind::Aura, passive: PassiveKind::Recovery, name: "Kutsal Ateş" },
    Evolution { weapon: WeaponKind::Orbit, passive: PassiveKind::Armor, name: "Ölüm Çarkı" },
];

impl WeaponSlot {
    pub fn stats(&self, p: &Stats) -> WStats {
        self.kind.stats(self.level, self.evolved, p)
    }

    /// Ekranda gösterilecek ad (evrildiyse evrim adı)
    pub fn display_name(&self) -> &'static str {
        if self.evolved {
            EVOLUTIONS.iter().find(|e| e.weapon == self.kind).map(|e| crate::lang::tx(e.name)).unwrap_or(self.kind.name())
        } else {
            self.kind.name()
        }
    }
}

/// Bu envanterde evrime hazır bir silah varsa onu evirir ve evrimin adını döndürür.
pub fn try_evolve(inv: &mut Inventory) -> Option<&'static str> {
    for evo in &EVOLUTIONS {
        let has_passive = inv.passives.iter().any(|(k, _)| *k == evo.passive);
        if let Some(slot) = inv.weapons.iter_mut().find(|w| w.kind == evo.weapon) {
            if has_passive && !slot.evolved && slot.level >= WEAPON_MAX_LEVEL {
                slot.evolved = true;
                return Some(crate::lang::tx(evo.name));
            }
        }
    }
    None
}

#[derive(Component)]
pub struct Projectile {
    pub vel: Vec2,
    pub damage: f32,
    pub pierce: i32,
    pub life: f32,
    pub radius: f32,
    pub knockback: f32,
    pub hits: Vec<Entity>,
    /// Atan oyuncu ve silah (istatistik için)
    pub owner: u8,
    pub weapon: WeaponKind,
}

/// Bir oyuncunun hale görseli: dolgu daire (+ çocuğu altın çember)
#[derive(Component)]
struct AuraVisual {
    owner: Entity,
    fill: Handle<ColorMaterial>,
    ring: Handle<ColorMaterial>,
}

#[derive(Component)]
struct OrbitBlade {
    owner: Entity,
    index: u32,
    /// (düşman, kalan bekleme) — aynı düşmana çok sık vurmamak için
    hits: Vec<(Entity, f32)>,
}

pub struct WeaponsPlugin;

impl Plugin for WeaponsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, |mut commands: Commands, server: Res<AssetServer>| {
                commands.insert_resource(WeaponArt {
                    dagger: Art::load(Cell::still("Items/ShortWep", 0, 0), &server),
                    axe: Art::load(Cell::still("Items/MedWep", 0, 1), &server),
                });
            })
            .add_systems(Update, move_projectiles.in_set(GameSet::Movement))
            .add_systems(Update, (fire_weapons, aura, orbit).in_set(GameSet::Weapons))
            .add_systems(Update, projectile_hits.in_set(GameSet::Collision));
    }
}


/// Silah görselleri (DawnLike)
#[derive(Resource)]
struct WeaponArt {
    /// Ucu sol üste (135°) bakan hançer
    dagger: Art,
    /// Balta (dönen silah)
    axe: Art,
}

/// `look` mermi görseli; `rot_offset` görsel sağa bakmıyorsa düzeltme açısı.
#[allow(clippy::too_many_arguments)]
fn spawn_projectile(
    commands: &mut Commands,
    pos: Vec2,
    dir: Vec2,
    w: &WStats,
    radius: f32,
    look: Sprite,
    rot_offset: f32,
    owner: u8,
    weapon: WeaponKind,
) -> Entity {
    commands.spawn((
        Projectile {
            vel: dir * w.speed,
            damage: w.damage,
            pierce: w.pierce,
            life: w.duration,
            radius: radius * w.area,
            knockback: w.knockback,
            hits: Vec::new(),
            owner,
            weapon,
        },
        GameEntity,
        look,
        Transform::from_translation(pos.extend(8.0))
            .with_rotation(Quat::from_rotation_z(dir.to_angle() + rot_offset))
            .with_scale(Vec3::splat(w.area)),
    ))
    .id()
}

/// Mermi atan silahların zamanlayıcıları.
fn fire_weapons(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<WeaponArt>,
    mut players: Query<(&Player, &Transform, &Stats, &PlayerState, &mut Inventory), Without<Downed>>,
    enemies: Query<&Transform, (With<Enemy>, Without<Player>)>,
    fx: Res<crate::fx::FxArt>,
) {
    let dt = time.delta_secs();
    for (who, p, stats, state, mut inv) in &mut players {
    let pid = who.id;
    let ppos = p.translation.truncate();

    // Menzildeki düşmanlar, yakından uzağa (gerekirse bir kez hesaplanır)
    let mut targets: Option<Vec<Vec2>> = None;
    let mut nearest = |n: usize| -> Vec<Vec2> {
        let list = targets.get_or_insert_with(|| {
            let mut v: Vec<(f32, Vec2)> = enemies
                .iter()
                .map(|t| {
                    let ep = t.translation.truncate();
                    (ep.distance_squared(ppos), ep)
                })
                .filter(|(d, _)| *d < AIM_RANGE * AIM_RANGE)
                .collect();
            v.sort_by(|a, b| a.0.total_cmp(&b.0));
            v.into_iter().map(|(_, p)| p).collect()
        });
        list.iter().take(n).copied().collect()
    };

    for slot in inv.weapons.iter_mut() {
        if !matches!(slot.kind, WeaponKind::MagicBolt | WeaponKind::Knife) {
            continue;
        }
        slot.timer -= dt;
        if slot.timer > 0.0 {
            continue;
        }
        let w = slot.stats(stats);
        slot.timer = w.cooldown;

        match slot.kind {
            WeaponKind::MagicBolt => {
                // Her mermi sıradaki en yakın düşmana: kalabalığa dağılarak vurur
                let targets = nearest(w.amount as usize);
                if targets.is_empty() {
                    slot.timer = 0.1; // hedef yoksa kısa süre sonra tekrar dene
                    continue;
                }
                for i in 0..w.amount as usize {
                    let target = targets[i % targets.len()];
                    let dir = (target - ppos).normalize_or(Vec2::X);
                    let (bolt, anim, rot, _) = fx.sprite(crate::fx::Fx::MagicBolt, 1.0);
                    let id = spawn_projectile(&mut commands, ppos, dir, &w, 10.0, bolt, rot, pid, WeaponKind::MagicBolt);
                    commands.entity(id).insert(anim);
                }
            }
            WeaponKind::Knife => {
                // En yakın düşmana nişan al; menzilde düşman yoksa baktığın yöne at
                let dir = nearest(1)
                    .first()
                    .map(|t| (*t - ppos).normalize_or(state.facing))
                    .unwrap_or(state.facing);
                let side = Vec2::new(-dir.y, dir.x);
                let n = w.amount as f32;
                for i in 0..w.amount {
                    let off = side * (i as f32 - (n - 1.0) * 0.5) * 10.0 - dir * (i as f32 * 6.0);
                    // Hançerin ucu sol üste (135°) bakıyor; uçuş yönüne çevirmek için -135°
                    spawn_projectile(&mut commands, ppos + off, dir, &w, 12.0, art.dagger.sprite(48.0), -3.0 * FRAC_PI_4, pid, WeaponKind::Knife);
                }
            }
            _ => {}
        }
    }
}
}

fn move_projectiles(
    mut commands: Commands,
    time: Res<Time>,
    mut q: Query<(Entity, &mut Transform, &mut Projectile)>,
) {
    let dt = time.delta_secs();
    for (e, mut t, mut p) in &mut q {
        t.translation += (p.vel * dt).extend(0.0);
        p.life -= dt;
        if p.life <= 0.0 {
            commands.entity(e).despawn();
        }
    }
}

fn projectile_hits(
    mut commands: Commands,
    grid: Res<EnemyGrid>,
    mut dmg: MessageWriter<DamageMsg>,
    mut bursts: MessageWriter<crate::fx::BurstMsg>,
    mut q: Query<(Entity, &Transform, &mut Projectile)>,
) {
    for (e, t, mut p) in &mut q {
        if p.pierce <= 0 {
            continue;
        }
        let pos = t.translation.truncate();
        let mut hit_now: Vec<(Entity, Vec2)> = Vec::new();
        grid.query(pos, p.radius, |o| {
            if o.pos.distance_squared(pos) < (o.radius + p.radius).powi(2) && !p.hits.contains(&o.entity) {
                hit_now.push((o.entity, o.pos));
            }
        });
        for (target, tpos) in hit_now {
            if p.pierce <= 0 {
                break;
            }
            p.hits.push(target);
            p.pierce -= 1;
            let knock = (tpos - pos).normalize_or(p.vel.normalize_or_zero()) * p.knockback;
            dmg.write(DamageMsg { target, amount: p.damage, knock, by: p.owner, weapon: p.weapon });
            bursts.write(crate::fx::BurstMsg { fx: crate::fx::Fx::Spark, pos: tpos, size: 26.0 });
        }
        if p.pierce <= 0 {
            commands.entity(e).despawn();
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn aura(
    mut commands: Commands,
    time: Res<Time>,
    grid: Res<EnemyGrid>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut dmg: MessageWriter<DamageMsg>,
    clock: Res<crate::RunClock>,
    mut players: Query<(Entity, &Player, &Transform, &Stats, &Inventory, &mut PlayerState, Has<Downed>)>,
    mut visuals: Query<(Entity, &AuraVisual, &mut Transform), Without<Player>>,
) {
    for (owner, who, p, stats, inv, mut state, down) in &mut players {
        let slot = inv.weapons.iter().find(|w| w.kind == WeaponKind::Aura);
        let visual = visuals.iter_mut().find(|(_, v, _)| v.owner == owner);
        let (Some(slot), false) = (slot, down) else {
            // Silah yoksa ya da oyuncu düştüyse görseli kaldır
            if let Some((e, _, _)) = visual {
                commands.entity(e).despawn();
            }
            continue;
        };
        let ppos = p.translation.truncate();
        let w = slot.stats(stats);
        let radius = 60.0 * w.area;

        // Animasyon: vuruşta parlayıp genişler, aralarda yavaşça "nefes alır"
        state.aura_pulse = (state.aura_pulse - time.delta_secs() * 3.0).max(0.0);
        let pulse = state.aura_pulse;
        let breathe = (clock.elapsed * 2.5).sin() * 0.03;
        match visual {
            Some((_, v, mut t)) => {
                t.translation = ppos.extend(1.0);
                t.scale = Vec3::splat(radius * (1.0 + breathe + pulse * 0.12));
                t.rotate_z(time.delta_secs() * 0.6);
                if let Some(mut m) = materials.get_mut(&v.fill) {
                    m.color = Color::srgba(1.0, 0.9, 0.5, 0.08 + pulse * 0.22);
                }
                if let Some(mut m) = materials.get_mut(&v.ring) {
                    m.color = Color::srgba(1.0, 0.85, 0.35, 0.35 + pulse * 0.5);
                }
            }
            None => {
                let fill = materials.add(Color::srgba(1.0, 0.9, 0.5, 0.08));
                let ring = materials.add(Color::srgba(1.0, 0.85, 0.35, 0.35));
                commands
                    .spawn((
                        AuraVisual { owner, fill: fill.clone(), ring: ring.clone() },
                        GameEntity,
                        Mesh2d(meshes.add(Circle::new(1.0))),
                        MeshMaterial2d(fill),
                        Transform::from_translation(ppos.extend(1.0)).with_scale(Vec3::splat(radius)),
                    ))
                    .with_children(|c| {
                        // İnce altın çember (biraz kesik görünsün diye çokgen)
                        c.spawn((
                            Mesh2d(meshes.add(Annulus::new(0.93, 1.0).mesh().resolution(12))),
                            MeshMaterial2d(ring),
                            Transform::from_xyz(0.0, 0.0, 0.1),
                        ));
                    });
            }
        }

        state.aura_timer -= time.delta_secs();
        if state.aura_timer > 0.0 {
            continue;
        }
        state.aura_timer = w.cooldown;
        state.aura_pulse = 1.0;
        grid.query(ppos, radius, |o| {
            if o.pos.distance_squared(ppos) < (radius + o.radius).powi(2) {
                let knock = (o.pos - ppos).normalize_or_zero() * w.knockback;
                dmg.write(DamageMsg { target: o.entity, amount: w.damage, knock, by: who.id, weapon: WeaponKind::Aura });
            }
        });
    }
}

#[allow(clippy::too_many_arguments)]
fn orbit(
    mut commands: Commands,
    time: Res<Time>,
    grid: Res<EnemyGrid>,
    art: Res<WeaponArt>,
    mut dmg: MessageWriter<DamageMsg>,
    mut players: Query<(Entity, &Player, &Transform, &Stats, &Inventory, &mut PlayerState, Has<Downed>)>,
    mut blades: Query<(Entity, &mut Transform, &mut OrbitBlade), Without<Player>>,
) {
    let dt = time.delta_secs();
    for (owner, who, p, stats, inv, mut state, down) in &mut players {
        let slot = inv.weapons.iter().find(|w| w.kind == WeaponKind::Orbit);
        let w = slot.map(|s| s.stats(stats));
        let amount = if down { 0 } else { w.map(|w| w.amount).unwrap_or(0) };
        let ppos = p.translation.truncate();

        // Adet değiştiyse (ya da silah yoksa / oyuncu düştüyse) baltaları yeniden oluştur
        if state.orbit_spawned != amount {
            for (e, _, b) in &blades {
                if b.owner == owner {
                    commands.entity(e).despawn();
                }
            }
            for index in 0..amount {
                commands.spawn((
                    OrbitBlade { owner, index, hits: Vec::new() },
                    GameEntity,
                    art.axe.sprite(32.0),
                    Transform::from_translation(ppos.extend(9.0)),
                ));
            }
            state.orbit_spawned = amount;
            continue;
        }
        let Some(w) = w else { continue };
        if amount == 0 {
            continue;
        }

        state.orbit_angle = (state.orbit_angle + w.speed * dt) % TAU;
        let orbit_r = 75.0 * w.area;
        let blade_r = 10.0 * w.area;
        for (_, mut t, mut blade) in &mut blades {
            if blade.owner != owner {
                continue;
            }
            let a = state.orbit_angle + blade.index as f32 / w.amount as f32 * TAU;
            let pos = ppos + Vec2::from_angle(a) * orbit_r;
            t.translation = pos.extend(9.0);
            t.rotation = Quat::from_rotation_z(a * 2.0);
            t.scale = Vec3::splat(w.area);

            blade.hits.retain_mut(|(_, cd)| {
                *cd -= dt;
                *cd > 0.0
            });
            let mut new_hits = Vec::new();
            grid.query(pos, blade_r, |o| {
                if o.pos.distance_squared(pos) < (o.radius + blade_r).powi(2)
                    && !blade.hits.iter().any(|(e, _)| *e == o.entity)
                {
                    new_hits.push((o.entity, o.pos));
                }
            });
            for (target, tpos) in new_hits {
                blade.hits.push((target, w.cooldown));
                let knock = (tpos - ppos).normalize_or_zero() * w.knockback;
                dmg.write(DamageMsg { target, amount: w.damage, knock, by: who.id, weapon: WeaponKind::Orbit });
            }
        }
    }
}
