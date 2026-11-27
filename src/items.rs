//! Envanter: silah ve pasif slotları, pasiflerden oyuncu statlarının hesaplanması.

use crate::player::Stats;
use crate::weapons::WeaponKind;
use bevy::prelude::*;

/// Vampire Survivors 6+6 verir; bizde 4+4: her seçim önemli, her koşu farklı bir build
pub const MAX_WEAPONS: usize = 4;
pub const MAX_PASSIVES: usize = 4;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PassiveKind {
    Might,
    Area,
    Cooldown,
    MoveSpeed,
    Magnet,
    MaxHp,
    Armor,
    Recovery,
    Amount,
    Growth,
    /// Her öldürme can yeniler
    Lifesteal,
    /// Şans: sandıktan lanet daha az çıkar, 4. seçenek ihtimali artar
    Luck,
}

pub const ALL_PASSIVES: [PassiveKind; 12] = [
    PassiveKind::Lifesteal,
    PassiveKind::Luck,
    PassiveKind::Might,
    PassiveKind::Area,
    PassiveKind::Cooldown,
    PassiveKind::MoveSpeed,
    PassiveKind::Magnet,
    PassiveKind::MaxHp,
    PassiveKind::Armor,
    PassiveKind::Recovery,
    PassiveKind::Amount,
    PassiveKind::Growth,
];

impl PassiveKind {
    pub fn name(self) -> &'static str {
        match self {
            Self::Might => crate::lang::tx("Güç Yüzüğü"),
            Self::Area => crate::lang::tx("Büyüteç Kristali"),
            Self::Cooldown => crate::lang::tx("Kum Saati"),
            Self::MoveSpeed => crate::lang::tx("Kanatlı Çizme"),
            Self::Magnet => crate::lang::tx("Mıknatıs Taşı"),
            Self::MaxHp => crate::lang::tx("Kalp Kristali"),
            Self::Armor => crate::lang::tx("Kalkan Tılsımı"),
            Self::Recovery => crate::lang::tx("Yaşam Otu"),
            Self::Amount => crate::lang::tx("İkiz Ayna"),
            Self::Growth => crate::lang::tx("Bilgelik Kitabı"),
            Self::Lifesteal => crate::lang::tx("Vampir Dişi"),
            Self::Luck => crate::lang::tx("Şans Tılsımı"),
        }
    }

    pub fn desc(self) -> &'static str {
        match self {
            Self::Might => crate::lang::tx("+%10 hasar"),
            Self::Area => crate::lang::tx("+%10 saldırı alanı"),
            Self::Cooldown => crate::lang::tx("-%8 bekleme süresi"),
            Self::MoveSpeed => crate::lang::tx("+%10 hareket hızı"),
            Self::Magnet => crate::lang::tx("+%30 toplama yarıçapı"),
            Self::MaxHp => crate::lang::tx("+20 maksimum can"),
            Self::Armor => crate::lang::tx("+1 zırh"),
            Self::Recovery => crate::lang::tx("+0.3 can/sn yenilenme"),
            Self::Amount => crate::lang::tx("+1 mermi (tüm silahlar)"),
            Self::Growth => crate::lang::tx("+%8 tecrübe"),
            Self::Lifesteal => crate::lang::tx("Her öldürme +0.4 can yeniler"),
            Self::Luck => crate::lang::tx("+%15 şans (sandıktan daha az lanet)"),
        }
    }

    pub fn max_level(self) -> u8 {
        match self {
            Self::Amount => 2,
            _ => 5,
        }
    }
}

pub struct WeaponSlot {
    pub kind: WeaponKind,
    pub level: u8,
    pub timer: f32,
    /// Evrime uğradı mı
    pub evolved: bool,
    /// Sandıktan gelen kutsama ya da lanet
    pub mark: Mark,
}

/// Bir silahın üstündeki damga: sandıktan kutsama ya da lanet olarak gelir
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Mark {
    #[default]
    None,
    /// +%30 hasar, -%10 bekleme
    Blessed,
    /// -%30 hasar
    Rusty,
    /// +%35 bekleme süresi
    Heavy,
    /// -1 mermi, -%20 alan
    Brittle,
}

