//! Düşman yetenekleri: her düşman türünün kendine ait bir hareketi var, bosslar ise
//! sırayla değişen saldırı kalıplarıyla dövüşür.
//!
//! - Yarasa: yana süzülür (zikzak)
//! - Zombi: ölünce bir kez ayağa kalkabilir (bkz. combat.rs, `Reanimate`)
//! - İskelet: kemik fırlatır
//! - Kurt: hazırlanıp atılır
//! - Hayalet: kaybolup oyuncunun yanında belirir
//! - İmp: oyuncunun etrafında dolanıp aniden saldırır
//! - Örümcek: yavaşlatan ağ atar
//! - Ogre: yere vurur (kırmızı alan uyarısından sonra patlar)
//! - Ruh Biçen: üçlü karanlık mermi
//! - Okçu: arada üçlü ok yağmuru
//! - Nekromant: ölüleri çağırır
//! - Ateş İblisi: düştüğü yerde yanan ateş topu (bkz. enemy.rs)
//! - Elitler ve bosslar: 2-3 saldırıyı sırayla yapar, canı yarının altına inince hızlanır.
//!
//! Tehlikeli alanlar önce soluk kırmızı bir uyarı olarak görünür, sonra patlar; oyuncunun
//! kaçmak için zamanı olur. Hasar player::contact_damage içinde uygulanır.

use crate::enemy::{Boss, Enemy, EnemyArt, EnemyBolt, EnemyKind, spawn_enemy, EnemyAi};
use crate::fx::{BurstMsg, Fx, FxArt, Spin};
use crate::player::{Downed, Player};
use crate::rng::Rng;
use crate::{GameEntity, GameSet};
use bevy::prelude::*;
use std::f32::consts::TAU;

/// Düşmanın kendi hareketini geçici olarak ezen hız (atılma, durma, süzülme)
#[derive(Component)]
pub struct MoveOverride {
    pub vel: Vec2,
    pub t: f32,
}

/// Zombi ölünce bu kadar canla bir kez kalkar
#[derive(Component)]
pub struct Reanimate(pub f32);

/// Tehlikeli alan: `fuse` boyunca uyarı, sonra `linger` boyunca etkin
#[derive(Component)]
pub struct EnemyHazard {
    pub radius: f32,
    pub damage: f32,
    pub fuse: f32,
    pub linger: f32,
    /// Yavaşlatma süresi (sn), 0 = yok
    pub slow: f32,
    color: Color,
}

impl EnemyHazard {
    pub fn active(&self) -> bool {
        self.fuse <= 0.0 && self.linger > 0.0
    }
}

/// Tehlikeli alan isteği (çizim kaynakları tek bir sistemde)
#[derive(Message, Clone, Copy)]
pub struct HazardMsg {
    pub pos: Vec2,
    pub radius: f32,
    pub damage: f32,
    pub fuse: f32,
    pub linger: f32,
    pub slow: f32,
    pub color: Color,
}

/// Bir yeteneğin anlık aşaması
#[derive(Clone, Copy)]
enum Phase {
    Idle,
    /// Hazırlanıyor: süre dolunca `step` saldırısı yapılır
    Windup { t: f32, target: Vec2 },
    /// Kaybolma (hayalet / vampir ışınlanması)
    Fading { t: f32, target: Vec2 },
    /// Ateş nefesi gibi süren saldırı
    Channel { t: f32 },
}

#[derive(Component)]
pub struct Ability {
    kind: EnemyKind,
    timer: f32,
    phase: Phase,
    /// Elit/boss saldırı sırası
    step: u32,
    /// Çağırılan yardımcıların can çarpanı (çağıranınki)
    scale: f32,
}

impl Ability {
    pub fn new(kind: EnemyKind, scale: f32, first: f32) -> Self {
        Self { kind, timer: first, phase: Phase::Idle, step: 0, scale }
    }
}

pub struct AbilitiesPlugin;

impl Plugin for AbilitiesPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<HazardMsg>()
            .add_systems(Startup, crate::beam::load)
            .add_systems(Update, (use_abilities, crate::beam::tick, spawn_hazards, tick_hazards).chain().in_set(GameSet::Weapons));
    }
}

/// Düz mermi
pub fn bolt(commands: &mut Commands, fx: &FxArt, pos: Vec2, dir: Vec2, speed: f32, damage: f32, look: Fx) {
    bolt_ex(commands, fx, pos, dir, speed, damage, look, 0.0, None, 4.0);
}

/// Mermi: `slow` yavaşlatma süresi, `pool` bittiği yerde bırakacağı alan, `life` ömür
#[allow(clippy::too_many_arguments)]
pub fn bolt_ex(
    commands: &mut Commands,
    fx: &FxArt,
    pos: Vec2,
    dir: Vec2,
    speed: f32,
    damage: f32,
    look: Fx,
    slow: f32,
    pool: Option<HazardMsg>,
    life: f32,
) {
    let (sprite, anim, rotation, spin) = fx.projectile(look, dir);
    let mut e = commands.spawn((
        EnemyBolt { hit_radius: if look == Fx::Web { 24.0 } else { crate::player::PLAYER_RADIUS + 7.0 }, vel: dir * speed, damage, life, pulse: !look.world_pixels(), slow, pool },
        GameEntity,
        sprite,
        anim,
        Transform::from_translation((pos + dir * launch_distance(look)).extend(8.5)).with_rotation(rotation),
    ));
    if spin != 0.0 {
        e.insert(Spin(spin));
    }
}

