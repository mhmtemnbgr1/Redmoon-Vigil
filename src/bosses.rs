//! Konuk bosslar: her haritaya ait 3-4 boss, bölüm sırasında ~4. ve ~8. dakikada gelir
//! (bkz. enemy.rs `spawner`), kalanlar sonsuz modda çıkar.
//!
//! Her bossun üç saldırısı vardır ve sırayla kullanır. Saldırı `Plan` ile tanımlanır: hangi
//! hareket oynar, kaç saniye uyarır, kaç vuruştan (`beat`) oluşur. Uyarılar `begin`'de çizilir,
//! vuruşlar `beat`'te yapılır. Yeni boss eklemek = `plan`, `begin` ve `beat`'e birer satır.
//!
//! - Kadim Kök: kök kafesi, yarılan kökler, kök salıp iyileşme
//! - Kuzgun Kraliçe: üçlü dalış, yarasa sürüsü, tüy yelpazesi
//! - Ay Geyiği: ay sıçrayışı, boşluğundan geçilen ışık duvarı, uluma
//! - Başsız Süvari: ateş izli dörtnala, balkabağı bombası, çevrende dönen ölüm çemberi
//! - Dikişli Dev: kanca (atılınca kurtulursun), zehirli safra, göbek atlayışı
//! - Ağıt Kraliçesi: boşluklu çığlık halkaları, vurulamayan hayalet hâli, yansımalar
//! - Minotor: üç hücum ve bitkinlik (bu sırada çok hasar alır), sarsıntı halkaları, dönen balta
//! - Göz Tiranı: dönen mermi sarmalı, kovalayan gözler, felç bakışı
//! - Lav Solucanı: yerin altından çıkış, lav kusması, yer çatlağı
//! - Mimik Kral: kapağı kapalıyken sert, altın halkaları, yapışkan dil, zıplayış

use crate::abilities::{FIRE, FROST, HazardMsg, LEAP, MoveOverride, POISON, ROOT, SHADOW, STONE};
use crate::chars::{BossMove, CharAnim, PlayAttack, PlayMove};
use crate::enemy::{Boss, Enemy, EnemyAi, EnemyArt, EnemyBolt, EnemyKind, spawn_enemy};
use crate::fx::{Fx, FxArt};
use crate::pickups::{Loot, LootMsg};
use crate::player::{Downed, Player, PlayerState};
use crate::rng::Rng;
use crate::sfx::{PlaySfx, Sfx};
use crate::strips::{Art, Strips};
use crate::vfx::SpawnPuff;
use crate::{GameEntity, GameSet};
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use std::f32::consts::TAU;

/// Vurulamaz ve değmez (hayalet hâli, yerin altı): düşman ızgarasına hiç girmez
#[derive(Component)]
pub struct Untouchable;

/// Gelen hasarın çarpanı: Mimik'in kapalı kapağı (0.2), yorulan Minotor (1.5)
#[derive(Component)]
pub struct Guard(pub f32);

/// Bu tür konuk boss mu (kendi saldırı sistemi burada)
pub fn is_guest(kind: EnemyKind) -> bool {
    crate::stages::STAGES.iter().any(|s| s.guests.contains(&kind))
}

/// Konuk bosslar bölüm içinde zayıf gelir; sonsuz modda diğer bosslarla aynı canda olsunlar
pub fn endless_hp(kind: EnemyKind) -> f32 {
    if is_guest(kind) { 2.5 } else { 1.0 }
}

#[derive(Clone, Copy, Debug)]
enum Phase {
    /// Kovalar; süre dolunca sıradaki saldırı
    Rest,
    /// Uyarı: `t` dolunca ilk vuruş. Animasyon `lead` saniye kala başlar
    Windup { t: f32, lead: f32, mv: BossMove },
    /// Vuruşlar: `n` sıradaki vuruş
    Act { t: f32, n: u32 },
}

#[derive(Component)]
pub struct Fight {
    kind: EnemyKind,
    /// Çağırdığı yaratıkların can çarpanı
    scale: f32,
    step: u32,
    rest: f32,
    phase: Phase,
    enraged: bool,
    melee: f32,
    /// Saldırının hedefi ve açısı (vuruşlar arasında korunur)
    aim: Vec2,
    angle: f32,
    /// Bu süre boyunca ardında ateş izi bırakır
    trail: f32,
    drop: f32,
}

impl Fight {
    pub fn new(kind: EnemyKind, scale: f32) -> Self {
        Self { kind, scale, step: 0, rest: 1.6, phase: Phase::Rest, enraged: false, melee: 0.0, aim: Vec2::ZERO, angle: 0.0, trail: 0.0, drop: 0.0 }
    }
}

/// Bir saldırının zamanlaması
struct Plan {
    mv: BossMove,
    /// Hareketin vurduğu kare: ilk vuruş buna denk gelir
    frame: usize,
    /// En az uyarı süresi
    warn: f32,
    beats: u32,
    /// Vuruşlar arası süre
    gap: f32,
    /// Saldırıdan sonra dinlenme
    rest: f32,
}

