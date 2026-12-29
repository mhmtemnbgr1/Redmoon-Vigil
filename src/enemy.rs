//! Düşmanlar: tanımlar, bölüme göre dalga sistemi, olaylar, elit ve boss, yapay zekâ, ayrışma.
//! Rapor bölüm 8 ve 9.

use crate::player::{Downed, Player, Stats, centroid, nearest};
use crate::rng::Rng;
use crate::sfx::PlayMusic;
use crate::spatial::EnemyGrid;
use crate::stages::{BOSS_MUSIC, Selection};
use crate::{GameEntity, GameSet, GameState, RunClock};
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use std::f32::consts::TAU;

/// Ekrandaki düşman tavanı (performans güvencesi).
pub const MAX_ENEMIES: usize = 400;
/// Ortak oyunda her ek oyuncu için düşman canı, kalabalık, boss canı ve hasar artışı.
/// Tecrübe taşları paylaşıldığı için ikinci oyuncu hasarı iki katına çıkarmıyor: paylar buna göre
const COOP_HP: f32 = 0.3;
const COOP_CROWD: f32 = 0.2;
const COOP_BOSS: f32 = 0.6;
const COOP_DAMAGE: f32 = 0.05;
/// Düşman gücünün dakikayla artışı. Seviyeler 3 kat pahalı olduğundan oyuncu yavaş güçlenir
const HP_PER_MINUTE: f32 = 0.08;
const HP_LATE: f32 = 0.006;
const DAMAGE_BASE: f32 = 1.1;
const DAMAGE_PER_MINUTE: f32 = 0.06;
/// Hız artışı sınırlı: kurt ve imp Kızıl Ay'da bile oyuncudan (170) belirgin yavaş kalmalı, yoksa kaçış yok
const SPEED_PER_MINUTE: f32 = 0.014;
const SPEED_MAX: f32 = 0.2;
/// Her dakika bir dalgadır: önce baskı, son saniyelerde nefes (taş toplama ve yer değiştirme zamanı)
const WAVE_PUSH: f32 = 1.1;
const WAVE_REST: f32 = 0.65;
const REST_FROM: f32 = 42.0;

fn wave_pulse(elapsed: f32) -> f32 {
    if elapsed % 60.0 < REST_FROM { WAVE_PUSH } else { WAVE_REST }
}

/// Koşunun belirli anlarındaki olaylar
#[derive(Clone, Copy, PartialEq, Debug)]
enum Beat {
    /// Bir kenardan düz geçen sürü
    Swarm,
    /// Oyuncunun çevresinde kapanan, bir çeyreği açık halka
    Ring,
    /// Sandık taşıyan elit
    Elite,
}

/// İlk on dakikanın takvimi. Kızıl Ay (180, 420), konuk bosslar (240, 500) ve ara boss (330) ile üst üste
/// binmez: 3. dakikada sürü, elit ve ay birlikte gelince koşuların çoğu orada bitiyordu
const BEATS: [(f32, Beat); 8] = [
    (60.0, Beat::Swarm),
    (110.0, Beat::Swarm),
    (150.0, Beat::Elite),
    (232.0, Beat::Swarm),
    (300.0, Beat::Ring),
    (390.0, Beat::Elite),
    (475.0, Beat::Elite),
    (560.0, Beat::Ring),
];
/// Sonsuz modda bu dizi `ENDLESS_LOOP` saniyede bir yinelenir
const ENDLESS_BEATS: [(f32, Beat); 4] = [(30.0, Beat::Swarm), (70.0, Beat::Elite), (110.0, Beat::Ring), (150.0, Beat::Swarm)];
const ENDLESS_LOOP: f32 = 160.0;
/// Boss ya da Kızıl Ay sürerken sürü ve halka en çok bu kadar bekler, sonra atlanır
const BEAT_WINDOW: f32 = 40.0;
/// İlk elit, oyuncu daha zayıfken gelir
const FIRST_ELITE_HP: f32 = 0.6;

/// `i`. olay ve anı
fn beat(i: usize) -> (f32, Beat) {
    if let Some(b) = BEATS.get(i) {
        return *b;
    }
    let k = i - BEATS.len();
    let (t, b) = ENDLESS_BEATS[k % ENDLESS_BEATS.len()];
    (600.0 + (k / ENDLESS_BEATS.len()) as f32 * ENDLESS_LOOP + t, b)
}

/// Bölüm kazanıldıktan sonra (sonsuz mod) dakikada katlanan can ve hasar: koşu bir yerde bitmeli
const OVERTIME_HP: f32 = 1.15;
const OVERTIME_DAMAGE: f32 = 1.12;
const OVERTIME_CROWD: f32 = 0.1;

/// Düşmanların doğduğu halka: ekran köşegeninin yarısından biraz fazla.
const SPAWN_RING: f32 = 760.0;
/// Bundan uzaklaşan takipçi düşman oyuncunun karşı tarafına taşınır.
const REPOSITION_DIST: f32 = 1050.0;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum EnemyKind {
    // Sıradan düşmanlar
    Bat,
    Zombie,
    Skeleton,
    Wolf,
    Ghost,
    Imp,
    Spider,
    Brute,
    Wraith,
    /// Üstüne atılıp kan küresi fırlatan soylu vampir
    VampireCount,
    /// Hazırlanıp düz bir çizgide atılır
    Boar,
    /// Yaklaşınca şişip patlar
    Bloat,
    /// Ölünce iki damlaya bölünür
    Slime,
    Slimeling,
    /// Uzakta durur, oyuncunun ayağının altına zehir döker
    Witch,
    /// Kaybolup oyuncunun yanında belirir
    Shade,
    // Uzaktan saldıranlar
    Archer,
    Necromancer,
    FireImp,
    // Elitler
    Werewolf,
    Demon,
    // Bosslar
    VampireLord,
    Lich,
    Dragon,
    // Sonsuz modda gelen bosslar
    OrcWarlord,
    BoneKing,
    DemonLord,
    // Ara bosslar
    SpiderQueen,
    StoneGolem,
    // Konuk bosslar (bkz. bosses.rs)
    AncientRoot,
    RavenQueen,
    MoonStag,
    HeadlessRider,
    PatchworkGiant,
    WailQueen,
    Minotaur,
    GazeTyrant,
    LavaWorm,
    MimicKing,
}

