//! Bölümler (haritalar). Her bölüm: zemin karoları, dekor, dalga tablosu, olay düşmanları,
//! elit, boss ve müzik. Yeni bölüm eklemek = STAGES dizisine bir satır.

use crate::enemy::EnemyKind;
use crate::input::Device;
use crate::ground::{GroundKind, GroundStyle};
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
    /// İlk boss bu dakikada gelir. Ölünce bölüm kazanılır ama oyun sürer (sonsuz mod):
    /// ardından her `EXTRA_BOSS_EVERY` saniyede yeni bir boss gelir.
    pub boss_minute: u32,
    /// (karo, ağırlık) — zemin bu karolardan rastgele ama sabit desenle döşenir.
    /// Boşsa zemin düz `ground_tint` rengidir (DawnLike çimeni büyütülünce fazla gürültülü).
    pub ground: &'static [(Cell, u32)],
    pub ground_tint: Color,
    /// Büyük dekor (ağaç, mezar taşı, tabut...): kümeler hâlinde yerleşir
    pub decor: &'static [Cell],
    pub decor_count: usize,
    pub decor_tint: Color,
    /// Küçük dekor (ot, çakıl, kemik...): kümelerin çevresine ve arasına serpilir
    pub scatter: &'static [Cell],
    pub scatter_count: usize,
    /// Pixlender dekoru (`props.rs` adları). Doluysa `decor` yerine bunlar kümelenir;
    /// kahramanla aynı ölçekte çizilir. (ad, ağırlık): ağırlık seçilme sıklığı.
    pub props: &'static [(&'static str, u32)],
    /// Küçük Pixlender dekoru (ot, kemik...); doluysa `scatter` yerine serpilir
    pub small_props: &'static [(&'static str, u32)],
    /// Kodla üretilen piksel sanatı zemin (bkz. ground.rs)
    pub ground_style: GroundStyle,
    pub waves: &'static [Wave],
    /// Sürü olayında düz geçen düşman
    pub swarm: EnemyKind,
    /// Çember olayında oyuncuyu saran düşman
    pub ring: EnemyKind,
    pub elite: EnemyKind,
    pub boss: EnemyKind,
    /// Bölüm kazanıldıktan sonra gelen ikinci boss
    pub extra_boss: EnemyKind,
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

/// Sonsuz modda bosslar arası süre (sn)
pub const EXTRA_BOSS_EVERY: f32 = 300.0;

/// Sonsuz modda sırayla gelen bütün bosslar
pub const ALL_BOSSES: [EnemyKind; 6] = [VampireLord, OrcWarlord, Lich, BoneKing, Dragon, DemonLord];

use EnemyKind::*;