// Vampir gövdesinin bütün animasyon kutuları ve kürenin yarıçapı dışındaki halka.
fn launch_distance(look: Fx) -> f32 {
    if look == Fx::Blood { 128.0 } else { 16.0 }
}

#[allow(clippy::too_many_arguments)]
fn fan(commands: &mut Commands, fx: &FxArt, pos: Vec2, dir: Vec2, n: usize, spread: f32, speed: f32, damage: f32, look: Fx) {
    let base = dir.to_angle();
    for i in 0..n {
        let a = if n == 1 { base } else { base - spread * 0.5 + spread * i as f32 / (n - 1) as f32 };
        // Dar kan yelpazesinde yalnız yarıçap açmak komşu küreleri ayırmaz.
        let origin = if look == Fx::Blood {
            pos + dir.perp() * (i as f32 - (n - 1) as f32 * 0.5) * 40.0
        } else { pos };
        bolt(commands, fx, origin, Vec2::from_angle(a), speed, damage, look);
    }
}

#[allow(clippy::too_many_arguments)]
fn nova(commands: &mut Commands, fx: &FxArt, pos: Vec2, n: usize, offset: f32, speed: f32, damage: f32, look: Fx) {
    for i in 0..n {
        let a = offset + i as f32 / n as f32 * TAU;
        bolt(commands, fx, pos, Vec2::from_angle(a), speed, damage, look);
    }
}

const BONE: Color = Color::srgb(0.92, 0.9, 0.8);
const BLOOD: Color = Color::srgb(0.85, 0.1, 0.2);
const SHADOW: Color = Color::srgb(0.55, 0.25, 0.9);
const FIRE: Color = Color::srgb(1.0, 0.5, 0.15);
const FROST: Color = Color::srgb(0.5, 0.8, 1.0);
const WEB: Color = Color::srgb(0.85, 0.85, 0.9);
const DANGER: Color = Color::srgb(1.0, 0.2, 0.15);

/// Sıradan düşmanların yeteneği için ekrandaki mermi / alan sınırı
const BOLT_BUDGET: usize = 90;
const HAZARD_BUDGET: usize = 8;

