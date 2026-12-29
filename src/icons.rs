//! Simge sayfasının (`assets/ui/simgeler.png`) satırları: silah, pasif, güçlendirme ve
//! toplanabilir simgeleri.

use crate::items::PassiveKind;
use crate::sprites::Icon;
use crate::weapons::WeaponKind;

/// Sayfadaki sırayla; sayfa yeniden üretilirse sıra korunmalı
pub const MAGIC_WAND: Icon = Icon(0);
pub const FIRE_STAFF: Icon = Icon(1);
pub const BOLT_STAFF: Icon = Icon(2);
pub const FROST_RING: Icon = Icon(3);
pub const KNIFE: Icon = Icon(4);
pub const SWORD: Icon = Icon(5);
pub const HALO: Icon = Icon(6);
pub const AXE: Icon = Icon(7);
pub const HOLY_WATER: Icon = Icon(8);
pub const POTION: Icon = Icon(9);
pub const BOOMERANG: Icon = Icon(10);
pub const WHIP: Icon = Icon(11);
pub const TRAP: Icon = Icon(12);
pub const QUAKE: Icon = Icon(13);
pub const SHIELD: Icon = Icon(14);
pub const LANCE: Icon = Icon(15);
pub const SUN_PILLAR: Icon = Icon(16);
pub const RING: Icon = Icon(17);
pub const MAGNIFIER: Icon = Icon(18);
pub const HOURGLASS: Icon = Icon(19);
pub const BOOT: Icon = Icon(20);
pub const MAGNET: Icon = Icon(21);
pub const HEART: Icon = Icon(22);
pub const AMULET: Icon = Icon(23);
pub const HERB: Icon = Icon(24);
pub const MIRRORS: Icon = Icon(25);
pub const FANG: Icon = Icon(26);
pub const CLOVER: Icon = Icon(27);
pub const EYE: Icon = Icon(28);
pub const BUBBLE: Icon = Icon(29);
pub const THORNS: Icon = Icon(30);
pub const BREASTPLATE: Icon = Icon(31);
pub const CANDLE: Icon = Icon(32);
pub const SWIFT_ARROW: Icon = Icon(33);
pub const CLOCK: Icon = Icon(34);
pub const GROWTH_BOOK: Icon = Icon(35);
pub const SKULL: Icon = Icon(36);
pub const FEATHER: Icon = Icon(37);
pub const STAR: Icon = Icon(38);
pub const HORN: Icon = Icon(39);
pub const BROKEN_FANG: Icon = Icon(40);
pub const DICE: Icon = Icon(41);
pub const SKIP_ARROWS: Icon = Icon(42);
pub const BAN: Icon = Icon(43);
pub const KEY: Icon = Icon(44);
pub const CHEST: Icon = Icon(45);
pub const COIN: Icon = Icon(46);
pub const GOLD: Icon = Icon(47);
pub const BOMB: Icon = Icon(48);
pub const GEM_BLUE: Icon = Icon(49);
pub const GEM_GREEN: Icon = Icon(50);
pub const GEM_RED: Icon = Icon(51);
pub const SPIRIT_WOLF: Icon = Icon(52);
pub const BONE_GUARD: Icon = Icon(53);
pub const SPIRIT_LANTERN: Icon = Icon(54);
pub const RAVEN: Icon = Icon(55);
pub const SUMMON_CHARM: Icon = Icon(56);

pub fn weapon(k: WeaponKind) -> Icon {
    match k {
        WeaponKind::MagicBolt => MAGIC_WAND,
        WeaponKind::Knife => KNIFE,
        WeaponKind::Aura => HALO,
        WeaponKind::Orbit => AXE,
        WeaponKind::Lightning => BOLT_STAFF,
        WeaponKind::HolyWater => HOLY_WATER,
        WeaponKind::Boomerang => BOOMERANG,
        WeaponKind::FireWand => FIRE_STAFF,
        WeaponKind::Whip => WHIP,
        WeaponKind::Trap => TRAP,
        WeaponKind::Frost => FROST_RING,
        WeaponKind::Sword => SWORD,
        WeaponKind::Quake => QUAKE,
        WeaponKind::Shield => SHIELD,
        WeaponKind::Lance => LANCE,
        WeaponKind::Smite => SUN_PILLAR,
        WeaponKind::SpiritWolf => SPIRIT_WOLF,
        WeaponKind::BoneGuard => BONE_GUARD,
        WeaponKind::SpiritLantern => SPIRIT_LANTERN,
        WeaponKind::RavenFlock => RAVEN,
    }
}

pub fn passive(k: PassiveKind) -> Icon {
    match k {
        PassiveKind::Might => RING,
        PassiveKind::Area => MAGNIFIER,
        PassiveKind::Cooldown => HOURGLASS,
        PassiveKind::MoveSpeed => BOOT,
        PassiveKind::Magnet => MAGNET,
        PassiveKind::MaxHp => HEART,
        PassiveKind::Armor => AMULET,
        PassiveKind::Recovery => HERB,
        PassiveKind::Amount => MIRRORS,
        PassiveKind::Lifesteal => FANG,
        PassiveKind::Luck => CLOVER,
        PassiveKind::Crit => EYE,
        PassiveKind::Ward => BUBBLE,
        PassiveKind::Thorns => THORNS,
        PassiveKind::Faith => CANDLE,
        PassiveKind::Summon => SUMMON_CHARM,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sayfa_butun_simgeleri_iceriyor() {
        let path = format!("{}/assets/{}", env!("CARGO_MANIFEST_DIR"), crate::sprites::ICON_SHEET);
        let bytes = std::fs::read(&path).expect(&path);
        // PNG başlığındaki genişlik ve yükseklik: tek sütun, son satır SUMMON_CHARM
        let at = |o: usize| u32::from_be_bytes(bytes[o..o + 4].try_into().unwrap());
        let cell = crate::sprites::ICON_SIZE as u32;
        assert_eq!((at(16), at(20)), (cell, (SUMMON_CHARM.0 + 1) * cell));
    }
}
