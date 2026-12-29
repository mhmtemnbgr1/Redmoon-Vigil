//! Silahlar. Her silah bir *arketip* (davranış) + seviye tablosu (veri).
//! Rapor bölüm 4.

use crate::arsenal::{self, FROST_RADIUS};
use crate::combat::DamageMsg;
use crate::enemy::Enemy;
use crate::items::{Inventory, Mark, PassiveKind, WeaponSlot};
use crate::player::{Downed, Player, PlayerState, Stats};
use crate::spatial::EnemyGrid;
use crate::strips::{Art as Strip, Strips};
use crate::icons;
use crate::sprites::Art;
use crate::{GameEntity, GameSet};
use crate::sfx::{PlaySfx, Sfx};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_4, TAU};

pub const WEAPON_MAX_LEVEL: u8 = 8;
/// Ateş topu patlamasının çevreye verdiği hasar oranı
const SPLASH: f32 = 0.4;
/// Otomatik nişan menzili (ekranın yarısından biraz fazla)
const AIM_RANGE: f32 = 650.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WeaponKind {
    /// En yakın düşmana mermi
    MagicBolt,
    /// Bakış yönüne hızlı bıçaklar
    Knife,
    /// Oyuncu etrafında hasar alanı
    Aura,
    /// Oyuncunun etrafında dönen kalkanlar
    Orbit,
    /// Rastgele düşmanlara yıldırım: düştüğü yerde küçük alan hasarı
    Lightning,
    /// Yere kutsal su: bir süre yanan, içindekilere hasar veren alan
    HolyWater,
    /// Gidip geri dönen bumerang: gidişte ve dönüşte vurur
    Boomerang,
    /// Ateş topu: değdiği yerde patlar (alan hasarı)
    FireWand,
    /// Kırbaç: baktığın yana (ve seviyeyle arkana) yatay vuruş
    Whip,
    /// Kapan: olduğun yere bırakılır, basan düşmanı ve çevresini ısırır
    Trap,
    /// Don halkası: etrafındakilere vurur ve yavaşlatır
    Frost,
    /// Kılıç: en yakın düşmana doğru geniş yay
    Sword,
    /// Yer sarsıntısı: nişan yönünde ilerleyen yarık
    Quake,
    /// Fırlatılan kalkan: düşmandan düşmana seker
    Shield,
    /// Işık mızrağı: düz bir hatta herkesi deler
    Lance,
    /// Güneş sütunu: en güçlü düşmanların tepesine iner
    Smite,
    // Çağırıcı'nın yaratıkları (bkz. summons.rs)
    SpiritWolf,
    BoneGuard,
    SpiritLantern,
    RavenFlock,
}

pub const ALL_WEAPONS: [WeaponKind; 20] = [
    WeaponKind::Knife,
    WeaponKind::Boomerang,
    WeaponKind::Whip,
    WeaponKind::Trap,
    WeaponKind::MagicBolt,
    WeaponKind::FireWand,
    WeaponKind::Lightning,
    WeaponKind::Frost,
    WeaponKind::Orbit,
    WeaponKind::Sword,
    WeaponKind::Quake,
    WeaponKind::Shield,
    WeaponKind::Aura,
    WeaponKind::HolyWater,
    WeaponKind::Lance,
    WeaponKind::Smite,
    WeaponKind::SpiritWolf,
    WeaponKind::BoneGuard,
    WeaponKind::SpiritLantern,
    WeaponKind::RavenFlock,
];

/// Seviye başına bonus türleri.
#[derive(Clone, Copy)]
pub enum Bonus {
    Damage(f32),
    Cooldown(f32),
    Amount(u32),
    Pierce(i32),
    Area(f32),
    Speed(f32),
}

impl Bonus {
    pub fn describe(self) -> String {
        match self {
            Bonus::Damage(v) => format!("+{v} {}", crate::lang::t("hasar", "damage")),
            Bonus::Cooldown(v) => format!("-{v}{}", crate::lang::t(" sn bekleme", "s cooldown")),
            Bonus::Amount(v) => format!("+{v} {}", crate::lang::t("adet", "projectile")),
            Bonus::Pierce(v) => format!("+{v} {}", crate::lang::t("delme", "pierce")),
            Bonus::Area(v) => if crate::lang::en() { format!("+{}% area", (v * 100.0) as i32) } else { format!("+%{} alan", (v * 100.0) as i32) },
            Bonus::Speed(v) => if crate::lang::en() { format!("+{}% speed", (v * 100.0) as i32) } else { format!("+%{} hız", (v * 100.0) as i32) },
        }
    }
}

/// Hesaplanmış silah değerleri (oyuncu statları dahil).
#[derive(Clone, Copy)]
pub struct WStats {
    pub damage: f32,
    pub cooldown: f32,
    pub amount: u32,
    pub pierce: i32,
    pub speed: f32,
    pub duration: f32,
    pub area: f32,
    pub knockback: f32,
    /// Seçilen dal (0 = henüz yok, bkz. branches.rs)
    pub branch: u8,
}

