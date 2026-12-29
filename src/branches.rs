//! Silah dalları: her silah 4. seviyede iki yoldan birine ayrılır, biri seçilince diğeri kapanır.
//! Aynı silah her koşuda başka oynasın diye dallar sayıyı büyütmekle kalmaz, davranışı da değiştirir.

use crate::weapons::{WStats, WeaponKind};

/// Dal bu seviyeye çıkarken seçilir
pub const BRANCH_LEVEL: u8 = 4;

/// Dalın (ad, açıklama) bilgisi. `branch` 1 ya da 2.
pub fn info(kind: WeaponKind, branch: u8) -> (&'static str, &'static str) {
    use WeaponKind as W;
    let t = crate::lang::t;
    let first = branch == 1;
    macro_rules! pair {
        ($a:expr, $ad:expr, $b:expr, $bd:expr) => {
            if first { ($a, $ad) } else { ($b, $bd) }
        };
    }
    match kind {
        W::Knife => pair!(
            t("Yelpaze", "Fan"), t("+3 bıçak geniş açıyla saçılır, her biri %30 az vurur", "+3 knives in a wide fan, each 30% weaker"),
            t("Delici", "Skewer"), t("Tek dev bıçak: herkesi delip geçer, bütün bıçakların gücüyle", "One huge knife that pierces everyone with the force of all")
        ),
        W::Boomerang => pair!(
            t("Çifte Kanat", "Twin Wings"), t("+2 bumerang, her biri %25 az vurur", "+2 boomerangs, each 25% weaker"),
            t("Dev Kanat", "Great Wing"), t("Çok daha büyük ve ağır: +%50 hasar, düşmanı uzağa iter", "Far bigger and heavier: +50% damage, hurls foes back")
        ),
        W::Whip => pair!(
            t("Hızlı Kamçı", "Quick Lash"), t("Çok daha sık şaklar: -%35 bekleme", "Cracks far more often: -35% cooldown"),
            t("Ağır Kamçı", "Heavy Lash"), t("Uzun ve sert: +%35 hasar ve alan, sertçe iter; biraz yavaş", "Long and hard: +35% damage and reach, strong knockback, a bit slower")
        ),
        W::Trap => pair!(
            t("Kapan Tarlası", "Trap Field"), t("Yerde 3 kapan fazla durur, daha sık kurulur, %25 az vurur", "3 more traps stay out and are laid more often, 25% weaker"),
            t("Ayı Kapanı", "Bear Trap"), t("Dev çene: 2 kat hasar, geniş ısırık; daha seyrek", "Huge jaws: double damage and a wide bite, laid less often")
        ),
        W::MagicBolt => pair!(
            t("Ok Yağmuru", "Arrow Rain"), t("+2 ok, her biri %30 az vurur", "+2 bolts, each 30% weaker"),
            t("Delen Ok", "Piercing Bolt"), t("+4 delme, +%50 hasar, daha hızlı", "+4 pierce, +50% damage, faster")
        ),
        W::FireWand => pair!(
            t("Büyük Patlama", "Great Blast"), t("Patlama %60 daha geniş; biraz daha seyrek", "Blast is 60% wider, cast a bit less often"),
            t("Üçlü Alev", "Triple Flame"), t("+2 ateş topu, daha küçük ve %35 az vurur", "+2 fireballs, smaller and 35% weaker")
        ),
        W::Lightning => pair!(
            t("Fırtına", "Storm"), t("+3 yıldırım, her biri %35 az vurur", "+3 strikes, each 35% weaker"),
            t("Gök Balyozu", "Sky Hammer"), t("2 kat hasar, geniş çarpma; daha seyrek", "Double damage and a wide impact, less often")
        ),
        W::Frost => pair!(
            t("Donduran Buz", "Deep Freeze"), t("Neredeyse tamamen dondurur ve daha uzun tutar; %30 az vurur", "Freezes almost solid and longer, 30% weaker"),
            t("Kırağı Patlaması", "Frost Burst"), t("+%70 hasar, düşmanı savurur; daha sık patlar", "+70% damage, throws foes back, bursts more often")
        ),
        W::Orbit => pair!(
            t("Geniş Çember", "Wide Ring"), t("+1 balta, çok daha geniş yörünge; %15 az vurur", "+1 axe on a far wider orbit, 15% weaker"),
            t("Öğütücü", "Grinder"), t("Yakında hızla döner: +%40 hasar, sert itme", "Spins fast and close: +40% damage, hard knockback")
        ),
        W::Sword => pair!(
            t("Kasırga", "Whirlwind"), t("Her yöne savurur, her savuruş %30 az vurur", "Slashes every direction, each slash 30% weaker"),
            t("Cellat", "Executioner"), t("+%70 hasar, daha uzun kılıç; daha yavaş", "+70% damage, longer blade, slower")
        ),
        W::Quake => pair!(
            t("Çatal Yarık", "Forked Rift"), t("+2 yarık, her biri %30 az vurur", "+2 rifts, each 30% weaker"),
            t("Derin Sarsıntı", "Deep Tremor"), t("Geniş ve ağır: +%40 hasar, sert savurma; daha seyrek", "Wide and heavy: +40% damage, hard knockback, less often")
        ),
        W::Shield => pair!(
            t("Sektirme", "Ricochet"), t("Kalkan 4 kez fazla seker", "The shield bounces 4 more times"),
            t("Kale Kalkanı", "Bulwark"), t("Dev kalkan: +%60 hasar, düşmanı uzağa fırlatır", "Huge shield: +60% damage, launches foes")
        ),
        W::Aura => pair!(
            t("Geniş Hale", "Wide Halo"), t("Hale belirgin biçimde büyür, %20 az vurur", "The halo grows a lot, 20% weaker"),
            t("Yakıcı Hale", "Searing Halo"), t("Dar ama yakıcı: +%60 hasar, daha sık vurur", "Tighter but searing: +60% damage, hits more often")
        ),
        W::HolyWater => pair!(
            t("Kutsal Göl", "Holy Lake"), t("Büyük ve uzun yanan birikinti", "A large pool that burns long"),
            t("Sağanak", "Downpour"), t("+3 şişe, daha küçük birikintiler", "+3 flasks with smaller pools")
        ),
        W::Lance => pair!(
            t("Işık Çemberi", "Ring of Light"), t("+3 mızrak her yöne, her biri %30 az vurur", "+3 lances all around, each 30% weaker"),
            t("Güneş Mızrağı", "Sun Lance"), t("Kalın mızrak: +%60 hasar, +5 delme", "A thick lance: +60% damage, +5 pierce")
        ),
        W::Smite => pair!(
            t("Sütun Korosu", "Pillar Choir"), t("+2 güneş sütunu, her biri %30 az vurur", "+2 sun pillars, each 30% weaker"),
            t("Son Yargı", "Final Verdict"), t("+%80 hasar, geniş sütun; daha seyrek", "+80% damage and a wide pillar, less often")
        ),
        W::SpiritWolf => pair!(
            t("Büyük Sürü", "Great Pack"), t("+2 kurt, her biri %30 az vurur", "+2 wolves, each 30% weaker"),
            t("Alfa", "Alpha"), t("Tek dev kurt: bütün sürünün gücüyle geniş ısırır, sertçe iter", "One giant wolf: bites wide with the force of the pack, strong knockback")
        ),
        W::BoneGuard => pair!(
            t("Kalkan Duvarı", "Shield Wall"), t("+2 muhafız, düşmanı çok daha sert iter; %25 az vurur", "+2 guards that shove far harder, 25% weaker"),
            t("Cellatlar", "Headsmen"), t("+%60 hasar, daha uzun kılıç; daha seyrek çağrılır", "+60% damage, longer blades, called less often")
        ),
        W::SpiritLantern => pair!(
            t("Fener Alayı", "Lantern Row"), t("+2 fener, her biri %35 az vurur", "+2 lanterns, each 35% weaker"),
            t("Araf Işığı", "Limbo Light"), t("+%50 hasar, +3 delme, uzun menzil", "+50% damage, +3 pierce, longer range")
        ),
        W::RavenFlock => pair!(
            t("Kara Bulut", "Black Cloud"), t("+3 kuzgun, her biri %35 az vurur", "+3 ravens, each 35% weaker"),
            t("Leş Kargası", "Carrion Crow"), t("+%60 hasar, +3 delme, iri kuzgunlar; daha seyrek", "+60% damage, +3 pierce, larger ravens, less often")
        ),
    }
}