fn plan(kind: EnemyKind, step: u32) -> Plan {
    use BossMove::{Roar, Shot, Slam};
    use EnemyKind::*;
    let (mv, frame, warn, beats, gap, rest) = match (kind, step) {
        (AncientRoot, 0) => (Slam, 5, 1.1, 1, 0.5, 2.4),
        (AncientRoot, 1) => (Roar, 2, 0.5, 3, 0.8, 2.4),
        (AncientRoot, _) => (Roar, 2, 0.6, 4, 0.8, 2.6),
        // Dalış ve sıçrayışlar çift vuruştur: önce işaret, sonra atılma
        (RavenQueen, 0) => (Shot, 3, 0.4, 6, 0.42, 2.2),
        (RavenQueen, 1) => (Roar, 2, 0.5, 1, 0.4, 3.0),
        (RavenQueen, _) => (Shot, 3, 0.5, 4, 0.42, 2.2),
        (MoonStag, 0) => (Slam, 3, 0.4, 7, 0.45, 2.2),
        (MoonStag, 1) => (Roar, 2, 0.6, 10, 0.24, 2.6),
        (MoonStag, _) => (Roar, 2, 0.6, 1, 0.5, 2.8),
        (HeadlessRider, 0) => (Shot, 3, 0.4, 6, 0.5, 2.4),
        (HeadlessRider, 1) => (Slam, 5, 0.6, 3, 0.55, 2.4),
        (HeadlessRider, _) => (Roar, 2, 0.5, 9, 0.3, 2.6),
        (PatchworkGiant, 0) => (Shot, 3, 0.8, 1, 1.0, 1.6),
        (PatchworkGiant, 1) => (Roar, 2, 0.5, 3, 0.45, 2.4),
        (PatchworkGiant, _) => (Slam, 3, 0.6, 3, 0.55, 2.6),
        (WailQueen, 0) => (Roar, 2, 0.6, 4, 0.75, 2.4),
        (WailQueen, 1) => (Shot, 3, 0.4, 4, 0.8, 2.2),
        (WailQueen, _) => (Roar, 2, 0.5, 1, 0.5, 2.8),
        // Son vuruşta bitkin düşer: uzun dinlenme, bol hasar
        (Minotaur, 0) => (Shot, 3, 0.4, 7, 0.55, 2.6),
        (Minotaur, 1) => (Slam, 5, 0.9, 1, 0.8, 2.4),
        (Minotaur, _) => (Shot, 3, 0.6, 1, 0.6, 2.8),
        (GazeTyrant, 0) => (Roar, 2, 0.6, 16, 0.14, 2.4),
        (GazeTyrant, 1) => (Shot, 3, 0.5, 2, 0.6, 3.0),
        (GazeTyrant, _) => (Shot, 3, 1.1, 2, 1.1, 2.4),
        (LavaWorm, 0) => (Slam, 5, 0.6, 4, 0.9, 2.2),
        (LavaWorm, 1) => (Shot, 3, 0.5, 3, 0.45, 2.4),
        (LavaWorm, _) => (Slam, 5, 1.0, 1, 1.2, 2.4),
        (MimicKing, 0) => (Roar, 2, 0.9, 3, 0.55, 2.4),
        (MimicKing, 1) => (Shot, 3, 0.7, 1, 1.0, 1.8),
        (MimicKing, _) => (Slam, 3, 0.4, 7, 0.45, 2.4),
        _ => (Roar, 2, 0.5, 1, 0.5, 3.0),
    };
    Plan { mv, frame, warn, beats, gap, rest }
}

// ---------- Araçlar ----------

/// Saldırıların kullandığı her şey
#[derive(SystemParam)]
struct Kit<'w, 's> {
    commands: Commands<'w, 's>,
    art: Res<'w, EnemyArt>,
    fx: Res<'w, FxArt>,
    strips: Res<'w, Strips>,
    rng: ResMut<'w, Rng>,
    hazards: MessageWriter<'w, HazardMsg>,
    puffs: MessageWriter<'w, SpawnPuff>,
    loot: MessageWriter<'w, LootMsg>,
    sfx: MessageWriter<'w, PlaySfx>,
    enemies: Query<'w, 's, (), With<Enemy>>,
}

impl Kit<'_, '_> {
    /// Uyarıdan sonra patlayan alan
    fn zone(&mut self, pos: Vec2, radius: f32, damage: f32, fuse: f32, color: Color) {
        self.pool(pos, radius, damage, fuse, 0.2, 0.0, color);
    }

    /// Patladıktan sonra `linger` saniye yanan, istenirse yavaşlatan alan
    #[allow(clippy::too_many_arguments)]
    fn pool(&mut self, pos: Vec2, radius: f32, damage: f32, fuse: f32, linger: f32, slow: f32, color: Color) {
        self.hazards.write(HazardMsg { pos, radius, damage, fuse, linger, slow, color });
    }

    fn shot(&mut self, pos: Vec2, dir: Vec2, speed: f32, damage: f32, look: Fx) -> Entity {
        crate::abilities::bolt_ex(&mut self.commands, &self.fx, pos, dir, speed, damage, look, 0.0, None, 4.5)
    }

    /// Her yöne `n` mermi; `gap` sıradan başlayarak `open` tanesi eksik bırakılır (kaçış boşluğu)
    #[allow(clippy::too_many_arguments)]
    fn ring(&mut self, pos: Vec2, n: usize, offset: f32, open: usize, speed: f32, damage: f32, look: Fx) {
        for i in open..n {
            self.shot(pos, Vec2::from_angle(offset + i as f32 / n as f32 * TAU), speed, damage, look);
        }
    }

    /// Havadan atılıp `to` noktasına düşen, orada yanan mermi
    fn lob(&mut self, from: Vec2, to: Vec2, time: f32, radius: f32, damage: f32, look: Fx) {
        let d = (from.distance(to) - 16.0).max(1.0);
        let dir = (to - from).normalize_or(Vec2::X);
        let pool = HazardMsg { pos: to, radius, damage, fuse: 0.3, linger: 0.9, slow: 0.0, color: FIRE };
        crate::abilities::bolt_ex(&mut self.commands, &self.fx, from, dir, d / time, damage * 0.7, look, 0.0, Some(pool), time);
    }

    fn call(&mut self, kind: EnemyKind, pos: Vec2, ai: EnemyAi, scale: f32) {
        if self.enemies.iter().count() < crate::enemy::MAX_ENEMIES {
            spawn_enemy(&mut self.commands, &self.art, &mut self.rng, kind, pos, ai, scale, 0.0);
        }
    }

