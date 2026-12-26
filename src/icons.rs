//! Silah, pasif ve güçlendirme ikonları (DawnLike Items sayfalarından).

use crate::items::PassiveKind;
use crate::sprites::Cell;
use crate::weapons::WeaponKind;

const fn item(sheet: &'static str, col: u32, row: u32) -> Cell {
    Cell::still(sheet, col, row)
}

pub fn weapon(k: WeaponKind) -> Cell {
    match k {
        WeaponKind::MagicBolt => item("Items/Wand", 2, 0),
        WeaponKind::Knife => item("Items/ShortWep", 0, 0),
        WeaponKind::Aura => item("Items/Light", 4, 0),
        WeaponKind::Orbit => item("Items/MedWep", 0, 1),
        WeaponKind::Lightning => item("Items/Wand", 5, 0),
        WeaponKind::HolyWater => item("Items/Potion", 5, 2),
        WeaponKind::Boomerang => item("Items/Wand", 7, 2),
        WeaponKind::FireWand => item("Items/Wand", 1, 0),
        WeaponKind::Whip => item("Items/LongWep", 0, 0),
        WeaponKind::Trap => item("Items/Tool", 3, 2),
        WeaponKind::Frost => item("Items/Wand", 3, 2),
        WeaponKind::Sword => item("Items/MedWep", 0, 0),
        WeaponKind::Quake => item("Items/Rock", 2, 1),
        WeaponKind::Shield => item("Items/Shield", 4, 0),
        WeaponKind::Lance => item("Items/LongWep", 7, 0),
        WeaponKind::Smite => item("Items/Light", 2, 0),
    }
}

pub fn passive(k: PassiveKind) -> Cell {
    match k {
        PassiveKind::Might => item("Items/Ring", 2, 0),
        PassiveKind::Area => item("Items/Book", 6, 0),
        PassiveKind::Cooldown => item("Items/Scroll", 3, 0),
        PassiveKind::MoveSpeed => item("Items/Boot", 3, 0),
        PassiveKind::Magnet => item("Items/Rock", 0, 0),
        PassiveKind::MaxHp => item("Items/Flesh", 6, 0),
        PassiveKind::Armor => item("Items/Shield", 2, 0),
        PassiveKind::Recovery => item("Items/Potion", 0, 0),
        PassiveKind::Amount => item("Items/Ammo", 0, 0),
        PassiveKind::Lifesteal => item("Items/Flesh", 4, 0),
        PassiveKind::Luck => item("Items/Amulet", 3, 1),
        PassiveKind::Crit => item("Items/Ring", 4, 0),
        PassiveKind::Ward => item("Items/Amulet", 1, 0),
        PassiveKind::Thorns => item("Items/Armor", 1, 0),
        PassiveKind::Faith => item("Items/Book", 1, 0),
    }
}

pub const GOLD: Cell = item("Items/Money", 0, 1);
pub const POTION: Cell = item("Items/Potion", 0, 0);
