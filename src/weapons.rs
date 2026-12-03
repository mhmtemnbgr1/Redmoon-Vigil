//! Silahlar. Her silah bir *arketip* (davranış) + seviye tablosu (veri).
//! Rapor bölüm 4.

use crate::combat::DamageMsg;
use crate::enemy::Enemy;
use crate::items::{Inventory, Mark, PassiveKind, WeaponSlot};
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
    /// Rastgele düşmanlara yıldırım: düştüğü yerde küçük alan hasarı
    Lightning,
    /// Yere kutsal su: bir süre yanan, içindekilere hasar veren alan
    HolyWater,
    /// Gidip geri dönen bumerang: gidişte ve dönüşte vurur
    Boomerang,
    /// Ateş topu: değdiği yerde patlar (alan hasarı)
    FireWand,
    /// Kırbaç: baktığın yana (ve seviyeyle arkana) yatay vuruş
    Whip,
}

pub const ALL_WEAPONS: [WeaponKind; 9] = [
    WeaponKind::FireWand,
    WeaponKind::Whip,
    WeaponKind::MagicBolt,
    WeaponKind::Knife,
    WeaponKind::Aura,
    WeaponKind::Orbit,
    WeaponKind::Lightning,
    WeaponKind::HolyWater,
    WeaponKind::Boomerang,
];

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
            Self::Lightning => crate::lang::tx("Yıldırım Asası"),
            Self::HolyWater => crate::lang::tx("Kutsal Su"),
            Self::Boomerang => crate::lang::tx("Bumerang"),
            Self::FireWand => crate::lang::tx("Ateş Asası"),
            Self::Whip => crate::lang::tx("Kırbaç"),
        }
    }

    pub fn desc(self) -> &'static str {
        match self {
            Self::MagicBolt => crate::lang::tx("En yakın düşmana sihirli mermi atar"),
            Self::Knife => crate::lang::tx("Baktığın yöne hızlı bıçaklar fırlatır"),
            Self::Aura => crate::lang::tx("Etrafındaki düşmanlara sürekli hasar verir"),
            Self::Orbit => crate::lang::tx("Etrafında dönen baltalar düşmanları biçer"),
            Self::Lightning => crate::lang::tx("Rastgele düşmanlara yıldırım düşürür"),
            Self::HolyWater => crate::lang::tx("Yanan kutsal su şişeleri atar"),
            Self::Boomerang => crate::lang::tx("Gidip geri dönen bumerang fırlatır"),
            Self::FireWand => crate::lang::tx("Değdiği yerde patlayan ateş topları atar"),
            Self::Whip => crate::lang::tx("Yanlara geniş kırbaç darbeleri vurur"),
        }
    }

    fn base(self) -> WStats {
        match self {
            Self::MagicBolt => WStats { damage: 10.0, cooldown: 1.0, amount: 1, pierce: 1, speed: 450.0, duration: 2.0, area: 1.0, knockback: 120.0 },
            Self::Knife => WStats { damage: 11.0, cooldown: 0.6, amount: 1, pierce: 2, speed: 650.0, duration: 1.5, area: 1.0, knockback: 60.0 },
            // Aura: cooldown = hasar tik aralığı, area = yarıçap çarpanı (taban 60px, en fazla 1.5 kat)
            Self::Aura => WStats { damage: 4.5, cooldown: 1.0, amount: 0, pierce: 0, speed: 0.0, duration: 0.0, area: 1.0, knockback: 40.0 },
            // Orbit: speed = dönüş hızı (rad/sn), cooldown = aynı düşmana tekrar vurma süresi
            Self::Orbit => WStats { damage: 16.0, cooldown: 0.5, amount: 3, pierce: 0, speed: 3.5, duration: 0.0, area: 1.0, knockback: 200.0 },
            // Yıldırım: amount = düşen yıldırım sayısı, area = çarpma yarıçapı çarpanı (taban 45px)
            Self::Lightning => WStats { damage: 16.0, cooldown: 2.2, amount: 2, pierce: 0, speed: 0.0, duration: 0.0, area: 1.0, knockback: 30.0 },
            // Kutsal Su: damage = 0.4 sn'de bir verilen hasar, duration = alanın ömrü, area = yarıçap (taban 55px)
            Self::HolyWater => WStats { damage: 4.0, cooldown: 4.2, amount: 1, pierce: 0, speed: 0.0, duration: 2.5, area: 1.0, knockback: 10.0 },
            // Bumerang: duration = gidiş-dönüş süresi; her düşmana gidişte ve dönüşte bir kez vurur
            Self::Boomerang => WStats { damage: 15.0, cooldown: 1.6, amount: 1, pierce: 999, speed: 380.0, duration: 1.4, area: 1.0, knockback: 80.0 },
            // Ateş Asası: area = patlama yarıçapı çarpanı (taban 55px), patlama hasarı %60
            Self::FireWand => WStats { damage: 14.0, cooldown: 1.7, amount: 1, pierce: 1, speed: 300.0, duration: 2.2, area: 1.0, knockback: 60.0 },
            // Kırbaç: area = vuruş boyu çarpanı (taban 170x48px), amount 2 = arkaya da vurur
            Self::Whip => WStats { damage: 12.0, cooldown: 1.35, amount: 1, pierce: 0, speed: 0.0, duration: 0.0, area: 1.0, knockback: 140.0 },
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
            Self::Lightning => &[&[Amount(1)], &[Damage(8.0)], &[Cooldown(0.3)], &[Amount(1)], &[Area(0.3)], &[Damage(10.0)], &[Amount(1)]],
            Self::HolyWater => &[&[Amount(1)], &[Area(0.2)], &[Damage(3.0)], &[Cooldown(0.5)], &[Amount(1)], &[Area(0.2)], &[Damage(4.0)]],
            Self::Boomerang => &[&[Damage(5.0)], &[Amount(1)], &[Speed(0.2)], &[Damage(8.0)], &[Amount(1)], &[Area(0.3)], &[Damage(10.0)]],
            Self::FireWand => &[&[Damage(6.0)], &[Amount(1)], &[Area(0.25)], &[Cooldown(0.25)], &[Damage(8.0)], &[Amount(1)], &[Area(0.25)]],
            Self::Whip => &[&[Amount(1)], &[Damage(5.0)], &[Area(0.15), Damage(3.0)], &[Damage(5.0)], &[Area(0.15)], &[Damage(5.0)], &[Cooldown(0.2)]],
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

pub const EVOLUTIONS: [Evolution; 9] = [
    Evolution { weapon: WeaponKind::FireWand, passive: PassiveKind::Cooldown, name: "Cehennem Asası" },
    Evolution { weapon: WeaponKind::Whip, passive: PassiveKind::MaxHp, name: "Kanlı Kamçı" },
    Evolution { weapon: WeaponKind::Lightning, passive: PassiveKind::Amount, name: "Gök Gürültüsü" },
    Evolution { weapon: WeaponKind::HolyWater, passive: PassiveKind::Area, name: "Kutsal Sel" },
    Evolution { weapon: WeaponKind::Boomerang, passive: PassiveKind::Might, name: "Kan Hilali" },
    Evolution { weapon: WeaponKind::MagicBolt, passive: PassiveKind::Growth, name: "Arkan Fırtına" },
    Evolution { weapon: WeaponKind::Knife, passive: PassiveKind::MoveSpeed, name: "Hançer Kasırgası" },
    Evolution { weapon: WeaponKind::Aura, passive: PassiveKind::Recovery, name: "Kutsal Ateş" },
    Evolution { weapon: WeaponKind::Orbit, passive: PassiveKind::Armor, name: "Ölüm Çarkı" },
];

impl WeaponSlot {
    pub fn stats(&self, p: &Stats) -> WStats {
        let mut s = self.kind.stats(self.level, self.evolved, p);
        // Sandıktan gelen kutsama / lanet
        match self.mark {
            Mark::None => {}
            Mark::Blessed => {
                s.damage *= 1.3;
                s.cooldown *= 0.9;
            }
            Mark::Rusty => s.damage *= 0.7,
            Mark::Heavy => s.cooldown *= 1.35,
            Mark::Brittle => {
                if s.amount > 1 {
                    s.amount -= 1;
                }
                s.area *= 0.8;
            }
        }
        s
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

/// Bir oyuncunun hale görseli: üç tonlu, sabit dünya pikseliyle çizilen halka.
#[derive(Component)]
struct AuraVisual {
    owner: Entity,
}

const AURA_COLOR: Color = Color::srgb(1.0, 0.86, 0.45);

/// Kısa süre parlayıp sönen görsel (yıldırım)
#[derive(Component)]
struct Flash {
    life: f32,
    max: f32,
}

/// Havada uçan kutsal su şişesi
#[derive(Component)]
struct Flask {
    from: Vec2,
    to: Vec2,
    t: f32,
    pool: HolyPool,
}

/// Şişenin uçuş süresi ve tepe yüksekliği
const FLASK_TIME: f32 = 0.5;
const FLASK_HEIGHT: f32 = 110.0;

/// Yerde yanan kutsal su
#[derive(Component, Clone, Copy)]
struct HolyPool {
    owner: u8,
    damage: f32,
    radius: f32,
    knock: f32,
    tick: f32,
    life: f32,
    max: f32,
}

const POOL_COLOR: Color = Color::srgb(0.55, 0.82, 1.0);
const POOL_TICK: f32 = 0.4;

/// Değince patlayan mermi (yarıçap)
#[derive(Component)]
struct Explosive(f32);

/// Gidip dönen bumerang
#[derive(Component)]
struct Boomerang {
    owner: Entity,
    dir: Vec2,
    speed: f32,
    t: f32,
    total: f32,
    returning: bool,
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
                    boomerang: Art::load(Cell::still("Items/Wand", 7, 2), &server),
                    flask: Art::load(Cell::still("Items/Potion", 5, 2), &server),
                });
            })
            .add_systems(Update, (boomerangs, move_projectiles).chain().in_set(GameSet::Movement))
            .add_systems(Update, (fire_weapons, aura, orbit, flasks, holy_pools, flashes).in_set(GameSet::Weapons))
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
    /// Bumerang
    boomerang: Art,
    /// Kutsal su şişesi
    flask: Art,
}