    /// Atılma yolunun yerdeki kırmızı şeridi
    fn lane(&mut self, from: Vec2, to: Vec2, width: f32, life: f32) {
        let d = to - from;
        self.commands.spawn((
            Lane { life, max: life },
            GameEntity,
            Sprite::from_color(Color::NONE, Vec2::new(d.length(), width)),
            Transform::from_translation(((from + to) * 0.5).extend(1.9)).with_rotation(Quat::from_rotation_z(d.to_angle())),
        ));
    }

    /// Boss `t` saniyede `to` noktasına varır
    fn dash(&mut self, me: &Me, to: Vec2, t: f32) {
        self.commands.entity(me.e).insert(MoveOverride { vel: (to - me.pos) / t, t });
    }

    fn sound(&mut self, s: Sfx) {
        self.sfx.write(PlaySfx(s));
    }
}

/// Atılma yolu uyarısı
#[derive(Component)]
struct Lane {
    life: f32,
    max: f32,
}

/// Bossun başının üstünde kısa süre duran yazı (bitkin düştü)
#[derive(Component)]
struct Shout(f32);

/// Saldıran bossun bu karedeki durumu
struct Me {
    e: Entity,
    pos: Vec2,
    /// En yakın oyuncu
    target: Vec2,
    dir: Vec2,
    damage: f32,
    gap: f32,
}

pub struct BossesPlugin;

impl Plugin for BossesPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, fight.before(crate::abilities::spawn_hazards).in_set(GameSet::Weapons))
            .add_systems(Update, (homing, axes, lanes, shouts).in_set(GameSet::Weapons))
            .add_systems(Update, (hooks, drag).chain().after(crate::player::player_move).in_set(GameSet::Movement));
    }
}

/// Atılma ve sıçrayışlarda çift sayılı vuruş işaret, tek sayılı vuruş hareket
fn marks(n: u32) -> bool {
    n % 2 == 0
}

#[allow(clippy::type_complexity)]
fn fight(
    mut kit: Kit,
    time: Res<Time>,
    players: Query<&Transform, (With<Player>, Without<Downed>, Without<Enemy>)>,
    mut q: Query<(Entity, &mut Transform, &mut Sprite, &mut Enemy, &mut Fight, &Boss, Option<&CharAnim>), Without<Player>>,
    blessings: Res<crate::events::Blessings>,
    view: Res<crate::player::View>,
) {
    let party: Vec<Vec2> = players.iter().map(|t| t.translation.truncate()).collect();
    if party.is_empty() {
        return;
    }
    let dt = time.delta_secs() * blessings.time_mult();
    for (entity, mut t, mut sprite, mut e, mut f, boss, anim) in &mut q {
        let pos = t.translation.truncate();
        let Some(target) = party.iter().copied().min_by(|a, b| a.distance_squared(pos).total_cmp(&b.distance_squared(pos))) else {
            continue;
        };
        let dir = (target - pos).normalize_or(Vec2::X);
        let mut me = Me { e: entity, pos, target, dir, damage: e.damage, gap: 0.0 };

        // Ateş izi (Başsız Süvari'nin dörtnalası)
        if f.trail > 0.0 {
            f.trail -= dt;
            f.drop -= dt;
            if f.drop <= 0.0 {
                f.drop = 0.07;
                kit.pool(pos + Vec2::new(0.0, -46.0), 24.0, me.damage * 0.35, 0.05, 2.2, 0.0, FIRE);
            }
        }

        match f.phase {
            Phase::Rest => {
                // Canı yarıya inince öfkelenir: bir kez kükrer, sonra daha az dinlenir
                if !f.enraged && e.hp < boss.max_hp * 0.5 {
                    f.enraged = true;
                    let total = anim.and_then(|a| a.move_times(BossMove::Enrage, 0)).map_or(0.8, |t| t.1);
                    kit.commands.entity(entity).insert((MoveOverride { vel: Vec2::ZERO, t: total }, PlayMove(BossMove::Enrage, dir)));
                    kit.sound(Sfx::Roar);
                    f.rest = f.rest.max(total);
                    if f.kind == EnemyKind::PatchworkGiant {
                        // Dikişleri patlar: içinden şişkin cesetler dökülür
                        for i in 0..4 {
                            kit.call(EnemyKind::Bloat, pos + Vec2::from_angle(i as f32 / 4.0 * TAU) * 80.0, EnemyAi::Chase, f.scale);
                        }
                    }
                }
                // Yakındaki oyuncuya vuruş hareketi (hasar temastan gelir)
                f.melee -= dt;
                if f.melee <= 0.0 && target.distance(pos) < e.radius + 55.0 {
                    kit.commands.entity(entity).insert(PlayAttack(dir));
                    f.melee = 1.3;
                }
                f.rest -= dt * if f.enraged { 1.5 } else { 1.0 };
                // Koşan oyuncu ağır bossu geride bırakır: ekrana girene kadar koşarak yetişir
                if !view.sees(pos) {
                    kit.commands.entity(entity).insert(MoveOverride { vel: dir * e.speed.max(CATCH_UP), t: 0.05 });
                    continue;
                }
                if f.rest > 0.0 {
                    continue;
                }
                let p = plan(f.kind, f.step % 3);
                let (lead, _) = anim.and_then(|a| a.move_times(p.mv, p.frame)).unwrap_or((0.3, 0.6));
                let total = p.warn.max(lead);
                me.gap = p.gap;
                kit.commands.entity(entity).insert(MoveOverride { vel: Vec2::ZERO, t: total + 0.05 });
                begin(&mut kit, &mut f, &me, &party, total);
                if lead >= total {
                    kit.commands.entity(entity).insert(PlayMove(p.mv, dir));
                }
                f.phase = Phase::Windup { t: total, lead, mv: p.mv };
            }
            Phase::Windup { t: left, lead, mv } => {
                let next = left - dt;
                if left > lead && next <= lead {
                    kit.commands.entity(entity).insert(PlayMove(mv, (f.aim - pos).normalize_or(dir)));
                }
                f.phase = if next > 0.0 { Phase::Windup { t: next, lead, mv } } else { Phase::Act { t: 0.0, n: 0 } };
            }
            Phase::Act { t: left, n } => {
                let next = left - dt;
                if next > 0.0 {
                    f.phase = Phase::Act { t: next, n };
                    continue;
                }
                let p = plan(f.kind, f.step % 3);
                me.gap = p.gap;
                if n < p.beats {
                    // Vuruş kendisi hareket ettirmiyorsa boss yerinde durur
                    kit.commands.entity(entity).insert(MoveOverride { vel: Vec2::ZERO, t: p.gap + 0.05 });
                    beat(&mut kit, &mut f, &me, &party, n, &mut t, &mut sprite, &mut e, boss);
                    f.phase = Phase::Act { t: p.gap, n: n + 1 };
                } else {
                    // Geçici hâller mutlaka biter
                    kit.commands.entity(entity).remove::<(Untouchable, Guard)>();
                    sprite.color = e.base_color;
                    f.step += 1;
                    f.rest = p.rest;
                    f.phase = Phase::Rest;
                }
            }
        }
    }
}

