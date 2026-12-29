//! Bölümler (haritalar). Her bölüm: zemin karoları, dekor, dalga tablosu, olay düşmanları,
//! elit, boss ve müzik. Yeni bölüm eklemek = STAGES dizisine bir satır.

use crate::enemy::EnemyKind;
use crate::input::Device;
use crate::landscape::Theme;
use bevy::prelude::*;

/// Dalga tablosu satırı: bu dakikadan itibaren geçerli.
pub struct Wave {
    pub from_minute: u32,
    pub min_alive: usize,
    pub interval: f32,
    pub kinds: &'static [EnemyKind],
}

pub struct StageDef {
    pub name: &'static str,
    pub desc: &'static str,
    /// İlk boss bu dakikada gelir. Ölünce bölüm kazanılır ama oyun sürer (sonsuz mod):
    /// ardından her `EXTRA_BOSS_EVERY` saniyede yeni bir boss gelir.
    pub boss_minute: u32,
    /// Peyzaj teması (bkz. landscape.rs ve ground.rs)
    pub theme: Theme,
    /// Zemin yüklenene kadarki arka plan rengi
    pub ground_tint: Color,
    pub waves: &'static [Wave],
    /// Sürü olayında düz geçen düşman
    pub swarm: EnemyKind,
    /// Çember olayında oyuncuyu saran düşman
    pub ring: EnemyKind,
    pub elite: EnemyKind,
    pub boss: EnemyKind,
    /// Bölüm ortasında (`MID_BOSS_AT`) gelen, bölümü bitirmeyen boss
    pub mid_boss: Option<EnemyKind>,
    /// Bu haritanın konuk bossları: ikisi bölüm içinde (rastgele), kalanlar sonsuz modda gelir
    pub guests: &'static [EnemyKind],
    /// Bölüm kazanıldıktan sonra gelen ikinci boss
    pub extra_boss: EnemyKind,
    /// Seyrek gelen, uzaktan ateş eden düşman
    pub ranged: EnemyKind,
    /// Tüm düşman canlarına çarpan (zorluk)
    pub hp_mult: f32,
    /// Tüm düşman hasarlarına çarpan: sonraki bölümler kalıcı güçlendirme ister
    pub damage_mult: f32,
    pub music: &'static str,
}

impl StageDef {
    pub fn wave(&self, minute: u32) -> &Wave {
        self.waves.iter().rev().find(|w| w.from_minute <= minute).unwrap_or(&self.waves[0])
    }

    /// O anki kalabalık hedefi: iki dalga arasında basamak basamak değil düz artar
    pub fn crowd(&self, elapsed: f32) -> f32 {
        let m = elapsed / 60.0;
        let w = self.wave(m as u32);
        let Some(next) = self.waves.iter().find(|n| n.from_minute > w.from_minute) else { return w.min_alive as f32 };
        let t = (m - w.from_minute as f32) / (next.from_minute - w.from_minute) as f32;
        w.min_alive as f32 + (next.min_alive as f32 - w.min_alive as f32) * t.clamp(0.0, 1.0)
    }
}

pub const BOSS_MUSIC: &str = "audio/music/redmoon/boss.wav";

/// Ara bossun geldiği an (sn)
pub const MID_BOSS_AT: f32 = 330.0;

/// Sonsuz modda bosslar arası süre (sn)
pub const EXTRA_BOSS_EVERY: f32 = 300.0;

/// Sonsuz modda sırayla gelen bütün bosslar
pub const ALL_BOSSES: [EnemyKind; 18] = [
    VampireLord, OrcWarlord, Lich, BoneKing, Dragon, DemonLord, SpiderQueen, StoneGolem, MoonStag, HeadlessRider, GazeTyrant, AncientRoot, WailQueen, Minotaur, RavenQueen,
    PatchworkGiant, LavaWorm, MimicKing,
];

use EnemyKind::*;