impl Mark {
    pub fn is_curse(self) -> bool {
        matches!(self, Mark::Rusty | Mark::Heavy | Mark::Brittle)
    }

    pub fn name(self) -> &'static str {
        match self {
            Mark::None => "",
            Mark::Blessed => crate::lang::t("kutsandı", "is blessed"),
            Mark::Rusty => crate::lang::t("paslandı", "rusted"),
            Mark::Heavy => crate::lang::t("ağırlaştı", "grew heavy"),
            Mark::Brittle => crate::lang::t("kırılganlaştı", "turned brittle"),
        }
    }

    pub fn desc(self) -> &'static str {
        match self {
            Mark::None => "",
            Mark::Blessed => crate::lang::t("+%30 hasar, -%10 bekleme", "+30% damage, -10% cooldown"),
            Mark::Rusty => crate::lang::t("-%30 hasar", "-30% damage"),
            Mark::Heavy => crate::lang::t("+%35 bekleme", "+35% cooldown"),
            Mark::Brittle => crate::lang::t("-1 mermi, -%20 alan", "-1 projectile, -20% area"),
        }
    }
}

#[derive(Component, Default)]
pub struct Inventory {
    pub weapons: Vec<WeaponSlot>,
    pub passives: Vec<(PassiveKind, u8)>,
    /// Lanetle solmuş pasifler: etkileri yarıya iner
    pub cursed_passives: Vec<PassiveKind>,
    /// Kahramanın alabileceği silahlar
    pub pool: &'static [WeaponKind],
    /// Kahramanın sırası (HEROES): seviye bonusu için
    pub hero: usize,
}

impl Inventory {
    pub fn starting(weapon: WeaponKind, hero: usize) -> Self {
        Self {
            pool: crate::heroes::HEROES[hero].pool,
            hero,
            weapons: vec![WeaponSlot { kind: weapon, level: 1, timer: 0.3, evolved: false, mark: Mark::None }],
            passives: Vec::new(),
            cursed_passives: Vec::new(),
        }
    }

    /// Pasiflerden, uyumlardan ve kahramanın seviye bonusundan son statlar
    pub fn stats_at(&self, base: &Stats, level: u32) -> Stats {
        let mut s = self.compute_stats(base);
        crate::heroes::innate(self.hero, level, &mut s);
        s
    }

    pub fn weapon_level(&self, kind: WeaponKind) -> Option<u8> {
        self.weapons.iter().find(|w| w.kind == kind).map(|w| w.level)
    }

    /// Kahramanın temel statlarına pasifleri ekleyerek oyuncu statlarını hesaplar.
    pub fn compute_stats(&self, base: &Stats) -> Stats {
        let mut s = base.clone();
        for &(kind, lvl) in &self.passives {
            // Solmuş (lanetli) pasif yarı etki verir
            let withered = self.cursed_passives.contains(&kind);
            let l = lvl as f32 * if withered { 0.5 } else { 1.0 };
            let lvl = if withered { lvl / 2 } else { lvl };
            match kind {
                PassiveKind::Might => s.might += 0.10 * l,
                PassiveKind::Area => s.area += 0.10 * l,
                PassiveKind::Cooldown => s.cooldown += 0.08 * l,
                PassiveKind::MoveSpeed => s.move_speed += 0.10 * l,
                PassiveKind::Magnet => s.magnet += 0.30 * l,
                PassiveKind::MaxHp => s.max_hp += 20.0 * l,
                PassiveKind::Armor => s.armor += l,
                PassiveKind::Recovery => s.recovery += 0.3 * l,
                PassiveKind::Amount => s.amount += lvl as u32,
                PassiveKind::Growth => s.growth += 0.08 * l,
                PassiveKind::Lifesteal => s.lifesteal += 0.4 * l,
                PassiveKind::Luck => s.luck += 0.15 * l,
            }
        }
        // Eşya uyumları ve çatışmaları
        for (link, n) in active_links(self) {
            (link.apply)(&mut s, n as f32);
        }
        s
    }
}