/// Saldırı başlarken: hedef seçilir, uyarılar `warn` saniye sonra patlayacak biçimde çizilir
fn begin(kit: &mut Kit, f: &mut Fight, me: &Me, party: &[Vec2], warn: f32) {
    use EnemyKind::*;
    f.aim = me.target;
    f.angle = kit.rng.range(0.0, TAU);
    let step = f.step % 3;
    if plan(f.kind, step).mv == BossMove::Roar {
        kit.sound(Sfx::Roar);
    }
    match (f.kind, step) {
        // Oyuncuyu saran kökler; iki kökün arası açık. Ardından ortası patlar
        (AncientRoot, 0) => {
            for p in party {
                let open = kit.rng.index(11);
                for i in 0..11 {
                    if i == open || i == (open + 1) % 11 {
                        continue;
                    }
                    kit.zone(*p + Vec2::from_angle(i as f32 / 11.0 * TAU) * 125.0, 36.0, me.damage * 0.6, warn, ROOT);
                }
                kit.zone(*p, 85.0, me.damage * 0.9, warn + 0.75, ROOT);
            }
        }
        // Kancanın ve dilin gideceği yol
        (PatchworkGiant, 0) => {
            f.aim = me.pos + me.dir * HOOK_RANGE;
            kit.lane(me.pos, f.aim, 26.0, warn);
        }
        (MimicKing, 1) => {
            f.aim = me.pos + me.dir * TONGUE_RANGE;
            kit.lane(me.pos, f.aim, 30.0, warn);
        }
        // Kapağını kapatır: açılana kadar neredeyse işlemez
        (MimicKing, 0) => {
            kit.commands.entity(me.e).insert(Guard(0.2));
        }
        // Dama gibi iç içe halkalar: birinin boşluğu ötekinin dolusuna denk gelir
        (Minotaur, 1) => {
            for ring in 0..4 {
                let r = 85.0 + ring as f32 * 82.0;
                let n = (8 + ring * 4) as usize;
                for i in (0..n).step_by(2) {
                    let a = f.angle + (i as f32 + (ring % 2) as f32) / n as f32 * TAU;
                    kit.zone(me.pos + Vec2::from_angle(a) * r, 46.0, me.damage * 0.7, warn + ring as f32 * 0.32, STONE);
                }
            }
        }
        (GazeTyrant, 2) => gaze(kit, me, warn),
        // Bosstan her oyuncuya doğru sırayla açılan çatlaklar
        (LavaWorm, 2) => {
            for p in party {
                let base = (*p - me.pos).normalize_or(me.dir).to_angle();
                for side in [-0.5, 0.0, 0.5] {
                    let d = Vec2::from_angle(base + side);
                    for i in 0..7 {
                        kit.pool(me.pos + d * (70.0 + i as f32 * 62.0), 32.0, me.damage * 0.55, warn + i as f32 * 0.11, 1.3, 0.0, FIRE);
                    }
                }
            }
        }
        _ => {}
    }
}

/// Göz Tiranı'nın bakışı: ileri doğru genişleyen, yavaşlatan koni
fn gaze(kit: &mut Kit, me: &Me, warn: f32) {
    let base = me.dir.to_angle();
    for i in 0..5 {
        let r = 95.0 + i as f32 * 78.0;
        for k in 0..=i {
            let a = base + (k as f32 - i as f32 * 0.5) * 0.2;
            kit.pool(me.pos + Vec2::from_angle(a) * r, 42.0, me.damage * 0.45, warn, 0.25, 1.6, SHADOW);
        }
    }
}

/// Ekran dışındaki bossun koşu hızı (oyuncunun 1,5 katı)
const CATCH_UP: f32 = crate::player::BASE_SPEED * 1.5;
const HOOK_RANGE: f32 = 430.0;
const TONGUE_RANGE: f32 = 340.0;