impl WeaponKind {
    pub fn name(self) -> &'static str {
        match self {
            Self::MagicBolt => crate::lang::tx("Sihirli Ok"),
            Self::Knife => crate::lang::tx("Fırlatma Bıçağı"),
            Self::Aura => crate::lang::tx("Kutsal Hale"),
            Self::Orbit => crate::lang::tx("Dönen Baltalar"),
            Self::Lightning => crate::lang::tx("Yıldırım Asası"),
            Self::HolyWater => crate::lang::tx("Kutsal Su"),
            Self::Boomerang => crate::lang::tx("Bumerang"),
            Self::FireWand => crate::lang::tx("Ateş Asası"),
            Self::Whip => crate::lang::tx("Kırbaç"),
            Self::Trap => crate::lang::tx("Avcı Kapanı"),
            Self::Frost => crate::lang::tx("Don Halkası"),
            Self::Sword => crate::lang::tx("Kılıç Savurma"),
            Self::Quake => crate::lang::tx("Yer Sarsıntısı"),
            Self::Shield => crate::lang::tx("Kalkan Fırlatma"),
            Self::Lance => crate::lang::tx("Işık Mızrağı"),
            Self::Smite => crate::lang::tx("Güneş Sütunu"),
            Self::SpiritWolf => crate::lang::tx("Ruh Kurdu"),
            Self::BoneGuard => crate::lang::tx("Kemik Muhafız"),
            Self::SpiritLantern => crate::lang::tx("Ruh Feneri"),
            Self::RavenFlock => crate::lang::tx("Kuzgun Sürüsü"),
        }
    }

    pub fn desc(self) -> &'static str {
        match self {
            Self::MagicBolt => crate::lang::tx("En yakın düşmana sihirli mermi atar"),
            Self::Knife => crate::lang::tx("Baktığın yöne hızlı bıçaklar fırlatır"),
            Self::Aura => crate::lang::tx("Etrafındaki düşmanlara sürekli hasar verir"),
            Self::Orbit => crate::lang::tx("Etrafında dönen baltalar düşmanları biçer"),
            Self::Lightning => crate::lang::tx("Rastgele düşmanlara yıldırım düşürür"),
            Self::HolyWater => crate::lang::tx("Yanan kutsal su şişeleri atar"),
            Self::Boomerang => crate::lang::tx("Gidip geri dönen bumerang fırlatır"),
            Self::FireWand => crate::lang::tx("Değdiği yerde patlayan ateş topları atar"),
            Self::Whip => crate::lang::tx("Yanlara geniş kırbaç darbeleri vurur"),
            Self::Trap => crate::lang::tx("Yere kapan kurar; basanı ısırır ve tutar"),
            Self::Frost => crate::lang::tx("Etrafındakileri dondurup yavaşlatır"),
            Self::Sword => crate::lang::tx("Yakındaki düşmanlara geniş kılıç savurur"),
            Self::Quake => crate::lang::tx("Yeri yarıp ileri doğru sarsıntı gönderir"),
            Self::Shield => crate::lang::tx("Düşmandan düşmana seken kalkan fırlatır"),
            Self::Lance => crate::lang::tx("Bir hattaki herkesi delen ışık mızrağı"),
            Self::Smite => crate::lang::tx("En güçlü düşmanın üstüne güneş indirir"),
            Self::SpiritWolf => crate::lang::tx("Yanından ayrılmayan ruh kurdu düşmanları ısırır"),
            Self::BoneGuard => crate::lang::tx("Çevrende dizilen iskeletler yaklaşanı biçer"),
            Self::SpiritLantern => crate::lang::tx("Yere dikilen fener yakındakilere ruh ateşi atar"),
            Self::RavenFlock => crate::lang::tx("Hedefini kendi bulan kuzgunlar salar"),
        }
    }

    fn base(self) -> WStats {
        match self {
            Self::MagicBolt => WStats { damage: 10.0, cooldown: 0.85, amount: 1, pierce: 2, speed: 450.0, duration: 2.0, area: 1.0, knockback: 55.0, branch: 0 },
            Self::Knife => WStats { damage: 10.0, cooldown: 0.75, amount: 1, pierce: 2, speed: 650.0, duration: 1.5, area: 1.0, knockback: 60.0, branch: 0 },
            // Aura: cooldown = hasar tik aralığı, area = yarıçap çarpanı (taban 60px, en fazla 1.5 kat)
            Self::Aura => WStats { damage: 4.5, cooldown: 1.0, amount: 0, pierce: 0, speed: 0.0, duration: 0.0, area: 1.0, knockback: 40.0, branch: 0 },
            // Orbit: speed = dönüş hızı (rad/sn), cooldown = aynı düşmana tekrar vurma süresi
            Self::Orbit => WStats { damage: 19.0, cooldown: 0.5, amount: 2, pierce: 0, speed: 3.5, duration: 0.0, area: 1.0, knockback: 200.0, branch: 0 },
            // Yıldırım: amount = düşen yıldırım sayısı, area = çarpma yarıçapı çarpanı (taban 40px)
            Self::Lightning => WStats { damage: 16.0, cooldown: 2.2, amount: 2, pierce: 0, speed: 0.0, duration: 0.0, area: 1.0, knockback: 30.0, branch: 0 },
            // Kutsal Su: damage = 0.4 sn'de bir verilen hasar, duration = alanın ömrü, area = yarıçap (taban 55px)
            Self::HolyWater => WStats { damage: 4.0, cooldown: 4.2, amount: 1, pierce: 0, speed: 0.0, duration: 2.5, area: 1.0, knockback: 10.0, branch: 0 },
            // Bumerang: duration = gidiş-dönüş süresi; her düşmana gidişte ve dönüşte bir kez vurur
            Self::Boomerang => WStats { damage: 15.0, cooldown: 1.6, amount: 1, pierce: 999, speed: 380.0, duration: 1.4, area: 1.0, knockback: 80.0, branch: 0 },
            // Ateş Asası: area = patlama yarıçapı çarpanı (taban 45px), patlama hasarı bkz. SPLASH
            Self::FireWand => WStats { damage: 14.0, cooldown: 1.7, amount: 1, pierce: 1, speed: 300.0, duration: 2.2, area: 1.0, knockback: 60.0, branch: 0 },
            // Kırbaç: area = vuruş boyu çarpanı (taban 170x48px), amount 2 = arkaya da vurur
            Self::Whip => WStats { damage: 12.0, cooldown: 1.35, amount: 1, pierce: 0, speed: 0.0, duration: 0.0, area: 1.0, knockback: 140.0, branch: 0 },
            // Kapan: cooldown = yeni kapan süresi, duration = yerde kalma, area = ısırma yarıçapı
            Self::Trap => WStats { damage: 32.0, cooldown: 2.4, amount: 1, pierce: 0, speed: 0.0, duration: 8.0, area: 1.0, knockback: 60.0, branch: 0 },
            // Don: area = halka yarıçapı (taban 120px)
            Self::Frost => WStats { damage: 11.0, cooldown: 3.6, amount: 1, pierce: 0, speed: 0.0, duration: 0.0, area: 1.0, knockback: 35.0, branch: 0 },
            // Kılıç: area = menzil (taban 95px), amount 2 = arkaya da savurur
            Self::Sword => WStats { damage: 22.0, cooldown: 1.15, amount: 1, pierce: 0, speed: 0.0, duration: 0.0, area: 1.0, knockback: 160.0, branch: 0 },
            // Deprem: amount = yarık kolu sayısı
            Self::Quake => WStats { damage: 26.0, cooldown: 3.2, amount: 1, pierce: 0, speed: 0.0, duration: 0.0, area: 1.0, knockback: 120.0, branch: 0 },
            // Kalkan: pierce = sekme sayısı
            Self::Shield => WStats { damage: 20.0, cooldown: 2.0, amount: 1, pierce: 3, speed: 430.0, duration: 2.2, area: 1.0, knockback: 150.0, branch: 0 },
            Self::Lance => WStats { damage: 14.0, cooldown: 1.7, amount: 1, pierce: 4, speed: 500.0, duration: 1.2, area: 1.0, knockback: 60.0, branch: 0 },
            // Güneş Sütunu: amount = vurulan düşman sayısı
            Self::Smite => WStats { damage: 45.0, cooldown: 3.0, amount: 1, pierce: 0, speed: 0.0, duration: 0.0, area: 1.0, knockback: 20.0, branch: 0 },
            // Ruh Kurdu: amount = sürüdeki kurt, cooldown = iki ısırık arası
            Self::SpiritWolf => WStats { damage: 11.0, cooldown: 0.8, amount: 2, pierce: 0, speed: 0.0, duration: 0.0, area: 1.0, knockback: 90.0, branch: 0 },
            // Muhafız ve fener: duration = kalma süresi (fenerin mermisi speed ile uçar)
            Self::BoneGuard => WStats { damage: 17.0, cooldown: 7.0, amount: 2, pierce: 0, speed: 0.0, duration: 5.5, area: 1.0, knockback: 190.0, branch: 0 },
            Self::SpiritLantern => WStats { damage: 10.0, cooldown: 6.0, amount: 1, pierce: 2, speed: 380.0, duration: 6.0, area: 1.0, knockback: 45.0, branch: 0 },
            Self::RavenFlock => WStats { damage: 10.0, cooldown: 2.2, amount: 2, pierce: 2, speed: 340.0, duration: 2.2, area: 1.0, knockback: 50.0, branch: 0 },
        }
    }

    /// levels()[i] = seviye (i+2)'ye geçerken alınan bonuslar.
    pub fn levels(self) -> &'static [&'static [Bonus]] {
        use Bonus::*;
        match self {
            Self::MagicBolt => &[&[Amount(1)], &[Cooldown(0.15)], &[Damage(6.0)], &[Amount(1)], &[Damage(8.0)], &[Pierce(1)], &[Damage(10.0)]],
            Self::Knife => &[&[Amount(1)], &[Damage(5.0)], &[Amount(1)], &[Pierce(1)], &[Cooldown(0.1)], &[Amount(1)], &[Damage(5.0)]],
            Self::Aura => &[&[Area(0.2), Damage(1.0)], &[Cooldown(0.1), Damage(0.5)], &[Area(0.15), Damage(0.5)], &[Cooldown(0.1), Damage(1.0)], &[Area(0.15), Damage(0.5)], &[Cooldown(0.1), Damage(0.5)], &[Area(0.15), Damage(1.0)]],
            Self::Orbit => &[&[Amount(1)], &[Speed(0.3)], &[Damage(10.0)], &[Amount(1)], &[Area(0.25)], &[Speed(0.3)], &[Damage(10.0)]],
            Self::Lightning => &[&[Amount(1)], &[Damage(8.0)], &[Cooldown(0.3)], &[Amount(1)], &[Area(0.3)], &[Damage(10.0)], &[Damage(10.0)]],
            Self::HolyWater => &[&[Amount(1)], &[Area(0.2)], &[Damage(3.0)], &[Cooldown(0.5)], &[Amount(1)], &[Area(0.2)], &[Damage(4.0)]],
            Self::Boomerang => &[&[Damage(5.0)], &[Amount(1)], &[Speed(0.2)], &[Damage(8.0)], &[Amount(1)], &[Area(0.3)], &[Damage(10.0)]],
            Self::FireWand => &[&[Damage(6.0)], &[Amount(1)], &[Area(0.25)], &[Cooldown(0.25)], &[Damage(8.0)], &[Amount(1)], &[Area(0.25)]],
            Self::Whip => &[&[Amount(1)], &[Damage(5.0)], &[Area(0.15), Damage(3.0)], &[Damage(5.0)], &[Area(0.15)], &[Damage(5.0)], &[Cooldown(0.2)]],
            Self::Trap => &[&[Amount(1)], &[Damage(10.0)], &[Area(0.2)], &[Cooldown(0.3)], &[Damage(12.0)], &[Amount(1)], &[Damage(15.0)]],
            Self::Frost => &[&[Damage(5.0)], &[Area(0.15)], &[Cooldown(0.3)], &[Damage(6.0)], &[Cooldown(0.3)], &[Area(0.2)], &[Damage(8.0)]],
            Self::Sword => &[&[Damage(6.0)], &[Amount(1)], &[Area(0.15)], &[Cooldown(0.15)], &[Damage(8.0)], &[Area(0.15)], &[Damage(10.0)]],
            Self::Quake => &[&[Damage(8.0)], &[Area(0.2)], &[Amount(1)], &[Cooldown(0.3)], &[Damage(10.0)], &[Amount(1)], &[Damage(12.0)]],
            Self::Shield => &[&[Pierce(1)], &[Damage(6.0)], &[Amount(1)], &[Pierce(1)], &[Damage(8.0)], &[Cooldown(0.3)], &[Pierce(2)]],
            Self::Lance => &[&[Amount(1)], &[Damage(5.0)], &[Amount(1)], &[Pierce(2)], &[Damage(7.0)], &[Amount(1)], &[Damage(8.0)]],
            Self::Smite => &[&[Damage(12.0)], &[Amount(1)], &[Cooldown(0.3)], &[Damage(15.0)], &[Area(0.3)], &[Amount(1)], &[Damage(20.0)]],
            Self::SpiritWolf => &[&[Damage(4.0)], &[Amount(1)], &[Cooldown(0.1)], &[Damage(6.0)], &[Amount(1)], &[Cooldown(0.1)], &[Damage(8.0)]],
            Self::BoneGuard => &[&[Damage(6.0)], &[Amount(1)], &[Area(0.15)], &[Damage(8.0)], &[Cooldown(0.8)], &[Amount(1)], &[Damage(10.0)]],
            Self::SpiritLantern => &[&[Damage(4.0)], &[Pierce(1)], &[Amount(1)], &[Damage(5.0)], &[Area(0.2)], &[Cooldown(0.8)], &[Damage(8.0)]],
            Self::RavenFlock => &[&[Amount(1)], &[Damage(4.0)], &[Pierce(1)], &[Amount(1)], &[Cooldown(0.3)], &[Damage(6.0)], &[Amount(1)]],
        }
    }

    pub fn level_desc(self, next_level: u8) -> String {
        if next_level <= 1 {
            return self.desc().to_string();
        }
        self.levels()[(next_level - 2) as usize]
            .iter()
            .map(|b| b.describe())
            .collect::<Vec<_>>()
            .join(", ")
    }

    pub fn stats(self, level: u8, evolved: bool, p: &Stats) -> WStats {
        let mut s = self.base();
        let mut speed_mult = 1.0;
        for bonuses in self.levels().iter().take(level.saturating_sub(1) as usize) {
            for b in bonuses.iter() {
                match *b {
                    Bonus::Damage(v) => s.damage += v,
                    Bonus::Cooldown(v) => s.cooldown -= v,
                    Bonus::Amount(v) => s.amount += v,
                    Bonus::Pierce(v) => s.pierce += v,
                    Bonus::Area(v) => s.area += v,
                    Bonus::Speed(v) => speed_mult += v,
                }
            }
        }
        if evolved {
            // Evrim: belirgin şekilde güçlü bir sürüm
            s.damage *= 1.5;
            s.cooldown *= 0.8;
            s.area *= 1.2;
            s.pierce += 2;
            if s.amount > 0 {
                s.amount += 1;
            }
            speed_mult += 0.2;
        }
        s.speed *= speed_mult * (1.0 + p.speed);
        s.damage *= 1.0 + p.might;
        s.cooldown *= (1.0 - p.cooldown).max(0.1);
        s.area *= 1.0 + p.area;
        s.duration *= 1.0 + p.duration;
        if self == Self::HolyWater {
            s.duration *= 1.0 + 0.1 * p.faith;
        }
        if s.amount > 0 {
            s.amount += p.amount;
        }
        s
    }
}