pub const STAGES: [StageDef; 3] = [
    StageDef {
        name: "Lanetli Orman",
        desc: "Ay ışığında kımıldayan ağaçlar... Vampir Lordu bekliyor.",
        boss_minute: 10,
        ground: &[],
        ground_tint: Color::srgb(0.10, 0.15, 0.09),
        decor: &[
            tree(3, 3), tree(3, 3), tree(3, 6), tree(3, 15), tree(3, 15), tree(9, 15),
            plant(3, 3), plant(3, 4), plant(7, 4), plant(0, 3),
        ],
        decor_count: 150,
        decor_tint: Color::srgb(0.9, 0.95, 0.92),
        scatter: &[plant(0, 0), plant(1, 0), plant(0, 1), plant(1, 1)],
        scatter_count: 110,
        props: &[("mese", 3), ("kayin", 3), ("yasli_agac", 2), ("cali", 2), ("bogurtlen", 1), ("kaya", 1), ("yosunlu_kaya", 1)],
        small_props: &[("ot", 3), ("uzun_ot", 2)],
        ground_style: GroundStyle {
            kind: GroundKind::Grass,
            shades: [
                Color::srgb(0.10, 0.15, 0.09),
                Color::srgb(0.12, 0.185, 0.105),
                Color::srgb(0.145, 0.215, 0.12),
                Color::srgb(0.17, 0.25, 0.135),
            ],
            accent: Color::srgb(0.22, 0.33, 0.16),
            dark: Color::srgb(0.07, 0.11, 0.07),
            rare: Color::srgb(0.78, 0.72, 0.42),
        },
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
        extra_boss: OrcWarlord,
        ranged: Archer,
        hp_mult: 1.0,
        music: "audio/music/battle_music_01-loop.ogg",
    },
    StageDef {
        name: "Sessiz Mezarlık",
        desc: "Mezar taşlarının arasında ölüler uyanıyor. Liç Kral hükmediyor.",
        boss_minute: 10,
        ground: &[],
        ground_tint: Color::srgb(0.085, 0.09, 0.12),
        decor: &[
            decor(0, 17), decor(1, 17), decor(2, 17), decor(3, 17), decor(0, 18), decor(1, 18), decor(2, 18),
            decor(3, 18), decor(0, 17), decor(1, 17), decor(0, 11), decor(3, 20), decor(4, 20), tree(9, 3),
            tree(9, 9), tree(9, 15),
        ],
        decor_count: 170,
        decor_tint: Color::srgb(0.85, 0.85, 0.95),
        scatter: &[decor(0, 12), decor(1, 12), decor(5, 12), decor(0, 13), decor(4, 17), decor(4, 18)],
        scatter_count: 120,
        props: &[("olu_agac", 2), ("olu_agac_egri", 2), ("mezar_yuvarlak", 3), ("mezar_hac", 2), ("mezar_kirik", 2)],
        small_props: &[("kemikler", 2), ("mezar_kaya", 2)],
        ground_style: GroundStyle {
            kind: GroundKind::Grave,
            shades: [
                Color::srgb(0.085, 0.09, 0.12),
                Color::srgb(0.105, 0.11, 0.145),
                Color::srgb(0.125, 0.13, 0.17),
                Color::srgb(0.15, 0.155, 0.195),
            ],
            accent: Color::srgb(0.25, 0.24, 0.2),
            dark: Color::srgb(0.05, 0.05, 0.07),
            rare: Color::srgb(0.32, 0.33, 0.38),
        },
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
        extra_boss: BoneKing,
        ranged: Necromancer,
        hp_mult: 1.25,
        music: "audio/music/8BitBattleLoop_0.ogg",
    },
    StageDef {
        name: "Kızıl Zindan",
        desc: "Yerin altında iblisler fısıldıyor. Ejderha uyanmak üzere.",
        boss_minute: 10,
        ground: &[(floor(1, 25), 1)],
        ground_tint: Color::srgb(0.15, 0.11, 0.12),
        decor: &[
            decor(2, 8), decor(1, 8), decor(3, 8), decor(7, 8), decor(6, 10), decor(7, 10), decor(1, 11),
            decor(6, 11), decor(3, 20), decor(4, 20), decor(1, 21), decor(0, 3), decor(1, 3),
        ],
        decor_count: 150,
        decor_tint: Color::srgb(0.9, 0.85, 0.85),
        scatter: &[decor(0, 12), decor(1, 12), decor(2, 12), decor(3, 12), decor(0, 13), decor(2, 13), decor(4, 13)],
        // Sarılan alanın tamamında en çok altı kemik grubu ve altı moloz.
        scatter_count: 12,
        props: &[("samdan", 6), ("samdan_kisa", 4), ("fici", 3), ("fici_kucuk", 2), ("kup", 4), ("kafes", 1), ("kafes_acik", 1), ("tabut", 1), ("tabut_acik", 1)],
        small_props: &[("kemikler_zindan", 2), ("moloz", 1)],
        ground_style: GroundStyle {
            kind: GroundKind::Stone,
            shades: [
                Color::srgb(0.15, 0.11, 0.12),
                Color::srgb(0.19, 0.14, 0.15),
                Color::srgb(0.23, 0.17, 0.17),
                Color::srgb(0.27, 0.2, 0.2),
            ],
            accent: Color::srgb(0.32, 0.13, 0.12),
            dark: Color::srgb(0.07, 0.05, 0.06),
            rare: Color::srgb(0.35, 0.28, 0.26),
        },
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
        extra_boss: DemonLord,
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