/// Hazırlanırken düşmanın aldığı renk (oyuncu ne geleceğini görsün)
const WINDUP_TINT: Color = Color::srgb(1.0, 0.9, 0.3);

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn use_abilities(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<EnemyArt>,
    fx: Res<FxArt>,
    beam_art: Res<crate::beam::BeamArt>,
    mut rng: ResMut<Rng>,
    mut hazards: MessageWriter<HazardMsg>,
    mut bursts: MessageWriter<BurstMsg>,
    clock: Res<crate::RunClock>,
    players: Query<&Transform, (With<Player>, Without<Downed>, Without<Enemy>)>,
    mut q: Query<(Entity, &mut Transform, &mut Sprite, &Enemy, &mut Ability, Option<&Boss>, Has<crate::enemy::Elite>), Without<Player>>,
    all: Query<(), With<Enemy>>,
    bolts: Query<(), With<EnemyBolt>>,
    live_hazards: Query<(), With<EnemyHazard>>,
) {
    // Kalabalıkta ekran mermiyle dolmasın: sıradan düşmanlar bu sınırları aşınca bekler
    let busy = bolts.iter().count() > BOLT_BUDGET || live_hazards.iter().count() > HAZARD_BUDGET;
    let party: Vec<Vec2> = players.iter().map(|t| t.translation.truncate()).collect();
    if party.is_empty() {
        return;
    }
    let dt = time.delta_secs();
    let mut alive = all.iter().count();
    // Yetenekler oyun ilerledikçe sıklaşır: ilk dakikada 2.5 kat seyrek, 6. dakikada tam
    let ramp = (0.4 + clock.elapsed / 60.0 * 0.1).min(1.0);
    for (entity, mut t, mut sprite, e, mut ab, boss, elite) in &mut q {
        let pos = t.translation.truncate();
        let Some(target) = party.iter().copied().min_by(|a, b| a.distance_squared(pos).total_cmp(&b.distance_squared(pos))) else {
            continue;
        };
        let dist = target.distance(pos);
        let dir = (target - pos).normalize_or(Vec2::X);
        // Boss canı yarının altındaysa öfkelenir: saldırılar sıklaşır
        let enraged = boss.is_some_and(|b| e.hp < b.max_hp * 0.5);
        let haste = if enraged { 0.6 } else { 1.0 };
        let kind = ab.kind;

        // ----- Süren aşamalar -----
        match ab.phase {
            Phase::Windup { t: left, target: aim } => {
                let left = left - dt;
                sprite.color = WINDUP_TINT;
                if left > 0.0 {
                    ab.phase = Phase::Windup { t: left, target: aim };
                    continue;
                }
                sprite.color = e.base_color;
                ab.phase = Phase::Idle;
                release(&mut commands, &mut hazards, &mut ab, entity, pos, aim, e.damage, &mut t);
                continue;
            }
            Phase::Fading { t: left, target: aim } => {
                let left = left - dt;
                if left > 0.0 {
                    sprite.color = e.base_color.with_alpha((left / 0.6).clamp(0.1, 1.0));
                    ab.phase = Phase::Fading { t: left, target: aim };
                    continue;
                }
                // Hedefin yanında belir
                let spot = aim + rng.unit_vec() * if kind == EnemyKind::Ghost { 110.0 } else { 160.0 };
                t.translation.x = spot.x;
                t.translation.y = spot.y;
                sprite.color = e.base_color;
                ab.phase = Phase::Idle;
                if matches!(kind, EnemyKind::Ghost | EnemyKind::DemonLord) {
                    bursts.write(BurstMsg { fx: Fx::BlastDark, pos: spot, size: 48.0 });
                }
                if kind == EnemyKind::VampireLord {
                    // Belirdiği yerde kan halkası
                    nova(&mut commands, &fx, spot, 10, rng.f32() * TAU, 150.0, e.damage * 0.4, Fx::Blood);
                } else if kind == EnemyKind::DemonLord {
                    // Belirdiği yerde karanlık halka
                    nova(&mut commands, &fx, spot, 12, rng.f32() * TAU, 160.0, e.damage * 0.4, Fx::Shadow);
                }
                continue;
            }
            Phase::Channel { t: left } => {
                let left = left - dt;
                ab.phase = if left > 0.0 { Phase::Channel { t: left } } else { Phase::Idle };
                continue;
            }
            Phase::Idle => {}
        }

        ab.timer -= dt * if boss.is_some() || elite { 1.0 } else { ramp };
        if ab.timer > 0.0 {
            continue;
        }
        // Dalgada gelen İblis / Kurt Adam elit değildir: elit yeteneklerini kullanmaz
        if matches!(kind, EnemyKind::Demon | EnemyKind::Werewolf) && !elite {
            ab.timer = 99.0;
            continue;
        }
        // Bosslar her zaman saldırır; diğerleri ekran doluysa biraz bekler (yalnızca hareket yetenekleri hariç)
        if busy && boss.is_none() && !matches!(kind, EnemyKind::Bat | EnemyKind::Imp | EnemyKind::Zombie) {
            ab.timer = rng.range(0.5, 1.5);
            continue;
        }

        // ----- Yeni hareket -----
        if !matches!(kind, EnemyKind::Bat | EnemyKind::Zombie) {
            commands.entity(entity).insert(crate::chars::PlayAttack(dir));
        }
        use EnemyKind::*;
        match kind {
            Bat => {
                // Yana süzülme: hangi yöne gideceği belli olmaz
                let side = Vec2::new(-dir.y, dir.x) * if rng.f32() < 0.5 { 1.0 } else { -1.0 };
                commands.entity(entity).insert(MoveOverride { vel: (side * 1.4 + dir * 0.6) * e.speed, t: 0.35 });
                ab.timer = rng.range(1.0, 1.8);
            }
            Zombie => {
                // Arada bir sendeleyerek hızlanır
                if dist < 300.0 {
                    commands.entity(entity).insert(MoveOverride { vel: dir * e.speed * 1.8, t: 0.6 });
                }
                ab.timer = rng.range(3.0, 5.0);
            }
            Skeleton => {
                if dist < 360.0 {
                    bolt(&mut commands, &fx, pos, dir, 200.0, e.damage * 0.6, Fx::Bone);
                }
                ab.timer = rng.range(3.0, 4.0);
            }
            Wolf | Werewolf => {
                if kind == Wolf || ab.step % 2 == 0 {
                    // Atılma: dur, sarıya dön, sonra hedefin olduğu yere hızla atıl
                    let range = if kind == Wolf { 260.0 } else { 340.0 };
                    if dist < range {
                        commands.entity(entity).insert(MoveOverride { vel: Vec2::ZERO, t: 0.45 });
                        ab.phase = Phase::Windup { t: 0.45, target: target + dir * 60.0 };
                        ab.timer = if kind == Wolf { 3.5 } else { 2.5 };
                        if kind == Werewolf {
                            ab.step += 1;
                        }
                    } else {
                        ab.timer = 0.5;
                    }
                } else {
                    // Kurt Adam'ın uluması: kurt sürüsü çağırır
                    for i in 0..3 {
                        if alive >= crate::enemy::MAX_ENEMIES {
                            break;
                        }
                        let p = pos + Vec2::from_angle(i as f32 / 3.0 * TAU) * 50.0;
                        spawn_enemy(&mut commands, &art, &mut rng, Wolf, p, EnemyAi::Chase, ab.scale, 0.0);
                        alive += 1;
                    }
                    ab.step += 1;
                    ab.timer = 3.0;
                }
            }
            Ghost => {
                if dist > 160.0 && dist < 520.0 {
                    ab.phase = Phase::Fading { t: 0.6, target };
                    ab.timer = rng.range(5.0, 7.0);
                } else {
                    ab.timer = 1.0;
                }
            }
            Imp => {
                // Etrafında dolan, sonra dal
                let side = Vec2::new(-dir.y, dir.x) * if rng.f32() < 0.5 { 1.0 } else { -1.0 };
                if dist < 220.0 {
                    commands.entity(entity).insert(MoveOverride { vel: (side * 1.2 - dir * 0.3) * e.speed, t: 1.0 });
                }
                ab.timer = rng.range(2.0, 3.0);
            }
            Spider => {
                if dist < 380.0 {
                    bolt_ex(&mut commands, &fx, pos, dir, 180.0, e.damage * 0.3, Fx::Web, 1.5, None, 4.0);
                }
                ab.timer = rng.range(4.5, 6.0);
            }
            Brute => {
                // Ogre'lerin hepsi aynı anda vurmasın: yarısı bu turu pas geçer
                if dist < 170.0 && rng.f32() < 0.5 {
                    commands.entity(entity).insert(MoveOverride { vel: Vec2::ZERO, t: 0.9 });
                    hazards.write(HazardMsg { pos, radius: 90.0, damage: e.damage * 1.1, fuse: 1.0, linger: 0.2, slow: 0.0, color: DANGER });
                    ab.timer = rng.range(4.0, 6.0);
                } else {
                    ab.timer = 0.5;
                }
            }
            Wraith => {
                if dist < 440.0 {
                    fan(&mut commands, &fx, pos, dir, 3, 0.6, 180.0, e.damage * 0.5, Fx::Shadow);
                }
                ab.timer = rng.range(4.0, 5.0);
            }
            Archer => {
                if dist < 480.0 {
                    fan(&mut commands, &fx, pos, dir, 3, 0.4, 220.0, e.damage * 0.7, Fx::Arrow);
                }
                ab.timer = rng.range(5.5, 7.0);
            }
            Necromancer => {
                for _ in 0..2 {
                    if alive >= crate::enemy::MAX_ENEMIES {
                        break;
                    }
                    let k = if rng.f32() < 0.5 { Skeleton } else { Zombie };
                    let p = pos + rng.unit_vec() * 40.0;
                    spawn_enemy(&mut commands, &art, &mut rng, k, p, EnemyAi::Chase, ab.scale, 0.0);
                    alive += 1;
                }
                ab.timer = rng.range(8.0, 10.0);
            }
            FireImp => {
                ab.timer = 99.0; // ateş topunu enemy::ranged_fire atar
            }
            Demon => {
                if ab.step % 2 == 0 {
                    nova(&mut commands, &fx, pos, 10, rng.f32() * TAU, 160.0, e.damage * 0.4, Fx::Fireball);
                } else {
                    commands.entity(entity).insert(MoveOverride { vel: Vec2::ZERO, t: 1.0 });
                    hazards.write(HazardMsg { pos, radius: 150.0, damage: e.damage * 0.9, fuse: 1.1, linger: 0.2, slow: 0.0, color: DANGER });
                }
                ab.step += 1;
                ab.timer = 3.5;
            }
            // ----- Bosslar -----
            VampireLord => {
                match ab.step % 3 {
                    0 => {
                        // Yarasa sürüsü
                        for i in 0..6 {
                            if alive >= crate::enemy::MAX_ENEMIES {
                                break;
                            }
                            let p = pos + Vec2::from_angle(i as f32 / 6.0 * TAU) * 70.0;
                            spawn_enemy(&mut commands, &art, &mut rng, Bat, p, EnemyAi::Chase, ab.scale, 0.0);
                            alive += 1;
                        }
                    }
                    1 => fan(&mut commands, &fx, pos, dir, 7, 0.9, 200.0, e.damage * 0.4, Fx::Blood),
                    _ => {
                        // Kaybolup bir oyuncunun yanında belirir, kan halkası saçar
                        let who = party[rng.index(party.len())];
                        ab.phase = Phase::Fading { t: 0.6, target: who };
                    }
                }
                ab.step += 1;
                ab.timer = 3.0 * haste;
            }
            Lich => {
                match ab.step % 3 {
                    0 => nova(&mut commands, &fx, pos, 14, rng.f32() * TAU, 160.0, e.damage * 0.35, Fx::Ice),
                    1 => {
                        for i in 0..5 {
                            if alive >= crate::enemy::MAX_ENEMIES {
                                break;
                            }
                            let p = pos + Vec2::from_angle(i as f32 / 5.0 * TAU) * 90.0;
                            spawn_enemy(&mut commands, &art, &mut rng, Skeleton, p, EnemyAi::Chase, ab.scale, 0.0);
                            alive += 1;
                        }
                    }
                    _ => {
                        // Her oyuncunun altında buz alanı: yavaşlatır
                        for p in &party {
                            hazards.write(HazardMsg { pos: *p, radius: 90.0, damage: e.damage * 0.5, fuse: 1.3, linger: 1.2, slow: 2.0, color: FROST });
                        }
                    }
                }
                ab.step += 1;
                ab.timer = 3.2 * haste;
            }
            Dragon => {
                match ab.step % 3 {
                    0 => {
                        // Yön uyarısı + sabit yönlü, kaçılabilir ışın; diğer alev mermileri değişmez.
                        let duration = crate::beam::WARNING + crate::beam::DURATION;
                        commands.entity(entity).insert(MoveOverride { vel: Vec2::ZERO, t: duration + 0.1 });
                        crate::beam::spawn(&mut commands, &beam_art, entity, dir, e.damage, &mut rng);
                        ab.phase = Phase::Channel { t: duration };
                    }
                    1 => {
                        // Hücum
                        commands.entity(entity).insert(MoveOverride { vel: Vec2::ZERO, t: 0.7 });
                        ab.phase = Phase::Windup { t: 0.7, target: target + dir * 120.0 };
                    }
                    _ => {
                        // Göktaşları: oyuncuların çevresine düşer
                        for p in &party {
                            for _ in 0..3 {
                                let spot = *p + rng.unit_vec() * rng.range(0.0, 140.0);
                                hazards.write(HazardMsg { pos: spot, radius: 70.0, damage: e.damage * 0.6, fuse: rng.range(1.2, 1.8), linger: 0.25, slow: 0.0, color: FIRE });
                            }
                        }
                    }
                }
                ab.step += 1;
                ab.timer = 3.4 * haste;
            }
            OrcWarlord => {
                match ab.step % 3 {
                    0 => {
                        // Savaş çığlığı: ogre ve kurt çağırır
                        for i in 0..4 {
                            if alive >= crate::enemy::MAX_ENEMIES {
                                break;
                            }
                            let k = if i % 2 == 0 { Brute } else { Wolf };
                            let p = pos + Vec2::from_angle(i as f32 / 4.0 * TAU) * 90.0;
                            spawn_enemy(&mut commands, &art, &mut rng, k, p, EnemyAi::Chase, ab.scale, 0.0);
                            alive += 1;
                        }
                    }
                    1 => {
                        // Hücum: durur, sonra hedefin ötesine kadar dalar
                        commands.entity(entity).insert(MoveOverride { vel: Vec2::ZERO, t: 0.6 });
                        ab.phase = Phase::Windup { t: 0.6, target: target + dir * 140.0 };
                    }
                    _ => {
                        // Yer sarsıntısı: önce yakın, sonra geniş halka
                        commands.entity(entity).insert(MoveOverride { vel: Vec2::ZERO, t: 1.0 });
                        hazards.write(HazardMsg { pos, radius: 170.0, damage: e.damage, fuse: 1.0, linger: 0.2, slow: 0.0, color: DANGER });
                        hazards.write(HazardMsg { pos, radius: 290.0, damage: e.damage * 0.5, fuse: 1.7, linger: 0.2, slow: 1.0, color: DANGER });
                    }
                }
                ab.step += 1;
                ab.timer = 3.2 * haste;
            }
            BoneKing => {
                match ab.step % 3 {
                    0 => nova(&mut commands, &fx, pos, 16, rng.f32() * TAU, 170.0, e.damage * 0.35, Fx::Bone),
                    1 => {
                        // Kemik muhafızlar
                        for i in 0..6 {
                            if alive >= crate::enemy::MAX_ENEMIES {
                                break;
                            }
                            let p = pos + Vec2::from_angle(i as f32 / 6.0 * TAU) * 100.0;
                            spawn_enemy(&mut commands, &art, &mut rng, Skeleton, p, EnemyAi::Chase, ab.scale, 0.0);
                            alive += 1;
                        }
                    }
                    _ => {
                        // Her oyuncuya kemik yelpazesi
                        for p in &party {
                            let to = (*p - pos).normalize_or(dir);
                            fan(&mut commands, &fx, pos, to, 5, 0.7, 210.0, e.damage * 0.4, Fx::Bone);
                        }
                    }
                }
                ab.step += 1;
                ab.timer = 3.0 * haste;
            }
            DemonLord => {
                match ab.step % 3 {
                    0 => {
                        // Cehennem halkası: ateş ve karanlık iç içe
                        nova(&mut commands, &fx, pos, 14, rng.f32() * TAU, 170.0, e.damage * 0.35, Fx::Fireball);
                        nova(&mut commands, &fx, pos, 8, rng.f32() * TAU, 120.0, e.damage * 0.35, Fx::Shadow);
                    }
                    1 => {
                        // Oyuncuların altında yanan cehennem ateşi
                        for p in &party {
                            hazards.write(HazardMsg { pos: *p, radius: 100.0, damage: e.damage * 0.35, fuse: 1.2, linger: 2.5, slow: 0.0, color: FIRE });
                        }
                    }
                    _ => {
                        // Kaybolup bir oyuncunun yanında belirir
                        let who = party[rng.index(party.len())];
                        ab.phase = Phase::Fading { t: 0.6, target: who };
                    }
                }
                ab.step += 1;
                ab.timer = 3.0 * haste;
            }
        }
    }
}