/// Saldırının `n`. vuruşu
#[allow(clippy::too_many_arguments)]
fn beat(kit: &mut Kit, f: &mut Fight, me: &Me, party: &[Vec2], n: u32, t: &mut Transform, sprite: &mut Sprite, e: &mut Enemy, boss: &Boss) {
    use EnemyKind::*;
    let dmg = me.damage;
    let who = party[n as usize % party.len()];
    let place = |t: &mut Transform, p: Vec2| {
        t.translation.x = p.x;
        t.translation.y = p.y;
    };
    match (f.kind, f.step % 3) {
        // ---------- Orman ----------
        (AncientRoot, 1) => {
            // Işın gibi yayılan kökler; her vuruşta aradaki boşluğa kayar
            for arm in 0..6 {
                let d = Vec2::from_angle(f.angle + (arm as f32 + n as f32 * 0.5) / 6.0 * TAU);
                for i in 0..5 {
                    kit.zone(me.pos + d * (80.0 + i as f32 * 66.0), 34.0, dmg * 0.55, 0.65 + i as f32 * 0.05, ROOT);
                }
            }
        }
        (AncientRoot, 2) => {
            // Kök salar: her vuruşta canının %2'sini geri alır, yaprak savurur
            if e.hp > 0.0 {
                e.hp = (e.hp + boss.max_hp * 0.02).min(boss.max_hp);
            }
            kit.sound(Sfx::Heal);
            kit.ring(me.pos, 9, f.angle + n as f32 * 0.35, 0, 135.0, dmg * 0.4, Fx::Leaf);
        }
        (RavenQueen, 0) => {
            if marks(n) {
                f.aim = crate::bounds::clamp(who + (who - me.pos).normalize_or(me.dir) * 130.0, 60.0);
                kit.lane(me.pos, f.aim, 64.0, me.gap);
            } else {
                kit.dash(me, f.aim, me.gap);
                kit.sound(Sfx::Whip);
            }
        }
        (RavenQueen, 1) => {
            // İki yandan geçen yarasa sıraları; ortalarında bir boşluk
            for side in [-1.0, 1.0] {
                let d = Vec2::new(-side, 0.0);
                let open = 2 + kit.rng.index(6);
                for i in 0..10 {
                    if i == open || i == open + 1 {
                        continue;
                    }
                    let at = me.target + Vec2::new(side * 520.0, (i as f32 - 4.5) * 52.0);
                    kit.call(Bat, at, EnemyAi::Swarm(d), f.scale);
                }
            }
        }
        (RavenQueen, _) => {
            let base = me.dir.to_angle() + if n % 2 == 0 { 0.0 } else { 0.11 };
            for i in 0..7 {
                kit.shot(me.pos, Vec2::from_angle(base + (i as f32 - 3.0) * 0.22), 195.0, dmg * 0.4, Fx::Feather);
            }
        }
        (MoonStag, 0) => {
            // Bir önceki inişten yayılan buz
            if marks(n) && n > 0 {
                kit.ring(me.pos, 8, f.angle + n as f32 * 0.4, 0, 150.0, dmg * 0.35, Fx::Ice);
            }
            if n == 6 {
                return;
            }
            if marks(n) {
                f.aim = crate::bounds::clamp(who, 60.0);
                kit.zone(f.aim, 88.0, dmg * 0.8, me.gap * 2.0, FROST);
            } else {
                kit.dash(me, f.aim, me.gap);
                kit.commands.entity(me.e).insert(PlayMove(BossMove::Slam, me.dir));
            }
        }
        (MoonStag, 1) => {
            // Ekranı boydan boya tarayan ışık sütunları; geçilecek boşluk yavaşça kayar
            if n == 0 {
                f.aim = me.target;
                f.angle = if kit.rng.f32() < 0.5 { 1.0 } else { -1.0 };
            }
            let x = f.aim.x + f.angle * (n as f32 - 4.5) * 84.0;
            let gap = (n as f32 * 0.45).sin() * 105.0;
            for i in 0..9 {
                let y = (i as f32 - 4.0) * 74.0;
                if (y - gap).abs() > 74.0 {
                    kit.zone(Vec2::new(x, f.aim.y + y), 42.0, dmg * 0.6, 0.85, FROST);
                }
            }
        }
        (MoonStag, _) => {
            for i in 0..4 {
                kit.call(Wolf, me.pos + Vec2::from_angle(i as f32 / 4.0 * TAU) * 85.0, EnemyAi::Chase, f.scale);
            }
            kit.ring(me.pos, 12, f.angle, 0, 150.0, dmg * 0.35, Fx::Ice);
        }
        // ---------- Mezarlık ----------
        (HeadlessRider, 0) => {
            if marks(n) {
                f.aim = crate::bounds::clamp(who + (who - me.pos).normalize_or(me.dir) * 190.0, 60.0);
                kit.lane(me.pos, f.aim, 70.0, me.gap);
            } else {
                kit.dash(me, f.aim, me.gap);
                f.trail = me.gap;
                f.drop = 0.0;
                kit.sound(Sfx::Charge);
            }
        }
        (HeadlessRider, 1) => {
            for p in party {
                kit.lob(me.pos, *p, 0.8, 62.0, dmg * 0.6, Fx::Pumpkin);
                for _ in 0..2 {
                    let off = kit.rng.unit_vec() * kit.rng.range(90.0, 190.0);
                    kit.lob(me.pos, *p + off, 0.9, 54.0, dmg * 0.6, Fx::Pumpkin);
                }
            }
            kit.sound(Sfx::Fireball);
        }
        (HeadlessRider, _) => {
            // Oyuncunun çevresinde dörtnala döner, içeri ateş savurur
            let from = me.pos - me.target;
            let next = me.target + Vec2::from_angle(from.to_angle() + 0.62) * 235.0;
            kit.dash(me, crate::bounds::clamp(next, 40.0), me.gap);
            if n > 0 {
                kit.shot(me.pos, me.dir, 165.0, dmg * 0.4, Fx::Fireball);
            }
        }
        (PatchworkGiant, 0) => {
            throw_hook(kit, me, (f.aim - me.pos).normalize_or(me.dir), HOOK_RANGE, false);
            // Çektiği yere iner: atılan kurtulur
            kit.zone(me.pos, 125.0, dmg, 1.25, STONE);
        }
        (PatchworkGiant, 1) => {
            let base = me.dir.to_angle();
            for i in 0..5 {
                let a = base + (i as f32 - 2.0) * 0.36;
                kit.pool(me.pos + Vec2::from_angle(a) * (110.0 + n as f32 * 85.0), 44.0, dmg * 0.4, 0.7, 2.2, 1.0, POISON);
            }
        }
        (PatchworkGiant, _) => match n {
            0 => {
                f.aim = crate::bounds::clamp(who, 60.0);
                kit.zone(f.aim, 145.0, dmg, me.gap * 2.0, STONE);
            }
            1 => kit.dash(me, f.aim, me.gap),
            _ => {
                for i in 0..8 {
                    kit.zone(me.pos + Vec2::from_angle(i as f32 / 8.0 * TAU) * 205.0, 44.0, dmg * 0.6, 0.55, STONE);
                }
            }
        },
        (WailQueen, 0) => {
            // Çığlık halkası: kaçış boşluğu her seferinde döner
            f.angle += 1.1;
            kit.ring(me.pos, 20, f.angle, 4, 150.0, dmg * 0.4, Fx::Wail);
        }
        (WailQueen, 1) => {
            // Hayalet hâli: vurulmaz, dibinde belirip patlar
            kit.commands.entity(me.e).insert(Untouchable);
            sprite.color = e.base_color.with_alpha(0.35);
            let at = crate::bounds::clamp(who + kit.rng.unit_vec() * 60.0, 60.0);
            place(t, at);
            kit.zone(at, 92.0, dmg * 0.7, me.gap * 0.95, SHADOW);
        }
        (WailQueen, _) => {
            // Yansımalar: beş noktadan birinde kendisi, ötekilerde hayaletler
            let mine = kit.rng.index(5);
            for i in 0..5 {
                let at = crate::bounds::clamp(me.target + Vec2::from_angle(f.angle + i as f32 / 5.0 * TAU) * 230.0, 60.0);
                kit.puffs.write(SpawnPuff { pos: at, size: 80.0 });
                if i == mine {
                    place(t, at);
                } else {
                    kit.call(Ghost, at, EnemyAi::Chase, f.scale);
                }
            }
        }
        // ---------- Zindan ----------
        (Minotaur, 0) => {
            if n == 6 {
                // Bitkin: bu pencerede hasarın bir buçuk katını alır
                kit.commands.entity(me.e).insert((Guard(1.5), MoveOverride { vel: Vec2::ZERO, t: 2.0 }));
                kit.commands.entity(me.e).with_child((
                    Shout(1.6),
                    Text2d::new(crate::lang::t("BİTKİN!", "EXHAUSTED!")),
                    TextFont::from_font_size(20.0),
                    TextColor(Color::srgb(1.0, 0.85, 0.3)),
                    Transform::from_xyz(0.0, 105.0, 20.0),
                ));
            } else if marks(n) {
                f.aim = crate::bounds::clamp(who + (who - me.pos).normalize_or(me.dir) * 160.0, 60.0);
                kit.lane(me.pos, f.aim, 84.0, me.gap);
            } else {
                kit.dash(me, f.aim, me.gap);
                kit.sound(Sfx::Charge);
            }
        }
        (Minotaur, 2) => {
            for side in [-0.28, 0.28] {
                let d = Vec2::from_angle(me.dir.to_angle() + side);
                let id = kit.shot(me.pos, d, 330.0, dmg * 0.6, Fx::Axe);
                kit.commands.entity(id).insert(ReturningAxe { home: me.e, t: 0.0 });
            }
            kit.sound(Sfx::Boomerang);
        }
        (GazeTyrant, 0) => {
            for arm in 0..3 {
                let a = f.angle + arm as f32 / 3.0 * TAU + n as f32 * 0.24;
                kit.shot(me.pos, Vec2::from_angle(a), 145.0, dmg * 0.35, Fx::Eye);
            }
        }
        (GazeTyrant, 1) => {
            for i in 0..3 {
                let a = me.dir.to_angle() + (i as f32 - 1.0) * 0.9;
                let id = kit.shot(me.pos, Vec2::from_angle(a), 125.0, dmg * 0.45, Fx::Eye);
                kit.commands.entity(id).insert(Homing(1.5));
            }
        }
        (GazeTyrant, _) if n == 0 => {
            // İlk bakış indi: yeniden nişan alır
            gaze(kit, me, me.gap);
        }
        (LavaWorm, 0) => match n {
            0..=2 => {
                if n == 0 {
                    kit.puffs.write(SpawnPuff { pos: me.pos, size: 150.0 });
                    kit.commands.entity(me.e).insert(Untouchable);
                    sprite.color = Color::NONE;
                }
                f.aim = crate::bounds::clamp(who, 60.0);
                kit.zone(f.aim, 82.0, dmg * 0.8, me.gap * 0.95, STONE);
                place(t, f.aim);
            }
            _ => {
                // Son sarsıntının olduğu yerden çıkar
                kit.commands.entity(me.e).remove::<Untouchable>();
                sprite.color = e.base_color;
                kit.puffs.write(SpawnPuff { pos: me.pos, size: 170.0 });
                kit.commands.entity(me.e).insert(PlayMove(BossMove::Roar, me.dir));
                kit.ring(me.pos, 10, f.angle, 0, 150.0, dmg * 0.4, Fx::Fireball);
                kit.sound(Sfx::Roar);
            }
        },
        (LavaWorm, 1) => {
            for p in party {
                for i in 0..3 {
                    let off = if i == 0 { Vec2::ZERO } else { kit.rng.unit_vec() * kit.rng.range(80.0, 180.0) };
                    kit.lob(me.pos, *p + off, 0.9, 58.0, dmg * 0.55, Fx::Fireball);
                }
            }
            kit.sound(Sfx::Fireball);
        }
        (MimicKing, 0) => {
            // Kapak açılır, altın saçılır
            kit.commands.entity(me.e).remove::<Guard>();
            kit.ring(me.pos, 14, f.angle + n as f32 * 0.22, 0, 165.0, dmg * 0.4, Fx::Coin);
            kit.sound(Sfx::Coin);
        }
        (MimicKing, 1) => {
            throw_hook(kit, me, (f.aim - me.pos).normalize_or(me.dir), TONGUE_RANGE, true);
            kit.zone(me.pos, 100.0, dmg, 1.0, LEAP);
        }
        (MimicKing, _) => {
            if marks(n) && n > 0 {
                kit.ring(me.pos, 6, f.angle + n as f32 * 0.5, 0, 160.0, dmg * 0.35, Fx::Coin);
                // Her inişte birkaç altın gerçekten dökülür
                kit.loot.write(LootMsg { pos: me.pos + kit.rng.unit_vec() * 60.0, kind: Loot::Coin(2) });
            }
            if n == 6 {
                return;
            }
            if marks(n) {
                f.aim = crate::bounds::clamp(who, 60.0);
                kit.zone(f.aim, 80.0, dmg * 0.8, me.gap * 2.0, LEAP);
            } else {
                kit.dash(me, f.aim, me.gap);
                kit.commands.entity(me.e).insert(PlayMove(BossMove::Slam, me.dir));
            }
        }
        _ => {}
    }
}