pub const STAGES: [StageDef; 3] = [
    StageDef {
        name: "Lanetli Orman",
        desc: "Ay ışığında kımıldayan ağaçlar... Vampir Lordu bekliyor.",
        boss_minute: 10,
        theme: Theme::Forest,
        ground_tint: Color::srgb(0.085, 0.12, 0.11),
        waves: &[
            Wave { from_minute: 0, min_alive: 16, interval: 1.0, kinds: &[Bat] },
            Wave { from_minute: 1, min_alive: 26, interval: 0.9, kinds: &[Bat, Zombie] },
            Wave { from_minute: 2, min_alive: 34, interval: 0.8, kinds: &[Zombie, Zombie, Wolf, Wolf, Boar] },
            Wave { from_minute: 4, min_alive: 46, interval: 0.6, kinds: &[Wolf, Wolf, Skeleton, Skeleton, Bat, Bat, Boar, Bloat] },
            Wave { from_minute: 6, min_alive: 64, interval: 0.5, kinds: &[Skeleton, Skeleton, Brute, Wolf, Wolf, VampireCount, Boar, Boar, Bloat, Slime] },
            Wave { from_minute: 8, min_alive: 84, interval: 0.4, kinds: &[Zombie, Zombie, Skeleton, Skeleton, Brute, VampireCount, Boar, Bloat, Slime] },
        ],
        swarm: Bat,
        ring: Zombie,
        elite: Werewolf,
        boss: VampireLord,
        mid_boss: Some(SpiderQueen),
        guests: &[AncientRoot, RavenQueen, MoonStag],
        extra_boss: OrcWarlord,
        ranged: Archer,
        hp_mult: 1.0,
        damage_mult: 1.0,
        music: "audio/music/battle_music_01-loop.ogg",
    },
    StageDef {
        name: "Sessiz Mezarlık",
        desc: "Mezar taşlarının arasında ölüler uyanıyor. Liç Kral hükmediyor.",
        boss_minute: 10,
        theme: Theme::Graveyard,
        ground_tint: Color::srgb(0.085, 0.09, 0.12),
        waves: &[
            Wave { from_minute: 0, min_alive: 16, interval: 1.0, kinds: &[Zombie] },
            Wave { from_minute: 1, min_alive: 26, interval: 0.8, kinds: &[Zombie, Ghost] },
            Wave { from_minute: 3, min_alive: 40, interval: 0.6, kinds: &[Skeleton, Skeleton, Ghost, Ghost, Bat, Bloat] },
            Wave { from_minute: 5, min_alive: 56, interval: 0.5, kinds: &[Skeleton, Skeleton, Skeleton, Wraith, Wraith, Zombie, Zombie, Bloat, Witch] },
            Wave { from_minute: 8, min_alive: 80, interval: 0.4, kinds: &[Wraith, Wraith, Wraith, Brute, Brute, Ghost, Ghost, Shade, Shade, Witch] },
            Wave { from_minute: 10, min_alive: 120, interval: 0.3, kinds: &[Skeleton, Skeleton, Wraith, Wraith, Brute, Brute, Shade, Bloat] },
        ],
        swarm: Ghost,
        ring: Skeleton,
        elite: Wraith,
        boss: Lich,
        mid_boss: Some(StoneGolem),
        guests: &[HeadlessRider, PatchworkGiant, WailQueen],
        extra_boss: BoneKing,
        ranged: Necromancer,
        hp_mult: 1.12,
        damage_mult: 1.0,
        music: "audio/music/8BitBattleLoop_0.ogg",
    },
    StageDef {
        name: "Kızıl Zindan",
        desc: "Yerin altında iblisler fısıldıyor. Ejderha uyanmak üzere.",
        boss_minute: 10,
        theme: Theme::Dungeon,
        ground_tint: Color::srgb(0.15, 0.11, 0.12),
        waves: &[
            Wave { from_minute: 0, min_alive: 12, interval: 1.0, kinds: &[Imp] },
            Wave { from_minute: 1, min_alive: 22, interval: 0.8, kinds: &[Imp, Spider] },
            Wave { from_minute: 2, min_alive: 32, interval: 0.7, kinds: &[Imp, Imp, Skeleton, Skeleton, Spider, Spider, Slime] },
            // İblis (900 can) dalgada yok, yalnız elit olarak gelir: dalgadayken kalabalığı eritilemez yapıyordu
            Wave { from_minute: 4, min_alive: 46, interval: 0.6, kinds: &[Skeleton, Skeleton, Imp, Imp, Brute, Slime, Witch] },
            Wave { from_minute: 7, min_alive: 70, interval: 0.45, kinds: &[Skeleton, Skeleton, Brute, Brute, Spider, Slime, Shade] },
            Wave { from_minute: 10, min_alive: 115, interval: 0.35, kinds: &[Wraith, Wraith, Wraith, Brute, Shade, Bloat] },
            Wave { from_minute: 13, min_alive: 140, interval: 0.3, kinds: &[Wraith, Brute, Imp] },
        ],
        swarm: Imp,
        ring: Spider,
        elite: Demon,
        boss: Dragon,
        mid_boss: None,
        guests: &[Minotaur, GazeTyrant, LavaWorm, MimicKing],
        extra_boss: DemonLord,
        ranged: FireImp,
        hp_mult: 1.22,
        damage_mult: 1.05,
        music: "audio/music/ungerncy_chiptunev2_0.ogg",
    },
];

/// Bir oyuncunun lobide seçtiği aygıt ve kahraman
#[derive(Clone, Debug)]
pub struct PartySlot {
    pub device: Device,
    pub hero: usize,
    /// Lobide yazılan isim; boşsa "P1" gibi numarası görünür
    pub name: String,
}

/// Menüde yapılan seçim: oyuncular (1-3) ve bölüm.
#[derive(Resource)]
pub struct Selection {
    pub party: Vec<PartySlot>,
    pub stage: usize,
    /// Zorluk basamağı (0 = normal); bölümü bitirdikçe açılır
    pub tier: u8,
}

/// En yüksek zorluk basamağı
pub const MAX_TIER: u8 = 5;

/// Basamağın düşman canı, düşman hasarı ve bitiş altını çarpanları
pub fn tier_hp(tier: u8) -> f32 {
    1.0 + 0.25 * tier as f32
}

pub fn tier_damage(tier: u8) -> f32 {
    1.0 + 0.15 * tier as f32
}

pub fn tier_gold(tier: u8) -> f32 {
    1.0 + 0.25 * tier as f32
}

impl Default for Selection {
    fn default() -> Self {
        Self { party: vec![PartySlot { device: Device::Keyboard, hero: 0, name: String::new() }], stage: 0, tier: 0 }
    }
}

impl Selection {
    /// Oyuncunun ekranda görünen adı
    pub fn name(&self, id: u8) -> String {
        match self.party.get(id as usize) {
            Some(s) if !s.name.is_empty() => s.name.clone(),
            _ => format!("P{}", id + 1),
        }
    }
    pub fn stage(&self) -> &'static StageDef {
        &STAGES[self.stage.min(STAGES.len() - 1)]
    }
}
