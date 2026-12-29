//! Oynanabilir kahramanlar. Her biri: görsel, başlangıç silahı ve stat farkları.

use crate::items::PassiveKind as P;
use crate::player::Stats;
use crate::weapons::WeaponKind as W;

/// Kahramanı açan koşul
#[derive(Clone, Copy)]
pub enum Unlock {
    /// Baştan açık
    Start,
    /// Bu kadar bölüm bitirilince
    Stage(usize),
    /// Bütün koşularda toplam bu kadar boss yenilince
    Bosses(u32),
}

impl Unlock {
    /// (ulaşılan, hedef)
    pub fn progress(self, save: &crate::save::SaveData) -> (u32, u32) {
        let (value, target) = match self {
            Unlock::Start => (1, 1),
            Unlock::Stage(n) => (save.cleared as u32, n as u32),
            Unlock::Bosses(n) => (save.bosses, n),
        };
        (value.min(target), target)
    }

    pub fn text(self) -> String {
        let en = crate::lang::en();
        match self {
            Unlock::Start => crate::lang::t("Baştan açık", "Open from the start").into(),
            Unlock::Stage(n) => {
                let stage = crate::lang::tx(crate::stages::STAGES[n - 1].name);
                if en { format!("Clear stage {n}:\n{stage}") } else { format!("{n}. bölümü bitir:\n{stage}") }
            }
            Unlock::Bosses(n) => if en { format!("Defeat {n} bosses\n(all runs together)") } else { format!("Toplam {n} boss yen\n(bütün koşular sayılır)") },
        }
    }
}

pub struct HeroDef {
    pub name: &'static str,
    pub desc: &'static str,
    pub weapon: W,
    /// Yalnız bu kahramanın silahları (başlangıç silahı dahil); kahramanlar arasında ortak silah yok
    pub pool: &'static [W],
    /// Yetenek ağacı: her silahın evrim pasifi ve destek pasifleri
    pub passives: &'static [P],
    pub max_hp: f32,
    pub armor: f32,
    pub move_speed: f32,
    pub cooldown: f32,
    pub recovery: f32,
    pub might: f32,
    /// Nasıl açılır (bkz. roster.rs)
    pub unlock: Unlock,
}

impl HeroDef {
    pub fn base_stats(&self) -> Stats {
        Stats {
            max_hp: self.max_hp,
            armor: self.armor,
            move_speed: self.move_speed,
            cooldown: self.cooldown,
            recovery: self.recovery,
            might: self.might,
            ..Stats::default()
        }
    }
}