pub const ALL_KINDS: [EnemyKind; 39] = [
    EnemyKind::AncientRoot,
    EnemyKind::RavenQueen,
    EnemyKind::MoonStag,
    EnemyKind::HeadlessRider,
    EnemyKind::PatchworkGiant,
    EnemyKind::WailQueen,
    EnemyKind::Minotaur,
    EnemyKind::GazeTyrant,
    EnemyKind::LavaWorm,
    EnemyKind::MimicKing,
    EnemyKind::Boar,
    EnemyKind::Bloat,
    EnemyKind::Slime,
    EnemyKind::Slimeling,
    EnemyKind::Witch,
    EnemyKind::Shade,
    EnemyKind::SpiderQueen,
    EnemyKind::StoneGolem,
    EnemyKind::VampireCount,
    EnemyKind::OrcWarlord,
    EnemyKind::BoneKing,
    EnemyKind::DemonLord,
    EnemyKind::Archer,
    EnemyKind::Necromancer,
    EnemyKind::FireImp,
    EnemyKind::Bat,
    EnemyKind::Zombie,
    EnemyKind::Skeleton,
    EnemyKind::Wolf,
    EnemyKind::Ghost,
    EnemyKind::Imp,
    EnemyKind::Spider,
    EnemyKind::Brute,
    EnemyKind::Wraith,
    EnemyKind::Werewolf,
    EnemyKind::Demon,
    EnemyKind::VampireLord,
    EnemyKind::Lich,
    EnemyKind::Dragon,
];

struct EnemyDef {
    hp: f32,
    damage: f32,
    speed: f32,
    radius: f32,
    xp: u32,
    kb_resist: f32,
    /// Ekrandaki boyutu (16'nın katı = en keskin)
    size: f32,
}

fn def(kind: EnemyKind) -> EnemyDef {
    use EnemyKind::*;
    let d = |hp, damage, speed, radius, xp, kb_resist, size| EnemyDef {
        hp,
        damage,
        speed,
        radius,
        xp,
        kb_resist,
        size,
    };
    match kind {
        Bat => d(5.0, 5.0, 105.0, 9.0, 1, 0.0, 32.0),
        Zombie => d(14.0, 8.0, 60.0, 13.0, 2, 0.2, 48.0),
        Skeleton => d(25.0, 10.0, 80.0, 13.0, 3, 0.3, 48.0),
        Wolf => d(18.0, 9.0, 115.0, 12.0, 2, 0.1, 48.0),
        Ghost => d(16.0, 8.0, 90.0, 12.0, 2, 0.0, 48.0),
        Imp => d(12.0, 8.0, 120.0, 10.0, 2, 0.0, 32.0),
        Spider => d(22.0, 10.0, 95.0, 12.0, 3, 0.2, 48.0),
        Brute => d(80.0, 16.0, 50.0, 20.0, 8, 0.7, 64.0),
        Wraith => d(45.0, 14.0, 85.0, 14.0, 5, 0.4, 48.0),
        VampireCount => d(55.0, 13.0, 90.0, 13.0, 7, 0.4, 48.0),
        // Sonradan eklenenler: boy, sayfadaki küçük/geniş gövdelere göre ayarlı
        Boar => d(34.0, 12.0, 72.0, 14.0, 4, 0.4, 52.0),
        Bloat => d(20.0, 17.0, 68.0, 13.0, 3, 0.2, 56.0),
        Slime => d(42.0, 10.0, 55.0, 15.0, 4, 0.3, 56.0),
        Slimeling => d(12.0, 7.0, 88.0, 9.0, 1, 0.1, 34.0),
        Witch => d(34.0, 10.0, 62.0, 12.0, 6, 0.2, 48.0),
        Shade => d(30.0, 14.0, 82.0, 12.0, 5, 0.2, 48.0),
        Archer => d(22.0, 6.0, 75.0, 12.0, 5, 0.2, 48.0),
        Necromancer => d(30.0, 6.0, 65.0, 12.0, 6, 0.2, 48.0),
        FireImp => d(26.0, 6.0, 90.0, 11.0, 6, 0.1, 40.0),
        Werewolf => d(600.0, 25.0, 85.0, 28.0, 60, 0.95, 80.0),
        Demon => d(900.0, 30.0, 75.0, 30.0, 80, 0.95, 80.0),
        VampireLord => d(4000.0, 35.0, 70.0, 40.0, 200, 1.0, 128.0),
        Lich => d(6000.0, 40.0, 65.0, 40.0, 300, 1.0, 128.0),
        Dragon => d(9000.0, 50.0, 60.0, 52.0, 500, 1.0, 135.0),
        OrcWarlord => d(7000.0, 45.0, 72.0, 44.0, 350, 1.0, 128.0),
        BoneKing => d(7500.0, 42.0, 62.0, 40.0, 380, 1.0, 128.0),
        DemonLord => d(9500.0, 50.0, 66.0, 44.0, 520, 1.0, 136.0),
        // Movix 2 boyutlu çizimler: boy / çizim boyu = piksel ölçeği (~2.6-3, diğer bosslar gibi iri)
        SpiderQueen => d(2600.0, 26.0, 72.0, 44.0, 150, 1.0, 84.0),
        StoneGolem => d(2800.0, 32.0, 48.0, 42.0, 170, 1.0, 125.0),
        // Konuk bosslar: can, geldiği dakikaya göre ölçeklenir (bkz. GUEST_SLOTS)
        AncientRoot => d(3000.0, 26.0, 44.0, 38.0, 150, 1.0, 110.0),
        RavenQueen => d(2300.0, 24.0, 92.0, 32.0, 150, 1.0, 115.0),
        MoonStag => d(2500.0, 25.0, 84.0, 34.0, 150, 1.0, 100.0),
        HeadlessRider => d(2600.0, 27.0, 88.0, 36.0, 160, 1.0, 120.0),
        PatchworkGiant => d(3300.0, 29.0, 50.0, 38.0, 170, 1.0, 130.0),
        WailQueen => d(2300.0, 24.0, 66.0, 30.0, 160, 1.0, 120.0),
        Minotaur => d(3000.0, 29.0, 72.0, 38.0, 170, 1.0, 112.0),
        GazeTyrant => d(2700.0, 25.0, 56.0, 38.0, 170, 1.0, 122.0),
        LavaWorm => d(2800.0, 27.0, 48.0, 36.0, 170, 1.0, 115.0),
        MimicKing => d(2900.0, 27.0, 64.0, 34.0, 180, 1.0, 125.0),
    }
}

