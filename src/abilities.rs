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
//! - Nekromant: yere mühür açar, ölüler mühürden doğrulur
//! - Ateş İblisi: düştüğü yerde yanan ateş topu (bkz. enemy.rs)
//! - Elitler ve bosslar: 2-3 saldırıyı sırayla yapar, canı yarının altına inince hızlanır.
//!
//! Tehlikeli alanlar önce soluk kırmızı bir uyarı olarak görünür, sonra patlar; oyuncunun
//! kaçmak için zamanı olur. Hasar player::contact_damage içinde uygulanır.

use crate::chars::{BossMove, CharAnim, PlayAttack, PlayMove};
use crate::enemy::{Boss, Enemy, EnemyArt, EnemyBolt, EnemyKind, spawn_enemy, EnemyAi};
use crate::fx::{BurstMsg, Fx, FxArt};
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

/// Patlamaya başlayan şişkin ceset: süre dolunca yok olur
#[derive(Component)]
pub struct Fused(pub f32);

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
    material: Handle<ColorMaterial>,
}

impl EnemyHazard {
    /// Cadı'nın zehir birikintisi mi
    pub fn poison(&self) -> bool {
        self.color == POISON
    }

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
    /// Boss saldırıya hazırlanıyor: `t` dolunca saldırı çıkar. Animasyon `lead` saniye kala
    /// başlar, böylece vurduğu kare saldırıyla aynı ana denk gelir. `jump`: sıçrama
    Cast { t: f32, lead: f32, mv: Option<BossMove>, target: Vec2, jump: bool },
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
    /// Öfkelenme animasyonu bir kez oynar
    enraged: bool,
    /// Yakındaki oyuncuya pençe / ısırık / çekiç hareketi için bekleme
    melee: f32,
}

impl Ability {
    pub fn new(kind: EnemyKind, scale: f32, first: f32) -> Self {
        Self { kind, timer: first, phase: Phase::Idle, step: 0, scale, enraged: false, melee: 0.0 }
    }
}

pub struct AbilitiesPlugin;

impl Plugin for AbilitiesPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<HazardMsg>()
            .add_systems(Startup, crate::beam::load)
            .add_systems(Update, (use_abilities, burst_bloats, rise, crate::beam::tick, spawn_hazards, tick_hazards).chain().in_set(GameSet::Weapons));
    }
}

/// Nekromant'ın mühründen doğrulacak ölü
#[derive(Component)]
struct Rising {
    kind: EnemyKind,
    pos: Vec2,
    scale: f32,
    t: f32,
}

/// Mührün açılmasından ölünün doğrulmasına kadar geçen süre
const RISE_TIME: f32 = 0.6;

fn rise(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<EnemyArt>,
    strips: Res<crate::strips::Strips>,
    mut rng: ResMut<Rng>,
    blessings: Res<crate::events::Blessings>,
    mut q: Query<(Entity, &mut Rising)>,
) {
    let dt = time.delta_secs() * blessings.time_mult();
    for (e, mut r) in &mut q {
        if r.t == RISE_TIME {
            let (mut look, anchor, anim) = strips.play(crate::strips::Art::CallDead, 1.6);
            look.color = Color::WHITE.with_alpha(0.9);
            commands.spawn((look, anchor, anim, GameEntity, Transform::from_translation((r.pos + Vec2::new(0.0, -20.0)).extend(4.5))));
        }
        r.t -= dt;
        if r.t <= 0.0 {
            spawn_enemy(&mut commands, &art, &mut rng, r.kind, r.pos, EnemyAi::Chase, r.scale, 0.0);
            commands.entity(e).despawn();
        }
    }
}