/// Seçilen dalın değerlerini uygular. Davranış farkları (yelpaze açısı, donma, yörünge...)
/// `WStats::branch` alanına bakılarak silahın kendi kodunda yapılır.
pub fn apply(kind: WeaponKind, branch: u8, s: &mut WStats) {
    use WeaponKind as W;
    if branch == 0 {
        return;
    }
    s.branch = branch;
    let first = branch == 1;
    match (kind, first) {
        (W::Knife, true) => {
            s.amount += 3;
            s.damage *= 0.7;
        }
        (W::Knife, false) => {
            s.damage *= 0.6 + 0.8 * s.amount as f32;
            s.amount = 1;
            s.pierce = 999;
            s.area *= 1.6;
            s.knockback *= 1.5;
        }
        (W::Boomerang, true) => {
            s.amount += 2;
            s.damage *= 0.75;
        }
        (W::Boomerang, false) => {
            s.area *= 1.7;
            s.damage *= 1.5;
            s.speed *= 0.85;
            s.knockback *= 2.0;
        }
        (W::Whip, true) => s.cooldown *= 0.65,
        (W::Whip, false) => {
            s.damage *= 1.35;
            s.area *= 1.35;
            s.knockback *= 2.0;
            s.cooldown *= 1.15;
        }
        (W::Trap, true) => {
            s.cooldown *= 0.75;
            s.damage *= 0.75;
        }
        (W::Trap, false) => {
            s.damage *= 2.0;
            s.area *= 1.5;
            s.cooldown *= 1.2;
        }
        (W::MagicBolt, true) => {
            s.amount += 2;
            s.damage *= 0.7;
        }
        (W::MagicBolt, false) => {
            s.pierce += 4;
            s.damage *= 1.5;
            s.speed *= 1.25;
        }
        (W::FireWand, true) => {
            s.area *= 1.6;
            s.cooldown *= 1.15;
        }
        (W::FireWand, false) => {
            s.amount += 2;
            s.damage *= 0.65;
            s.area *= 0.8;
        }
        (W::Lightning, true) => {
            s.amount += 3;
            s.damage *= 0.65;
        }
        (W::Lightning, false) => {
            s.damage *= 2.0;
            s.area *= 1.5;
            s.cooldown *= 1.3;
        }
        (W::Frost, true) => s.damage *= 0.7,
        (W::Frost, false) => {
            s.damage *= 1.7;
            s.knockback *= 4.0;
            s.cooldown *= 0.8;
        }
        (W::Orbit, true) => {
            s.amount += 1;
            s.damage *= 0.85;
        }
        (W::Orbit, false) => {
            s.damage *= 1.4;
            s.speed *= 1.7;
            s.knockback *= 1.6;
        }
        (W::Sword, true) => {
            s.amount = (s.amount + 2).max(4);
            s.damage *= 0.7;
        }
        (W::Sword, false) => {
            s.damage *= 1.7;
            s.area *= 1.25;
            s.cooldown *= 1.2;
        }
        (W::Quake, true) => {
            s.amount += 2;
            s.damage *= 0.7;
        }
        (W::Quake, false) => {
            s.damage *= 1.4;
            s.area *= 1.5;
            s.knockback *= 2.0;
            s.cooldown *= 1.2;
        }
        (W::Shield, true) => s.pierce += 4,
        (W::Shield, false) => {
            s.damage *= 1.6;
            s.area *= 1.5;
            s.knockback *= 2.0;
        }
        (W::Aura, true) => s.damage *= 0.8,
        (W::Aura, false) => {
            s.damage *= 1.6;
            s.cooldown *= 0.85;
        }
        (W::HolyWater, true) => {
            s.area *= 1.5;
            s.duration *= 1.5;
        }
        (W::HolyWater, false) => {
            s.amount += 3;
            s.area *= 0.7;
            s.damage *= 0.85;
        }
        (W::Lance, true) => {
            s.amount += 3;
            s.damage *= 0.7;
        }
        (W::Lance, false) => {
            s.damage *= 1.6;
            s.pierce += 5;
            s.area *= 1.5;
        }
        (W::Smite, true) => {
            s.amount += 2;
            s.damage *= 0.7;
        }
        (W::Smite, false) => {
            s.damage *= 1.8;
            s.area *= 1.5;
            s.cooldown *= 1.25;
        }
        (W::SpiritWolf, true) => {
            s.amount += 2;
            s.damage *= 0.7;
        }
        (W::SpiritWolf, false) => {
            s.damage *= 0.5 + 0.6 * s.amount as f32;
            s.amount = 1;
            s.area *= 1.7;
            s.knockback *= 2.0;
        }
        (W::BoneGuard, true) => {
            s.amount += 2;
            s.damage *= 0.75;
            s.knockback *= 1.8;
        }
        (W::BoneGuard, false) => {
            s.damage *= 1.6;
            s.area *= 1.25;
            s.cooldown *= 1.15;
        }
        (W::SpiritLantern, true) => {
            s.amount += 2;
            s.damage *= 0.65;
        }
        (W::SpiritLantern, false) => {
            s.damage *= 1.5;
            s.pierce += 3;
            s.area *= 1.3;
        }
        (W::RavenFlock, true) => {
            s.amount += 3;
            s.damage *= 0.65;
        }
        (W::RavenFlock, false) => {
            s.damage *= 1.6;
            s.pierce += 3;
            s.area *= 1.4;
            s.cooldown *= 1.2;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::player::Stats;

    #[test]
    fn every_weapon_has_two_different_branches() {
        for hero in crate::heroes::HEROES.iter() {
            for &kind in hero.pool {
                let (a, b) = (info(kind, 1), info(kind, 2));
                assert_ne!(a.0, b.0);
                let plain = kind.stats(4, false, &Stats::default());
                for branch in [1, 2] {
                    let mut s = plain;
                    apply(kind, branch, &mut s);
                    assert_eq!(s.branch, branch);
                    assert!(s.damage > 0.0 && s.cooldown > 0.0 && s.amount >= plain.amount.min(1));
                }
            }
        }
    }
}