/// Hazırlığı biten hareketi yap (şimdilik: atılma)
#[allow(clippy::too_many_arguments)]
fn release(
    commands: &mut Commands,
    _hazards: &mut MessageWriter<HazardMsg>,
    ab: &mut Ability,
    entity: Entity,
    pos: Vec2,
    aim: Vec2,
    _damage: f32,
    _t: &mut Transform,
) {
    let dir = (aim - pos).normalize_or(Vec2::X);
    let (speed, time) = match ab.kind {
        EnemyKind::Wolf => (380.0, 0.4),
        EnemyKind::Werewolf => (460.0, 0.45),
        EnemyKind::Dragon => (520.0, 0.6),
        EnemyKind::OrcWarlord => (500.0, 0.55),
        _ => (300.0, 0.3),
    };
    commands.entity(entity).insert(MoveOverride { vel: dir * speed, t: time });
}

/// Tehlikeli alan isteklerini çizer.
fn frost_warning(fuse: f32) -> f32 {
    0.08 + 0.12 * ((fuse * 6.0).sin() * 0.5 + 0.5)
}

fn fire_warning(fuse: f32, overlapping: usize) -> f32 {
    // Tam opak kenarlar bile üst üste %40'ı geçmesin: 1 - (1 - alfa)^n <= 0,40.
    frost_warning(fuse).min(0.12).min(1.0 - 0.6001_f32.powf(1.0 / overlapping.max(1) as f32))
}