impl EnemyKind {
    pub fn name(self) -> &'static str {
        use EnemyKind::*;
        match self {
            Bat => crate::lang::tx("Yarasa"),
            Zombie => crate::lang::tx("Zombi"),
            Skeleton => crate::lang::tx("İskelet"),
            Wolf => crate::lang::tx("Kurt"),
            Ghost => crate::lang::tx("Hayalet"),
            Imp => crate::lang::tx("İmp"),
            Spider => crate::lang::tx("Örümcek"),
            Brute => crate::lang::tx("Ogre"),
            Wraith => crate::lang::tx("Ruh Biçen"),
            VampireCount => crate::lang::tx("Vampir Kontu"),
            Boar => crate::lang::tx("Yaban Domuzu"),
            Bloat => crate::lang::tx("Şişkin Ceset"),
            Slime => crate::lang::tx("Kan Balçığı"),
            Slimeling => crate::lang::tx("Balçık Damlası"),
            Witch => crate::lang::tx("Bataklık Cadısı"),
            Shade => crate::lang::tx("Gölge"),
            Archer => crate::lang::tx("Haydut Okçu"),
            Necromancer => crate::lang::tx("Nekromant"),
            FireImp => crate::lang::tx("Ateş İblisi"),
            Werewolf => crate::lang::tx("Kurt Adam"),
            Demon => crate::lang::tx("İblis"),
            VampireLord => crate::lang::tx("Vampir Lordu"),
            Lich => crate::lang::tx("Liç Kral"),
            Dragon => crate::lang::tx("Kızıl Ejderha"),
            OrcWarlord => crate::lang::tx("Ork Savaş Ağası"),
            BoneKing => crate::lang::tx("Kemik Kral"),
            DemonLord => crate::lang::tx("İblis Lordu"),
            SpiderQueen => crate::lang::tx("Örümcek Ana"),
            StoneGolem => crate::lang::tx("Taş Golem"),
            AncientRoot => crate::lang::tx("Kadim Kök"),
            RavenQueen => crate::lang::tx("Kuzgun Kraliçe"),
            MoonStag => crate::lang::tx("Ay Geyiği"),
            HeadlessRider => crate::lang::tx("Başsız Süvari"),
            PatchworkGiant => crate::lang::tx("Dikişli Dev"),
            WailQueen => crate::lang::tx("Ağıt Kraliçesi"),
            Minotaur => crate::lang::tx("Minotor"),
            GazeTyrant => crate::lang::tx("Göz Tiranı"),
            LavaWorm => crate::lang::tx("Lav Solucanı"),
            MimicKing => crate::lang::tx("Mimik Kral"),
        }
    }
}

/// Her düşman türünün yüklenmiş, 8 yönlü animasyonlu görseli.
#[derive(Resource)]
pub struct EnemyArt(HashMap<EnemyKind, crate::chars::CharSet>);

impl EnemyArt {
    /// Menülerde göstermek için
    pub fn get(&self, kind: EnemyKind) -> &crate::chars::CharSet {
        &self.0[&kind]
    }
}

fn load_art(mut commands: Commands, server: Res<AssetServer>, mut layouts: ResMut<Assets<TextureAtlasLayout>>) {
    let map = ALL_KINDS.iter().map(|k| (*k, crate::chars::enemy_set(*k, &server, &mut layouts))).collect();
    commands.insert_resource(EnemyArt(map));
}

/// Vurulunca kısa süre bu renge boyanır.
const FLASH_TINT: Color = Color::srgb(1.0, 0.35, 0.35);
const BOSS_FLASH_TINT: Color = Color::srgb(1.0, 0.82, 0.82);

#[derive(Component)]
pub struct Enemy {
    pub hp: f32,
    pub damage: f32,
    pub speed: f32,
    pub radius: f32,
    pub xp: u32,
    pub kb_resist: f32,
    pub base_color: Color,
}

/// Ölünce iki damlaya bölünür (değer: damlaların can çarpanı)
#[derive(Component)]
pub struct Splits(pub f32);

/// Bölünen bir düşmanın öldüğü yer: damlalar burada doğar
#[derive(Component)]
pub struct SplitAt {
    pub pos: Vec2,
    pub scale: f32,
}

/// Zararsız doğmuş düşman (Dişsizleştir güçlendirmesi)
#[derive(Component)]
pub struct Defanged;

/// Uçan düşman: engellerin üstünden geçer (yarasa, hayalet, ruh biçen, bosslar)
#[derive(Component)]
pub struct Flying;

/// Elit düşman: ölünce sandık düşürür.
#[derive(Component)]
pub struct Elite;

/// Bölüm sonu canavarı: ölünce bölüm biter.
#[derive(Component)]
pub struct Boss {
    pub name: &'static str,
    pub max_hp: f32,
}

/// Konuk bosslar: (geldiği an, can çarpanı, hasar çarpanı). İlki oyuncu daha zayıfken gelir.
/// Anlar Kızıl Ay'ın hemen sonrasıdır (bkz. moon.rs): ikisi üst üste binince koşu orada bitiyor
const GUEST_SLOTS: [(f32, f32, f32); 2] = [(240.0, 0.32, 0.6), (500.0, 0.75, 0.75)];
/// Ara bossu olmayan bölümde (Zindan) onun yerine gelen konuğun can ve hasar çarpanı
const GUEST_MID: (f32, f32) = (0.6, 0.75);
/// Konuk boss bu kadar gecikirse gelmez
const GUEST_WINDOW: f32 = 50.0;

/// Hasarı bu çarpanla azaltılmış boss
#[derive(Component)]
struct Softened(f32);

/// Bölüm ortasında gelen boss: ölünce bölüm bitmez, sandık düşürür
#[derive(Component)]
pub struct MidBoss;

#[derive(Component)]
pub enum EnemyAi {
    /// Oyuncuyu kovalar.
    Chase,
    /// Sabit yönde düz geçer (sürü olayı).
    Swarm(Vec2),
    /// Oyuncudan kaçar, zikzak çizerek (gizli Ay Tilkisi).
    Flee,
    /// Mesafeli durur, etrafında dolaşır ve ateş eder (bekleme süresiyle).
    Ranged { cooldown: f32 },
}

/// Uzaktan saldıranlar oyuncuyla bu mesafe aralığında durmaya çalışır
const RANGED_MIN: f32 = 220.0;
const RANGED_MAX: f32 = 320.0;
/// Bu mesafeden yakınsa ateş eder
const RANGED_FIRE: f32 = 460.0;
const RANGED_COOLDOWN: f32 = 4.5;
/// Nişancı mermisi: oyuncudan (170) yavaş
const RANGED_BOLT_SPEED: f32 = 155.0;

/// Düşman mermisi (oyuncuya değince hasar verir; bkz. player::contact_damage)
#[derive(Component)]
pub struct EnemyBolt {
    pub vel: Vec2,
    pub damage: f32,
    pub life: f32,
    /// Hafif büyüyüp küçülme; sabit piksel ölçeği isteyen buz kristalinde kapalı.
    pub pulse: bool,
    /// Değerse oyuncuyu bu kadar saniye yavaşlatır (örümcek ağı)
    pub slow: f32,
    /// Ömrü bitince düştüğü yerde bırakacağı alan (ateş topu)
    pub pool: Option<crate::abilities::HazardMsg>,
}

/// Bir uzaktan saldırganın mermi görünümü
fn bolt_look(kind: EnemyKind) -> crate::fx::Fx {
    match kind {
        EnemyKind::Archer => crate::fx::Fx::Arrow,
        EnemyKind::Necromancer => crate::fx::Fx::Skull,
        _ => crate::fx::Fx::Fireball,
    }
}

/// Uzaktan saldırganın türü (mermi görünümü için)
#[derive(Component)]
pub struct Shooter(pub EnemyKind);

#[derive(Component, Default)]
pub struct Knockback(pub Vec2);

#[derive(Component)]
pub struct HitFlash(pub f32);