fn burst_bloats(mut commands: Commands, time: Res<Time>, mut puffs: MessageWriter<crate::vfx::SpawnPuff>, mut q: Query<(Entity, &Transform, &mut Fused)>) {
    for (e, t, mut f) in &mut q {
        f.0 -= time.delta_secs();
        if f.0 <= 0.0 {
            puffs.write(crate::vfx::SpawnPuff { pos: t.translation.truncate(), size: 96.0 });
            commands.entity(e).despawn();
        }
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
) -> Entity {
    let (sprite, anim, rotation) = fx.projectile(look, dir);
    commands.spawn((
        EnemyBolt { vel: dir * speed, damage, life, pulse: look != Fx::Ice, slow, pool },
        GameEntity,
        sprite,
        anim,
        Transform::from_translation((pos + dir * 16.0).extend(8.5)).with_rotation(rotation),
    ))
    .id()
}

#[allow(clippy::too_many_arguments)]
fn fan(commands: &mut Commands, fx: &FxArt, pos: Vec2, dir: Vec2, n: usize, spread: f32, speed: f32, damage: f32, look: Fx) {
    let base = dir.to_angle();
    for i in 0..n {
        let a = if n == 1 { base } else { base - spread * 0.5 + spread * i as f32 / (n - 1) as f32 };
        bolt(commands, fx, pos, Vec2::from_angle(a), speed, damage, look);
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
pub(crate) const SHADOW: Color = Color::srgb(0.55, 0.25, 0.9);
pub(crate) const FIRE: Color = Color::srgb(1.0, 0.5, 0.15);
pub(crate) const FROST: Color = Color::srgb(0.5, 0.8, 1.0);
const WEB: Color = Color::srgb(0.85, 0.85, 0.9);
const DANGER: Color = Color::srgb(1.0, 0.2, 0.15);
pub(crate) const POISON: Color = Color::srgb(0.35, 0.95, 0.2);
/// Örümcek Ana'nın ineceği yer: koyu kızıl uyarı
pub(crate) const LEAP: Color = Color::srgb(0.7, 0.16, 0.3);
/// Kaya / toprak alanları: patlayınca ateş yerine toz kalkar
pub(crate) const STONE: Color = Color::srgb(0.75, 0.6, 0.4);
/// Kadim Kök'ün kökleri: patlayınca yerden sivri kökler çıkar
pub(crate) const ROOT: Color = Color::srgb(0.6, 0.75, 0.25);

/// Havada bundan çok mermi varken sıradan atıcılar bekler (tek oyuncu; her ek oyuncu için artar).
/// Sınır olmayınca kalabalıkta mermiden kaçacak yer kalmıyordu
const SHOT_BUDGET: usize = 5;
const SHOT_PER_EXTRA_PLAYER: usize = 2;
/// Sıradan atıcıların mermi hızı: oyuncudan (170) yavaş, yana çekilmeye vakit kalsın
const SHOT_SPEED: f32 = 155.0;
/// Aynı anda en fazla bu kadar zehir birikintisi: cadılar kalabalıkta ekranı yeşile boyuyordu
const POISON_BUDGET: usize = 2;
const HAZARD_BUDGET: usize = 8;

/// Hazırlanırken düşmanın aldığı renk (oyuncu ne geleceğini görsün)
const WINDUP_TINT: Color = Color::srgb(1.0, 0.9, 0.3);

/// Saldırıları animasyonla eşlenen bosslar
fn is_boss_kind(k: EnemyKind) -> bool {
    use EnemyKind::*;
    matches!(k, VampireLord | Lich | Dragon | OrcWarlord | BoneKing | DemonLord | SpiderQueen | StoneGolem)
}

/// Mermilerin çıktığı yer: ejderhanın ve örümceğin ağzı
fn mouth(kind: EnemyKind, pos: Vec2, dir: Vec2) -> Vec2 {
    match kind {
        // 2 boyutlu çizim yalnız sağa / sola bakar: ağız hep o yanda
        EnemyKind::Dragon => pos + Vec2::new(dir.x.signum() * 108.0, -16.0),
        EnemyKind::SpiderQueen => pos + Vec2::new(dir.x.signum() * 52.0, -18.0),
        _ => pos,
    }
}

/// Saldırının planı: (hazırlık süresi, yerde uyarı süresi, hareket, hareketin vurduğu ana kadar geçen
/// süre, sıçrama mı). Kare numaraları 2 boyutlu boss sayfalarındaki sıra: ağız açılır / kol iner / yere konar.
fn plan_cast(kind: EnemyKind, step: u32, anim: Option<&CharAnim>) -> (f32, f32, Option<BossMove>, f32, bool) {
    use EnemyKind::*;
    let (mv, frame, warn): (BossMove, usize, f32) = match (kind, step) {
        (Dragon, 0) => (BossMove::Shot, 2, 0.0),
        (Dragon, 1) => (BossMove::Roar, 1, 0.0),
        (Dragon, _) => (BossMove::Slam, 3, 1.4),
        (SpiderQueen, 0) => (BossMove::Shot, 2, 0.0),
        (SpiderQueen, 1) => (BossMove::Roar, 1, 0.0),
        (SpiderQueen, _) => (BossMove::Slam, 3, 1.1),
        (StoneGolem, 0) => (BossMove::Slam, 3, 1.0),
        (StoneGolem, 1) => (BossMove::Roar, 1, 1.4),
        (StoneGolem, _) => (BossMove::Shot, 2, 1.1),
        // Diğer bossların tek saldırı animasyonu var
        _ => return (0.3, 0.0, None, 0.3, false),
    };
    let lead = anim.and_then(|a| a.move_times(mv, frame)).map_or(0.3, |t| t.0);
    let total = warn.max(lead);
    (total, if warn > 0.0 { total } else { 0.0 }, Some(mv), lead, kind == SpiderQueen && step == 2)
}

fn start_anim(commands: &mut Commands, entity: Entity, mv: Option<BossMove>, dir: Vec2) {
    match mv {
        Some(m) => commands.entity(entity).insert(PlayMove(m, dir)),
        None => commands.entity(entity).insert(PlayAttack(dir)),
    };
}

/// Yerdeki kırmızı uyarılar: hazırlık bitince (boss vurduğu anda) patlar
#[allow(clippy::too_many_arguments)]
fn telegraph(
    hazards: &mut MessageWriter<HazardMsg>,
    rng: &mut Rng,
    kind: EnemyKind,
    step: u32,
    pos: Vec2,
    target: Vec2,
    party: &[Vec2],
    damage: f32,
    fuse: f32,
) {
    let mut zone = |pos: Vec2, radius: f32, damage: f32, fuse: f32, slow: f32, color: Color| {
        hazards.write(HazardMsg { pos, radius, damage, fuse, linger: 0.2, slow, color });
    };
    match (kind, step) {
        // Ejderha: oyuncuların çevresine göktaşları
        (EnemyKind::Dragon, _) => {
            for p in party {
                for _ in 0..3 {
                    let spot = *p + rng.unit_vec() * rng.range(0.0, 140.0);
                    zone(spot, 70.0, damage * 0.6, fuse + rng.range(0.0, 0.5), 0.0, FIRE);
                }
            }
        }
        // Örümcek: ineceği yer
        (EnemyKind::SpiderQueen, _) => zone(target, 110.0, damage, fuse, 2.0, LEAP),
        // Golem: her oyuncuya doğru sırayla patlayan yer yarığı
        (EnemyKind::StoneGolem, 0) => {
            for p in party {
                let to = (*p - pos).normalize_or(Vec2::X);
                for i in 0..6 {
                    zone(pos + to * (80.0 + i as f32 * 70.0), 48.0, damage * 0.8, fuse + i as f32 * 0.13, 0.0, STONE);
                }
            }
        }
        // Golem: kaya yağmuru
        (EnemyKind::StoneGolem, 1) => {
            for p in party {
                zone(*p, 60.0, damage * 0.6, fuse, 0.0, STONE);
                for _ in 0..4 {
                    zone(*p + rng.unit_vec() * rng.range(80.0, 200.0), 60.0, damage * 0.6, fuse + rng.range(0.0, 0.7), 0.0, STONE);
                }
            }
        }
        // Golem: çekiç darbesi
        (EnemyKind::StoneGolem, _) => zone(pos, 180.0, damage, fuse, 1.5, STONE),
        _ => {}
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn use_abilities(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<EnemyArt>,
    fx: Res<FxArt>,
    beam_art: Res<crate::beam::BeamArt>,
    mut rng: ResMut<Rng>,
    mut hazards: MessageWriter<HazardMsg>,
    clock: Res<crate::RunClock>,
    players: Query<&Transform, (With<Player>, Without<Downed>, Without<Enemy>)>,
    mut q: Query<(Entity, &mut Transform, &mut Sprite, &Enemy, &mut Ability, Option<&Boss>, Has<crate::enemy::Elite>, Option<&CharAnim>), Without<Player>>,
    all: Query<(), With<Enemy>>,
    bolts: Query<(), With<EnemyBolt>>,
    live_hazards: Query<&EnemyHazard>,
    blessings: Res<crate::events::Blessings>,
    view: Res<crate::player::View>,
) {
    // Kalabalıkta ekran mermiyle dolmasın: sıradan düşmanlar bu sınırları aşınca bekler
    let busy = live_hazards.iter().count() > HAZARD_BUDGET;
    let party: Vec<Vec2> = players.iter().map(|t| t.translation.truncate()).collect();
    if party.is_empty() {
        return;
    }
    let shot_budget = SHOT_BUDGET + (party.len() - 1) * SHOT_PER_EXTRA_PLAYER;
    let mut flying = bolts.iter().count();
    let dt = time.delta_secs() * blessings.time_mult();
    let mut alive = all.iter().count();
    let mut pools = live_hazards.iter().filter(|h| h.poison()).count();
    // Yetenekler oyun ilerledikçe sıklaşır: ilk dakikada 2.5 kat seyrek, 6. dakikada tam
    let ramp = (0.4 + clock.elapsed / 60.0 * 0.1).min(1.0);
    for (entity, mut t, mut sprite, e, mut ab, boss, elite, anim) in &mut q {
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
        // Saldırının ortasında araya girmesin
        if enraged && !ab.enraged && matches!(ab.phase, Phase::Idle) {
            ab.enraged = true;
            if let Some((_, total)) = anim.and_then(|a| a.move_times(BossMove::Enrage, 0)) {
                commands.entity(entity).insert((MoveOverride { vel: Vec2::ZERO, t: total }, PlayMove(BossMove::Enrage, dir)));
                ab.timer = ab.timer.max(total);
            }
        }
        // Bu karede hazırlığı biten boss saldırısı
        let mut fire = false;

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
                let spot = aim
                    + rng.unit_vec()
                        * match kind {
                            EnemyKind::Ghost => 110.0,
                            EnemyKind::Shade => 90.0,
                            _ => 160.0,
                        };
                t.translation.x = spot.x;
                t.translation.y = spot.y;
                sprite.color = e.base_color;
                ab.phase = Phase::Idle;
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
            Phase::Cast { t: left, lead, mv, target: aim, jump } => {
                let next = left - dt;
                if left > lead && next <= lead {
                    start_anim(&mut commands, entity, mv, (aim - pos).normalize_or(dir));
                }
                let mut jump = jump;
                if jump && next <= LEAP_TIME {
                    jump = false;
                    commands.entity(entity).insert(MoveOverride { vel: (aim - pos) / next.max(0.05), t: next.max(0.05) });
                }
                if next > 0.0 {
                    ab.phase = Phase::Cast { t: next, lead, mv, target: aim, jump };
                    continue;
                }
                ab.phase = Phase::Idle;
                fire = true;
            }
            Phase::Idle => {}
        }

        if !fire {
            // Boss yakındaki oyuncuya pençe / ısırık / çekiç hareketi yapar (hasar temastan gelir)
            ab.melee -= dt;
            if boss.is_some() && ab.melee <= 0.0 && dist < e.radius + 55.0 {
                commands.entity(entity).insert(PlayAttack(dir));
                ab.melee = 1.3;
            }
            ab.timer -= dt * if boss.is_some() || elite { 1.0 } else { ramp };
            if ab.timer > 0.0 {
                continue;
            }
            // Ekranda görünmeyen düşman uzaktan saldırmaz
            let shoots = is_boss_kind(kind)
                || matches!(kind, EnemyKind::Skeleton | EnemyKind::Spider | EnemyKind::Wraith | EnemyKind::VampireCount | EnemyKind::Witch);
            if shoots && !view.sees(pos) {
                ab.timer = 0.3;
                continue;
            }
            if is_boss_kind(kind) {
                let (total, warn, mv, lead, jump) = plan_cast(kind, ab.step % 3, anim);
                if warn > 0.0 {
                    telegraph(&mut hazards, &mut rng, kind, ab.step % 3, pos, target, &party, e.damage, warn);
                }
                if lead >= total {
                    start_anim(&mut commands, entity, mv, dir);
                }
                // Saldırı boyunca yerinde durur (animasyonun kalanı dahil)
                let tail = mv.and_then(|m| anim.and_then(|a| a.move_times(m, 0))).map_or(0.3, |(_, len)| (len - lead).max(0.0));
                commands.entity(entity).insert(MoveOverride { vel: Vec2::ZERO, t: total + tail });
                ab.phase = Phase::Cast { t: total, lead, mv, target, jump };
                continue;
            }
        }
        // Dalgada gelen İblis / Kurt Adam elit değildir: elit yeteneklerini kullanmaz
        if matches!(kind, EnemyKind::Demon | EnemyKind::Werewolf) && !elite {
            ab.timer = 99.0;
            continue;
        }
        // Bosslar her zaman saldırır; diğerleri ekran doluysa biraz bekler (yalnızca hareket yetenekleri hariç)
        if busy && boss.is_none() && !matches!(kind, EnemyKind::Bat | EnemyKind::Imp | EnemyKind::Zombie | EnemyKind::Boar | EnemyKind::Bloat) {
            ab.timer = rng.range(0.5, 1.5);
            continue;
        }

        // Havada yeterince mermi varsa sıradan atıcılar sırasını bekler (elit ve bosslar beklemez)
        let shooter = matches!(kind, EnemyKind::Skeleton | EnemyKind::Spider | EnemyKind::Wraith | EnemyKind::VampireCount | EnemyKind::Archer);
        if shooter && boss.is_none() && !elite && flying >= shot_budget {
            ab.timer = rng.range(1.0, 2.5);
            continue;
        }

        // ----- Yeni hareket -----
        // Yeni türlerin saldırı karesi yalnız gerçekten saldırırken oynar (aşağıda)
        let own_anim = matches!(kind, EnemyKind::Boar | EnemyKind::Bloat | EnemyKind::Slime | EnemyKind::Slimeling | EnemyKind::Witch | EnemyKind::Shade);
        if !matches!(kind, EnemyKind::Bat | EnemyKind::Zombie | EnemyKind::Necromancer) && !is_boss_kind(kind) && !own_anim {
            commands.entity(entity).insert(PlayAttack(dir));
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
                    bolt(&mut commands, &fx, pos, dir, SHOT_SPEED, e.damage * 0.6, Fx::Bone);
                    flying += 1;
                }
                ab.timer = rng.range(6.0, 9.0);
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
                    bolt_ex(&mut commands, &fx, pos, dir, SHOT_SPEED * 0.9, e.damage * 0.3, Fx::Web, 1.5, None, 4.0);
                    flying += 1;
                }
                ab.timer = rng.range(7.0, 10.0);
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
            Boar => {
                // Atılma: dur, sarıya dön, sonra oyuncunun ötesine kadar düz koş
                if dist < 330.0 && dist > 70.0 {
                    commands.entity(entity).insert((MoveOverride { vel: Vec2::ZERO, t: 0.6 }, PlayAttack(dir)));
                    ab.phase = Phase::Windup { t: 0.6, target: target + dir * 90.0 };
                    ab.timer = rng.range(3.5, 4.5);
                } else {
                    ab.timer = 0.4;
                }
            }
            Bloat => {
                // Dibine gelince şişer ve patlar; patlama başladıktan sonra öldürmek durdurmaz
                if dist < 75.0 {
                    commands.entity(entity).insert((MoveOverride { vel: Vec2::ZERO, t: 1.0 }, PlayAttack(dir), Fused(0.8)));
                    hazards.write(HazardMsg { pos, radius: 80.0, damage: e.damage, fuse: 0.8, linger: 0.15, slow: 0.0, color: DANGER });
                    ab.timer = 99.0;
                } else {
                    ab.timer = 0.15;
                }
            }
            Witch => {
                if dist < 520.0 && pools < POISON_BUDGET {
                    pools += 1;
                    commands.entity(entity).insert(PlayAttack(dir));
                    hazards.write(HazardMsg { pos: target, radius: 62.0, damage: e.damage * 0.6, fuse: 0.9, linger: 3.0, slow: 1.0, color: POISON });
                    ab.timer = rng.range(8.0, 10.0);
                } else {
                    ab.timer = 1.5;
                }
            }
            Shade => {
                if dist > 130.0 && dist < 560.0 {
                    ab.phase = Phase::Fading { t: 0.5, target };
                    ab.timer = rng.range(3.5, 5.0);
                } else {
                    ab.timer = 0.8;
                }
            }
            Slime | Slimeling => ab.timer = 99.0,
            // Konuk bossların saldırıları bosses.rs'te (bu bileşeni taşımazlar)
            AncientRoot | RavenQueen | MoonStag | HeadlessRider | PatchworkGiant | WailQueen | Minotaur | GazeTyrant | LavaWorm | MimicKing => ab.timer = 99.0,
            Wraith => {
                if dist < 440.0 {
                    fan(&mut commands, &fx, pos, dir, 3, 0.9, SHOT_SPEED, e.damage * 0.5, Fx::Shadow);
                    flying += 3;
                }
                ab.timer = rng.range(7.0, 9.0);
            }
            VampireCount => {
                // Yakındaysa üstüne atılır, uzaktaysa kan küresi fırlatır
                if dist < 200.0 {
                    commands.entity(entity).insert(MoveOverride { vel: dir * e.speed * 3.0, t: 0.4 });
                } else if dist < 420.0 {
                    bolt(&mut commands, &fx, pos, dir, SHOT_SPEED * 1.1, e.damage * 0.6, Fx::Blood);
                    flying += 1;
                }
                ab.timer = rng.range(5.0, 7.0);
            }
            Archer => {
                if dist < 480.0 {
                    fan(&mut commands, &fx, pos, dir, 3, 0.8, SHOT_SPEED * 1.1, e.damage * 0.7, Fx::Arrow);
                    flying += 3;
                }
                ab.timer = rng.range(11.0, 14.0);
            }
            Necromancer => {
                // Asasını kaldırır, iki yanında mühür açılır; ölüler mühürden doğrulur (bkz. rise)
                commands.entity(entity).insert((PlayMove(BossMove::Roar, dir), MoveOverride { vel: Vec2::ZERO, t: 1.0 }));
                for side in [-1.0, 1.0] {
                    if alive >= crate::enemy::MAX_ENEMIES {
                        break;
                    }
                    let k = if rng.f32() < 0.5 { Skeleton } else { Zombie };
                    let p = pos + Vec2::new(side * rng.range(44.0, 60.0), rng.range(-26.0, 14.0));
                    commands.spawn((Rising { kind: k, pos: p, scale: ab.scale, t: RISE_TIME }, GameEntity));
                    alive += 1;
                }
                ab.timer = rng.range(8.0, 10.0);
            }
            FireImp => {
                ab.timer = 99.0; // ateş topunu enemy::ranged_fire atar
            }
            Demon => {
                if ab.step % 2 == 0 {
                    nova(&mut commands, &fx, pos, 7, rng.f32() * TAU, SHOT_SPEED, e.damage * 0.4, Fx::Fireball);
                } else {
                    commands.entity(entity).insert(MoveOverride { vel: Vec2::ZERO, t: 1.0 });
                    hazards.write(HazardMsg { pos, radius: 150.0, damage: e.damage * 0.9, fuse: 1.1, linger: 0.2, slow: 0.0, color: DANGER });
                }
                ab.step += 1;
                ab.timer = 5.0;
            }
            // ----- Ara bosslar -----
            SpiderQueen => {
                match ab.step % 3 {
                    0 => {
                        // Ağ yaylımı: her oyuncuya yavaşlatan beş ağ
                        let from = mouth(kind, pos, dir);
                        for p in &party {
                            let base = (*p - pos).normalize_or(dir).to_angle();
                            for i in 0..5 {
                                let a = base + (i as f32 - 2.0) * 0.24;
                                bolt_ex(&mut commands, &fx, from, Vec2::from_angle(a), 190.0, e.damage * 0.35, Fx::Web, 1.5, None, 3.5);
                            }
                        }
                    }
                    1 => {
                        // Yavrular
                        for i in 0..5 {
                            if alive >= crate::enemy::MAX_ENEMIES {
                                break;
                            }
                            let p = pos + Vec2::from_angle(i as f32 / 5.0 * TAU) * 80.0;
                            spawn_enemy(&mut commands, &art, &mut rng, Spider, p, EnemyAi::Chase, ab.scale, 0.0);
                            alive += 1;
                        }
                    }
                    // Sıçrama hazırlıkta yapılır (bkz. telegraph ve Phase::Cast)
                    _ => {}
                }
                ab.step += 1;
                ab.timer = 3.4 * haste;
            }
            StoneGolem => {
                // Bütün saldırıları hazırlık sırasında işaretlenir (bkz. telegraph)
                ab.step += 1;
                ab.timer = 3.0 * haste;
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
                        crate::beam::spawn(&mut commands, &beam_art, entity, dir, e.damage);
                        ab.phase = Phase::Channel { t: duration };
                    }
                    1 => {
                        // Hücum: kükremenin sonunda ısırarak atılır
                        commands.entity(entity).insert(PlayAttack(dir));
                        release(&mut commands, &mut hazards, &mut ab, entity, pos, target + dir * 120.0, e.damage, &mut t);
                    }
                    // Göktaşları hazırlıkta işaretlendi
                    _ => {}
                }
                ab.step += 1;
                ab.timer = 3.0 * haste;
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

/// Örümcek Ana'nın sıçrayışta havada kaldığı süre
const LEAP_TIME: f32 = 0.45;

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
        // Sıçrama: işaretli yere tam süresinde varır
        EnemyKind::SpiderQueen => (pos.distance(aim) / LEAP_TIME, LEAP_TIME),
        EnemyKind::Wolf => (380.0, 0.4),
        EnemyKind::Boar => (430.0, 0.6),
        EnemyKind::Werewolf => (460.0, 0.45),
        EnemyKind::Dragon => (520.0, 0.6),
        EnemyKind::OrcWarlord => (500.0, 0.55),
        _ => (300.0, 0.3),
    };
    commands.entity(entity).insert(MoveOverride { vel: dir * speed, t: time });
}

/// Tehlikeli alan isteklerini çizer.
pub fn spawn_hazards(
    mut commands: Commands,
    mut reader: MessageReader<HazardMsg>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    for h in reader.read() {
        let material = materials.add(h.color.with_alpha(0.15));
        commands.spawn((
            EnemyHazard { radius: h.radius, damage: h.damage, fuse: h.fuse, linger: h.linger, slow: h.slow, color: h.color, material: material.clone() },
            GameEntity,
            Mesh2d(meshes.add(Circle::new(1.0))),
            MeshMaterial2d(material),
            Transform::from_translation(h.pos.extend(2.0)).with_scale(Vec3::splat(h.radius)),
        ));
    }
}

/// Uyarı yavaşça koyulaşır, patlayınca parlar, sonra söner.
fn tick_hazards(
    mut commands: Commands,
    time: Res<Time>,
    mut bursts: MessageWriter<BurstMsg>,
    mut puffs: MessageWriter<crate::vfx::SpawnPuff>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut q: Query<(Entity, &mut EnemyHazard, &Transform)>,
    mut sfx: MessageWriter<crate::sfx::PlaySfx>,
    mut juice: MessageWriter<crate::juice::Juice>,
    blessings: Res<crate::events::Blessings>,
    strips: Option<Res<crate::strips::Strips>>,
) {
    let dt = time.delta_secs() * blessings.time_mult();
    for (e, mut h, t) in &mut q {
        let alpha = if h.fuse > 0.0 {
            h.fuse -= dt;
            if h.fuse <= 0.0 {
                // Patlama anı: alanın rengine göre efekt
                sfx.write(crate::sfx::PlaySfx(crate::sfx::Sfx::Slam));
                juice.write(crate::juice::Juice::Slam(h.radius));
                let pos = t.translation.truncate();
                if h.color == ROOT {
                    if let Some(strips) = &strips {
                        let (mut look, anchor, anim) = strips.play(crate::strips::Art::Quake, h.radius / 13.0);
                        look.color = Color::srgb(0.75, 0.9, 0.6);
                        commands.spawn((look, anchor, anim, GameEntity, Transform::from_translation((pos + Vec2::new(0.0, -h.radius * 0.4)).extend(6.0))));
                    }
                } else if h.color == STONE || h.color == LEAP {
                    puffs.write(crate::vfx::SpawnPuff { pos, size: h.radius * 1.8 });
                } else {
                    let fx = if h.color == SHADOW { Fx::BlastDark } else if h.slow > 0.0 || h.color == FROST { Fx::BlastFrost } else { Fx::BlastFire };
                    bursts.write(BurstMsg { fx, pos, size: h.radius * 1.6 });
                }
            }
            // Patlamaya yaklaştıkça yanıp söner
            let warning = 0.15 + 0.25 * (1.0 - (h.fuse * 6.0).sin().abs() * 0.5);
            if h.slow > 0.0 { warning * 0.5 } else { warning }
        } else {
            h.linger -= dt;
            if h.linger <= -0.3 {
                commands.entity(e).despawn();
                continue;
            }
            // Buzun geniş hasar alanı sprite söndükten sonra da okunur; dokusuz disk baskın olmasın.
            // Zehir birikintisi uzun kalır ve üst üste biner: en soluk o
            let active_alpha = if h.color == POISON { 0.1 } else if h.slow > 0.0 { 0.2 } else { 0.32 };
            if h.linger > 0.0 { active_alpha } else { active_alpha * (1.0 + h.linger / 0.3) }
        };
        if let Some(mut m) = materials.get_mut(&h.material) {
            m.color = h.color.with_alpha(alpha.clamp(0.0, 1.0));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn lic_buz_alani_sprite_altinda_saydam_kalir_ve_patlama_gonderir() {
        let mut app = App::new();
        app.insert_resource(Time::<()>::default())
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<ColorMaterial>>()
            .add_message::<HazardMsg>()
            .add_message::<BurstMsg>()
            .add_message::<crate::sfx::PlaySfx>()
            .add_message::<crate::juice::Juice>()
            .add_message::<crate::vfx::SpawnPuff>()
            .init_resource::<crate::events::Blessings>()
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
        let (h, t) = world.query::<(&EnemyHazard, &Transform)>().single(world).unwrap();
        assert!(h.active());
        assert_eq!(h.radius, 90.0);
        assert_eq!(h.slow, 2.0);
        assert!(t.translation.z < 9.5);
        let material = world.resource::<Assets<ColorMaterial>>().get(&h.material).unwrap();
        assert_eq!(material.color.alpha(), 0.2);
    }
}
