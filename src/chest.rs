//! Sandık: açınca ya bir lütuf ya da bir lanet çıkar.
//!
//! - Evrime hazır silah varsa sandık önce onu evirir (eskisi gibi).
//! - Lanet (şansa göre ~%28, Şans statı azaltır): taşıdığın bir eşyaya işler. Silah paslanır,
//!   ağırlaşır ya da kırılganlaşır; pasif eşya solar (etkisi yarıya iner). Kutsanmış bir silaha
//!   gelen lanet ise yalnızca kutsamayı bozar. Karşılığında "kanlı altın" verir.
//! - Lütuf: laneti kaldırma, yeni silah, silahı kutsama, silaha seviye, bedava seviye seçimi ya da altın.

use crate::items::{Inventory, MAX_WEAPONS, Mark};
use crate::rng::Rng;
use crate::weapons::{WEAPON_MAX_LEVEL, try_evolve};
use crate::items::WeaponSlot;
use bevy::prelude::*;

pub const CURSE_COLOR: Color = Color::srgb(0.72, 0.35, 1.0);
pub const BLESS_COLOR: Color = Color::srgb(1.0, 0.85, 0.3);

/// Sandığın sonucu: ekranda gösterilecek yazı ve renk
pub struct ChestResult {
    pub text: String,
    pub color: Color,
    pub evolved: bool,
    pub cursed: bool,
    /// Verilen bedava seviye seçimi
    pub level_up: bool,
    pub gold: u32,
}

impl ChestResult {
    fn new(text: String, color: Color) -> Self {
        Self { text, color, evolved: false, cursed: false, level_up: false, gold: 0 }
    }
}

/// Sandığı açar; envanteri değiştirir. `luck` oyuncunun şans statı, `greed` altın çarpanı.
pub fn open(inv: &mut Inventory, rng: &mut Rng, luck: f32, greed: f32) -> ChestResult {
    if let Some(name) = try_evolve(inv) {
        let mut r = ChestResult::new(format!("{}: {name}!", crate::lang::t("EVRİM", "EVOLUTION")), BLESS_COLOR);
        r.evolved = true;
        return r;
    }
    let curse_chance = (0.28 - luck * 0.15).max(0.08);
    if rng.f32() < curse_chance {
        if let Some(mut r) = curse(inv, rng) {
            r.gold = (25.0 * (1.0 + greed)).round() as u32;
            r.text = format!("{}\n{} +{}", r.text, crate::lang::t("Kanlı altın", "Blood gold"), r.gold);
            return r;
        }
    }
    bless(inv, rng, greed)
}

fn curse(inv: &mut Inventory, rng: &mut Rng) -> Option<ChestResult> {
    // Hedef: lanetsiz bir silah ya da solmamış bir pasif
    let weapons: Vec<usize> = (0..inv.weapons.len()).filter(|i| !inv.weapons[*i].mark.is_curse()).collect();
    let passives: Vec<usize> =
        (0..inv.passives.len()).filter(|i| !inv.cursed_passives.contains(&inv.passives[*i].0)).collect();
    let total = weapons.len() + passives.len();
    if total == 0 {
        return None;
    }
    let pick = rng.index(total);
    let title = crate::lang::t("LANET!", "CURSED!");
    let mut r = if pick < weapons.len() {
        let slot = &mut inv.weapons[weapons[pick]];
        if slot.mark == Mark::Blessed {
            // Kutsama laneti yuttu
            slot.mark = Mark::None;
            ChestResult::new(
                format!("{title} {} {}", slot.display_name(), crate::lang::t("kutsamasını kaybetti", "lost its blessing")),
                CURSE_COLOR,
            )
        } else {
            let mark = [Mark::Rusty, Mark::Heavy, Mark::Brittle][rng.index(3)];
            slot.mark = mark;
            ChestResult::new(format!("{title} {} {} ({})", slot.display_name(), mark.name(), mark.desc()), CURSE_COLOR)
        }
    } else {
        let kind = inv.passives[passives[pick - weapons.len()]].0;
        inv.cursed_passives.push(kind);
        ChestResult::new(
            format!("{title} {} {}", kind.name(), crate::lang::t("soldu (etkisi yarıya indi)", "withered (half effect)")),
            CURSE_COLOR,
        )
    };
    r.cursed = true;
    Some(r)
}