#[derive(Resource)]
pub struct Spawner {
    timer: f32,
    /// Uzaktan saldıran düşmanların ayrı (seyrek) zamanlayıcısı
    ranged_timer: f32,
    /// Sıradaki olay (bkz. `beat`)
    beat: usize,
    /// Bu koşuda gelen boss sayısı
    pub bosses: u32,
    mid_done: bool,
    /// Bu koşuda gelen konuk bosslar ve sıradaki konuk
    guests: Vec<EnemyKind>,
    guest_slot: usize,
}

impl Spawner {
    /// Sıradaki bossun geleceği an (sn)
    pub fn next_boss_at(&self, stage: &crate::stages::StageDef) -> f32 {
        stage.boss_minute as f32 * 60.0 + self.bosses as f32 * crate::stages::EXTRA_BOSS_EVERY
    }
}

/// Sonsuz mod: ilk boss ölünce bölüm kazanılır (ödül verilir) ama oyun sürer.
#[derive(Resource, Default)]
pub struct Endless {
    /// Bölüm bu koşuda kazanıldı
    pub cleared: bool,
    /// Zaferde kalıcı altına eklenmiş olan altın ve o anki süre (ölünce tekrar sayılmasın)
    pub banked_gold: u32,
    pub banked_time: f32,
    /// Boss bu karede öldü: zafer ekranı seviye atlamadan önce gelsin
    pub victory_now: bool,
}

pub struct EnemyPlugin;

impl Plugin for EnemyPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Spawner { timer: 0.0, ranged_timer: 30.0, beat: 0, bosses: 0, mid_done: false, guests: Vec::new(), guest_slot: 0 })
            .init_resource::<Endless>()
            .add_systems(Startup, load_art)
            .add_systems(OnEnter(GameState::Starting), reset_spawner)
            .add_systems(Update, (move_enemies, reposition_far, move_bolts).in_set(GameSet::Movement))
            .add_systems(Update, (ranged_fire, aim_marks).chain().in_set(GameSet::Weapons))
            .add_systems(
                Update,
                separation.after(crate::spatial::rebuild_grid).in_set(GameSet::Spatial),
            )
            .add_systems(Update, (spawner, hit_flash, toughen, split).in_set(GameSet::Pickup))
            .add_observer(defang);
    }
}

fn reset_spawner(mut s: ResMut<Spawner>, mut endless: ResMut<Endless>) {
    *endless = Endless::default();
    s.timer = 0.0;
    // İlk uzaktan saldıran 30. saniyede gelir
    s.ranged_timer = 30.0;
    s.beat = 0;
    s.bosses = 0;
    s.mid_done = false;
    s.guests.clear();
    s.guest_slot = 0;
}

/// Bir düşman oluşturur ve entity'sini döndürür (elit/boss işareti eklemek için).
#[allow(clippy::too_many_arguments)]
pub fn spawn_enemy(
    commands: &mut Commands,
    art: &EnemyArt,
    rng: &mut Rng,
    kind: EnemyKind,
    pos: Vec2,
    ai: EnemyAi,
    hp_scale: f32,
    curse: f32,
) -> Entity {
    let d = def(kind);
    let pos = crate::bounds::clamp(pos, 0.0);
    // Cadı kalabalıkla birlikte gelse de mesafesini korur
    let ai = if kind == EnemyKind::Witch { EnemyAi::Ranged { cooldown: 1.0 } } else { ai };
    let anim = crate::chars::CharAnim::new(&art.0[&kind], d.size * crate::chars::enemy_scale(kind), rng.f32());
    let (sprite, anchor) = anim.sprite();
    // Her düşmanın kendi yeteneği (ilk kullanımı rastgele gecikmeli: hepsi aynı anda yapmasın)
    let first = 1.0 + rng.f32() * 2.5;
    let id = commands
        .spawn((
            Enemy {
                hp: d.hp * hp_scale,
                damage: d.damage,
                speed: d.speed * (1.0 + curse * 0.5),
                radius: d.radius,
                xp: d.xp,
                kb_resist: d.kb_resist,
                base_color: Color::WHITE,
            },
            ai,
            Knockback::default(),
            GameEntity,
            sprite,
            anchor,
            anim,
            Transform::from_translation(pos.extend(5.0)),
        ))
        .id();
    if crate::bosses::is_guest(kind) {
        commands.entity(id).insert(crate::bosses::Fight::new(kind, hp_scale));
    } else {
        commands.entity(id).insert(crate::abilities::Ability::new(kind, hp_scale, first));
    }
    if matches!(kind, EnemyKind::Bat | EnemyKind::Ghost | EnemyKind::Wraith | EnemyKind::Shade) {
        commands.entity(id).insert(Flying);
    }
    if kind == EnemyKind::Slime {
        commands.entity(id).insert(Splits(hp_scale));
    }
    if kind == EnemyKind::Zombie {
        // Zombi ölünce bir kez yarı canla kalkabilir
        commands.entity(id).insert(crate::abilities::Reanimate(d.hp * hp_scale * 0.5));
    }
    id
}