// ---------- Özel mermiler ----------

/// Oyuncuyu kovalayan mermi (saniyede en çok bu kadar radyan döner)
#[derive(Component)]
struct Homing(f32);

fn homing(
    time: Res<Time>,
    blessings: Res<crate::events::Blessings>,
    players: Query<&Transform, (With<Player>, Without<Downed>, Without<Homing>)>,
    mut q: Query<(&Homing, &mut EnemyBolt, &Transform)>,
) {
    let dt = time.delta_secs() * blessings.time_mult();
    for (h, mut b, t) in &mut q {
        let pos = t.translation.truncate();
        let Some(to) = players.iter().map(|p| p.translation.truncate() - pos).min_by(|a, b| a.length_squared().total_cmp(&b.length_squared())) else {
            continue;
        };
        let turn = b.vel.angle_to(to).clamp(-h.0 * dt, h.0 * dt);
        b.vel = Vec2::from_angle(turn).rotate(b.vel);
    }
}

/// Gidip bossa dönen balta
#[derive(Component)]
struct ReturningAxe {
    home: Entity,
    t: f32,
}

/// Baltanın uzaklaşma süresi
const AXE_OUT: f32 = 1.0;

fn axes(
    mut commands: Commands,
    time: Res<Time>,
    blessings: Res<crate::events::Blessings>,
    bosses: Query<&Transform, (With<Boss>, Without<ReturningAxe>)>,
    mut q: Query<(Entity, &mut ReturningAxe, &mut EnemyBolt, &Transform)>,
) {
    let dt = time.delta_secs() * blessings.time_mult();
    for (e, mut a, mut b, t) in &mut q {
        a.t += dt;
        let Ok(home) = bosses.get(a.home) else { continue };
        let to = home.translation.truncate() - t.translation.truncate();
        if a.t > AXE_OUT {
            if to.length() < 40.0 {
                commands.entity(e).despawn();
                continue;
            }
            // Dönüşte eve doğru hızlanır
            b.vel = to.normalize_or_zero() * ((a.t - AXE_OUT) * 520.0).min(340.0);
        } else {
            b.vel = b.vel.normalize_or_zero() * 330.0 * (1.0 - (a.t / AXE_OUT).powi(3)).max(0.02);
        }
    }
}

