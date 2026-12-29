//! Dil desteği: Türkçe / English.
//!
//! Seçili dil kayıttan okunur ve genel bir bayrakta tutulur; böylece her yerde
//! `t("Türkçe", "English")` ile doğru metin seçilebilir (kaynak gerekmez).
//! Dil değişince ekranlar zaten yeniden çizildiği için yeni dil hemen görünür.

use std::sync::atomic::{AtomicU8, Ordering};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    Tr,
    En,
}

static CURRENT: AtomicU8 = AtomicU8::new(0);

impl Lang {
    pub fn id(self) -> &'static str {
        match self {
            Lang::Tr => "tr",
            Lang::En => "en",
        }
    }

    pub fn from_id(s: &str) -> Self {
        if s == "en" { Lang::En } else { Lang::Tr }
    }

    /// Dilin kendi dilindeki adı (ayarlarda gösterilir)
    pub fn name(self) -> &'static str {
        match self {
            Lang::Tr => "Türkçe",
            Lang::En => "English",
        }
    }

    pub fn toggle(self) -> Self {
        match self {
            Lang::Tr => Lang::En,
            Lang::En => Lang::Tr,
        }
    }
}

pub fn set(lang: Lang) {
    CURRENT.store(if lang == Lang::En { 1 } else { 0 }, Ordering::Relaxed);
}

pub fn current() -> Lang {
    if CURRENT.load(Ordering::Relaxed) == 1 { Lang::En } else { Lang::Tr }
}

pub fn en() -> bool {
    current() == Lang::En
}

/// Seçili dile göre metin: `t("Oyna", "Play")`
pub fn t(tr: &'static str, en: &'static str) -> &'static str {
    if self::en() { en } else { tr }
}

/// Seçili dilin kurallarıyla büyük harf: Türkçede i → İ ("Rahip" → "RAHİP")
pub fn upper(s: &str) -> String {
    if en() { s.to_uppercase() } else { s.replace('i', "İ").to_uppercase() }
}