/// Alan vuran silahların (hasar çarpanı, en büyük alan çarpanı). Kalabalığı tek vuruşta
/// eritiyorlardı; alan bonusları, dal ve evrim üst üste binince daireler ekranı kaplıyordu
fn area_balance(kind: WeaponKind) -> (f32, f32) {
    match kind {
        WeaponKind::Frost => (0.6, 1.5),
        WeaponKind::Lightning => (0.65, 1.5),
        WeaponKind::FireWand => (0.75, 1.5),
        WeaponKind::Quake | WeaponKind::HolyWater => (0.75, 1.6),
        WeaponKind::Smite | WeaponKind::Trap => (0.85, 1.6),
        _ => (1.0, f32::INFINITY),
    }
}

/// Silah evrimi: maksimum seviyedeki silah + bu pasif varken sandık açılınca dönüşür.
pub struct Evolution {
    pub weapon: WeaponKind,
    pub passive: PassiveKind,
    pub name: &'static str,
}

pub const EVOLUTIONS: [Evolution; 20] = [
    Evolution { weapon: WeaponKind::Knife, passive: PassiveKind::Crit, name: "Hançer Kasırgası" },
    Evolution { weapon: WeaponKind::Boomerang, passive: PassiveKind::Might, name: "Kan Hilali" },
    Evolution { weapon: WeaponKind::Whip, passive: PassiveKind::Lifesteal, name: "Kanlı Kamçı" },
    Evolution { weapon: WeaponKind::Trap, passive: PassiveKind::MoveSpeed, name: "Cehennem Kapanı" },
    Evolution { weapon: WeaponKind::MagicBolt, passive: PassiveKind::Amount, name: "Arkan Fırtına" },
    Evolution { weapon: WeaponKind::FireWand, passive: PassiveKind::Cooldown, name: "Cehennem Asası" },
    Evolution { weapon: WeaponKind::Lightning, passive: PassiveKind::Area, name: "Gök Gürültüsü" },
    Evolution { weapon: WeaponKind::Frost, passive: PassiveKind::Ward, name: "Mutlak Sıfır" },
    Evolution { weapon: WeaponKind::Orbit, passive: PassiveKind::Armor, name: "Ölüm Çarkı" },
    Evolution { weapon: WeaponKind::Sword, passive: PassiveKind::Thorns, name: "Yargı Kılıcı" },
    Evolution { weapon: WeaponKind::Quake, passive: PassiveKind::MaxHp, name: "Dünya Kıran" },
    Evolution { weapon: WeaponKind::Shield, passive: PassiveKind::Might, name: "Aegis" },
    Evolution { weapon: WeaponKind::Aura, passive: PassiveKind::Recovery, name: "Kutsal Ateş" },
    Evolution { weapon: WeaponKind::HolyWater, passive: PassiveKind::Faith, name: "Kutsal Sel" },
    Evolution { weapon: WeaponKind::Lance, passive: PassiveKind::Cooldown, name: "Şafak Mızrakları" },
    Evolution { weapon: WeaponKind::Smite, passive: PassiveKind::Luck, name: "Güneş Yargısı" },
    Evolution { weapon: WeaponKind::SpiritWolf, passive: PassiveKind::Summon, name: "Ay Sürüsü" },
    Evolution { weapon: WeaponKind::BoneGuard, passive: PassiveKind::MaxHp, name: "Ölümsüz Alay" },
    Evolution { weapon: WeaponKind::SpiritLantern, passive: PassiveKind::Cooldown, name: "Araf Feneri" },
    Evolution { weapon: WeaponKind::RavenFlock, passive: PassiveKind::Amount, name: "Kara Fırtına" },
];