// ---------- Kanca ve dil ----------

/// Fırlatılan kanca ya da dil: değdiği oyuncuyu bossa çeker
#[derive(Component)]
struct Hook {
    owner: Entity,
    dir: Vec2,
    left: f32,
    caught: Option<Entity>,
}

/// Kanca ile boss arasındaki zincir halkası (0..1 arası yeri)
#[derive(Component)]
struct Link {
    hook: Entity,
    k: f32,
}

/// Kancaya takılan oyuncu. Atılma (dokunulmazlık) zinciri koparır
#[derive(Component)]
pub struct Dragged {
    by: Entity,
    t: f32,
}

const HOOK_SPEED: f32 = 520.0;
const DRAG_SPEED: f32 = 430.0;
const LINKS: usize = 14;

fn throw_hook(kit: &mut Kit, me: &Me, dir: Vec2, range: f32, tongue: bool) {
    let (tip, link) = if tongue { (Art::TongueTip, Art::Tongue) } else { (Art::Hook, Art::Chain) };
    let (mut look, anchor) = kit.strips.frame(tip, 0, 2.4);
    look.color = Color::WHITE;
    let rot = Quat::from_rotation_z(dir.to_angle());
    let hook = kit
        .commands
        .spawn((
            Hook { owner: me.e, dir, left: range, caught: None },
            GameEntity,
            look,
            anchor,
            Transform::from_translation((me.pos + dir * 20.0).extend(10.6)).with_rotation(rot),
        ))
        .id();
    for i in 0..LINKS {
        let (mut look, anchor) = kit.strips.frame(link, 0, 2.2);
        look.color = Color::WHITE;
        kit.commands.spawn((Link { hook, k: i as f32 / LINKS as f32 }, GameEntity, look, anchor, Transform::from_translation(me.pos.extend(10.5)).with_rotation(rot)));
    }
    kit.sound(Sfx::Whip);
}