// ---------- Uyum ve çatışma ağı ----------
//
// İki pasif birlikte varken ikisinin DÜŞÜK seviyesi kadar etki uygulanır.
// Uyum güçlendirir, çatışma zayıflatır: yanlış eşyayı yükseltmek gücü düşürebilir.

pub struct Link {
    pub a: PassiveKind,
    pub b: PassiveKind,
    pub name: &'static str,
    pub synergy: bool,
    /// Ortak seviye başına etkinin açıklaması
    pub desc: &'static str,
    pub apply: fn(&mut Stats, f32),
}

pub const LINKS: [Link; 9] = [
    Link { a: PassiveKind::Might, b: PassiveKind::Cooldown, name: "Savaş Ritmi", synergy: true,
        desc: "+%4 hasar, -%2 bekleme", apply: |s, n| { s.might += 0.04 * n; s.cooldown += 0.02 * n; } },
    Link { a: PassiveKind::Area, b: PassiveKind::Amount, name: "Genişleyen Yansıma", synergy: true,
        desc: "+%6 alan", apply: |s, n| s.area += 0.06 * n },
    Link { a: PassiveKind::MoveSpeed, b: PassiveKind::Magnet, name: "Avcı İçgüdüsü", synergy: true,
        desc: "+%5 hız, +%15 mıknatıs", apply: |s, n| { s.move_speed += 0.05 * n; s.magnet += 0.15 * n; } },
    Link { a: PassiveKind::MaxHp, b: PassiveKind::Recovery, name: "Canlılık", synergy: true,
        desc: "+10 can, +0.15 iyileşme", apply: |s, n| { s.max_hp += 10.0 * n; s.recovery += 0.15 * n; } },
    Link { a: PassiveKind::Growth, b: PassiveKind::Cooldown, name: "Bilge Sabır", synergy: true,
        desc: "+%4 tecrübe", apply: |s, n| s.growth += 0.04 * n },
    Link { a: PassiveKind::Might, b: PassiveKind::Armor, name: "Öfke ve Temkin", synergy: false,
        desc: "-%6 hasar", apply: |s, n| s.might -= 0.06 * n },
    Link { a: PassiveKind::MoveSpeed, b: PassiveKind::MaxHp, name: "Ağır Gövde", synergy: false,
        desc: "-%6 hız", apply: |s, n| s.move_speed -= 0.06 * n },
    Link { a: PassiveKind::Amount, b: PassiveKind::Cooldown, name: "Dağınık Odak", synergy: false,
        desc: "+%5 bekleme (yavaşlar)", apply: |s, n| s.cooldown -= 0.05 * n },
    Link { a: PassiveKind::Magnet, b: PassiveKind::Growth, name: "Doyumsuzluk", synergy: false,
        desc: "-%4 tecrübe", apply: |s, n| s.growth -= 0.04 * n },
];

impl Link {
    /// Bu bağdaki diğer eşya
    pub fn other(&self, k: PassiveKind) -> PassiveKind {
        if self.a == k { self.b } else { self.a }
    }
}

fn level_of(inv: &Inventory, k: PassiveKind) -> u8 {
    inv.passives.iter().find(|(p, _)| *p == k).map(|(_, l)| *l).unwrap_or(0)
}

/// Şu an etkin olan bağlar ve ortak seviyeleri
pub fn active_links(inv: &Inventory) -> Vec<(&'static Link, u8)> {
    LINKS
        .iter()
        .filter_map(|l| {
            let n = level_of(inv, l.a).min(level_of(inv, l.b));
            (n > 0).then_some((l, n))
        })
        .collect()
}

/// Bir eşyanın dahil olduğu bütün bağlar (seviye atlama ekranında göstermek için)
pub fn links_of(k: PassiveKind) -> impl Iterator<Item = &'static Link> {
    LINKS.iter().filter(move |l| l.a == k || l.b == k)
}

/// Envanterde bu eşya var mı
pub fn owns(inv: &Inventory, k: PassiveKind) -> bool {
    level_of(inv, k) > 0
}