fn spawn_hazards(
    mut commands: Commands,
    mut reader: MessageReader<HazardMsg>,
    mut glow: ResMut<crate::glow::Glow>,
    mut images: ResMut<Assets<Image>>,
) {
    for h in reader.read() {
        let frost = h.slow > 0.0;
        let (image, size) = glow.halo(h.radius, &mut images);
        // Önceki buz alanlarının fizik merkezi korunur. Diğer alanlarda da yalnız
        // Sprite'ın GlobalTransform'u pixel_grid tarafından yuvarlanır.
        let pos = if frost { (h.pos / crate::ground::SCALE).round() * crate::ground::SCALE } else { h.pos };
        commands.spawn((
            EnemyHazard { radius: h.radius, damage: h.damage, fuse: h.fuse, linger: h.linger, slow: h.slow, color: h.color },
            GameEntity,
            Sprite {
                image,
                color: h.color.with_alpha(if frost { frost_warning(h.fuse) } else if h.color == SHADOW { 0.15 } else { 0.08 }),
                custom_size: Some(size),
                ..default()
            },
            Transform::from_translation(pos.extend(2.0)),
        ));
    }
}

/// Uyarı yavaşça koyulaşır, patlayınca parlar, sonra söner.
fn tick_hazards(
    mut commands: Commands,
    time: Res<Time>,
    mut bursts: MessageWriter<BurstMsg>,
    mut q: Query<(Entity, &mut EnemyHazard, &Transform, &mut Sprite)>,
) {
    let dt = time.delta_secs();
    let fire_disks: Vec<_> = q.iter()
        .filter(|(_, h, _, _)| h.fuse > 0.0 && h.slow == 0.0 && h.color != SHADOW)
        .map(|(_, h, t, _)| (t.translation.truncate(), h.radius.ceil()))
        .collect();
    for (e, mut h, t, mut sprite) in &mut q {
        let alpha = if h.fuse > 0.0 {
            h.fuse -= dt;
            if h.fuse <= 0.0 {
                // Patlama anı: alanın rengine göre efekt
                let fx = if h.slow > 0.0 { Fx::BlastFrost } else if h.color == SHADOW { Fx::BlastDark } else { Fx::BlastFire };
                bursts.write(BurstMsg { fx, pos: t.translation.truncate(), size: h.radius * 1.6 });
            }
            // Patlamaya yaklaştıkça yanıp söner
            if h.slow > 0.0 {
                frost_warning(h.fuse)
            } else if h.color == SHADOW {
                0.15 + 0.25 * (1.0 - (h.fuse * 6.0).sin().abs() * 0.5)
            } else {
                let overlapping = fire_disks.iter().filter(|(pos, radius)| {
                    pos.distance_squared(t.translation.truncate()) <= (radius + h.radius.ceil()).powi(2)
                }).count();
                fire_warning(h.fuse, overlapping)
            }
        } else {
            h.linger -= dt;
            if h.linger <= -0.3 {
                commands.entity(e).despawn();
                continue;
            }
            // Buzun geniş hasar alanı sprite söndükten sonra da okunur; dokusuz disk baskın olmasın.
            let active_alpha = if h.slow > 0.0 { 0.2 } else { 0.6 };
            if h.linger > 0.0 { active_alpha } else { active_alpha * (1.0 + h.linger / 0.3) }
        };
        sprite.color = h.color.with_alpha(alpha.clamp(0.0, 1.0));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn kan_halkasi_ve_yelpazesi_cikista_ayrilir_ve_ilk_onda_govdeye_degmez() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default(),
            bevy::image::ImagePlugin::default_nearest()))
            .init_asset::<TextureAtlasLayout>()
            .add_message::<BurstMsg>()
            .add_plugins(crate::fx::FxPlugin);
        app.update();
        for pattern in 0..2 {
            for angle in 0..32 {
                let world = app.world_mut();
                world.resource_scope(|world, fx: Mut<FxArt>| {
                    let mut commands = world.commands();
                    let a = angle as f32 * TAU / 32.0;
                    if pattern == 0 {
                        nova(&mut commands, &fx, Vec2::ZERO, 10, a, 150.0, 14.0, Fx::Blood);
                    } else {
                        fan(&mut commands, &fx, Vec2::ZERO, Vec2::from_angle(a), 7, 0.9, 200.0, 14.0, Fx::Blood);
                    }
                });
                world.flush();
                let bolts: Vec<_> = world.query::<(Entity, &EnemyBolt, &Transform, &Sprite)>()
                    .iter(world).map(|(e, b, t, s)| (e, b.vel, t.translation.truncate(), s.custom_size.unwrap())).collect();
                for (i, (_, _, p, size)) in bolts.iter().enumerate() {
                    for (_, _, q, other_size) in &bolts[i + 1..] {
                        let gap = (*p - *q).abs() - (*size + *other_size) * 0.5;
                        assert!(gap.max_element() >= 2.0 * crate::ground::SCALE,
                            "küreler arasında iki sanat pikseli: {pattern}/{angle}: {gap:?}");
                    }
                }
                // Vampirin en geniş 40×44 karesi, 128/40 ölçek; fizik dairesi değil görsel kutu.
                let body = Rect::new(-64.0, -80.0, 64.0, 64.0);
                for step in 0..=10 {
                    let dt = step as f32 * 0.01;
                    let overlap = bolts.iter().filter(|(_, vel, p, size)| {
                        let orb = Rect::from_center_size(*p + *vel * dt, *size);
                        // Boss ilk 0,1 sn'de en çok 7 birim yürüyebilir; kutuyu o kadar genişlet.
                        let padding = Vec2::splat(7.0);
                        (orb.min.cmplt(body.max + padding) & orb.max.cmpgt(body.min - padding)).all()
                    }).count();
                    assert!(overlap <= 2, "{pattern}/{angle}/{dt}: {overlap} küre gövdede");
                }
                for (e, ..) in bolts { world.despawn(e); }
            }
        }
    }

    #[test]
    fn buz_uyarisi_sekiz_yirmi_yuzde_araliginda() {
        let mut low = 1.0_f32;
        let mut high = 0.0_f32;
        for i in 0..10000 {
            let alpha = frost_warning(i as f32 * 0.001);
            assert!((0.08..=0.20).contains(&alpha));
            low = low.min(alpha);
            high = high.max(alpha);
        }
        assert!(low < 0.081 && high > 0.199);
    }

    #[test]
    fn uc_ates_uyarisinin_kenari_dahil_toplam_ortmesi_yuzde_kirki_gecmez() {
        let mut app = App::new();
        app.insert_resource(Time::<()>::default())
            .init_resource::<Assets<Image>>()
            .add_plugins(crate::glow::GlowPlugin)
            .add_message::<HazardMsg>()
            .add_message::<BurstMsg>()
            .add_systems(Update, (spawn_hazards, tick_hazards).chain());
        for pos in [Vec2::ZERO, Vec2::ZERO, Vec2::ZERO, Vec2::splat(1000.0)] {
            app.world_mut().write_message(HazardMsg {
                pos, radius: 90.0, damage: 10.0, fuse: TAU / 24.0, linger: 0.2, slow: 0.0, color: DANGER,
            });
        }
        app.update();
        for i in 0..1000 {
            // Ayrı fazlardaki gerçek sprite/doku alfalarını çarpar; tek alfayı
            // üçüncü kuvvete yükseltmek farklı evredeki diskleri doğrulamaz.
            let fuse = 0.01 + i as f32 * 0.01;
            let world = app.world_mut();
            for (j, mut h) in world.query::<&mut EnemyHazard>().iter_mut(world).enumerate() {
                h.fuse = fuse + j as f32 * 0.17;
            }
            app.update();
            let world = app.world_mut();
            let mut layers = Vec::new();
            for (h, t, sprite) in world.query::<(&EnemyHazard, &Transform, &Sprite)>().iter(world) {
                let alpha = sprite.color.alpha();
                assert!((0.08..=0.12).contains(&alpha));
                if t.translation.truncate() == Vec2::ZERO {
                    let image = world.resource::<Assets<Image>>().get(&sprite.image).unwrap();
                    layers.push((alpha, image.data.as_ref().unwrap().clone()));
                } else {
                    assert_eq!(alpha, frost_warning(h.fuse).min(0.12));
                }
            }
            assert_eq!(layers.len(), 3);
            for pixel in 0..layers[0].1.len() / 4 {
                let transmission: f32 = layers.iter().map(|(alpha, data)| {
                    1.0 - alpha * data[pixel * 4 + 3] as f32 / 255.0
                }).product();
                assert!(1.0 - transmission <= 0.40, "gerçek toplam örtme");
            }
        }
        // Çok sayıda çakışmada mevcut ek sınır da korunur.
        for n in 1..=90 {
            let transmission: f32 = (0..n).map(|i| 1.0 - fire_warning(i as f32 * 0.17, n)).product();
            assert!(1.0 - transmission <= 0.400001);
        }
    }

    #[test]
    fn kirmizi_uyarinin_fizigi_suresi_ve_rengi_degismez() {
        let mut app = App::new();
        app.insert_resource(Time::<()>::default())
            .init_resource::<Assets<Image>>()
            .add_plugins(crate::glow::GlowPlugin)
            .add_message::<HazardMsg>()
            .add_message::<BurstMsg>()
            .add_systems(Update, (spawn_hazards, tick_hazards).chain());
        let pos = Vec2::new(0.37, -0.91);
        app.world_mut().write_message(HazardMsg {
            pos, radius: 170.0, damage: 37.0, fuse: 1.0, linger: 0.2, slow: 0.0, color: DANGER,
        });
        app.update();
        let mut visual = None;
        for dt in [0.0, 0.4, 0.6, 0.1] {
            app.world_mut().resource_mut::<Time>().advance_by(Duration::from_secs_f32(dt));
            app.update();
            let world = app.world_mut();
            let (h, t, sprite) = world.query::<(&EnemyHazard, &Transform, &Sprite)>().single(world).unwrap();
            assert_eq!(t.translation.truncate(), pos);
            assert_eq!(h.radius, 170.0);
            assert_eq!(h.damage, 37.0);
            assert_eq!(h.slow, 0.0);
            assert_eq!(sprite.color.with_alpha(1.0), DANGER);
            let current = (sprite.image.clone(), sprite.custom_size, t.scale);
            assert_eq!(current.1, Some(Vec2::splat(340.0)));
            assert_eq!(current.2, Vec3::ONE);
            if let Some(ref original) = visual { assert_eq!(&current, original); }
            visual = Some(current);
        }
        let world = app.world_mut();
        let h = world.query::<&EnemyHazard>().single(world).unwrap();
        assert!(h.active());
        assert!((h.linger - 0.1).abs() < 0.0001);
        let bursts: Vec<_> = world.resource_mut::<Messages<BurstMsg>>().drain().collect();
        assert_eq!(bursts.len(), 1);
        assert_eq!(bursts[0].fx, Fx::BlastFire);
        assert_eq!(bursts[0].pos, pos);
        app.world_mut().resource_mut::<Time>().advance_by(Duration::from_secs_f32(0.41));
        app.update();
        let world = app.world_mut();
        assert_eq!(world.query::<&EnemyHazard>().iter(world).count(), 0);
    }

    #[test]
    fn lic_buz_alani_sprite_altinda_saydam_kalir_ve_patlama_gonderir() {
        let mut app = App::new();
        app.insert_resource(Time::<()>::default())
            .init_resource::<Assets<Image>>()
            .add_plugins(crate::glow::GlowPlugin)
            .add_message::<HazardMsg>()
            .add_message::<BurstMsg>()
            .add_systems(Update, (spawn_hazards, tick_hazards).chain());
        app.world_mut().write_message(HazardMsg {
            pos: Vec2::ZERO, radius: 90.0, damage: 20.0, fuse: 1.3, linger: 1.2, slow: 2.0, color: FROST,
        });
        app.update();
        app.world_mut().resource_mut::<Time>().advance_by(Duration::from_secs_f32(1.3));
        app.update();
        let bursts: Vec<_> = app.world_mut().resource_mut::<Messages<BurstMsg>>().drain().collect();
        assert_eq!(bursts.len(), 1);
        assert_eq!(bursts[0].fx, Fx::BlastFrost);
        app.world_mut().resource_mut::<Time>().advance_by(Duration::from_secs_f32(0.1));
        app.update();
        let world = app.world_mut();
        let (h, t, sprite) = world.query::<(&EnemyHazard, &Transform, &Sprite)>().single(world).unwrap();
        assert!(h.active());
        assert_eq!(h.radius, 90.0);
        assert_eq!(h.slow, 2.0);
        assert!(t.translation.z < 9.5);
        assert_eq!(sprite.color.alpha(), 0.2);
    }
}