pub const HEROES: [HeroDef; 5] = [
    HeroDef {
        name: "Avcı",
        desc: "Çevik nişancı: bıçak, bumerang, kırbaç ve kapan. +%10 hız, +20 can. Her seviyede +%0.8 kritik şansı",
        weapon: W::Knife,
        pool: &[W::Knife, W::Boomerang, W::Whip, W::Trap],
        passives: &[P::Crit, P::Might, P::Lifesteal, P::MoveSpeed, P::MaxHp, P::Magnet],
        max_hp: 120.0,
        armor: 0.0,
        move_speed: 0.10,
        cooldown: 0.0,
        recovery: 0.2,
        might: 0.0,
        unlock: Unlock::Start,
    },
    HeroDef {
        name: "Büyücü",
        desc: "Kırılgan ama güçlü: sihirli ok, ateş, yıldırım ve buz. -%10 bekleme, -10 can. 6. seviyede +1 mermi, her seviyede +%1.5 hasar (en fazla %25)",
        weapon: W::MagicBolt,
        pool: &[W::MagicBolt, W::FireWand, W::Lightning, W::Frost],
        passives: &[P::Amount, P::Cooldown, P::Area, P::Ward, P::MaxHp, P::Magnet],
        max_hp: 90.0,
        armor: 0.0,
        move_speed: 0.0,
        cooldown: 0.10,
        recovery: 0.0,
        might: 0.10,
        unlock: Unlock::Start,
    },
    HeroDef {
        name: "Şövalye",
        desc: "Ağır zırhlı: balta, kılıç, kalkan ve deprem. +2 zırh, +10 can, -%10 hız. Her seviyede +3 can, her 9 seviyede +1 zırh",
        weapon: W::Orbit,
        pool: &[W::Orbit, W::Sword, W::Quake, W::Shield],
        passives: &[P::Armor, P::Thorns, P::MaxHp, P::Might, P::Recovery, P::Magnet],
        max_hp: 110.0,
        armor: 2.0,
        move_speed: -0.10,
        cooldown: 0.0,
        recovery: 0.0,
        might: 0.0,
        unlock: Unlock::Stage(1),
    },
    HeroDef {
        name: "Rahip",
        desc: "Hale ve kutsal suyla başlar; ışık mızrağı ve güneş sütunu. Şifa Alanı: yanında duran herkes iyileşir. Her seviyede +%0.8 alan",
        weapon: W::Aura,
        pool: &[W::Aura, W::HolyWater, W::Lance, W::Smite],
        passives: &[P::Recovery, P::Faith, P::Cooldown, P::Luck, P::MaxHp, P::Magnet],
        max_hp: 100.0,
        armor: 0.0,
        move_speed: 0.0,
        cooldown: 0.0,
        recovery: 0.5,
        might: 0.0,
        unlock: Unlock::Stage(2),
    },
    HeroDef {
        name: "Çağırıcı",
        desc: "Kendisi vurmaz, çağırdıkları vurur: ruh kurdu, kemik muhafız, ruh feneri, kuzgunlar. +10 can. Her seviyede +%1.2 yaratık hasarı, 7. seviyede +1 yaratık",
        weapon: W::SpiritWolf,
        pool: &[W::SpiritWolf, W::BoneGuard, W::SpiritLantern, W::RavenFlock],
        passives: &[P::Summon, P::MaxHp, P::Cooldown, P::Amount, P::Recovery, P::Magnet],
        max_hp: 110.0,
        armor: 0.0,
        move_speed: 0.0,
        cooldown: 0.0,
        recovery: 0.1,
        might: 0.0,
        unlock: Unlock::Bosses(5),
    },
];

/// Kahramanın seviyeyle büyüyen kendi bonusu (Vampire Survivors'taki karakter bonusları gibi)
pub fn innate(hero: usize, level: u32, s: &mut Stats) {
    let l = level as f32;
    match hero {
        // Avcı: her seviyede +%0.8 kritik şansı, en fazla %12
        0 => s.crit += (l * 0.008).min(0.12),
        // Büyücü: 6. seviyede +1 mermi (kalabalığa karşı tek hedefli kalmasın), her seviyede +%1.5 hasar, en fazla %25
        1 => {
            s.amount += u32::from(level >= 6);
            s.might += (l * 0.015).min(0.25);
        }
        // Şövalye: her seviyede +3 can, her 9 seviyede +1 zırh
        2 => {
            s.max_hp += l * 3.0;
            s.armor += (level / 9) as f32;
        }
        // Rahip: her seviyede +%0.8 alan, en fazla %15
        3 => s.area += (l * 0.008).min(0.15),
        // Çağırıcı: her seviyede +%1.2 yaratık hasarı (en fazla %25), 7. seviyede +1 yaratık
        _ => {
            s.summon += (l * 0.012).min(0.25);
            s.amount += u32::from(level >= 7);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::weapons::{ALL_WEAPONS, EVOLUTIONS};

    #[test]
    fn silahlar_kahramana_ozel_ve_evrim_pasifi_agacta() {
        for &w in &ALL_WEAPONS {
            let owners: Vec<_> = HEROES.iter().filter(|h| h.pool.contains(&w)).collect();
            assert_eq!(owners.len(), 1, "{w:?} tek kahramanın olmalı");
            let evo = EVOLUTIONS.iter().find(|e| e.weapon == w).expect("her silahın evrimi var");
            assert!(owners[0].passives.contains(&evo.passive), "{w:?} evrim pasifi {} ağacında yok", owners[0].name);
        }
        assert!(HEROES.iter().all(|h| h.pool.contains(&h.weapon)));
    }
}
