//! Pixlender dekor sayfaları (çevre: ağaç, çalı, kaya, mezar taşı...).
//!
//! Bu dosya elle düzenlenmez: Pixlender'ın `teslim/dekor_tablosu.py` betiği `assets/dekor`
//! altındaki JSON'lardan üretir. Görseller: `assets/dekor/<key>.png`; tek satır, sütun = kare.
//! Dekor kahramanla aynı blok ölçeğinde çizilir: ekranda `PROP_SCALE` ile büyütülür.

/// Zemin ve efektlerle aynı dünya pikseli: sanat pikseli başına tam 2 birim.
pub const PROP_SCALE: f32 = 2.0;

/// Bir dekor sayfası
pub struct PropInfo {
    /// Tarifteki ad (`stages.rs` bununla arar)
    pub name: &'static str,
    /// `assets/dekor/` altındaki uzantısız yol
    pub key: &'static str,
    /// Bir karenin boyutu (piksel)
    pub frame: [u32; 2],
    /// Karenin sol üst köşesinden taban ortası (zemine değdiği nokta)
    pub pivot: [f32; 2],
    pub frames: u32,
    /// Her karenin süresi (sn)
    pub durations: &'static [f32],
    pub looping: bool,
    /// Engel dairesinin yarıçapı (sheet pikseli); 0: içinden geçilir
    pub footprint: f32,
}

impl PropInfo {
    /// Kaynak sayfada kafatası x=0..9, çapraz kemik x=10..son; x=9 saydamdır.
    /// Yükleme zamanlamasından bağımsız olarak tekil parçalar çizilir.
    pub fn bone_split(&self) -> Option<(f32, f32)> {
        matches!(self.name, "kemikler" | "kemikler_zindan").then_some((9.0, 10.0))
    }
}

/// Adıyla dekor; yoksa derleme sonrası ilk karede açıkça söyler
pub fn prop(name: &str) -> &'static PropInfo {
    PROPS.iter().find(|p| p.name == name).unwrap_or_else(|| panic!("dekor yok: {name}"))
}