impl WeaponSlot {
    pub fn stats(&self, p: &Stats) -> WStats {
        let mut s = self.kind.stats(self.level, self.evolved, p);
        crate::branches::apply(self.kind, self.branch, &mut s);
        // Sandıktan gelen kutsama
        match self.mark {
            Mark::None => {}
            Mark::Blessed => {
                s.damage *= 1.3;
                s.cooldown *= 0.9;
            }
        }
        let (damage, area_cap) = area_balance(self.kind);
        s.damage *= damage;
        s.area = s.area.min(area_cap);
        s
    }

    /// Ekranda gösterilecek ad (evrildiyse evrim adı)
    pub fn display_name(&self) -> &'static str {
        if self.evolved {
            EVOLUTIONS.iter().find(|e| e.weapon == self.kind).map(|e| crate::lang::tx(e.name)).unwrap_or(self.kind.name())
        } else {
            self.kind.name()
        }
    }
}

/// Bu envanterde evrime hazır bir silah varsa onu evirir ve evrimin adını döndürür.
pub fn try_evolve(inv: &mut Inventory) -> Option<&'static str> {
    for evo in &EVOLUTIONS {
        let has_passive = inv.passives.iter().any(|(k, _)| *k == evo.passive);
        if let Some(slot) = inv.weapons.iter_mut().find(|w| w.kind == evo.weapon) {
            if has_passive && !slot.evolved && slot.level >= WEAPON_MAX_LEVEL {
                slot.evolved = true;
                return Some(crate::lang::tx(evo.name));
            }
        }
    }
    None
}

#[derive(Component)]
pub struct Projectile {
    pub vel: Vec2,
    pub damage: f32,
    pub pierce: i32,
    pub life: f32,
    pub radius: f32,
    pub knockback: f32,
    pub hits: Vec<Entity>,
    /// Atan oyuncu ve silah (istatistik için)
    pub owner: u8,
    pub weapon: WeaponKind,
}

/// Bir oyuncunun hale görseli: dönen altın ışık yayları (bkz. rings.rs)
#[derive(Component)]
struct AuraVisual {
    owner: Entity,
}

/// Kısa süre parlayıp sönen görsel (yıldırım)
#[derive(Component)]
struct Flash {
    life: f32,
    max: f32,
}

/// Havada uçan kutsal su şişesi
#[derive(Component)]
struct Flask {
    from: Vec2,
    to: Vec2,
    t: f32,
    pool: HolyPool,
}

/// Şişenin uçuş süresi ve tepe yüksekliği
const FLASK_TIME: f32 = 0.5;
const FLASK_HEIGHT: f32 = 110.0;

/// Yerde yanan kutsal su
#[derive(Component, Clone, Copy)]
struct HolyPool {
    owner: u8,
    damage: f32,
    radius: f32,
    knock: f32,
    tick: f32,
    life: f32,
    max: f32,
}

const POOL_TICK: f32 = 0.4;

/// Her isabetten sonra en yakın vurulmamış düşmana dönen mermi (kalkan)
#[derive(Component)]
struct Bounce;

/// Sekmede sıradaki hedefin aranacağı uzaklık
const BOUNCE_RANGE: f32 = 260.0;

/// Değince patlayan mermi (yarıçap)
#[derive(Component)]
struct Explosive(f32);

/// Gidip dönen bumerang
#[derive(Component)]
struct Boomerang {
    owner: Entity,
    dir: Vec2,
    speed: f32,
    t: f32,
    total: f32,
    returning: bool,
}

#[derive(Component)]
struct OrbitBlade {
    owner: Entity,
    index: u32,
    /// (düşman, kalan bekleme) — aynı düşmana çok sık vurmamak için
    hits: Vec<(Entity, f32)>,
}

pub struct WeaponsPlugin;

impl Plugin for WeaponsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, |mut commands: Commands, server: Res<AssetServer>| {
                commands.insert_resource(WeaponArt {
                    dagger: Art::load(icons::KNIFE, &server),
                    axe: Art::load(icons::AXE, &server),
                    flask: Art::load(icons::HOLY_WATER, &server),
                });
            })
            .add_systems(Update, (boomerangs, move_projectiles).chain().in_set(GameSet::Movement))
            .add_systems(Update, (fire_weapons, aura, orbit, flasks, holy_pools, flashes).in_set(GameSet::Weapons))
            .add_systems(Update, projectile_hits.in_set(GameSet::Collision));
    }
}


/// Silah görselleri (simge sayfasından)
#[derive(Resource)]
struct WeaponArt {
    /// Ucu sağ üste (45°) bakan hançer
    dagger: Art,
    /// Balta (dönen silah)
    axe: Art,
    /// Kutsal su şişesi
    flask: Art,
}

