//! Oynanabilir kahramanlar. Her biri: görsel, başlangıç silahı ve stat farkları.

use crate::player::Stats;
use crate::sprites::Cell;
use crate::weapons::WeaponKind;

pub struct HeroDef {
    pub name: &'static str,
    pub desc: &'static str,
    /// DawnLike görseli
    pub cell: Cell,
    pub weapon: WeaponKind,
    /// Seviye atlarken ve sandıktan çıkabilecek silahlar (başlangıç silahı dahil)
    pub pool: &'static [WeaponKind],
    pub max_hp: f32,
    pub armor: f32,
    pub move_speed: f32,
    pub cooldown: f32,
    pub recovery: f32,
    pub might: f32,
    /// Bu kadar bölüm bitirilince açılır (0 = baştan açık)
    pub unlock_after: usize,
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

pub const HEROES: [HeroDef; 4] = [
    HeroDef {
        name: "Avcı",
        desc: "Hızlı ve çevik. Fırlatma bıçaklarıyla başlar. +%10 hız, +20 can, yavaş can yenileme. 10. ve 20. seviyede +1 mermi",
        cell: Cell::anim("Characters/Player", 2, 3),
        weapon: WeaponKind::Knife,
        pool: &[WeaponKind::Knife, WeaponKind::Boomerang, WeaponKind::Whip, WeaponKind::FireWand, WeaponKind::Lightning],
        max_hp: 120.0,
        armor: 0.0,
        move_speed: 0.10,
        cooldown: 0.0,
        recovery: 0.3,
        might: 0.0,
        unlock_after: 0,
    },
    HeroDef {
        name: "Büyücü",
        desc: "Kırılgan ama güçlü. Sihirli okla başlar. -%10 bekleme, -10 can. 5. seviyede +1 mermi, her seviyede +%1 hasar (en fazla %30)",
        cell: Cell::anim("Characters/Player", 6, 3),
        weapon: WeaponKind::MagicBolt,
        pool: &[WeaponKind::MagicBolt, WeaponKind::FireWand, WeaponKind::Lightning, WeaponKind::HolyWater, WeaponKind::Orbit],
        max_hp: 90.0,
        armor: 0.0,
        move_speed: 0.0,
        cooldown: 0.10,
        recovery: 0.0,
        might: 0.10,
        unlock_after: 0,
    },
    HeroDef {
        name: "Şövalye",
        desc: "Ağır zırhlı. Dönen baltalarla başlar. +1 zırh, +10 can, -%10 hız. Her seviyede +2 can, her 12 seviyede +1 zırh",
        cell: Cell::anim("Characters/Player", 1, 3),
        weapon: WeaponKind::Orbit,
        pool: &[WeaponKind::Orbit, WeaponKind::Whip, WeaponKind::Aura, WeaponKind::Boomerang, WeaponKind::Knife],
        max_hp: 110.0,
        armor: 1.0,
        move_speed: -0.10,
        cooldown: 0.0,
        recovery: 0.0,
        might: 0.0,
        unlock_after: 1,
    },
    HeroDef {
        name: "Rahip",
        desc: "Kutsal hale ve kutsal suyla başlar. Şifa Alanı: çevresindeki alanda duran herkes iyileşir. Her seviyede +%0.5 alan",
        cell: Cell::anim("Characters/Player", 1, 4),
        weapon: WeaponKind::Aura,
        pool: &[WeaponKind::Aura, WeaponKind::HolyWater, WeaponKind::Lightning, WeaponKind::MagicBolt, WeaponKind::Orbit],
        max_hp: 100.0,
        armor: 0.0,
        move_speed: 0.0,
        cooldown: 0.0,
        recovery: 0.3,
        might: 0.0,
        unlock_after: 2,
    },
];

/// Kahramanın seviyeyle büyüyen kendi bonusu (Vampire Survivors'taki karakter bonusları gibi)
pub fn innate(hero: usize, level: u32, s: &mut Stats) {
    let l = level as f32;
    match hero {
        // Avcı: 10. ve 20. seviyede +1 mermi
        0 => s.amount += (level / 10).min(2),
        // Büyücü: 5. seviyede +1 mermi; her seviyede +%1 hasar, en fazla %30
        1 => {
            s.amount += u32::from(level >= 5);
            s.might += (l * 0.01).min(0.3);
        }
        // Şövalye: her seviyede +2 can, her 12 seviyede +1 zırh
        2 => {
            s.max_hp += l * 2.0;
            s.armor += (level / 12) as f32;
        }
        // Rahip: her seviyede +%0.5 alan, en fazla %15
        _ => s.area += (l * 0.005).min(0.15),
    }
}
