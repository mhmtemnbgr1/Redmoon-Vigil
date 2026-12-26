//! Sandık: açınca bir lütuf çıkar.
//!
//! - Evrime hazır silah varsa sandık önce onu evirir.
//! - Yoksa: yeni silah, silahı kutsama, silaha seviye, bedava seviye seçimi ya da altın.
//!
//! Rastgele lanet yok: kötü yan etkiler yalnızca oyuncunun kendi seçtiği antlaşmalardan gelir (pacts.rs).

use crate::items::{Inventory, MAX_WEAPONS, Mark};
use crate::rng::Rng;
use crate::weapons::{WEAPON_MAX_LEVEL, try_evolve};
use crate::items::WeaponSlot;
use bevy::prelude::*;

pub const BLESS_COLOR: Color = Color::srgb(1.0, 0.85, 0.3);

/// Sandığın sonucu: ekranda gösterilecek yazı ve renk
pub struct ChestResult {
    pub text: String,
    pub color: Color,
    pub evolved: bool,
    /// Verilen bedava seviye seçimi
    pub level_up: bool,
    pub gold: u32,
}

impl ChestResult {
    fn new(text: String, color: Color) -> Self {
        Self { text, color, evolved: false, level_up: false, gold: 0 }
    }
}

/// Sandığı açar; envanteri değiştirir. `greed` altın çarpanı.
pub fn open(inv: &mut Inventory, rng: &mut Rng, greed: f32) -> ChestResult {
    if let Some(name) = try_evolve(inv) {
        let mut r = ChestResult::new(format!("{}: {name}!", crate::lang::t("EVRİM", "EVOLUTION")), BLESS_COLOR);
        r.evolved = true;
        return r;
    }
    bless(inv, rng, greed)
}

fn bless(inv: &mut Inventory, rng: &mut Rng, greed: f32) -> ChestResult {
    let title = crate::lang::t("LÜTUF!", "BLESSING!");
    let unowned: Vec<_> = inv.pool.iter().copied().filter(|k| inv.weapon_level(*k).is_none()).collect();
    let can_new = inv.weapons.len() < MAX_WEAPONS && !unowned.is_empty();
    let blessable: Vec<usize> = (0..inv.weapons.len()).filter(|i| inv.weapons[*i].mark == Mark::None).collect();
    // Dal seçilecek seviyeye sandık çıkaramaz: o seçim oyuncunun
    let upgradable: Vec<usize> = (0..inv.weapons.len())
        .filter(|i| {
            let level = inv.weapons[*i].level;
            level < WEAPON_MAX_LEVEL && level + 1 != crate::branches::BRANCH_LEVEL
        })
        .collect();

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
            inv.weapons.push(WeaponSlot { kind, level: 1, timer: 0.3, evolved: false, mark: Mark::None, branch: 0 });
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