/// `look` mermi görseli; `rot_offset` görsel sağa bakmıyorsa düzeltme açısı.
#[allow(clippy::too_many_arguments)]
pub fn spawn_projectile(
    commands: &mut Commands,
    pos: Vec2,
    dir: Vec2,
    w: &WStats,
    radius: f32,
    mut look: Sprite,
    rot_offset: f32,
    owner: u8,
    weapon: WeaponKind,
) -> Entity {
    // Kendi mermilerimiz biraz saydam: düşman mermisi aralarında seçilebilsin
    look.color = look.color.with_alpha(crate::fx::alpha() * 0.85);
    commands.spawn((
        Projectile {
            vel: dir * w.speed,
            damage: w.damage,
            pierce: w.pierce,
            life: w.duration,
            radius: radius * w.area,
            knockback: w.knockback,
            hits: Vec::new(),
            owner,
            weapon,
        },
        GameEntity,
        look,
        Transform::from_translation(pos.extend(8.0))
            .with_rotation(Quat::from_rotation_z(dir.to_angle() + rot_offset))
            .with_scale(Vec3::splat(w.area)),
    ))
    .id()
}

/// Mermi atan silahların zamanlayıcıları.
#[allow(clippy::too_many_arguments)]
fn fire_weapons(
    mut commands: Commands,
    time: Res<Time>,
    (art, strips, traps): (Res<WeaponArt>, Res<Strips>, Query<&arsenal::Trap>),
    mut players: Query<(Entity, &Player, &Transform, &Stats, &PlayerState, &mut Inventory), Without<Downed>>,
    enemies: Query<(&Transform, &Enemy), (Without<Player>, Without<crate::bosses::Untouchable>)>,
    fx: Res<crate::fx::FxArt>,
    (grid, view): (Res<EnemyGrid>, Res<crate::player::View>),
    glow: Res<crate::glow::Glow>,
    mut rng: ResMut<crate::rng::Rng>,
    mut dmg: MessageWriter<DamageMsg>,
    mut bursts: MessageWriter<crate::fx::BurstMsg>,
    mut sfx: MessageWriter<PlaySfx>,
) {
    let dt = time.delta_secs();
    for (player_entity, who, p, stats, state, mut inv) in &mut players {
    let pid = who.id;
    let ppos = p.translation.truncate();

    // Menzildeki düşmanlar, yakından uzağa (gerekirse bir kez hesaplanır)
    let mut targets: Option<Vec<Vec2>> = None;
    let mut nearest = |n: usize| -> Vec<Vec2> {
        let list = targets.get_or_insert_with(|| {
            let mut v: Vec<(f32, Vec2)> = enemies
                .iter()
                .map(|(t, _)| {
                    let ep = t.translation.truncate();
                    (ep.distance_squared(ppos), ep)
                })
                .filter(|(d, p)| *d < AIM_RANGE * AIM_RANGE && view.shows(*p))
                .collect();
            v.sort_by(|a, b| a.0.total_cmp(&b.0));
            v.into_iter().map(|(_, p)| p).collect()
        });
        list.iter().take(n).copied().collect()
    };

    for slot in inv.weapons.iter_mut() {
        if matches!(slot.kind, WeaponKind::Aura | WeaponKind::Orbit) || crate::summons::summons(slot.kind) {
            continue;
        }
        slot.timer -= dt;
        if slot.timer > 0.0 {
            continue;
        }
        let w = slot.stats(stats);
        slot.timer = w.cooldown;
        // Hedefi olmayan silah ateş etmez, ses de çıkarmaz
        let idle = matches!(
            slot.kind,
            WeaponKind::MagicBolt | WeaponKind::Lightning | WeaponKind::FireWand | WeaponKind::Sword | WeaponKind::Shield | WeaponKind::Lance | WeaponKind::Smite
        ) && nearest(1).is_empty();
        let sound = match slot.kind {
            WeaponKind::MagicBolt => Some(Sfx::Bolt),
            WeaponKind::Knife => Some(Sfx::Knife),
            WeaponKind::Lightning => Some(Sfx::Thunder),
            WeaponKind::HolyWater => Some(Sfx::Flask),
            WeaponKind::Boomerang => Some(Sfx::Boomerang),
            WeaponKind::FireWand => Some(Sfx::Fireball),
            WeaponKind::Whip => Some(Sfx::Whip),
            WeaponKind::Trap => Some(Sfx::Flask),
            WeaponKind::Frost => Some(Sfx::Orbit),
            WeaponKind::Sword => Some(Sfx::Whip),
            WeaponKind::Quake => Some(Sfx::Blast),
            WeaponKind::Shield => Some(Sfx::Boomerang),
            WeaponKind::Lance => Some(Sfx::Bolt),
            WeaponKind::Smite => Some(Sfx::Thunder),
            _ => None,
        };
        if let Some(s) = sound.filter(|_| !idle) {
            sfx.write(PlaySfx(s));
        }

        match slot.kind {
            WeaponKind::MagicBolt => {
                // Her mermi sıradaki en yakın düşmana: kalabalığa dağılarak vurur
                let targets = nearest(w.amount as usize);
                if targets.is_empty() {
                    slot.timer = 0.1; // hedef yoksa kısa süre sonra tekrar dene
                    continue;
                }
                for i in 0..w.amount as usize {
                    let target = targets[i % targets.len()];
                    let dir = (target - ppos).normalize_or(Vec2::X);
                    let ((bolt, _), anim) = fx.sprite(crate::fx::Fx::MagicBolt, 1.0);
                    let id = spawn_projectile(&mut commands, ppos, dir, &w, 10.0, bolt, 0.0, pid, WeaponKind::MagicBolt);
                    commands.entity(id).insert(anim);
                }
            }
            WeaponKind::Knife => {
                // En yakın düşmana nişan al; menzilde düşman yoksa baktığın yöne at
                let dir = nearest(1)
                    .first()
                    .map(|t| (*t - ppos).normalize_or(state.facing))
                    .unwrap_or(state.facing);
                let side = Vec2::new(-dir.y, dir.x);
                let n = w.amount as f32;
                for i in 0..w.amount {
                    let k = i as f32 - (n - 1.0) * 0.5;
                    // Yelpaze dalı: bıçaklar yan yana değil, açılarak saçılır
                    let (off, aim) = if w.branch == 1 {
                        (Vec2::ZERO, Vec2::from_angle(dir.to_angle() + k * 0.2))
                    } else {
                        (side * k * 10.0 - dir * (i as f32 * 6.0), dir)
                    };
                    // Hançerin ucu sol üste (135°) bakıyor; uçuş yönüne çevirmek için -135°
                    spawn_projectile(&mut commands, ppos + off, aim, &w, 12.0, art.dagger.sprite(48.0), -FRAC_PI_4, pid, WeaponKind::Knife);
                }
            }
            WeaponKind::Lightning => {
                let list = nearest(12);
                if list.is_empty() {
                    slot.timer = 0.2;
                    continue;
                }
                let radius = 40.0 * w.area;
                for _ in 0..w.amount {
                    let target = list[rng.index(list.len())];
                    let mut hits = Vec::new();
                    grid.query(target, radius, |o| {
                        if o.pos.distance_squared(target) < (radius + o.radius).powi(2) {
                            hits.push((o.entity, o.pos));
                        }
                    });
                    for (e, epos) in hits {
                        let knock = (epos - target).normalize_or_zero() * w.knockback;
                        dmg.write(DamageMsg { target: e, amount: w.damage, knock, by: pid, weapon: Some(WeaponKind::Lightning) });
                    }
                    // Gökten inen şimşek ve yerde yumuşak parlama
                    bursts.write(crate::fx::BurstMsg { fx: crate::fx::Fx::Lightning, pos: target, size: 150.0 * w.area });
                    commands.spawn((
                        Flash { life: 0.28, max: 0.28 },
                        GameEntity,
                        Sprite {
                            image: glow.soft.clone(),
                            color: Color::srgba(0.7, 0.85, 1.0, 0.75),
                            custom_size: Some(Vec2::splat(radius * 2.6)),
                            ..default()
                        },
                        Transform::from_translation(target.extend(9.4)),
                    ));
                }
            }
            WeaponKind::HolyWater => {
                let list = nearest(8);
                let r = 55.0 * w.area;
                for _ in 0..w.amount {
                    let spot = if list.is_empty() {
                        ppos + rng.unit_vec() * rng.range(60.0, 160.0)
                    } else {
                        list[rng.index(list.len())] + rng.unit_vec() * 20.0
                    };
                    // Şişe havaya atılır, kavis çizip düştüğü yerde alan açılır (bkz. flasks)
                    commands.spawn((
                        Flask {
                            from: ppos,
                            to: spot,
                            t: 0.0,
                            pool: HolyPool { owner: pid, damage: w.damage, radius: r, knock: w.knockback, tick: 0.0, life: w.duration, max: w.duration },
                        },
                        GameEntity,
                        Sprite { color: Color::WHITE.with_alpha(crate::fx::alpha().max(0.6)), ..art.flask.sprite(30.0) },
                        Transform::from_translation(ppos.extend(9.6)),
                    ));
                }
            }
            WeaponKind::Boomerang => {
                let aim = nearest(1).first().map(|t| (*t - ppos).normalize_or(state.facing)).unwrap_or(state.facing);
                let n = w.amount as f32;
                for i in 0..w.amount {
                    let dir = Vec2::from_angle(aim.to_angle() + (i as f32 - (n - 1.0) * 0.5) * 0.5);
                    let (look, anchor, anim) = strips.play(Strip::Boomerang, 1.7);
                    let id = spawn_projectile(&mut commands, ppos, dir, &w, 14.0, look, 0.0, pid, WeaponKind::Boomerang);
                    commands.entity(id).insert((
                        anchor,
                        anim,
                        Boomerang { owner: player_entity, dir, speed: w.speed, t: 0.0, total: w.duration, returning: false },
                    ));
                }
            }
            WeaponKind::FireWand => {
                let list = nearest(10);
                if list.is_empty() {
                    slot.timer = 0.2;
                    continue;
                }
                for _ in 0..w.amount {
                    let target = list[rng.index(list.len())];
                    let dir = (target - ppos).normalize_or(Vec2::X);
                    let ((ball, anchor), anim) = fx.sprite(crate::fx::Fx::Fireball, 1.4);
                    let id = spawn_projectile(&mut commands, ppos, dir, &w, 11.0, ball, 0.0, pid, WeaponKind::FireWand);
                    commands.entity(id).insert((anim, anchor, Explosive(45.0 * w.area)));
                }
            }
            WeaponKind::Whip => {
                let side = if state.facing.x >= 0.0 { 1.0 } else { -1.0 };
                let half = Vec2::new(85.0, 24.0) * w.area;
                for i in 0..w.amount {
                    // Önce baktığın yana, sonra arkana; üçüncüsü biraz yukarıda
                    let s = if i % 2 == 0 { side } else { -side };
                    let center = ppos + Vec2::new(s * (half.x - 10.0), 6.0 + (i / 2) as f32 * 22.0);
                    let mut hits = Vec::new();
                    grid.query(center, half.x + 20.0, |o| {
                        let d = (o.pos - center).abs();
                        if d.x < half.x + o.radius && d.y < half.y + o.radius {
                            hits.push(o.entity);
                        }
                    });
                    for e in hits {
                        dmg.write(DamageMsg { target: e, amount: w.damage, knock: Vec2::new(s, 0.0) * w.knockback, by: pid, weapon: Some(WeaponKind::Whip) });
                    }
                    // Deri kamçı: sap oyuncunun elinde, ucu vuruş yönünde şaklar
                    let (mut look, mut anchor, anim) = strips.play(Strip::Whip, 2.0 * w.area);
                    if s < 0.0 {
                        look.flip_x = true;
                        anchor.0.x = -anchor.0.x;
                    }
                    let hand = ppos + Vec2::new(s * 8.0, 2.0 + (i / 2) as f32 * 22.0);
                    commands.spawn((look, anchor, anim, GameEntity, Transform::from_translation(hand.extend(9.3))));
                }
            }
            WeaponKind::Trap => {
                let placed = traps.iter().filter(|t| t.owner == pid).count() as u32;
                let (count, damage_mult) = arsenal::trap_batch(w.amount, placed, w.branch == 1);
                let mut trap = w;
                trap.damage *= damage_mult;
                for i in 0..count {
                    let spot = if i == 0 { ppos } else { ppos + rng.unit_vec() * rng.range(45.0, 90.0) };
                    arsenal::place_trap(&mut commands, &strips, pid, spot + Vec2::new(0.0, -14.0), &trap);
                }
            }
            WeaponKind::Frost => {
                // Ek adet: biraz uzağa, en yakın düşmanın üstüne ikinci halka
                if nearest(1).first().is_none_or(|t| t.distance(ppos) > FROST_RADIUS * w.area * 2.5) {
                    slot.timer = 0.3;
                    continue;
                }
                let spots = nearest(12);
                for i in 0..w.amount {
                    let center = if i == 0 { ppos } else { spots[rng.index(spots.len())] };
                    arsenal::frost_nova(&mut commands, &strips, &grid, &mut dmg, pid, center, &w);
                }
            }
            WeaponKind::Sword => {
                let dir = nearest(1).first().map(|t| (*t - ppos).normalize_or(state.facing)).unwrap_or(state.facing);
                arsenal::sword_slash(&mut commands, &strips, &grid, &mut dmg, pid, ppos, dir, &w);
            }
            WeaponKind::Quake => {
                let dir = nearest(1).first().map(|t| (*t - ppos).normalize_or(state.facing)).unwrap_or(state.facing);
                arsenal::quake(&mut commands, pid, ppos, dir, &w);
            }
            WeaponKind::Shield => {
                let list = nearest(w.amount as usize);
                if list.is_empty() {
                    slot.timer = 0.2;
                    continue;
                }
                for i in 0..w.amount as usize {
                    let dir = (list[i % list.len()] - ppos).normalize_or(state.facing);
                    let dir = Vec2::from_angle(dir.to_angle() + (i / list.len()) as f32 * 0.6);
                    let (look, anchor, anim) = strips.play(Strip::Shield, 1.6);
                    let id = spawn_projectile(&mut commands, ppos, dir, &w, 15.0, look, 0.0, pid, WeaponKind::Shield);
                    commands.entity(id).insert((anchor, anim, Bounce));
                }
            }
            WeaponKind::Lance => {
                let Some(first) = nearest(1).first().copied() else {
                    slot.timer = 0.2;
                    continue;
                };
                let aim = (first - ppos).normalize_or(state.facing).to_angle();
                for i in 0..w.amount {
                    let dir = Vec2::from_angle(aim + i as f32 / w.amount as f32 * TAU);
                    let (look, anchor, anim) = strips.play(Strip::Lance, 2.0);
                    let id = spawn_projectile(&mut commands, ppos, dir, &w, 13.0, look, 0.0, pid, WeaponKind::Lance);
                    commands.entity(id).insert((anchor, anim));
                }
            }
            WeaponKind::Smite => {
                // En canlı (elit, boss) düşmanlar önce
                let mut list: Vec<(f32, Vec2)> = enemies
                    .iter()
                    .map(|(t, e)| (e.hp, t.translation.truncate()))
                    .filter(|(_, p)| p.distance_squared(ppos) < AIM_RANGE * AIM_RANGE * 0.45 && view.shows(*p))
                    .collect();
                if list.is_empty() {
                    slot.timer = 0.2;
                    continue;
                }
                list.sort_by(|a, b| b.0.total_cmp(&a.0));
                for i in 0..w.amount as usize {
                    arsenal::smite(&mut commands, &strips, &grid, &mut dmg, pid, list[i % list.len()].1, &w);
                }
            }
            _ => {}
        }
    }
}
}