#[allow(clippy::too_many_arguments)]
fn spawner(
    mut commands: Commands,
    time: Res<Time>,
    clock: Res<RunClock>,
    party: Query<(&Transform, &Stats), (With<Player>, Without<Downed>)>,
    sel: Res<Selection>,
    progress: Res<crate::pickups::Progress>,
    art: Res<EnemyArt>,
    mut s: ResMut<Spawner>,
    mut rng: ResMut<Rng>,
    mut music: MessageWriter<PlayMusic>,
    enemies: Query<(), With<Enemy>>,
    shooters: Query<(), With<Shooter>>,
    live_bosses: Query<(), With<Boss>>,
    blessings: Res<crate::events::Blessings>,
    mut banner: MessageWriter<crate::hud::ShowBanner>,
) {
    // Düşmanlar yaşayan oyuncuların ortasına göre doğar; güçlendirme statları herkeste aynıdır
    let Some(ppos) = centroid(party.iter().map(|(t, _)| t.translation.truncate())) else { return };
    let Some((_, stats)) = party.iter().next() else { return };
    let stage = sel.stage();
    let minute = clock.minute();
    let alive = enemies.iter().count();
    let curse = stats.curse;
    // Zorluk: dakika, takım seviyesi, oyuncu sayısı, bölüm, basamak ve Lanet
    let party_size = party.iter().count().max(1) as f32;
    let past_boss = minute.saturating_sub(stage.boss_minute);
    // 3. dakikadan sonra can artışı hızlanır: güçlenen oyuncuya kalabalık da yetişir
    let late = minute.saturating_sub(3) as f32;
    let hp_scale = (1.0 + minute as f32 * HP_PER_MINUTE + late * late * HP_LATE)
        * (1.0 + progress.top_level() as f32 * 0.01)
        * (1.0 + (party_size - 1.0) * COOP_HP)
        * stage.hp_mult
        * crate::stages::tier_hp(sel.tier)
        * OVERTIME_HP.powi(past_boss as i32)
        * (1.0 + curse);

    // Ara boss: bir kez, bölüm ortasında (bölüm bossuna 1 dakikadan az kaldıysa atlanır)
    if let Some(kind) = stage.mid_boss {
        let last = stage.boss_minute as f32 * 60.0 - 60.0;
        if !s.mid_done && (crate::stages::MID_BOSS_AT..last).contains(&clock.elapsed) && live_bosses.is_empty() {
            s.mid_done = true;
            let scale = stage.hp_mult * crate::stages::tier_hp(sel.tier) * (1.0 + (party_size - 1.0) * COOP_BOSS) * (1.0 + progress.top_level() as f32 * 0.01);
            let pos = crate::bounds::spawn_near(ppos, rng.unit_vec() * 450.0);
            let e = spawn_enemy(&mut commands, &art, &mut rng, kind, pos, EnemyAi::Chase, scale, curse);
            let max_hp = def(kind).hp * scale;
            commands.entity(e).insert((Boss { name: kind.name(), max_hp }, MidBoss, Flying));
            music.write(PlayMusic(Some(BOSS_MUSIC)));
        }
    }

    // Konuk bosslar: haritanın havuzundan rastgele, her biri bir kez. Ara bossu olmayan bölümde o anda da biri gelir
    let mut guest = None;
    if live_bosses.is_empty() && blessings.moon <= 0.0 {
        // Önceki boss uzun sürdüyse bu sıra atlanır: bosslar üst üste binmesin
        if stage.mid_boss.is_none() && !s.mid_done && clock.elapsed >= crate::stages::MID_BOSS_AT {
            s.mid_done = true;
            guest = (clock.elapsed < crate::stages::MID_BOSS_AT + GUEST_WINDOW).then_some(GUEST_MID);
        } else if let Some(&(at, hp, damage)) = GUEST_SLOTS.get(s.guest_slot)
            && clock.elapsed >= at
        {
            s.guest_slot += 1;
            guest = (clock.elapsed < at + GUEST_WINDOW).then_some((hp, damage));
        }
    }
    if let Some((hp, damage)) = guest {
        let fresh: Vec<EnemyKind> = stage.guests.iter().copied().filter(|k| !s.guests.contains(k)).collect();
        if !fresh.is_empty() {
            let kind = fresh[rng.index(fresh.len())];
            s.guests.push(kind);
            let scale = hp * stage.hp_mult * crate::stages::tier_hp(sel.tier) * (1.0 + (party_size - 1.0) * COOP_BOSS) * (1.0 + progress.top_level() as f32 * 0.01);
            let pos = crate::bounds::spawn_near(ppos, rng.unit_vec() * 450.0);
            let e = spawn_enemy(&mut commands, &art, &mut rng, kind, pos, EnemyAi::Chase, scale, curse);
            commands.entity(e).insert((Boss { name: kind.name(), max_hp: def(kind).hp * scale }, MidBoss, Flying, Softened(damage)));
            banner.write(crate::hud::ShowBanner(crate::lang::upper(kind.name()), Color::srgb(1.0, 0.45, 0.35)));
            music.write(PlayMusic(Some(BOSS_MUSIC)));
        }
    }

    // Boss zamanı: ilki `boss_minute`'ta; sonra her 5 dakikada bir yenisi (önceki ölmüşse)
    if clock.elapsed >= s.next_boss_at(stage) && live_bosses.is_empty() {
        let n = s.bosses;
        s.bosses += 1;
        let kind = match n {
            0 => stage.boss,
            1 => stage.extra_boss,
            // Önce bu haritanın henüz görülmemiş konukları, sonra bütün bosslar sırayla
            _ => match stage.guests.iter().copied().find(|k| !s.guests.contains(k)) {
                Some(k) => {
                    s.guests.push(k);
                    k
                }
                None => crate::stages::ALL_BOSSES[(n as usize - 2 + sel.stage * 2) % crate::stages::ALL_BOSSES.len()],
            },
        };
        let pos = crate::bounds::spawn_near(ppos, rng.unit_vec() * 450.0);
        // Boss canı oyuncu sayısı ve takımın seviyesiyle ölçeklenir (3 kişide ~2.8 kat);
        // sonsuz modda her yeni boss %60 daha güçlü
        let boss_scale = stage.hp_mult
            * crate::stages::tier_hp(sel.tier)
            * (1.0 + (party_size - 1.0) * COOP_BOSS)
            * (1.0 + progress.top_level() as f32 * 0.01)
            * (1.0 + n as f32 * 0.9)
            * crate::bosses::endless_hp(kind);
        let e = spawn_enemy(&mut commands, &art, &mut rng, kind, pos, EnemyAi::Chase, boss_scale, curse);
        let max_hp = def(kind).hp * boss_scale;
        // Bosslar engellere takılıp kalmasın
        commands.entity(e).insert((Boss { name: kind.name(), max_hp }, Flying));
        music.write(PlayMusic(Some(BOSS_MUSIC)));
    }

    // Takvimdeki olaylar
    let (at, what) = beat(s.beat);
    if clock.elapsed >= at {
        // Elit hemen gelir (sandığı oyuncunun gücüdür); sürü ve halka boss ya da ay bitene kadar bekler
        let busy = what != Beat::Elite && (!live_bosses.is_empty() || blessings.moon > 0.0);
        if !busy || clock.elapsed > at + BEAT_WINDOW {
            s.beat += 1;
        }
        match what {
            _ if busy => {}
            Beat::Swarm => {
                // Sürü: bir kenardan düz geçen kalabalık
                let mut dir = rng.unit_vec();
                // Kenarın dışından gelecekse öbür yandan gelsin
                let from = ppos - dir * SPAWN_RING;
                if from.x.abs() > crate::bounds::MAP_HALF.x {
                    dir.x = -dir.x;
                }
                if from.y.abs() > crate::bounds::MAP_HALF.y {
                    dir.y = -dir.y;
                }
                let origin = crate::bounds::clamp(ppos - dir * SPAWN_RING, 0.0);
                let side = Vec2::new(-dir.y, dir.x);
                for i in 0..30 {
                    let off = side * (i as f32 - 15.0) * 22.0 + dir * rng.range(-40.0, 40.0);
                    spawn_enemy(&mut commands, &art, &mut rng, stage.swarm, origin + off, EnemyAi::Swarm(dir), hp_scale, curse);
                }
            }
            Beat::Ring => {
                // Çember: oyuncunun etrafında kapanan halka. Rastgele bir çeyreği açık kalır: tam kapalı
                // halka, canı dolu oyuncuyu bile birkaç saniyede öldürüyordu
                let n = 48;
                let gap = rng.range(0.0, TAU);
                for i in 0..n {
                    let a = i as f32 / n as f32 * TAU;
                    if (a - gap).rem_euclid(TAU) < TAU / 4.0 {
                        continue;
                    }
                    let pos = ppos + Vec2::from_angle(a) * 480.0;
                    spawn_enemy(&mut commands, &art, &mut rng, stage.ring, pos, EnemyAi::Chase, hp_scale, curse);
                }
            }
            Beat::Elite => {
                let weak = if at < 180.0 { FIRST_ELITE_HP } else { 1.0 };
                let pos = crate::bounds::spawn_near(ppos, rng.unit_vec() * SPAWN_RING);
                // Ortak oyunda 3 kişiyken iki elit
                for i in 0..if party_size >= 3.0 { 2 } else { 1 } {
                    let pos = pos + Vec2::from_angle(i as f32 * 2.1) * 120.0;
                    let e = spawn_enemy(&mut commands, &art, &mut rng, stage.elite, pos, EnemyAi::Chase, hp_scale * weak, curse);
                    commands.entity(e).insert(Elite);
                }
            }
        }
    }

    // Uzaktan saldıranlar: ~11 sn'de bir, aynı anda en fazla 1 + dakika/3 tane
    s.ranged_timer -= time.delta_secs();
    if s.ranged_timer <= 0.0 {
        s.ranged_timer = if minute >= 3 { 10.0 } else { 12.0 } / (1.0 + curse);
        let max_ranged = ((1.0 + minute as f32 * 0.33) * (1.0 + (party_size - 1.0) * 0.35)) as usize;
        if shooters.iter().count() < max_ranged {
            let pos = crate::bounds::spawn_near(ppos, rng.unit_vec() * SPAWN_RING);
            let kind = stage.ranged;
            let e = spawn_enemy(&mut commands, &art, &mut rng, kind, pos, EnemyAi::Ranged { cooldown: 1.5 }, hp_scale, curse);
            commands.entity(e).insert(Shooter(kind));
        }
    }

    s.timer -= time.delta_secs();
    if s.timer > 0.0 {
        return;
    }
    let w = stage.wave(minute);
    // Lanet: daha sık ve daha kalabalık; Cazibe: ek düşman
    // Lanet dalgası sürerken iki kat sık ve kalabalık
    s.timer = w.interval / (1.0 + curse) / blessings.crowd_mult();
    // Ortak oyunda her ek oyuncu için kalabalık artar; sonsuz modda her dakika biraz daha
    let overtime = 1.0 + past_boss as f32 * OVERTIME_CROWD;
    let min_alive = (stage.crowd(clock.elapsed) * wave_pulse(clock.elapsed) * (1.0 + curse) * (1.0 + (party_size - 1.0) * COOP_CROWD) * overtime * blessings.crowd_mult()) as usize
        + stats.charm as usize;
    // Hedefin altındaysa açığı azar azar doldur (öldürülenlerin hepsi aynı anda dönmesin); üstündeyse
    // yavaşça artır ama iki katında dur. Sınır olmayınca yavaş öldüren kahraman boğuluyordu
    let want = if alive < min_alive {
        (min_alive - alive).min(8)
    } else if alive < min_alive * 2 && clock.elapsed % 60.0 < REST_FROM {
        2
    } else {
        0
    };
    let count = want.min(MAX_ENEMIES.saturating_sub(alive));
    for _ in 0..count {
        let kind = w.kinds[rng.index(w.kinds.len())];
        let pos = crate::bounds::spawn_near(ppos, rng.unit_vec() * rng.range(SPAWN_RING, SPAWN_RING + 120.0));
        let e = spawn_enemy(&mut commands, &art, &mut rng, kind, pos, EnemyAi::Chase, hp_scale, curse);
        // Dişsizleştir: bazı düşmanlar zararsız (ve soluk) doğar
        if rng.f32() < stats.defang {
            commands.entity(e).insert(Defanged);
        }
    }
}