/// Oyun verilerindeki (bölüm, kahraman, eşya, düşman, güçlendirme...) Türkçe metnin
/// İngilizcesi. Türkçe seçiliyse ya da karşılığı yoksa metnin kendisi döner.
pub fn tx(s: &'static str) -> &'static str {
    if !en() {
        return s;
    }
    match s {
        // Bölümler
        "Lanetli Orman" => "Cursed Forest",
        "Ay ışığında kımıldayan ağaçlar... Vampir Lordu bekliyor." => "Trees stir in the moonlight... the Vampire Lord awaits.",
        "Sessiz Mezarlık" => "Silent Graveyard",
        "Mezar taşlarının arasında ölüler uyanıyor. Liç Kral hükmediyor." => "The dead rise between the gravestones. The Lich King rules.",
        "Kızıl Zindan" => "Crimson Dungeon",
        "Yerin altında iblisler fısıldıyor. Ejderha uyanmak üzere." => "Demons whisper below the earth. The dragon is about to wake.",
        // Kahramanlar
        "Avcı" => "Hunter",
        "Çevik nişancı: bıçak, bumerang, kırbaç ve kapan. +%10 hız, +20 can. Her seviyede +%0.8 kritik şansı" => "Agile marksman: knives, boomerang, whip and traps. +10% speed, +20 HP. +0.8% crit chance per level",
        "Büyücü" => "Mage",
        "Kırılgan ama güçlü: sihirli ok, ateş, yıldırım ve buz. -%10 bekleme, -10 can. 6. seviyede +1 mermi, her seviyede +%1.5 hasar (en fazla %25)" => "Fragile but strong: bolts, fire, lightning and frost. -10% cooldown, -10 HP. +1 projectile at level 6, +1.5% damage per level (max 25%)",
        "Şövalye" => "Knight",
        "Ağır zırhlı: balta, kılıç, kalkan ve deprem. +2 zırh, +10 can, -%10 hız. Her seviyede +3 can, her 9 seviyede +1 zırh" => "Heavily armored: axes, sword, shield and quake. +2 armor, +10 HP, -10% speed. +3 HP per level, +1 armor every 9 levels",
        "Rahip" => "Priest",
        "Hale ve kutsal suyla başlar; ışık mızrağı ve güneş sütunu. Şifa Alanı: yanında duran herkes iyileşir. Her seviyede +%0.8 alan" => "Starts with Aura and Holy Water; light lances and sun pillars. Healing Field: everyone nearby heals. +0.8% area per level",
        "Çağırıcı" => "Summoner",
        "Kendisi vurmaz, çağırdıkları vurur: ruh kurdu, kemik muhafız, ruh feneri, kuzgunlar. +10 can. Her seviyede +%1.2 yaratık hasarı, 7. seviyede +1 yaratık" => "Never strikes, her spirits do: wolves, bone guards, lanterns and ravens. +10 HP. +1.2% minion damage per level, +1 minion at level 7",
        // Pasif eşyalar
        "Güç Yüzüğü" => "Ring of Might",
        "Büyüteç Kristali" => "Lens Crystal",
        "Kum Saati" => "Hourglass",
        "Kanatlı Çizme" => "Winged Boots",
        "Mıknatıs Taşı" => "Lodestone",
        "Kalp Kristali" => "Heart Crystal",
        "Kalkan Tılsımı" => "Shield Charm",
        "Yaşam Otu" => "Lifeherb",
        "İkiz Ayna" => "Twin Mirror",
        "Vampir Dişi" => "Vampire Fang",
        "Şans Tılsımı" => "Lucky Charm",
        "+%15 şans (4. seçenek daha sık çıkar)" => "+15% luck (a 4th choice appears more often)",
        "+%10 hasar" => "+10% damage",
        "+%10 saldırı alanı" => "+10% attack area",
        "-%8 bekleme süresi" => "-8% cooldown",
        "+%10 hareket hızı" => "+10% move speed",
        "+%30 toplama yarıçapı" => "+30% pickup radius",
        "+20 maksimum can" => "+20 max HP",
        "+1 zırh" => "+1 armor",
        "+1 mermi (tüm silahlar)" => "+1 projectile (all weapons)",
        // Uyum / çatışma
        "Genişleyen Yansıma" => "Spreading Reflection",
        "+%6 alan" => "+6% area",
        "Avcı İçgüdüsü" => "Hunter's Instinct",
        "+%5 hız, +%15 mıknatıs" => "+5% speed, +15% magnet",
        "Canlılık" => "Vitality",
        "+10 can, +0.1 iyileşme" => "+10 HP, +0.1 recovery",
        "Öfke ve Temkin" => "Rage and Caution",
        "-%6 hasar" => "-6% damage",
        "Ağır Gövde" => "Heavy Body",
        "-%6 hız" => "-6% speed",
        "Dağınık Odak" => "Scattered Focus",
        "+%5 bekleme (yavaşlar)" => "+5% cooldown (slower)",
        // Silahlar ve evrimler
        "Sihirli Ok" => "Magic Bolt",
        "Fırlatma Bıçağı" => "Throwing Knife",
        "Kutsal Hale" => "Holy Aura",
        "Dönen Baltalar" => "Spinning Axes",
        "En yakın düşmana sihirli mermi atar" => "Fires a magic bolt at the nearest enemy",
        "Baktığın yöne hızlı bıçaklar fırlatır" => "Throws fast knives where you face",
        "Etrafındaki düşmanlara sürekli hasar verir" => "Constantly damages enemies around you",
        "Etrafında dönen baltalar düşmanları biçer" => "Axes circle you and cut down enemies",
        "Arkan Fırtına" => "Arcane Storm",
        "Hançer Kasırgası" => "Dagger Tempest",
        "Kutsal Ateş" => "Holy Fire",
        "Ölüm Çarkı" => "Wheel of Death",
        "Yıldırım Asası" => "Lightning Staff",
        "Kutsal Su" => "Holy Water",
        "Bumerang" => "Boomerang",
        "Ateş Asası" => "Fire Wand",
        "Kırbaç" => "Whip",
        "Değdiği yerde patlayan ateş topları atar" => "Throws fireballs that explode on impact",
        "Yanlara geniş kırbaç darbeleri vurur" => "Lashes wide strikes to the sides",
        "Cehennem Asası" => "Hellfire Staff",
        "Kanlı Kamçı" => "Bloody Lash",
        "Rastgele düşmanlara yıldırım düşürür" => "Strikes random enemies with lightning",
        "Yanan kutsal su şişeleri atar" => "Throws flasks that leave burning holy pools",
        "Gidip geri dönen bumerang fırlatır" => "Throws a boomerang that flies out and returns",
        "Gök Gürültüsü" => "Thunderstorm",
        "Kutsal Sel" => "Holy Flood",
        "Kan Hilali" => "Blood Crescent",
        // Kahramana özel yetenekler
        "Keskin Göz" => "Keen Eye",
        "Mana Kalkanı" => "Mana Ward",
        "Diken Zırh" => "Thorned Mail",
        "İnanç" => "Faith",
        "+0.2 can/sn yenilenme" => "+0.2 HP/s regen",
        "Her öldürme +0.3 can (saniyede sınırlı)" => "Each kill heals 0.3 HP (capped per second)",
        "+%7 kritik şansı (kritik 2 kat vurur)" => "+7% crit chance (crits hit twice as hard)",
        "Bir darbeyi yutar; daha sık yenilenir" => "Absorbs one hit; recharges faster",
        "Sana değen düşman hasar alır" => "Enemies touching you take damage",
        "+%15 şifa, kutsal su daha uzun yanar" => "+15% healing, holy water burns longer",
        "Ölümcül Hassasiyet" => "Deadly Precision",
        "+%3 kritik şansı" => "+3% crit chance",
        "Demir Diken" => "Iron Thorns",
        "+4 diken hasarı" => "+4 thorn damage",
        "Hızlı Mühür" => "Quick Seal",
        "Kalkan 0.5 sn erken yenilenir" => "Ward recharges 0.5s sooner",
        "İlahi Talih" => "Divine Fortune",
        "+%5 alan" => "+5% area",
        "Ağır Uyku" => "Heavy Slumber",
        "-%5 hız" => "-5% speed",
        // Kahramana özel silahlar
        "Avcı Kapanı" => "Hunter's Trap",
        "Don Halkası" => "Frost Ring",
        "Kılıç Savurma" => "Sword Sweep",
        "Yer Sarsıntısı" => "Earthquake",
        "Kalkan Fırlatma" => "Shield Throw",
        "Işık Mızrağı" => "Light Lance",
        "Güneş Sütunu" => "Sun Pillar",
        "Yere kapan kurar; basanı ısırır ve tutar" => "Sets traps that bite and hold",
        "Etrafındakileri dondurup yavaşlatır" => "Freezes and slows enemies around you",
        "Yakındaki düşmanlara geniş kılıç savurur" => "Swings a wide blade at nearby foes",
        "Yeri yarıp ileri doğru sarsıntı gönderir" => "Splits the ground in a line ahead",
        "Düşmandan düşmana seken kalkan fırlatır" => "Throws a shield that bounces between foes",
        "Bir hattaki herkesi delen ışık mızrağı" => "A lance of light that pierces a line",
        "En güçlü düşmanın üstüne güneş indirir" => "Calls the sun down on the strongest foe",
        "Cehennem Kapanı" => "Hell Jaws",
        "Mutlak Sıfır" => "Absolute Zero",
        "Yargı Kılıcı" => "Blade of Judgement",
        "Dünya Kıran" => "World Breaker",
        "Aegis" => "Aegis",
        "Şafak Mızrakları" => "Dawn Lances",
        "Güneş Yargısı" => "Solar Judgement",
        "Ruh Kurdu" => "Spirit Wolf",
        "Kemik Muhafız" => "Bone Guard",
        "Ruh Feneri" => "Spirit Lantern",
        "Kuzgun Sürüsü" => "Raven Flock",
        "Yanından ayrılmayan ruh kurdu düşmanları ısırır" => "A spirit wolf that never leaves you bites nearby foes",
        "Çevrende dizilen iskeletler yaklaşanı biçer" => "Skeletons form up around you and cut down whoever comes close",
        "Yere dikilen fener yakındakilere ruh ateşi atar" => "A planted lantern hurls spirit fire at nearby foes",
        "Hedefini kendi bulan kuzgunlar salar" => "Releases ravens that hunt down their own targets",
        "Ay Sürüsü" => "Moon Pack",
        "Ölümsüz Alay" => "Deathless Legion",
        "Araf Feneri" => "Lantern of Limbo",
        "Kara Fırtına" => "Black Tempest",
        "Çağrı Tılsımı" => "Calling Charm",
        "+%12 yaratık hasarı, daha uzun kalırlar" => "+12% minion damage, they stay longer",
        "Ruh Bağı" => "Spirit Bond",
        "+%4 yaratık hasarı" => "+4% minion damage",
        // Düşmanlar
        "Yarasa" => "Bat",
        "Zombi" => "Zombie",
        "İskelet" => "Skeleton",
        "Kurt" => "Wolf",
        "Hayalet" => "Ghost",
        "İmp" => "Imp",
        "Örümcek" => "Spider",
        "Ogre" => "Ogre",
        "Ruh Biçen" => "Soul Reaper",
        "Vampir Kontu" => "Vampire Count",
        "Yaban Domuzu" => "Wild Boar",
        "Şişkin Ceset" => "Bloated Corpse",
        "Kan Balçığı" => "Blood Slime",
        "Balçık Damlası" => "Slimeling",
        "Bataklık Cadısı" => "Bog Witch",
        "Gölge" => "Shade",
        "Haydut Okçu" => "Bandit Archer",
        "Nekromant" => "Necromancer",
        "Ateş İblisi" => "Fire Imp",
        "Kurt Adam" => "Werewolf",
        "İblis" => "Demon",
        "Vampir Lordu" => "Vampire Lord",
        "Liç Kral" => "Lich King",
        "Kızıl Ejderha" => "Crimson Dragon",
        "Ork Savaş Ağası" => "Orc Warlord",
        "Kemik Kral" => "Bone King",
        "İblis Lordu" => "Demon Lord",
        "Örümcek Ana" => "Broodmother",
        "Taş Golem" => "Stone Golem",
        "Kadim Kök" => "Ancient Root",
        "Kuzgun Kraliçe" => "Raven Queen",
        "Ay Geyiği" => "Moon Stag",
        "Başsız Süvari" => "Headless Rider",
        "Dikişli Dev" => "Patchwork Giant",
        "Ağıt Kraliçesi" => "Wailing Queen",
        "Minotor" => "Minotaur",
        "Göz Tiranı" => "Gaze Tyrant",
        "Lav Solucanı" => "Lava Worm",
        "Mimik Kral" => "Mimic King",
        // Güçlendirmeler
        "Güç" => "Might",
        "+%5 hasar" => "+5% damage",
        "Zırh" => "Armor",
        "Gelen hasar -1" => "Incoming damage -1",
        "Maks. Can" => "Max HP",
        "+%10 maksimum can" => "+10% max HP",
        "İyileşme" => "Recovery",
        "+0.1 can/sn" => "+0.1 HP/s",
        "Bekleme" => "Cooldown",
        "Silahlar %2.5 daha hızlı" => "Weapons 2.5% faster",
        "Alan" => "Area",
        "+%5 saldırı alanı" => "+5% attack area",
        "Mermi Hızı" => "Shot Speed",
        "Mermiler %10 daha hızlı" => "Projectiles 10% faster",
        "Süre" => "Duration",
        "Silah etkileri %15 daha uzun" => "Weapon effects last 15% longer",
        "Miktar" => "Amount",
        "Tüm silahlara +1 mermi" => "+1 projectile for all weapons",
        "Hareket Hızı" => "Move Speed",
        "+%5 hareket hızı" => "+5% move speed",
        "Mıknatıs" => "Magnet",
        "+%25 toplama yarıçapı" => "+25% pickup radius",
        "Şans" => "Luck",
        "+%10 şans (4. seçenek ihtimali)" => "+10% luck (chance of a 4th choice)",
        "Gelişim" => "Growth",
        "+%3 tecrübe" => "+3% experience",
        "Açgözlülük" => "Greed",
        "+%10 altın" => "+10% gold",
        "Lanet" => "Curse",
        "Düşmanlar %10 güçlü ve kalabalık, ama +%10 altın" => "Enemies 10% stronger and more numerous, but +10% gold",
        "Diriliş" => "Revival",
        "Ölünce bir kez %50 canla dirilirsin" => "Revive once at 50% HP when you die",
        "Her Şey" => "Omni",
        "+%2 hasar, alan, süre ve mermi hızı" => "+2% damage, area, duration and projectile speed",
        "Cazibe" => "Charm",
        "+20 düşman (daha çok tecrübe)" => "+20 enemies (more experience)",
        "Dişsizleştir" => "Defang",
        "Düşmanın %3 ihtimalle zararsız doğması" => "3% chance for enemies to spawn harmless",
        "Yenile" => "Reroll",
        "+2 seçenek yenileme hakkı (R)" => "+2 rerolls (R)",
        "Atla" => "Skip",
        "+2 seçim atlama hakkı (S, tecrübe verir)" => "+2 skips (gives experience)",
        "Yasakla" => "Banish",
        "+2 yasaklama hakkı (B + 1-4)" => "+2 banishes (B + 1-4)",
        "Koru" => "Preserve",
        "%10 ihtimalle yenile/atla/yasakla harcanmaz" => "10% chance a reroll/skip/banish isn't used up",
        // Durum satırları (duraklatma ekranı)
        "Maks. can" => "Max HP",
        "Hareket hızı" => "Move speed",
        "Mermi hızı" => "Proj. speed",
        _ => s,
    }
}