fn move_projectiles(
    mut commands: Commands,
    time: Res<Time>,
    mut q: Query<(Entity, &mut Transform, &mut Projectile)>,
) {
    let dt = time.delta_secs();
    for (e, mut t, mut p) in &mut q {
        t.translation += (p.vel * dt).extend(0.0);
        p.life -= dt;
        if p.life <= 0.0 {
            commands.entity(e).despawn();
        }
    }
}

fn projectile_hits(
    mut commands: Commands,
    grid: Res<EnemyGrid>,
    mut dmg: MessageWriter<DamageMsg>,
    mut bursts: MessageWriter<crate::fx::BurstMsg>,
    mut q: Query<(Entity, &Transform, &mut Projectile, Option<&Explosive>, Has<Bounce>)>,
    mut sfx: MessageWriter<PlaySfx>,
) {
    for (e, t, mut p, explosive, bounces) in &mut q {
        if p.pierce <= 0 {
            continue;
        }
        let pos = t.translation.truncate();
        let mut hit_now: Vec<(Entity, Vec2)> = Vec::new();
        grid.query(pos, p.radius, |o| {
            if o.pos.distance_squared(pos) < (o.radius + p.radius).powi(2) && !p.hits.contains(&o.entity) {
                hit_now.push((o.entity, o.pos));
            }
        });
        // Kalkan kare başına tek düşmana vurur, sonra sıradakine döner
        if bounces {
            hit_now.truncate(1);
        }
        for (target, tpos) in hit_now {
            if p.pierce <= 0 {
                break;
            }
            p.hits.push(target);
            p.pierce -= 1;
            let knock = (tpos - pos).normalize_or(p.vel.normalize_or_zero()) * p.knockback;
            dmg.write(DamageMsg { target, amount: p.damage, knock, by: p.owner, weapon: Some(p.weapon) });
            bursts.write(crate::fx::BurstMsg { fx: crate::fx::Fx::Spark, pos: tpos, size: 26.0 });
            // Ateş topu: çevresine de vurur
            if let Some(Explosive(r)) = explosive {
                let r = *r;
                let mut around = Vec::new();
                grid.query(tpos, r, |o| {
                    if o.entity != target && o.pos.distance_squared(tpos) < (r + o.radius).powi(2) {
                        around.push((o.entity, o.pos));
                    }
                });
                for (other, opos) in around {
                    let k = (opos - tpos).normalize_or_zero() * p.knockback;
                    dmg.write(DamageMsg { target: other, amount: p.damage * SPLASH, knock: k, by: p.owner, weapon: Some(p.weapon) });
                }
                bursts.write(crate::fx::BurstMsg { fx: crate::fx::Fx::BlastFire, pos: tpos, size: r * 2.0 });
                sfx.write(PlaySfx(Sfx::Blast));
            }
            if bounces {
                let mut next: Option<(f32, Vec2)> = None;
                grid.query(tpos, BOUNCE_RANGE, |o| {
                    let d = o.pos.distance_squared(tpos);
                    if d < BOUNCE_RANGE * BOUNCE_RANGE && !p.hits.contains(&o.entity) && next.is_none_or(|n| d < n.0) {
                        next = Some((d, o.pos));
                    }
                });
                if let Some((_, to)) = next {
                    let speed = p.vel.length();
                    p.vel = (to - pos).normalize_or_zero() * speed;
                }
            }
        }
        if p.pierce <= 0 {
            commands.entity(e).despawn();
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn aura(
    mut commands: Commands,
    time: Res<Time>,
    grid: Res<EnemyGrid>,
    art: Res<crate::rings::RingArt>,
    mut dmg: MessageWriter<DamageMsg>,
    clock: Res<crate::RunClock>,
    mut players: Query<(Entity, &Player, &Transform, &Stats, &Inventory, &mut PlayerState, Has<Downed>)>,
    mut visuals: Query<(Entity, &AuraVisual, &mut Transform, &mut Sprite), Without<Player>>,
) {
    for (owner, who, p, stats, inv, mut state, down) in &mut players {
        let slot = inv.weapons.iter().find(|w| w.kind == WeaponKind::Aura);
        let visual = visuals.iter_mut().find(|(_, v, ..)| v.owner == owner);
        let (Some(slot), false) = (slot, down) else {
            // Silah yoksa ya da oyuncu düştüyse görseli kaldır
            if let Some((e, ..)) = visual {
                commands.entity(e).despawn();
            }
            continue;
        };
        let ppos = p.translation.truncate();
        let w = slot.stats(stats);
        // Alan statı haleyi en fazla %50 büyütür (ekranı kaplamasın); dal bunun üstüne biner
        let reach = match w.branch {
            1 => 1.4,
            2 => 0.85,
            _ => 1.0,
        };
        let radius = 60.0 * w.area.min(1.5) * reach;

        // Animasyon: yaylar döner, vuruş anında parlayıp hafifçe genişler
        state.aura_pulse = (state.aura_pulse - time.delta_secs() * 3.0).max(0.0);
        let pulse = state.aura_pulse;
        let mut ring = art.aura.sprite(radius * (1.0 + pulse * 0.06), clock.elapsed);
        ring.color = Color::WHITE.with_alpha((0.65 + pulse * 0.35) * crate::fx::alpha());
        match visual {
            Some((_, _, mut t, mut sprite)) => {
                t.translation = ppos.extend(1.0);
                *sprite = ring;
            }
            None => {
                commands.spawn((
                    AuraVisual { owner },
                    GameEntity,
                    ring,
                    Transform::from_translation(ppos.extend(1.0)),
                ));
            }
        }

        state.aura_timer -= time.delta_secs();
        if state.aura_timer > 0.0 {
            continue;
        }
        state.aura_timer = w.cooldown;
        state.aura_pulse = 1.0;
        grid.query(ppos, radius, |o| {
            if o.pos.distance_squared(ppos) < (radius + o.radius).powi(2) {
                let knock = (o.pos - ppos).normalize_or_zero() * w.knockback;
                dmg.write(DamageMsg { target: o.entity, amount: w.damage, knock, by: who.id, weapon: Some(WeaponKind::Aura) });
            }
        });
    }
}

#[allow(clippy::too_many_arguments)]
fn orbit(
    mut commands: Commands,
    time: Res<Time>,
    grid: Res<EnemyGrid>,
    art: Res<WeaponArt>,
    mut dmg: MessageWriter<DamageMsg>,
    mut players: Query<(Entity, &Player, &Transform, &Stats, &Inventory, &mut PlayerState, Has<Downed>)>,
    mut blades: Query<(Entity, &mut Transform, &mut OrbitBlade), Without<Player>>,
    mut sfx: MessageWriter<PlaySfx>,
) {
    let dt = time.delta_secs();
    for (owner, who, p, stats, inv, mut state, down) in &mut players {
        let slot = inv.weapons.iter().find(|w| w.kind == WeaponKind::Orbit);
        let w = slot.map(|s| s.stats(stats));
        let amount = if down { 0 } else { w.map(|w| w.amount).unwrap_or(0) };
        let ppos = p.translation.truncate();

        // Adet değiştiyse (ya da silah yoksa / oyuncu düştüyse) baltaları yeniden oluştur
        if state.orbit_spawned != amount {
            for (e, _, b) in &blades {
                if b.owner == owner {
                    commands.entity(e).despawn();
                }
            }
            for index in 0..amount {
                commands.spawn((
                    OrbitBlade { owner, index, hits: Vec::new() },
                    GameEntity,
                    Sprite { color: Color::WHITE.with_alpha(crate::fx::alpha()), ..art.axe.sprite(32.0) },
                    Transform::from_translation(ppos.extend(9.0)),
                ));
            }
            state.orbit_spawned = amount;
            if amount > 0 {
                sfx.write(PlaySfx(Sfx::Orbit));
            }
            continue;
        }
        let Some(w) = w else { continue };
        if amount == 0 {
            continue;
        }

        state.orbit_angle = (state.orbit_angle + w.speed * dt) % TAU;
        // Dallar: geniş çember uzakta, öğütücü dibinde döner
        let orbit_r = 75.0 * w.area
            * match w.branch {
                1 => 1.55,
                2 => 0.72,
                _ => 1.0,
            };
        let blade_r = 10.0 * w.area;
        for (_, mut t, mut blade) in &mut blades {
            if blade.owner != owner {
                continue;
            }
            let a = state.orbit_angle + blade.index as f32 / w.amount as f32 * TAU;
            let pos = ppos + Vec2::from_angle(a) * orbit_r;
            t.translation = pos.extend(9.0);
            t.rotation = Quat::from_rotation_z(a * 2.0);
            t.scale = Vec3::splat(w.area);

            blade.hits.retain_mut(|(_, cd)| {
                *cd -= dt;
                *cd > 0.0
            });
            let mut new_hits = Vec::new();
            grid.query(pos, blade_r, |o| {
                if o.pos.distance_squared(pos) < (o.radius + blade_r).powi(2)
                    && !blade.hits.iter().any(|(e, _)| *e == o.entity)
                {
                    new_hits.push((o.entity, o.pos));
                }
            });
            for (target, tpos) in new_hits {
                blade.hits.push((target, w.cooldown));
                let knock = (tpos - ppos).normalize_or_zero() * w.knockback;
                dmg.write(DamageMsg { target, amount: w.damage, knock, by: who.id, weapon: Some(WeaponKind::Orbit) });
            }
        }
    }
}

/// Bumerang: önce yavaşlayarak uzaklaşır, sonra sahibine geri döner (dönüşte yeniden vurabilir).
fn boomerangs(
    mut commands: Commands,
    time: Res<Time>,
    owners: Query<&Transform, With<Player>>,
    mut q: Query<(Entity, &mut Boomerang, &mut Projectile, &Transform), Without<Player>>,
) {
    let dt = time.delta_secs();
    for (e, mut b, mut p, t) in &mut q {
        b.t += dt;
        p.life = 5.0;
        let half = b.total * 0.5;
        if b.t < half {
            p.vel = b.dir * b.speed * (1.0 - b.t / half).max(0.15);
            continue;
        }
        if !b.returning {
            b.returning = true;
            p.hits.clear();
        }
        let Ok(ot) = owners.get(b.owner) else {
            commands.entity(e).despawn();
            continue;
        };
        let to = ot.translation.truncate() - t.translation.truncate();
        if to.length() < 24.0 || b.t > b.total * 3.0 {
            commands.entity(e).despawn();
            continue;
        }
        let k = ((b.t - half) / half).min(1.0);
        p.vel = to.normalize_or_zero() * b.speed * (0.3 + k * 0.9);
    }
}

/// Kutsal su alanları: belirir, 0.4 sn'de bir içindekilere vurur, sonra söner.
fn holy_pools(
    mut commands: Commands,
    time: Res<Time>,
    grid: Res<EnemyGrid>,
    mut dmg: MessageWriter<DamageMsg>,
    mut q: Query<(Entity, &mut HolyPool, &Transform, &mut Sprite)>,
) {
    let dt = time.delta_secs();
    for (e, mut pool, t, mut sprite) in &mut q {
        pool.life -= dt;
        if pool.life <= 0.0 {
            commands.entity(e).despawn();
            continue;
        }
        let born = ((pool.max - pool.life) / 0.2).min(1.0);
        let dying = (pool.life / 0.5).min(1.0);
        sprite.color = Color::WHITE.with_alpha(0.85 * born * dying * crate::fx::alpha());
        pool.tick -= dt;
        if pool.tick > 0.0 {
            continue;
        }
        pool.tick = POOL_TICK;
        let pos = t.translation.truncate();
        let r = pool.radius;
        grid.query(pos, r, |o| {
            if o.pos.distance_squared(pos) < (r + o.radius).powi(2) {
                let knock = (o.pos - pos).normalize_or_zero() * pool.knock;
                dmg.write(DamageMsg { target: o.entity, amount: pool.damage, knock, by: pool.owner, weapon: Some(WeaponKind::HolyWater) });
            }
        });
    }
}

/// Yıldırım ışınları: hızla söner.
fn flashes(mut commands: Commands, time: Res<Time>, mut q: Query<(Entity, &mut Flash, &mut Sprite)>) {
    for (e, mut f, mut sprite) in &mut q {
        f.life -= time.delta_secs();
        if f.life <= 0.0 {
            commands.entity(e).despawn();
            continue;
        }
        let a = sprite.color.alpha();
        sprite.color.set_alpha(a.min(f.life / f.max * crate::fx::alpha()));
    }
}

/// Kutsal su şişeleri: kavis çizerek uçar, dönerek düşer; düştüğü yerde sıçrar ve alan açılır.
fn flasks(
    mut commands: Commands,
    time: Res<Time>,
    strips: Res<Strips>,
    mut bursts: MessageWriter<crate::fx::BurstMsg>,
    mut puffs: MessageWriter<crate::vfx::SpawnPuff>,
    mut q: Query<(Entity, &mut Flask, &mut Transform)>,
) {
    let dt = time.delta_secs();
    for (e, mut f, mut t) in &mut q {
        f.t += dt;
        let k = (f.t / FLASK_TIME).min(1.0);
        let ground = f.from.lerp(f.to, k);
        let lift = (k * std::f32::consts::PI).sin() * FLASK_HEIGHT;
        t.translation.x = ground.x;
        t.translation.y = ground.y + lift;
        t.rotate_z(-9.0 * dt);
        if k < 1.0 {
            continue;
        }
        commands.entity(e).despawn();
        let pool = f.pool;
        bursts.write(crate::fx::BurstMsg { fx: crate::fx::Fx::Spark, pos: f.to, size: 48.0 });
        puffs.write(crate::vfx::SpawnPuff { pos: f.to, size: pool.radius * 1.2 });
        // 64px karede su yarıçapı ~30px
        let (mut look, anchor, anim) = strips.play(Strip::Pool, pool.radius / 30.0);
        look.color.set_alpha(0.0);
        commands.spawn((pool, GameEntity, look, anchor, anim, Transform::from_translation(f.to.extend(0.8))));
    }
}