fn move_enemies(
    mut commands: Commands,
    time: Res<Time>,
    clock: Res<RunClock>,
    player: Query<(Entity, &Transform), (With<Player>, Without<Enemy>, Without<Downed>)>,
    mut enemies: Query<
        (Entity, &mut Transform, &mut Sprite, &Enemy, &EnemyAi, &mut Knockback, Option<&mut crate::abilities::MoveOverride>, Option<&crate::arsenal::Chill>, Has<Boss>),
        Without<Player>,
    >,
    blessings: Res<crate::events::Blessings>,
    tide: Res<crate::pacts::Tide>,
    view: Res<crate::player::View>,
) {
    let players: Vec<(Entity, Vec2)> = player.iter().map(|(e, t)| (e, t.translation.truncate())).collect();
    if players.is_empty() {
        return;
    }
    let dt = time.delta_secs() * blessings.time_mult();
    let decay = (-10.0 * dt).exp();
    for (entity, mut t, mut sprite, e, ai, mut kb, over, chill, boss) in &mut enemies {
        if let Some(mut o) = over {
            o.t -= dt;
            let vel = o.vel + kb.0;
            kb.0 *= decay;
            t.translation += (vel * dt).extend(0.0);
            if o.vel.x != 0.0 {
                sprite.flip_x = o.vel.x < 0.0;
            }
            if o.t <= 0.0 {
                commands.entity(entity).remove::<crate::abilities::MoveOverride>();
            }
            continue;
        }
        let pos = t.translation.truncate();
        // Her düşman en yakın oyuncuyu kovalar (ya da ondan kaçar)
        let ppos = nearest(&players, pos).map(|(_, p)| p).unwrap_or(pos);
        let dir = match ai {
            EnemyAi::Chase => (ppos - pos).normalize_or_zero(),
            EnemyAi::Swarm(d) => {
                if pos.distance_squared(ppos) > 1600.0 * 1600.0 {
                    commands.entity(entity).despawn();
                    continue;
                }
                *d
            }
            EnemyAi::Flee => {
                let away = (pos - ppos).normalize_or(Vec2::X);
                let side = Vec2::new(-away.y, away.x);
                (away + side * (clock.elapsed * 3.0).sin() * 0.8).normalize_or_zero()
            }
            EnemyAi::Ranged { .. } => {
                // Mesafeyi koru: uzaksa yaklaş, yakınsa uzaklaş, aradaysa etrafında dolaş
                let to = ppos - pos;
                let d = to.length();
                let toward = to.normalize_or_zero();
                let side = Vec2::new(-toward.y, toward.x);
                // Ekran dışındaysa ateş edemez: görünene kadar yaklaşır
                if d > RANGED_MAX || !view.sees(pos) {
                    toward
                } else if d < RANGED_MIN {
                    -toward
                } else {
                    side * 0.6
                }
            }
        };
        // Don halkası ve kapan yavaşlatır (bossları değil)
        let slow = chill.filter(|_| !boss).map_or(1.0, |c| c.slow);
        let vel = dir * e.speed * slow * blessings.enemy_speed_mult() * tide.0 + kb.0;
        kb.0 *= decay;
        t.translation += (vel * dt).extend(0.0);
        // Oyuncunun içinden geçmez: gövdesine dayanır (atılan ve sıçrayanlar hariç)
        let min = e.radius + crate::player::PLAYER_RADIUS * 0.6;
        for (_, p) in &players {
            let off = t.translation.truncate() - *p;
            if off.length_squared() < min * min {
                let out = *p + off.normalize_or(-dir) * min;
                t.translation.x = out.x;
                t.translation.y = out.y;
            }
        }
        if dir.x != 0.0 {
            sprite.flip_x = dir.x < 0.0;
        }
    }
}

