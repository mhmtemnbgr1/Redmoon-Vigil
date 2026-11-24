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
        desc: "Hızlı ve çevik. Fırlatma bıçaklarıyla başlar. +%10 hız",
        cell: Cell::anim("Characters/Player", 2, 3),
        weapon: WeaponKind::Knife,
        max_hp: 100.0,
        armor: 0.0,
        move_speed: 0.10,
        cooldown: 0.0,
        recovery: 0.0,
        might: 0.0,
        unlock_after: 0,
    },
    HeroDef {
        name: "Büyücü",
        desc: "Kırılgan ama güçlü. Sihirli okla başlar. -%10 bekleme, -20 can",
        cell: Cell::anim("Characters/Player", 6, 3),
        weapon: WeaponKind::MagicBolt,
        max_hp: 80.0,
        armor: 0.0,
        move_speed: 0.0,
        cooldown: 0.10,
        recovery: 0.0,
        might: 0.10,
        unlock_after: 0,
    },
    HeroDef {
        name: "Şövalye",
        desc: "Ağır zırhlı. Dönen baltalarla başlar. +2 zırh, +30 can, -%10 hız",
        cell: Cell::anim("Characters/Player", 1, 3),
        weapon: WeaponKind::Orbit,
        max_hp: 130.0,
        armor: 2.0,
        move_speed: -0.10,
        cooldown: 0.0,
        recovery: 0.0,
        might: 0.0,
        unlock_after: 1,
    },
    HeroDef {
        name: "Rahip",
        desc: "Kutsal haleyle başlar. Şifa Alanı: çevresindeki alanda duran herkes sürekli iyileşir",
        cell: Cell::anim("Characters/Player", 1, 4),
        weapon: WeaponKind::Aura,
        max_hp: 100.0,
        armor: 0.0,
        move_speed: 0.0,
        cooldown: 0.0,
        recovery: 0.5,
        might: 0.0,
        unlock_after: 2,
    },
];