fn bless(inv: &mut Inventory, rng: &mut Rng, greed: f32) -> ChestResult {
    let title = crate::lang::t("LÜTUF!", "BLESSING!");
    let cursed_weapon = inv.weapons.iter().position(|w| w.mark.is_curse());
    let has_curse = cursed_weapon.is_some() || !inv.cursed_passives.is_empty();
    // Lanetliysen önce arınma ihtimali yüksek
    if has_curse && rng.f32() < 0.45 {
        if let Some(i) = cursed_weapon {
            inv.weapons[i].mark = Mark::None;
            return ChestResult::new(format!("{title} {} {}", inv.weapons[i].display_name(), crate::lang::t("arındı", "is cleansed")), BLESS_COLOR);
        }
        let kind = inv.cursed_passives.remove(0);
        return ChestResult::new(format!("{title} {} {}", kind.name(), crate::lang::t("arındı", "is cleansed")), BLESS_COLOR);
    }

    let unowned: Vec<_> = inv.pool.iter().copied().filter(|k| inv.weapon_level(*k).is_none()).collect();
    let can_new = inv.weapons.len() < MAX_WEAPONS && !unowned.is_empty();
    let blessable: Vec<usize> = (0..inv.weapons.len()).filter(|i| inv.weapons[*i].mark == Mark::None).collect();
    let upgradable: Vec<usize> = (0..inv.weapons.len()).filter(|i| inv.weapons[*i].level < WEAPON_MAX_LEVEL).collect();

    // (ağırlık, seçenek)
    let options = [
        (if can_new { 25 } else { 0 }, 0),
        (if blessable.is_empty() { 0 } else { 20 }, 1),
        (if upgradable.is_empty() { 0 } else { 20 }, 2),
        (20, 3),
        (15, 4),
    ];
    let total: u32 = options.iter().map(|(w, _)| w).sum();
    let mut roll = (rng.f32() * total as f32) as u32;
    let mut choice = 3;
    for (w, c) in options {
        if roll < w {
            choice = c;
            break;
        }
        roll -= w;
    }
    match choice {
        0 => {
            let kind = unowned[rng.index(unowned.len())];
            inv.weapons.push(WeaponSlot { kind, level: 1, timer: 0.3, evolved: false, mark: Mark::None });
            ChestResult::new(format!("{title} {}: {}", crate::lang::t("Yeni silah", "New weapon"), kind.name()), BLESS_COLOR)
        }
        1 => {
            let slot = &mut inv.weapons[blessable[rng.index(blessable.len())]];
            slot.mark = Mark::Blessed;
            ChestResult::new(format!("{title} {} {} ({})", slot.display_name(), Mark::Blessed.name(), Mark::Blessed.desc()), BLESS_COLOR)
        }
        2 => {
            let slot = &mut inv.weapons[upgradable[rng.index(upgradable.len())]];
            slot.level += 1;
            ChestResult::new(format!("{title} {} {} {}", slot.display_name(), crate::lang::t("seviye", "level"), slot.level), BLESS_COLOR)
        }
        3 => {
            let mut r = ChestResult::new(format!("{title} {}", crate::lang::t("Bedava seviye seçimi", "Free level-up")), BLESS_COLOR);
            r.level_up = true;
            r
        }
        _ => {
            let mut r = ChestResult::new(String::new(), BLESS_COLOR);
            r.gold = (50.0 * (1.0 + greed)).round() as u32;
            r.text = format!("{title} +{} {}", r.gold, crate::lang::t("altın", "gold"));
            r
        }
    }
}