/// Düşmanların üst üste binmemesi için birbirini hafifçe itmesi.
#[allow(clippy::type_complexity)]
fn separation(grid: Res<EnemyGrid>, mut enemies: Query<(Entity, &mut Transform, &Enemy), (Without<crate::brazier::Brazier>, Without<Boss>)>) {
    // Bosslar kalabalığı iter ama kendileri itilmez (yoksa titreyip yön değiştirirler)
    let mut pushes: Vec<(Entity, Vec2)> = Vec::new();
    for (entity, t, e) in &enemies {
        let pos = t.translation.truncate();
        let mut push = Vec2::ZERO;
        grid.query(pos, e.radius, |o| {
            if o.entity == entity {
                return;
            }
            let delta = pos - o.pos;
            let min = e.radius + o.radius;
            let d2 = delta.length_squared();
            if d2 < min * min && d2 > 0.0001 {
                let d = d2.sqrt();
                push += delta / d * (min - d) * 0.5;
            }
        });
        if push != Vec2::ZERO {
            pushes.push((entity, push.clamp_length_max(4.0)));
        }
    }
    for (entity, push) in pushes {
        if let Ok((_, mut t, _)) = enemies.get_mut(entity) {
            t.translation += push.extend(0.0);
        }
    }
}

/// Çok uzaklaşan takipçiler silinmez, oyuncunun önüne taşınır (rapor 8.4).
fn reposition_far(
    player: Query<&Transform, (With<Player>, Without<Enemy>, Without<Downed>)>,
    mut enemies: Query<(&mut Transform, &EnemyAi), (With<Enemy>, Without<Player>)>,
) {
    let Some(ppos) = centroid(player.iter().map(|t| t.translation.truncate())) else { return };
    for (mut t, ai) in &mut enemies {
        if !matches!(ai, EnemyAi::Chase) {
            continue;
        }
        let pos = t.translation.truncate();
        if pos.distance_squared(ppos) > REPOSITION_DIST * REPOSITION_DIST {
            let new = ppos + (ppos - pos).normalize_or_zero() * SPAWN_RING;
            t.translation.x = new.x;
            t.translation.y = new.y;
        }
    }
}

fn hit_flash(
    mut commands: Commands,
    time: Res<Time>,
    mut q: Query<(Entity, &mut HitFlash, &mut Sprite, &Enemy, Has<Boss>)>,
) {
    for (entity, mut f, mut sprite, e, boss) in &mut q {
        f.0 -= time.delta_secs();
        if f.0 > 0.0 {
            // Boss sürekli vurulur: koyu kırmızı olursa çizimi hiç görünmez
            sprite.color = if boss { BOSS_FLASH_TINT } else { FLASH_TINT };
        } else {
            sprite.color = e.base_color;
            commands.entity(entity).remove::<HitFlash>();
        }
    }
}

fn split(mut commands: Commands, art: Res<EnemyArt>, mut rng: ResMut<Rng>, q: Query<(Entity, &SplitAt)>) {
    for (e, s) in &q {
        for side in [-18.0, 18.0] {
            spawn_enemy(&mut commands, &art, &mut rng, EnemyKind::Slimeling, s.pos + Vec2::new(side, 0.0), EnemyAi::Chase, s.scale, 0.0);
        }
        commands.entity(e).despawn();
    }
}

/// Geç dakikalarda doğan düşman yalnız canlı değil, daha sert, hızlı ve zor itilir olur.
/// Yoksa güçlenen oyuncu yerinde durarak bile kalabalığı geri püskürtebiliyordu.
fn toughen(clock: Res<RunClock>, sel: Res<Selection>, mut q: Query<(&mut Enemy, Has<Boss>, Option<&Softened>), Added<Enemy>>) {
    let m = clock.minute() as f32;
    let stage = sel.stage();
    let coop = 1.0 + sel.party.len().saturating_sub(1) as f32 * COOP_DAMAGE;
    let overtime = OVERTIME_DAMAGE.powi(clock.minute().saturating_sub(stage.boss_minute) as i32);
    for (mut e, boss, soft) in &mut q {
        e.damage *= soft.map_or(1.0, |s| s.0);
        // Taban hasar tanımdakinden yüksek (can gözle görülür azalsın), 3. dakikadan sonra da artar
        let (base, per_minute) = if boss { (1.15, 0.035) } else { (DAMAGE_BASE, DAMAGE_PER_MINUTE) };
        e.damage *= base * (1.0 + (m - 3.0).max(0.0) * per_minute) * crate::stages::tier_damage(sel.tier) * stage.damage_mult * coop * overtime;
        if !boss {
            e.speed *= 1.0 + (m * SPEED_PER_MINUTE).min(SPEED_MAX);
            if e.kb_resist < 0.9 {
                e.kb_resist = (e.kb_resist + m * 0.05).min(0.9);
            }
        }
    }
}

/// Dişsizleştirilen düşmanın hasarını sıfırlar ve soluk gösterir.
fn defang(trigger: On<Add<Defanged>>, mut q: Query<(&mut Enemy, &mut Sprite)>) {
    if let Ok((mut e, mut sprite)) = q.get_mut(trigger.event().entity) {
        e.damage = 0.0;
        e.base_color = Color::srgba(0.7, 0.8, 1.0, 0.6);
        sprite.color = e.base_color;
    }
}

