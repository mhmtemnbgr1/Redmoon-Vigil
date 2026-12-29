//! Basit kayıt dosyası: bitirilen bölüm sayısı, en iyi süreler, altın ve yetenek ağacı.
//! Biçim: düz metin, satır başına `anahtar=değer` (elle de okunup düzeltilebilir).

use crate::stages::STAGES;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;

const PATH: &str = "redmoon_vigil_kayit.txt";
/// Oyunun eski adıyla (Vampir) yazılmış kayıt: yeni kayıt yoksa buradan okunur, ilerleme kaybolmaz
const OLD_PATH: &str = "vampir_kayit.txt";

#[derive(Resource)]
pub struct SaveData {
    /// Kaç bölüm bitirildi (bir sonraki bölüm ve bazı kahramanlar bununla açılır)
    pub cleared: usize,
    /// Bölüm başına en uzun hayatta kalma süresi (saniye)
    pub best: [f32; STAGES.len()],
    /// Harcanabilir altın
    pub gold: u32,
    /// Güçlendirmeler: kimlik → alınan kademe
    pub skills: HashMap<String, u8>,
    /// Güçlendirmelere harcanan toplam altın (iade için)
    pub spent: u32,
    /// Ayarlar (ses 0-10)
    pub music_volume: u8,
    pub sfx_volume: u8,
    pub fullscreen: bool,
    pub damage_numbers: bool,
    pub screen_shake: bool,
    /// Tuş atamaları: eylem kimliği → tuş adı (bkz. input.rs)
    pub bind_keys: HashMap<String, String>,
    pub bind_pad: HashMap<String, String>,
    /// Giriş hikayesi bir kez izlendi mi (ilk açılışta otomatik gösterilir)
    pub story_seen: bool,
    /// Geçmişi anlatılmış kahramanlar (bit başına bir kahraman)
    pub tales_seen: u8,
    /// Bütün koşularda yenilen boss sayısı (kahraman açar)
    pub bosses: u32,
    /// Açıldığı oyuncuya duyurulmuş kahramanlar (bit başına bir kahraman)
    pub heroes_known: u8,
    /// Tamamlanan görevler (bit başına bir görev, bkz. goals.rs)
    pub goals: u32,
    /// Bölüm başına açılan en yüksek zorluk basamağı
    pub tiers: [u8; STAGES.len()],
    /// Kol titreşim gücü 0-10 (0 = kapalı)
    pub rumble: u8,
    pub language: crate::lang::Lang,
    /// Oyuncu silah efektlerinin görünürlüğü 2-10 (10 = tam): kalabalıkta ekran okunsun
    pub fx_alpha: u8,
    /// Lobide en son yazılan isimler (sıradaki oyuncuya hazır gelir)
    pub names: [String; 3],
    /// Birim testleri gerçek kayıt dosyasına dokunmasın
    #[cfg(test)]
    pub no_store: bool,
}

impl Default for SaveData {
    fn default() -> Self {
        Self {
            cleared: 0,
            best: [0.0; STAGES.len()],
            gold: 0,
            skills: HashMap::default(),
            spent: 0,
            music_volume: 6,
            sfx_volume: 8,
            fullscreen: false,
            damage_numbers: true,
            screen_shake: true,
            bind_keys: HashMap::default(),
            bind_pad: HashMap::default(),
            story_seen: false,
            tales_seen: 0,
            bosses: 0,
            heroes_known: 0b11,
            goals: 0,
            tiers: [0; STAGES.len()],
            rumble: 7,
            language: crate::lang::Lang::Tr,
            fx_alpha: 10,
            names: Default::default(),
            #[cfg(test)]
            no_store: false,
        }
    }
}