/// `look` mermi görseli; `rot_offset` görsel sağa bakmıyorsa düzeltme açısı.
#[allow(clippy::too_many_arguments)]
fn spawn_projectile(
    commands: &mut Commands,
    pos: Vec2,
    dir: Vec2,
    w: &WStats,
    radius: f32,
    mut look: Sprite,
    rot_offset: f32,
    owner: u8,
    weapon: WeaponKind,
) -> Entity {
    look.color = look.color.with_alpha(look.color.alpha() * crate::fx::alpha());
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

/// Kafa merkezi gövde pivotundan 16 birim yukarıdadır. Merminin güncel kutusunun
/// yön üzerindeki yarı uzunluğuna 32 birim baş boşluğu eklenir; çıkış en az 72'dir.
fn magic_launch(pos: Vec2, dir: Vec2) -> Vec2 {
    let info = crate::sheets::sheet("efektler/buyu_mermisi_16_three_quarter_3b");
    let half_size = Vec2::from(info.frame.map(|v| v as f32)) * crate::ground::SCALE * 0.5;
    let distance = (dir.abs().dot(half_size) + 32.0).max(72.0);
    pos + Vec2::Y * 16.0 + dir * distance
}

/// Mermi atan silahların zamanlayıcıları.
#[allow(clippy::too_many_arguments)]
fn fire_weapons(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<WeaponArt>,
    mut players: Query<(Entity, &Player, &Transform, &Stats, &PlayerState, &mut Inventory), Without<Downed>>,
    enemies: Query<&Transform, (With<Enemy>, Without<Player>)>,
    fx: Res<crate::fx::FxArt>,
    grid: Res<EnemyGrid>,
    mut glow: ResMut<crate::glow::Glow>,
    mut images: ResMut<Assets<Image>>,
    mut rng: ResMut<crate::rng::Rng>,
    mut dmg: MessageWriter<DamageMsg>,
    mut bursts: MessageWriter<crate::fx::BurstMsg>,
) {
    let dt = time.delta_secs();
    for (player_entity, who, p, stats, state, mut inv) in &mut players {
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
        if matches!(slot.kind, WeaponKind::Aura | WeaponKind::Orbit) {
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
                    let ((bolt, anchor), anim, rotation, _) = fx.projectile(crate::fx::Fx::MagicBolt, dir);
                    let launch = magic_launch(ppos, dir);
                    let id = spawn_projectile(&mut commands, launch, dir, &w, 10.0, bolt, 0.0, pid, WeaponKind::MagicBolt);
                    // Kahraman z=10: mermi çıkışta da büyücünün önünde, sabit 2× çizilir.
                    // Alan yükseltmesi yalnız hasar yarıçapını etkiler.
                    commands.entity(id).insert((anchor, anim,
                        Transform::from_translation(launch.extend(10.5)).with_rotation(rotation)));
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
            WeaponKind::Lightning => {
                let list = nearest(12);
                if list.is_empty() {
                    slot.timer = 0.2;
                    continue;
                }
                let radius = 45.0 * w.area;
                for _ in 0..w.amount {
                    let target = list[rng.index(list.len())];
                    let mut hits = Vec::new();
                    grid.query(target, radius, |o| {
                        if o.pos.distance_squared(target) < (radius + o.radius).powi(2) {
                            hits.push((o.entity, o.pos));
                        }
                    });
                    for (e, epos) in hits {
                        let knock = (epos - target).normalize_or_zero() * w.knockback;
                        dmg.write(DamageMsg { target: e, amount: w.damage, knock, by: pid, weapon: WeaponKind::Lightning });
                    }
                    bursts.write(crate::fx::BurstMsg { fx: crate::fx::Fx::Spark, pos: target, size: 56.0 * w.area });
                    // Gökten inen yıldırım (Pixlender sayfası, tabanı hedefte) ve yerde piksel halkası
                    bursts.write(crate::fx::BurstMsg { fx: crate::fx::Fx::Bolt, pos: target, size: 560.0 });
                    let (image, size) = glow.halo(radius * 1.3, &mut images);
                    commands.spawn((
                        Flash { life: 0.28, max: 0.28 },
                        GameEntity,
                        Sprite {
                            image,
                            color: Color::srgba(0.7, 0.85, 1.0, 0.75),
                            custom_size: Some(size),
                            ..default()
                        },
                        Transform::from_translation(target.extend(9.4)),
                    ));
                }
            }
            WeaponKind::HolyWater => {
                let list = nearest(8);
                let r = 55.0 * w.area;
                for _ in 0..w.amount {
                    let spot = if list.is_empty() {
                        ppos + rng.unit_vec() * rng.range(60.0, 160.0)
                    } else {
                        list[rng.index(list.len())] + rng.unit_vec() * 20.0
                    };
                    // Şişe havaya atılır, kavis çizip düştüğü yerde alan açılır (bkz. flasks)
                    commands.spawn((
                        Flask {
                            from: ppos,
                            to: spot,
                            t: 0.0,
                            pool: HolyPool { owner: pid, damage: w.damage, radius: r, knock: w.knockback, tick: 0.0, life: w.duration, max: w.duration },
                        },
                        GameEntity,
                        Sprite { color: Color::WHITE.with_alpha(crate::fx::alpha().max(0.6)), ..art.flask.sprite(30.0) },
                        Transform::from_translation(ppos.extend(9.6)),
                    ));
                }
            }
            WeaponKind::Boomerang => {
                let aim = nearest(1).first().map(|t| (*t - ppos).normalize_or(state.facing)).unwrap_or(state.facing);
                let n = w.amount as f32;
                for i in 0..w.amount {
                    let dir = Vec2::from_angle(aim.to_angle() + (i as f32 - (n - 1.0) * 0.5) * 0.5);
                    let id = spawn_projectile(&mut commands, ppos, dir, &w, 14.0, art.boomerang.sprite(40.0), 0.0, pid, WeaponKind::Boomerang);
                    commands.entity(id).insert((
                        Boomerang { owner: player_entity, dir, speed: w.speed, t: 0.0, total: w.duration, returning: false },
                        crate::fx::Spin(14.0),
                    ));
                }
            }
            WeaponKind::FireWand => {
                let list = nearest(10);
                if list.is_empty() {
                    slot.timer = 0.2;
                    continue;
                }
                for _ in 0..w.amount {
                    let target = list[rng.index(list.len())];
                    let dir = (target - ppos).normalize_or(Vec2::X);
                    let ((ball, anchor), anim, rot, _) = fx.sprite(crate::fx::Fx::Fireball, 1.4);
                    let id = spawn_projectile(&mut commands, ppos, dir, &w, 11.0, ball, rot, pid, WeaponKind::FireWand);
                    commands.entity(id).insert((anim, anchor, Explosive(55.0 * w.area)));
                }
            }
            WeaponKind::Whip => {
                let side = if state.facing.x >= 0.0 { 1.0 } else { -1.0 };
                let half = Vec2::new(85.0, 24.0) * w.area;
                for i in 0..w.amount {
                    // Önce baktığın yana, sonra arkana; üçüncüsü biraz yukarıda
                    let s = if i % 2 == 0 { side } else { -side };
                    let center = ppos + Vec2::new(s * (half.x - 10.0), 6.0 + (i / 2) as f32 * 22.0);
                    let mut hits = Vec::new();
                    grid.query(center, half.x + 20.0, |o| {
                        let d = (o.pos - center).abs();
                        if d.x < half.x + o.radius && d.y < half.y + o.radius {
                            hits.push(o.entity);
                        }
                    });
                    for e in hits {
                        dmg.write(DamageMsg { target: e, amount: w.damage, knock: Vec2::new(s, 0.0) * w.knockback, by: pid, weapon: WeaponKind::Whip });
                    }
                    // Hilal biçimli kesik izi, vuruş yönüne doğru
                    commands.spawn((
                        Flash { life: 0.2, max: 0.2 },
                        GameEntity,
                        Sprite {
                            image: glow.slash.clone(),
                            color: Color::srgba(1.0, 0.95, 0.88, 0.95),
                            custom_size: Some(Vec2::new(half.x * 2.3, half.y * 2.6)),
                            flip_x: s < 0.0,
                            ..default()
                        },
                        Transform::from_translation(center.extend(9.3))
                            .with_rotation(Quat::from_rotation_z(if s < 0.0 { 0.25 } else { -0.25 })),
                    ));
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
    mut q: Query<(Entity, &Transform, &mut Projectile, Option<&Explosive>)>,
) {
    for (e, t, mut p, explosive) in &mut q {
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
            // Ateş topu: çevresine de vurur
            if let Some(Explosive(r)) = explosive {
                let r = *r;
                let mut around = Vec::new();
                grid.query(tpos, r, |o| {
                    if o.entity != target && o.pos.distance_squared(tpos) < (r + o.radius).powi(2) {
                        around.push((o.entity, o.pos));
                    }
                });
                for (other, opos) in around {
                    let k = (opos - tpos).normalize_or_zero() * p.knockback;
                    dmg.write(DamageMsg { target: other, amount: p.damage * 0.6, knock: k, by: p.owner, weapon: p.weapon });
                }
                bursts.write(crate::fx::BurstMsg { fx: crate::fx::Fx::BlastFire, pos: tpos, size: r * 2.0 });
            }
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
    mut glow: ResMut<crate::glow::Glow>,
    mut images: ResMut<Assets<Image>>,
    mut dmg: MessageWriter<DamageMsg>,
    mut players: Query<(Entity, &Player, &Transform, &Stats, &Inventory, &mut PlayerState, Has<Downed>)>,
    mut visuals: Query<(Entity, &AuraVisual, &mut Transform, &mut Sprite), Without<Player>>,
) {
    for (owner, who, p, stats, inv, mut state, down) in &mut players {
        let slot = inv.weapons.iter().find(|w| w.kind == WeaponKind::Aura);
        let visual = visuals.iter_mut().find(|(_, v, ..)| v.owner == owner);
        let (Some(slot), false) = (slot, down) else {
            // Silah yoksa ya da oyuncu düştüyse görseli kaldır
            if let Some((e, ..)) = visual {
                commands.entity(e).despawn();
            }
            continue;
        };
        let ppos = p.translation.truncate();
        let w = slot.stats(stats);
        // Alan statı haleyi en fazla %50 büyütür (ekranı kaplamasın)
        let radius = 60.0 * w.area.min(1.5);

        // Hasar nabzı yalnız rengi değiştirir; doku hep 2×, halka büyüyüp küçülmez.
        state.aura_pulse = (state.aura_pulse - time.delta_secs() * 3.0).max(0.0);
        let pulse = state.aura_pulse;
        let (image, size) = glow.halo(radius, &mut images);
        let color = AURA_COLOR.with_alpha((0.32 + pulse * 0.3) * crate::fx::alpha());
        match visual {
            Some((_, _, mut t, mut sprite)) => {
                t.translation = ppos.extend(1.0);
                sprite.custom_size = Some(size);
                sprite.image = image.clone();
                sprite.color = color;
            }
            None => {
                commands.spawn((
                    AuraVisual { owner },
                    GameEntity,
                    Sprite { image, color, custom_size: Some(size), ..default() },
                    Transform::from_translation(ppos.extend(1.0)),
                ));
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
                    Sprite { color: Color::WHITE.with_alpha(crate::fx::alpha()), ..art.axe.sprite(32.0) },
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

/// Bumerang: önce yavaşlayarak uzaklaşır, sonra sahibine geri döner (dönüşte yeniden vurabilir).
fn boomerangs(
    mut commands: Commands,
    time: Res<Time>,
    owners: Query<&Transform, With<Player>>,
    mut q: Query<(Entity, &mut Boomerang, &mut Projectile, &Transform), Without<Player>>,
) {
    let dt = time.delta_secs();
    for (e, mut b, mut p, t) in &mut q {
        b.t += dt;
        p.life = 5.0;
        let half = b.total * 0.5;
        if b.t < half {
            p.vel = b.dir * b.speed * (1.0 - b.t / half).max(0.15);
            continue;
        }
        if !b.returning {
            b.returning = true;
            p.hits.clear();
        }
        let Ok(ot) = owners.get(b.owner) else {
            commands.entity(e).despawn();
            continue;
        };
        let to = ot.translation.truncate() - t.translation.truncate();
        if to.length() < 24.0 || b.t > b.total * 3.0 {
            commands.entity(e).despawn();
            continue;
        }
        let k = ((b.t - half) / half).min(1.0);
        p.vel = to.normalize_or_zero() * b.speed * (0.3 + k * 0.9);
    }
}

/// Kutsal su alanları: belirir, 0.4 sn'de bir içindekilere vurur, sonra söner.
fn holy_pools(
    mut commands: Commands,
    time: Res<Time>,
    grid: Res<EnemyGrid>,
    mut dmg: MessageWriter<DamageMsg>,
    mut q: Query<(Entity, &mut HolyPool, &Transform, &mut Sprite)>,
) {
    let dt = time.delta_secs();
    for (e, mut pool, t, mut sprite) in &mut q {
        pool.life -= dt;
        if pool.life <= 0.0 {
            commands.entity(e).despawn();
            continue;
        }
        let born = ((pool.max - pool.life) / 0.2).min(1.0);
        let dying = (pool.life / 0.5).min(1.0);
        sprite.color = POOL_COLOR.with_alpha(0.5 * born * dying * crate::fx::alpha());
        pool.tick -= dt;
        if pool.tick > 0.0 {
            continue;
        }
        pool.tick = POOL_TICK;
        let pos = t.translation.truncate();
        let r = pool.radius;
        grid.query(pos, r, |o| {
            if o.pos.distance_squared(pos) < (r + o.radius).powi(2) {
                let knock = (o.pos - pos).normalize_or_zero() * pool.knock;
                dmg.write(DamageMsg { target: o.entity, amount: pool.damage, knock, by: pool.owner, weapon: WeaponKind::HolyWater });
            }
        });
    }
}

/// Yıldırım ışınları: hızla söner.
fn flashes(mut commands: Commands, time: Res<Time>, mut q: Query<(Entity, &mut Flash, &mut Sprite)>) {
    for (e, mut f, mut sprite) in &mut q {
        f.life -= time.delta_secs();
        if f.life <= 0.0 {
            commands.entity(e).despawn();
            continue;
        }
        let a = sprite.color.alpha();
        sprite.color.set_alpha(a.min(f.life / f.max * crate::fx::alpha()));
    }
}

/// Kutsal su şişeleri: kavis çizerek uçar, dönerek düşer; düştüğü yerde sıçrar ve alan açılır.
fn flasks(
    mut commands: Commands,
    time: Res<Time>,
    mut glow: ResMut<crate::glow::Glow>,
    mut images: ResMut<Assets<Image>>,
    mut bursts: MessageWriter<crate::fx::BurstMsg>,
    mut puffs: MessageWriter<crate::vfx::SpawnPuff>,
    mut q: Query<(Entity, &mut Flask, &mut Transform)>,
) {
    let dt = time.delta_secs();
    for (e, mut f, mut t) in &mut q {
        f.t += dt;
        let k = (f.t / FLASK_TIME).min(1.0);
        let ground = f.from.lerp(f.to, k);
        let lift = (k * std::f32::consts::PI).sin() * FLASK_HEIGHT;
        t.translation.x = ground.x;
        t.translation.y = ground.y + lift;
        t.rotate_z(-9.0 * dt);
        if k < 1.0 {
            continue;
        }
        commands.entity(e).despawn();
        let pool = f.pool;
        bursts.write(crate::fx::BurstMsg { fx: crate::fx::Fx::Spark, pos: f.to, size: 48.0 });
        puffs.write(crate::vfx::SpawnPuff { pos: f.to, size: pool.radius * 1.2 });
        let (image, size) = glow.halo(pool.radius, &mut images);
        commands.spawn((
            pool,
            GameEntity,
            Sprite { image, color: POOL_COLOR.with_alpha(0.0), custom_size: Some(size), ..default() },
            Transform::from_translation(f.to.extend(0.8)),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buyucu_mermisi_cikista_ve_ucarken_kahramanin_onunde_sabit_olcekte_kalir() {
        for octant in 0..8 {
        let dir = Vec2::from_angle(octant as f32 * FRAC_PI_4);
        let mut app = App::new();
        let art = || Art { frames: default(), rect: Rect::new(0.0, 0.0, 16.0, 16.0) };
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default(),
                bevy::image::ImagePlugin::default_nearest()))
            .init_asset::<TextureAtlasLayout>()
            .insert_resource(State::new(GameState::Playing))
            .insert_resource(WeaponArt { dagger: art(), axe: art(), boomerang: art(), flask: art() })
            .init_resource::<EnemyGrid>()
            .insert_resource(crate::rng::Rng::new(37))
            .add_message::<DamageMsg>()
            .add_plugins((crate::fx::FxPlugin, crate::glow::GlowPlugin))
            .add_systems(Update, fire_weapons);
        let hero = &crate::heroes::HEROES[1];
        let mut inventory = Inventory::starting(hero.weapon, 1);
        inventory.weapons[0].timer = 0.0;
        let stats = Stats { area: 3.0, ..hero.base_stats() };
        let player = app.world_mut().spawn((
            Player { id: 0, device: crate::input::Device::Bot(0) },
            PlayerState::default(), stats, inventory, Transform::from_xyz(0.0, 0.0, 10.0),
        )).id();
        app.world_mut().spawn((
            Enemy { hp: 100.0, damage: 1.0, speed: 0.0, radius: 10.0, xp: 1,
                kb_resist: 0.0, base_color: Color::WHITE },
            Transform::from_translation((dir * 100.0).extend(5.0)),
        ));
        app.update();
        let world = app.world_mut();
        let hero_z = world.get::<Transform>(player).unwrap().translation.z;
        let (projectile, transform, sprite) = world.query::<(&Projectile, &Transform, &Sprite)>().single(world).unwrap();
        assert_eq!(projectile.weapon, WeaponKind::MagicBolt);
        assert!(projectile.radius > 10.0, "alan yükseltmesi hasar yarıçapını artırır");
        assert!(transform.translation.z > hero_z);
        assert_eq!(transform.rotation, Quat::IDENTITY);
        assert_eq!(transform.scale, Vec3::ONE);
        let info = crate::sheets::sheet("efektler/buyu_mermisi_16_three_quarter_3b");
        assert_eq!(sprite.custom_size, Some(Vec2::from(info.frame.map(|v| v as f32)) * crate::ground::SCALE));
        assert_eq!(sprite.texture_atlas.as_ref().unwrap().index, ((8 - octant) % 8) * 6);
        let launch = transform.translation.truncate();
        assert!((launch - Vec2::Y * 16.0).dot(dir) >= 6.0 * crate::ground::SCALE);
        let bounds = Rect::from_center_size(launch, sprite.custom_size.unwrap());
        // Kaynak PNG'nin üst 24 satırı şapka ve başı tamamen kapsar.
        // Bütün animasyon kareleri ve yönleri: yalnız merkez mesafesi değil,
        // opak baş pikselleriyle ilk mermi kutusunun kesişimi sıfır olmalı.
        for key in ["Idle_Loop_32_three_quarter", "Walk_Loop_32_three_quarter", "Hero_Cast_32_three_quarter"] {
            let info = crate::sheets::sheet(&format!("kahramanlar/buyucu/{key}"));
            let png = std::fs::read(format!("{}/assets/chars/{}.png", env!("CARGO_MANIFEST_DIR"), info.key)).unwrap();
            let image = Image::from_buffer(&png, bevy::image::ImageType::Extension("png"),
                bevy::image::CompressedImageFormats::NONE, true, bevy::image::ImageSampler::nearest(),
                bevy::asset::RenderAssetUsages::default()).unwrap();
            for row in 0..info.dirs { for frame in 0..info.frames {
                for y in 0..24 { for x in 0..info.frame[0] {
                    if image.get_color_at(frame * info.frame[0] + x, row * info.frame[1] + y).unwrap().alpha() == 0.0 { continue; }
                    let min = Vec2::new(x as f32 - info.pivot[0],
                        info.pivot[1] - info.res * 0.5 - y as f32 - 1.0) * 1.5;
                    let max = min + Vec2::splat(1.5);
                    assert!(!(min.cmplt(bounds.max) & max.cmpgt(bounds.min)).all(),
                        "{key}/{row}/{frame}: {octant} yönünde başla örtüşme");
                }}
            }}
        }
        world.resource_mut::<Time>().advance_by(std::time::Duration::from_secs_f32(0.1));
        use bevy::ecs::system::RunSystemOnce;
        world.run_system_once(move_projectiles).unwrap();
        let transform = world.query_filtered::<&Transform, With<Projectile>>().single(world).unwrap();
        assert!(transform.translation.truncate().length() > 0.0);
        assert!(transform.translation.z > hero_z);
        assert_eq!(transform.scale, Vec3::ONE);
        }
    }
}