#[allow(clippy::type_complexity)]
fn hooks(
    mut commands: Commands,
    time: Res<Time>,
    blessings: Res<crate::events::Blessings>,
    bosses: Query<&Transform, (With<Boss>, Without<Hook>, Without<Link>, Without<Player>)>,
    players: Query<(Entity, &Transform, &PlayerState, Has<Dragged>), (With<Player>, Without<Downed>, Without<Hook>)>,
    mut hooks: Query<(Entity, &mut Hook, &mut Transform), Without<Link>>,
    mut links: Query<(Entity, &Link, &mut Transform), (Without<Hook>, Without<Player>)>,
    mut sfx: MessageWriter<PlaySfx>,
) {
    let dt = time.delta_secs() * blessings.time_mult();
    for (e, mut h, mut t) in &mut hooks {
        let Ok(home) = bosses.get(h.owner) else {
            commands.entity(e).despawn();
            continue;
        };
        let home = home.translation.truncate();
        if let Some(prey) = h.caught {
            // Oyuncu kurtulduysa ya da vardıysa kanca toplanır
            match players.get(prey) {
                Ok((_, p, _, true)) => t.translation = p.translation.truncate().extend(10.6),
                _ => commands.entity(e).despawn(),
            }
            continue;
        }
        let at = t.translation.truncate();
        if h.left <= 0.0 {
            // Boşa gitti: geri sarılır
            let to = home - at;
            if to.length() < 30.0 {
                commands.entity(e).despawn();
            } else {
                t.translation += (to.normalize_or_zero() * HOOK_SPEED * 1.6 * dt).extend(0.0);
            }
            continue;
        }
        let step = HOOK_SPEED * dt;
        h.left -= step;
        t.translation += (h.dir * step).extend(0.0);
        let at = t.translation.truncate();
        if let Some((prey, ..)) = players.iter().find(|(_, p, s, _)| s.invuln <= 0.0 && p.translation.truncate().distance(at) < 30.0) {
            h.caught = Some(prey);
            commands.entity(prey).insert(Dragged { by: h.owner, t: 0.9 });
            sfx.write(PlaySfx(Sfx::Hurt));
        }
    }
    for (e, link, mut t) in &mut links {
        let ends = hooks.get(link.hook).ok().and_then(|(_, h, ht)| bosses.get(h.owner).ok().map(|b| (b.translation.truncate(), ht.translation.truncate())));
        let Some((a, b)) = ends else {
            commands.entity(e).despawn();
            continue;
        };
        t.translation = a.lerp(b, link.k).extend(10.5);
        t.rotation = Quat::from_rotation_z((b - a).to_angle());
    }
}

fn drag(
    mut commands: Commands,
    time: Res<Time>,
    bosses: Query<&Transform, (With<Boss>, Without<Player>)>,
    mut q: Query<(Entity, &mut Dragged, &mut Transform, &PlayerState, Has<Downed>), With<Player>>,
) {
    let dt = time.delta_secs();
    for (e, mut d, mut t, state, down) in &mut q {
        d.t -= dt;
        let to = bosses.get(d.by).map(|b| b.translation.truncate() - t.translation.truncate()).unwrap_or(Vec2::ZERO);
        if d.t <= 0.0 || state.invuln > 0.0 || down || to.length() < 75.0 {
            commands.entity(e).remove::<Dragged>();
            continue;
        }
        t.translation += (to.normalize_or_zero() * DRAG_SPEED * dt).extend(0.0);
    }
}

// ---------- Görsel ----------

fn lanes(mut commands: Commands, time: Res<Time>, blessings: Res<crate::events::Blessings>, mut q: Query<(Entity, &mut Lane, &mut Sprite)>) {
    let dt = time.delta_secs() * blessings.time_mult();
    for (e, mut l, mut s) in &mut q {
        l.life -= dt;
        if l.life <= 0.0 {
            commands.entity(e).despawn();
            continue;
        }
        // Atılma yaklaştıkça koyulaşır
        s.color = Color::srgba(1.0, 0.2, 0.15, 0.12 + 0.26 * (1.0 - l.life / l.max));
    }
}

fn shouts(mut commands: Commands, time: Res<Time>, mut q: Query<(Entity, &mut Shout, &mut Transform)>) {
    for (e, mut s, mut t) in &mut q {
        s.0 -= time.delta_secs();
        t.translation.y += 10.0 * time.delta_secs();
        if s.0 <= 0.0 {
            commands.entity(e).despawn();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stages::{ALL_BOSSES, STAGES};

    #[test]
    fn her_haritanin_konuklari_farkli_ve_sonsuz_modda_da_var() {
        let all: Vec<EnemyKind> = STAGES.iter().flat_map(|s| s.guests.iter().copied()).collect();
        assert!(all.len() >= 10);
        for (i, k) in all.iter().enumerate() {
            assert!(!all[..i].contains(k), "{k:?} iki haritada");
            assert!(ALL_BOSSES.contains(k), "{k:?} sonsuz modda yok");
        }
        assert!(STAGES.iter().all(|s| s.guests.len() >= 3));
    }

    #[test]
    fn her_saldirinin_uyarisi_ve_dinlenmesi_var() {
        for s in &STAGES {
            for &k in s.guests {
                for step in 0..3 {
                    let p = plan(k, step);
                    assert!(p.beats >= 1 && p.gap > 0.0);
                    // Vuruşlardan önce kaçmaya, saldırıdan sonra karşılık vermeye vakit kalmalı
                    assert!(p.warn >= 0.4 && p.rest >= 1.5, "{k:?} {step}");
                }
            }
        }
    }
}
