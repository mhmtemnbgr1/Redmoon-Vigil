//! Envanter: silah ve pasif slotları, pasiflerden oyuncu statlarının hesaplanması.

use crate::player::Stats;
use crate::weapons::WeaponKind;
use bevy::prelude::*;

/// Her kahramanın 4 özel silahı var, koşuda 3 tanesi taşınır: her koşuda biri dışarıda kalır.
pub const MAX_WEAPONS: usize = 3;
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
    /// Her öldürme can yeniler (saniyede sınırlı)
    Lifesteal,
    /// Şans: sandıktan lanet daha az çıkar, 4. seçenek ihtimali artar
    Luck,
    /// Avcı: kritik vuruş ihtimali
    Crit,
    /// Büyücü: aralıklarla bir darbeyi yutan mana kalkanı
    Ward,
    /// Şövalye: değen düşman hasar alır
    Thorns,
    /// Rahip: şifa alanı ve kutsal su güçlenir
    Faith,
}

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
            Self::Lifesteal => crate::lang::tx("Vampir Dişi"),
            Self::Luck => crate::lang::tx("Şans Tılsımı"),
            Self::Crit => crate::lang::tx("Keskin Göz"),
            Self::Ward => crate::lang::tx("Mana Kalkanı"),
            Self::Thorns => crate::lang::tx("Diken Zırh"),
            Self::Faith => crate::lang::tx("İnanç"),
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
            Self::Recovery => crate::lang::tx("+0.2 can/sn yenilenme"),
            Self::Amount => crate::lang::tx("+1 mermi (tüm silahlar)"),
            Self::Lifesteal => crate::lang::tx("Her öldürme +0.3 can (saniyede sınırlı)"),
            Self::Luck => crate::lang::tx("+%15 şans (sandıktan daha az lanet)"),
            Self::Crit => crate::lang::tx("+%7 kritik şansı (kritik 2 kat vurur)"),
            Self::Ward => crate::lang::tx("Bir darbeyi yutar; daha sık yenilenir"),
            Self::Thorns => crate::lang::tx("Sana değen düşman hasar alır"),
            Self::Faith => crate::lang::tx("+%15 şifa, kutsal su daha uzun yanar"),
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
    /// Kahramanın yetenek ağacındaki pasifler
    pub passive_pool: &'static [PassiveKind],
    /// Kahramanın sırası (HEROES): seviye bonusu için
    pub hero: usize,
}

impl Inventory {
    pub fn starting(weapon: WeaponKind, hero: usize) -> Self {
        Self {
            pool: crate::heroes::HEROES[hero].pool,
            passive_pool: crate::heroes::HEROES[hero].passives,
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
                PassiveKind::Recovery => s.recovery += 0.2 * l,
                PassiveKind::Amount => s.amount += lvl as u32,
                PassiveKind::Lifesteal => s.lifesteal += 0.3 * l,
                PassiveKind::Luck => s.luck += 0.15 * l,
                PassiveKind::Crit => s.crit += 0.07 * l,
                PassiveKind::Ward if l > 0.0 => s.ward = 20.0 - 2.0 * l,
                PassiveKind::Ward => {}
                PassiveKind::Thorns => s.thorns += 8.0 * l,
                PassiveKind::Faith => s.faith += l,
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

pub const LINKS: [Link; 11] = [
    Link { a: PassiveKind::Area, b: PassiveKind::Amount, name: "Genişleyen Yansıma", synergy: true,
        desc: "+%6 alan", apply: |s, n| s.area += 0.06 * n },
    Link { a: PassiveKind::MoveSpeed, b: PassiveKind::Magnet, name: "Avcı İçgüdüsü", synergy: true,
        desc: "+%5 hız, +%15 mıknatıs", apply: |s, n| { s.move_speed += 0.05 * n; s.magnet += 0.15 * n; } },
    Link { a: PassiveKind::MaxHp, b: PassiveKind::Recovery, name: "Canlılık", synergy: true,
        desc: "+10 can, +0.1 iyileşme", apply: |s, n| { s.max_hp += 10.0 * n; s.recovery += 0.1 * n; } },
    Link { a: PassiveKind::Crit, b: PassiveKind::Might, name: "Ölümcül Hassasiyet", synergy: true,
        desc: "+%3 kritik şansı", apply: |s, n| s.crit += 0.03 * n },
    Link { a: PassiveKind::Armor, b: PassiveKind::Thorns, name: "Demir Diken", synergy: true,
        desc: "+4 diken hasarı", apply: |s, n| s.thorns += 4.0 * n },
    Link { a: PassiveKind::Cooldown, b: PassiveKind::Ward, name: "Hızlı Mühür", synergy: true,
        desc: "Kalkan 0.5 sn erken yenilenir", apply: |s, n| s.ward -= 0.5 * n },
    Link { a: PassiveKind::Faith, b: PassiveKind::Luck, name: "İlahi Talih", synergy: true,
        desc: "+%5 alan", apply: |s, n| s.area += 0.05 * n },
    Link { a: PassiveKind::Might, b: PassiveKind::Armor, name: "Öfke ve Temkin", synergy: false,
        desc: "-%6 hasar", apply: |s, n| s.might -= 0.06 * n },
    Link { a: PassiveKind::MoveSpeed, b: PassiveKind::MaxHp, name: "Ağır Gövde", synergy: false,
        desc: "-%6 hız", apply: |s, n| s.move_speed -= 0.06 * n },
    Link { a: PassiveKind::Amount, b: PassiveKind::Cooldown, name: "Dağınık Odak", synergy: false,
        desc: "+%5 bekleme (yavaşlar)", apply: |s, n| s.cooldown -= 0.05 * n },
    Link { a: PassiveKind::Recovery, b: PassiveKind::Armor, name: "Ağır Uyku", synergy: false,
        desc: "-%5 hız", apply: |s, n| s.move_speed -= 0.05 * n },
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