/// Uzaktan saldıranlar: en yakın oyuncu menzildeyse ona doğru mermi atar.
fn ranged_fire(
    mut commands: Commands,
    time: Res<Time>,
    players: Query<&Transform, (With<Player>, Without<Downed>, Without<Enemy>)>,
    fx: Res<crate::fx::FxArt>,
    mut shooters: Query<(Entity, &Transform, &Enemy, &mut EnemyAi, &Shooter)>,
    view: Res<crate::player::View>,
) {
    let party: Vec<Vec2> = players.iter().map(|t| t.translation.truncate()).collect();
    if party.is_empty() {
        return;
    }
    for (entity, t, e, mut ai, shooter) in &mut shooters {
        let EnemyAi::Ranged { cooldown } = &mut *ai else { continue };
        let pos = t.translation.truncate();
        // Ekranda görünmeden ateş etmez; görününce de önce başında ünlem belirir
        if !view.sees(pos) {
            *cooldown = cooldown.max(AIM_WARN + 0.2);
            continue;
        }
        *cooldown -= time.delta_secs();
        if *cooldown > 0.0 {
            continue;
        }
        let Some(target) = party.iter().copied().min_by(|a, b| a.distance_squared(pos).total_cmp(&b.distance_squared(pos))) else {
            continue;
        };
        if target.distance(pos) > RANGED_FIRE {
            continue;
        }
        *cooldown = RANGED_COOLDOWN;
        let dir = (target - pos).normalize_or(Vec2::X);
        commands.entity(entity).insert(crate::chars::PlayAttack(dir));
        let look = bolt_look(shooter.0);
        if shooter.0 == EnemyKind::FireImp {
            let dist = target.distance(pos);
            let pool = crate::abilities::HazardMsg {
                pos: target,
                radius: 55.0,
                damage: e.damage * 0.35,
                fuse: 0.0,
                linger: 2.0,
                slow: 0.0,
                color: Color::srgb(1.0, 0.45, 0.1),
            };
            crate::abilities::bolt_ex(&mut commands, &fx, pos, dir, RANGED_BOLT_SPEED, e.damage * 0.8, look, 0.0, Some(pool), dist / RANGED_BOLT_SPEED);
        } else {
            crate::abilities::bolt(&mut commands, &fx, pos, dir, RANGED_BOLT_SPEED, e.damage, look);
        }
    }
}

/// Ateşten bu kadar önce ünlem belirir (sn)
const AIM_WARN: f32 = 0.6;

/// Uzaktan saldıran ateş etmek üzereyken başında beliren ünlem. Hedefe çizilen çizgi karakterleri
/// birbirine bağlıymış gibi gösteriyordu
#[derive(Component)]
struct AimMark(Entity);

/// Ünlemin düşman merkezinden yüksekliği
const MARK_HEIGHT: f32 = 44.0;

fn aim_marks(
    mut commands: Commands,
    players: Query<&Transform, (With<Player>, Without<Downed>, Without<AimMark>)>,
    shooters: Query<(Entity, &Transform, &EnemyAi), (With<Shooter>, Without<AimMark>)>,
    mut marks: Query<(Entity, &AimMark, &mut Transform), Without<Player>>,
) {
    let party: Vec<Vec2> = players.iter().map(|t| t.translation.truncate()).collect();
    let mut aiming: HashMap<Entity, Vec2> = HashMap::default();
    for (e, t, ai) in &shooters {
        let EnemyAi::Ranged { cooldown } = ai else { continue };
        let pos = t.translation.truncate();
        if (0.0..AIM_WARN).contains(cooldown) && party.iter().any(|p| p.distance(pos) <= RANGED_FIRE) {
            aiming.insert(e, pos + Vec2::new(0.0, MARK_HEIGHT));
        }
    }
    for (e, mark, mut t) in &mut marks {
        match aiming.remove(&mark.0) {
            Some(at) => t.translation = at.extend(13.0),
            None => commands.entity(e).despawn(),
        }
    }
    for (shooter, at) in aiming {
        commands.spawn((
            AimMark(shooter),
            GameEntity,
            Text2d::new("!"),
            TextFont::from_font_size(24.0),
            TextColor(Color::srgb(1.0, 0.75, 0.15)),
            Transform::from_translation(at.extend(13.0)),
        ));
    }
}

fn move_bolts(
    mut commands: Commands,
    time: Res<Time>,
    mut hazards: MessageWriter<crate::abilities::HazardMsg>,
    mut q: Query<(Entity, &mut Transform, &mut EnemyBolt)>,
    blessings: Res<crate::events::Blessings>,
) {
    let dt = time.delta_secs() * blessings.time_mult();
    for (e, mut t, mut b) in &mut q {
        t.translation += (b.vel * dt).extend(0.0);
        // Hafif nabız: mermi görünür olsun
        if b.pulse {
            t.scale = Vec3::splat(1.0 + (b.life * 12.0).sin() * 0.12);
        }
        b.life -= dt;
        if b.life <= 0.0 {
            if let Some(mut pool) = b.pool {
                pool.pos = t.translation.truncate();
                hazards.write(pool);
            }
            commands.entity(e).despawn();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Olaylar sıralı gelir ve Kızıl Ay'ın, bossların başladığı anlara denk gelmez
    #[test]
    fn olaylar_ust_uste_binmez() {
        assert!((0..40).all(|i| beat(i).0 < beat(i + 1).0));
        let big = [180.0, 420.0, crate::stages::MID_BOSS_AT, GUEST_SLOTS[0].0, GUEST_SLOTS[1].0, 600.0];
        for (t, b) in BEATS {
            assert!(b == Beat::Elite || big.iter().all(|x| !(-6.0..20.0).contains(&(t - x))), "{b:?} {t}");
        }
    }
    use bevy::ecs::system::RunSystemOnce;
    use std::time::Duration;

    #[test]
    fn nisan_unlemi_yalniz_atesten_hemen_once_gorunur() {
        let mut world = World::new();
        world.spawn((Player { id: 0, device: crate::input::Device::Keyboard }, Transform::default()));
        let shooter = world
            .spawn((Shooter(EnemyKind::Archer), EnemyAi::Ranged { cooldown: 2.0 }, Transform::from_xyz(300.0, 0.0, 0.0)))
            .id();
        let marks = |world: &mut World| world.query::<(&AimMark, &Transform)>().iter(world).map(|(_, t)| t.translation.x).collect::<Vec<_>>();
        world.run_system_once(aim_marks).unwrap();
        assert!(marks(&mut world).is_empty());
        *world.get_mut::<EnemyAi>(shooter).unwrap() = EnemyAi::Ranged { cooldown: 0.3 };
        world.run_system_once(aim_marks).unwrap();
        world.run_system_once(aim_marks).unwrap();
        assert_eq!(marks(&mut world), vec![300.0]);
        // Ateş etti: bekleme yeniden doldu, ünlem kalkar
        *world.get_mut::<EnemyAi>(shooter).unwrap() = EnemyAi::Ranged { cooldown: 2.2 };
        world.run_system_once(aim_marks).unwrap();
        assert!(marks(&mut world).is_empty());
    }

    #[test]
    fn sabit_olcekli_mermi_ucarken_buyuyup_kuculmez() {
        let mut world = World::new();
        let mut time = Time::<()>::default();
        time.advance_by(Duration::from_secs_f32(0.1));
        world.insert_resource(time);
        world.init_resource::<Messages<crate::abilities::HazardMsg>>();
        world.init_resource::<crate::events::Blessings>();
        let id = world.spawn((
            EnemyBolt { vel: Vec2::X * 160.0, damage: 10.0, life: 4.0, pulse: false, slow: 0.0, pool: None },
            Transform::default(),
        )).id();
        for i in 1..=10 {
            world.run_system_once(move_bolts).unwrap();
            let t = world.get::<Transform>(id).unwrap();
            assert_eq!(t.scale, Vec3::ONE);
            assert_eq!(t.translation.x, i as f32 * 16.0);
        }
    }
}