impl SaveData {
    pub fn load() -> Self {
        let mut s = Self::default();
        let mut known = None;
        let Ok(text) = std::fs::read_to_string(PATH).or_else(|_| std::fs::read_to_string(OLD_PATH)) else { return s };
        for line in text.lines() {
            let Some((k, v)) = line.split_once('=') else { continue };
            let (k, v) = (k.trim(), v.trim());
            match k {
                "cleared" => s.cleared = v.parse().unwrap_or(0),
                "gold" => s.gold = v.parse().unwrap_or(0),
                "spent" => s.spent = v.parse().unwrap_or(0),
                "music_volume" => s.music_volume = v.parse::<u8>().unwrap_or(6).min(10),
                "sfx_volume" => s.sfx_volume = v.parse::<u8>().unwrap_or(8).min(10),
                "fullscreen" => s.fullscreen = v == "1",
                "damage_numbers" => s.damage_numbers = v != "0",
                "screen_shake" => s.screen_shake = v != "0",
                "story_seen" => s.story_seen = v == "1",
                "tales_seen" => s.tales_seen = v.parse().unwrap_or(0),
                "bosses" => s.bosses = v.parse().unwrap_or(0),
                "heroes_known" => known = v.parse().ok(),
                "goals" => s.goals = v.parse().unwrap_or(0),
                "rumble" => s.rumble = v.parse::<u8>().unwrap_or(7).min(10),
                "language" => s.language = crate::lang::Lang::from_id(v),
                "fx_alpha" => s.fx_alpha = v.parse::<u8>().unwrap_or(10).clamp(2, 10),
                k if k.starts_with("name_") => {
                    if let Some(n) = k[5..].parse::<usize>().ok().and_then(|i| s.names.get_mut(i)) {
                        *n = v.chars().take(crate::lobby::NAME_MAX).collect();
                    }
                }
                k if k.starts_with("best_") => {
                    if let (Ok(i), Ok(t)) = (k[5..].parse::<usize>(), v.parse::<f32>()) {
                        if i < s.best.len() {
                            s.best[i] = t;
                        }
                    }
                }
                k if k.starts_with("tier_") => {
                    if let (Ok(i), Ok(t)) = (k[5..].parse::<usize>(), v.parse::<u8>()) {
                        if i < s.tiers.len() {
                            s.tiers[i] = t.min(crate::stages::MAX_TIER);
                        }
                    }
                }
                k if k.starts_with("bind_key_") => {
                    s.bind_keys.insert(k[9..].to_string(), v.to_string());
                }
                k if k.starts_with("bind_pad_") => {
                    s.bind_pad.insert(k[9..].to_string(), v.to_string());
                }
                k if k.starts_with("skill_") => {
                    if let Ok(r) = v.parse::<u8>() {
                        s.skills.insert(k[6..].to_string(), r);
                    }
                }
                _ => {}
            }
        }
        // Basamaklardan önce bitirilmiş bölümlerde ilk basamak açık gelsin
        for t in s.tiers.iter_mut().take(s.cleared) {
            *t = (*t).max(1);
        }
        // Eski kayıtta zaten açık olan kahramanlar yeniymiş gibi duyurulmasın
        s.heroes_known = known.unwrap_or_else(|| s.open_heroes());
        // Kayıtlı dili hemen etkinleştir
        crate::lang::set(s.language);
        s
    }

    pub fn store(&self) {
        #[cfg(test)]
        if self.no_store {
            return;
        }
        let mut text = format!(
            "cleared={}\ngold={}\nspent={}\nmusic_volume={}\nsfx_volume={}\nfullscreen={}\ndamage_numbers={}\nscreen_shake={}\nstory_seen={}\nrumble={}\nlanguage={}\nfx_alpha={}\n",
            self.cleared,
            self.gold,
            self.spent,
            self.music_volume,
            self.sfx_volume,
            self.fullscreen as u8,
            self.damage_numbers as u8,
            self.screen_shake as u8,
            self.story_seen as u8,
            self.rumble,
            self.language.id(),
            self.fx_alpha
        );
        text += &format!("tales_seen={}\n", self.tales_seen);
        text += &format!("bosses={}\nheroes_known={}\n", self.bosses, self.heroes_known);
        text += &format!("goals={}\n", self.goals);
        for (i, n) in self.names.iter().enumerate() {
            text += &format!("name_{i}={n}\n");
        }
        for (i, t) in self.tiers.iter().enumerate() {
            text += &format!("tier_{i}={t}\n");
        }
        for (i, t) in self.best.iter().enumerate() {
            text += &format!("best_{i}={t:.1}\n");
        }
        let mut skills: Vec<_> = self.skills.iter().filter(|(_, r)| **r > 0).collect();
        skills.sort();
        for (id, r) in skills {
            text += &format!("skill_{id}={r}\n");
        }
        let mut binds: Vec<_> = self.bind_keys.iter().map(|(a, k)| format!("bind_key_{a}={k}")).collect();
        binds.extend(self.bind_pad.iter().map(|(a, k)| format!("bind_pad_{a}={k}")));
        binds.sort();
        for line in binds {
            text += &line;
            text.push('\n');
        }
        if let Err(e) = std::fs::write(PATH, text) {
            warn!("Kayıt dosyası yazılamadı: {e}");
        }
    }

    pub fn stage_unlocked(&self, stage: usize) -> bool {
        stage <= self.cleared
    }

    pub fn hero_unlocked(&self, hero: usize) -> bool {
        let (value, target) = crate::heroes::HEROES[hero].unlock.progress(self);
        value >= target
    }

    /// Açık kahramanlar (bit başına bir kahraman)
    pub fn open_heroes(&self) -> u8 {
        (0..crate::heroes::HEROES.len()).filter(|i| self.hero_unlocked(*i)).fold(0, |m, i| m | 1 << i)
    }

    pub fn rank(&self, id: &str) -> u8 {
        self.skills.get(id).copied().unwrap_or(0)
    }
}