pub static PROPS: &[PropInfo] = &[
    PropInfo { name: "bogurtlen", key: "bogurtlen_18_three_quarter", frame: [28, 18], pivot: [13.0, 16.0], frames: 1, durations: &[0.125], looping: false, footprint: 6.0 },
    PropInfo { name: "cali", key: "cali_20_three_quarter", frame: [33, 20], pivot: [16.0, 18.0], frames: 1, durations: &[0.125], looping: false, footprint: 7.0 },
    PropInfo { name: "fici", key: "fici_18_three_quarter", frame: [14, 18], pivot: [7.0, 16.0], frames: 1, durations: &[0.125], looping: false, footprint: 5.0 },
    PropInfo { name: "fici_kucuk", key: "fici_kucuk_15_three_quarter", frame: [12, 15], pivot: [6.0, 13.0], frames: 1, durations: &[0.125], looping: false, footprint: 4.0 },
    PropInfo { name: "kafes", key: "kafes_30_three_quarter", frame: [17, 29], pivot: [8.0, 25.0], frames: 1, durations: &[0.125], looping: false, footprint: 8.0 },
    PropInfo { name: "kafes_acik", key: "kafes_acik_30_three_quarter", frame: [21, 29], pivot: [8.0, 25.0], frames: 1, durations: &[0.125], looping: false, footprint: 8.0 },
    PropInfo { name: "kaya", key: "kaya_14_three_quarter", frame: [23, 14], pivot: [11.0, 11.0], frames: 1, durations: &[0.125], looping: false, footprint: 6.0 },
    PropInfo { name: "kayin", key: "kayin_58_three_quarter", frame: [39, 58], pivot: [12.0, 54.0], frames: 1, durations: &[0.125], looping: false, footprint: 5.0 },
    PropInfo { name: "kemikler", key: "kemikler_12_three_quarter", frame: [24, 12], pivot: [11.0, 10.0], frames: 1, durations: &[0.125], looping: false, footprint: 0.0 },
    PropInfo { name: "kemikler_zindan", key: "kemikler_zindan_11_three_quarter", frame: [23, 11], pivot: [12.0, 9.0], frames: 1, durations: &[0.125], looping: false, footprint: 0.0 },
    PropInfo { name: "kup", key: "kup_16_three_quarter", frame: [12, 16], pivot: [6.0, 14.0], frames: 1, durations: &[0.125], looping: false, footprint: 4.0 },
    PropInfo { name: "mese", key: "mese_60_three_quarter", frame: [58, 60], pivot: [28.0, 56.0], frames: 1, durations: &[0.125], looping: false, footprint: 6.0 },
    PropInfo { name: "mezar_hac", key: "mezar_hac_24_three_quarter", frame: [23, 24], pivot: [11.0, 22.0], frames: 1, durations: &[0.125], looping: false, footprint: 5.0 },
    PropInfo { name: "mezar_kaya", key: "mezar_kaya_12_three_quarter", frame: [18, 12], pivot: [9.0, 9.0], frames: 1, durations: &[0.125], looping: false, footprint: 5.0 },
    PropInfo { name: "mezar_kirik", key: "mezar_kirik_20_three_quarter", frame: [23, 20], pivot: [11.0, 18.0], frames: 1, durations: &[0.125], looping: false, footprint: 5.0 },
    PropInfo { name: "mezar_yuvarlak", key: "mezar_yuvarlak_22_three_quarter", frame: [19, 22], pivot: [9.0, 20.0], frames: 1, durations: &[0.125], looping: false, footprint: 5.0 },
    PropInfo { name: "moloz", key: "moloz_10_three_quarter", frame: [14, 10], pivot: [7.0, 7.0], frames: 1, durations: &[0.125], looping: false, footprint: 4.0 },
    PropInfo { name: "olu_agac", key: "olu_agac_56_three_quarter", frame: [57, 56], pivot: [24.0, 52.0], frames: 1, durations: &[0.125], looping: false, footprint: 6.0 },
    PropInfo { name: "olu_agac_egri", key: "olu_agac_egri_52_three_quarter", frame: [46, 52], pivot: [16.0, 49.0], frames: 1, durations: &[0.125], looping: false, footprint: 6.0 },
    PropInfo { name: "ot", key: "ot_8_three_quarter", frame: [11, 9], pivot: [5.0, 8.0], frames: 1, durations: &[0.125], looping: false, footprint: 0.0 },
    PropInfo { name: "samdan", key: "samdan_28_three_quarter", frame: [21, 28], pivot: [10.0, 27.0], frames: 6, durations: &[0.1, 0.1, 0.1, 0.1, 0.1, 0.1], looping: true, footprint: 3.0 },
    PropInfo { name: "samdan_kisa", key: "samdan_kisa_24_three_quarter", frame: [21, 24], pivot: [10.0, 23.0], frames: 6, durations: &[0.1, 0.1, 0.1, 0.1, 0.1, 0.1], looping: true, footprint: 3.0 },
    PropInfo { name: "sandik", key: "sandik_16_three_quarter", frame: [22, 16], pivot: [11.0, 12.0], frames: 1, durations: &[0.125], looping: false, footprint: 8.0 },
    PropInfo { name: "sandik_acik", key: "sandik_acik_15_three_quarter", frame: [22, 19], pivot: [11.0, 16.0], frames: 1, durations: &[0.125], looping: false, footprint: 8.0 },
    PropInfo { name: "tabut", key: "tabut_30_three_quarter", frame: [15, 30], pivot: [7.0, 19.0], frames: 1, durations: &[0.125], looping: false, footprint: 10.0 },
    PropInfo { name: "tabut_acik", key: "tabut_acik_30_three_quarter", frame: [20, 30], pivot: [6.0, 18.0], frames: 1, durations: &[0.125], looping: false, footprint: 10.0 },
    PropInfo { name: "uzun_ot", key: "uzun_ot_10_three_quarter", frame: [12, 11], pivot: [6.0, 10.0], frames: 1, durations: &[0.125], looping: false, footprint: 0.0 },
    PropInfo { name: "yasli_agac", key: "yasli_agac_62_three_quarter", frame: [60, 62], pivot: [33.0, 55.0], frames: 1, durations: &[0.125], looping: false, footprint: 8.0 },
    PropInfo { name: "yosunlu_kaya", key: "yosunlu_kaya_12_three_quarter", frame: [16, 12], pivot: [9.0, 9.0], frames: 1, durations: &[0.125], looping: false, footprint: 5.0 },
];
