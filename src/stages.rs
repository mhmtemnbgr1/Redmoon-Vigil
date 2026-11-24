//! Bölümler (haritalar). Her bölüm: zemin karoları, dekor, dalga tablosu, olay düşmanları,
//! elit, boss ve müzik. Yeni bölüm eklemek = STAGES dizisine bir satır.

use crate::enemy::EnemyKind;
use crate::input::Device;
use crate::sprites::Cell;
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
    /// Boss bu dakikada gelir; boss ölünce bölüm biter.
    pub boss_minute: u32,
    /// (karo, ağırlık) — zemin bu karolardan rastgele ama sabit desenle döşenir.
    /// Boşsa zemin düz `ground_tint` rengidir (DawnLike çimeni büyütülünce fazla gürültülü).
    pub ground: &'static [(Cell, u32)],
    pub ground_tint: Color,
    pub decor: &'static [Cell],
    pub decor_count: usize,
    pub decor_tint: Color,
    pub waves: &'static [Wave],
    /// Sürü olayında düz geçen düşman
    pub swarm: EnemyKind,
    /// Çember olayında oyuncuyu saran düşman
    pub ring: EnemyKind,
    pub elite: EnemyKind,
    pub boss: EnemyKind,
    /// Seyrek gelen, uzaktan ateş eden düşman
    pub ranged: EnemyKind,
    /// Tüm düşman canlarına çarpan (zorluk)
    pub hp_mult: f32,
    pub music: &'static str,
}

impl StageDef {
    pub fn wave(&self, minute: u32) -> &Wave {
        self.waves.iter().rev().find(|w| w.from_minute <= minute).unwrap_or(&self.waves[0])
    }
}

const fn floor(c: u32, r: u32) -> Cell {
    Cell::still("Objects/Floor", c, r)
}
const fn tree(c: u32, r: u32) -> Cell {
    Cell::still("Objects/Tree0", c, r)
}
const fn plant(c: u32, r: u32) -> Cell {
    Cell::still("Objects/Ground0", c, r)
}
const fn decor(c: u32, r: u32) -> Cell {
    Cell::still("Objects/Decor0", c, r)
}

pub const BOSS_MUSIC: &str = "audio/music/muBossFight.mp3";

use EnemyKind::*;

pub const STAGES: [StageDef; 3] = [
    StageDef {
        name: "Lanetli Orman",
        desc: "Ay ışığında kımıldayan ağaçlar... Vampir Lordu bekliyor.",
        boss_minute: 10,
        ground: &[],
        ground_tint: Color::srgb(0.14, 0.22, 0.13),
        decor: &[
            tree(3, 3), tree(3, 6), tree(3, 15),
            plant(0, 0), plant(1, 0), plant(2, 0), plant(0, 1), plant(1, 1), plant(0, 0), plant(1, 0),
            plant(0, 2), plant(1, 2), plant(1, 3), plant(3, 3),
        ],
        decor_count: 260,
        decor_tint: Color::srgb(0.85, 0.9, 0.9),
        waves: &[
            Wave { from_minute: 0, min_alive: 14, interval: 1.0, kinds: &[Bat] },
            Wave { from_minute: 1, min_alive: 28, interval: 0.9, kinds: &[Bat, Zombie] },
            Wave { from_minute: 2, min_alive: 45, interval: 0.8, kinds: &[Zombie, Wolf] },
            Wave { from_minute: 4, min_alive: 70, interval: 0.6, kinds: &[Wolf, Skeleton, Bat] },
            Wave { from_minute: 6, min_alive: 100, interval: 0.5, kinds: &[Skeleton, Brute, Wolf] },
            Wave { from_minute: 8, min_alive: 140, interval: 0.4, kinds: &[Zombie, Skeleton, Brute] },
        ],
        swarm: Bat,
        ring: Zombie,
        elite: Werewolf,
        boss: VampireLord,
        ranged: Archer,
        hp_mult: 1.0,
        music: "audio/music/battle_music_01-loop.ogg",
    },
    StageDef {
        name: "Sessiz Mezarlık",
        desc: "Mezar taşlarının arasında ölüler uyanıyor. Liç Kral hükmediyor.",
        boss_minute: 12,
        ground: &[],
        ground_tint: Color::srgb(0.12, 0.13, 0.18),
        decor: &[
            decor(0, 17), decor(1, 17), decor(2, 17), decor(3, 17), tree(9, 3), tree(9, 15),
            plant(4, 1), plant(4, 0), plant(5, 0), plant(4, 1), plant(5, 1), plant(4, 0),
        ],
        decor_count: 220,
        decor_tint: Color::srgb(0.85, 0.85, 0.95),
        waves: &[
            Wave { from_minute: 0, min_alive: 18, interval: 1.0, kinds: &[Zombie] },
            Wave { from_minute: 1, min_alive: 35, interval: 0.8, kinds: &[Zombie, Ghost] },
            Wave { from_minute: 3, min_alive: 60, interval: 0.6, kinds: &[Skeleton, Ghost, Bat] },
            Wave { from_minute: 5, min_alive: 90, interval: 0.5, kinds: &[Skeleton, Wraith, Zombie] },
            Wave { from_minute: 8, min_alive: 130, interval: 0.4, kinds: &[Wraith, Brute, Ghost] },
            Wave { from_minute: 10, min_alive: 170, interval: 0.3, kinds: &[Skeleton, Wraith, Brute] },
        ],
        swarm: Ghost,
        ring: Skeleton,
        elite: Wraith,
        boss: Lich,
        ranged: Necromancer,
        hp_mult: 1.25,
        music: "audio/music/8BitBattleLoop_0.ogg",
    },
    StageDef {
        name: "Kızıl Zindan",
        desc: "Yerin altında iblisler fısıldıyor. Ejderha uyanmak üzere.",
        boss_minute: 15,
        ground: &[(floor(1, 25), 1)],
        ground_tint: Color::srgb(0.9, 0.8, 0.8),
        decor: &[decor(2, 8), decor(6, 10), decor(1, 11), decor(4, 12), decor(0, 12), decor(6, 8)],
        decor_count: 60,
        decor_tint: Color::srgb(0.9, 0.85, 0.85),
        waves: &[
            Wave { from_minute: 0, min_alive: 12, interval: 1.0, kinds: &[Imp] },
            Wave { from_minute: 1, min_alive: 30, interval: 0.8, kinds: &[Imp, Spider] },
            Wave { from_minute: 2, min_alive: 45, interval: 0.7, kinds: &[Imp, Skeleton, Spider] },
            Wave { from_minute: 4, min_alive: 75, interval: 0.6, kinds: &[Skeleton, Demon, Imp] },
            Wave { from_minute: 7, min_alive: 110, interval: 0.45, kinds: &[Demon, Brute, Spider] },
            Wave { from_minute: 10, min_alive: 160, interval: 0.35, kinds: &[Demon, Wraith, Brute] },
            Wave { from_minute: 13, min_alive: 200, interval: 0.3, kinds: &[Demon, Brute, Imp] },
        ],
        swarm: Imp,
        ring: Spider,
        elite: Demon,
        boss: Dragon,
        ranged: FireImp,
        hp_mult: 1.5,
        music: "audio/music/ungerncy_chiptunev2_0.ogg",
    },
];

/// Bir oyuncunun lobide seçtiği aygıt ve kahraman
#[derive(Clone, Copy, Debug)]
pub struct PartySlot {
    pub device: Device,
    pub hero: usize,
}

/// Menüde yapılan seçim: oyuncular (1-3) ve bölüm.
#[derive(Resource)]
pub struct Selection {
    pub party: Vec<PartySlot>,
    pub stage: usize,
}

impl Default for Selection {
    fn default() -> Self {
        Self { party: vec![PartySlot { device: Device::Keyboard, hero: 0 }], stage: 0 }
    }
}

impl Selection {
    pub fn stage(&self) -> &'static StageDef {
        &STAGES[self.stage.min(STAGES.len() - 1)]
    }
}
