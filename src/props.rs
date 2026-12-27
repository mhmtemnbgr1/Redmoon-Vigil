//! Movix ile üretilen 3D çevre nesneleri (`assets/props`): karakterlerle aynı açı, ışık ve ölçek.
//! Ölçüler Movix'in JSON dosyalarından alınmıştır (piksel; y aşağı doğru).
//! Nesnelerin dünyaya nasıl dizildiği: bkz. landscape.rs.

use bevy::prelude::*;
use bevy::sprite::Anchor;

/// Nesne pikseli kaç ekran pikseli (karakterlerle aynı: 48 / 32)
pub const PROP_SCALE: f32 = 1.5;

pub struct Prop {
    pub file: &'static str,
    pub size: [f32; 2],
    /// Yere basan nokta
    pub pivot: [f32; 2],
    pub shadow_size: [f32; 2],
    pub shadow_pivot: [f32; 2],
    /// Karakterin giremediği dikdörtgen [x, y, en, boy]; en = 0 ise engel değil
    pub hit: [f32; 4],
    /// Yan yana dizili animasyon karesi sayısı (1 = hareketsiz)
    pub frames: u32,
}

fn anchored(path: String, size: [f32; 2], pivot: [f32; 2], server: &AssetServer) -> (Sprite, Anchor) {
    let sprite = Sprite {
        image: server.load(path),
        custom_size: Some(Vec2::from(size) * PROP_SCALE),
        ..default()
    };
    (sprite, Anchor(Vec2::new(pivot[0] / size[0] - 0.5, 0.5 - pivot[1] / size[1])))
}

impl Prop {
    pub fn sprite(&self, server: &AssetServer) -> (Sprite, Anchor) {
        let (mut sprite, anchor) = anchored(format!("props/{}.png", self.file), self.size, self.pivot, server);
        if self.frames > 1 {
            sprite.rect = Some(self.frame(0));
        }
        (sprite, anchor)
    }

    /// Animasyon karesinin sayfadaki yeri
    pub fn frame(&self, i: u32) -> Rect {
        let x = (i % self.frames.max(1)) as f32 * self.size[0];
        Rect::new(x, 0.0, x + self.size[0], self.size[1])
    }

    pub fn shadow(&self, server: &AssetServer) -> Option<(Sprite, Anchor)> {
        (self.shadow_size[0] > 0.0)
            .then(|| anchored(format!("props/{}_golge.png", self.file), self.shadow_size, self.shadow_pivot, server))
    }
}

pub const DIKEN_1: Prop = Prop { file: "orman/diken_1", size: [20.0, 12.0], pivot: [10.0, 10.0], shadow_size: [14.0, 3.0], shadow_pivot: [5.0, 1.0], hit: [0.0, 0.0, 0.0, 0.0], frames: 1 };
pub const FENER_1: Prop = Prop { file: "orman/fener_1", size: [28.0, 35.0], pivot: [14.0, 32.0], shadow_size: [27.0, 6.0], shadow_pivot: [4.0, 2.0], hit: [12.0, 31.0, 4.0, 3.0], frames: 1 };
pub const KAYA_2: Prop = Prop { file: "orman/kaya_2", size: [30.0, 19.0], pivot: [15.0, 14.0], shadow_size: [26.0, 8.0], shadow_pivot: [12.0, 3.0], hit: [3.0, 10.0, 26.0, 9.0], frames: 1 };
pub const KAYA_3: Prop = Prop { file: "orman/kaya_3", size: [30.0, 18.0], pivot: [15.0, 13.0], shadow_size: [27.0, 8.0], shadow_pivot: [12.0, 3.0], hit: [3.0, 9.0, 26.0, 9.0], frames: 1 };
pub const KAYA_1: Prop = Prop { file: "orman/kaya_1", size: [30.0, 19.0], pivot: [15.0, 14.0], shadow_size: [27.0, 8.0], shadow_pivot: [12.0, 3.0], hit: [3.0, 10.0, 26.0, 9.0], frames: 1 };
pub const KEMIK_1: Prop = Prop { file: "orman/kemik_1", size: [22.0, 8.0], pivot: [11.0, 6.0], shadow_size: [16.0, 3.0], shadow_pivot: [5.0, 1.0], hit: [0.0, 0.0, 0.0, 0.0], frames: 1 };
pub const KIRIK_CIT_1: Prop = Prop { file: "orman/kirik_cit_1", size: [50.0, 23.0], pivot: [25.0, 19.0], shadow_size: [49.0, 5.0], shadow_pivot: [20.0, 1.0], hit: [3.0, 18.0, 45.0, 5.0], frames: 1 };
pub const KURU_AGAC_2: Prop = Prop { file: "orman/kuru_agac_2", size: [62.0, 63.0], pivot: [31.0, 58.0], shadow_size: [57.0, 7.0], shadow_pivot: [15.0, 1.0], hit: [25.0, 56.0, 12.0, 5.0], frames: 1 };
pub const KURU_AGAC_3: Prop = Prop { file: "orman/kuru_agac_3", size: [70.0, 56.0], pivot: [35.0, 51.0], shadow_size: [62.0, 6.0], shadow_pivot: [17.0, 1.0], hit: [29.0, 49.0, 12.0, 5.0], frames: 1 };
pub const KURU_AGAC_4: Prop = Prop { file: "orman/kuru_agac_4", size: [62.0, 61.0], pivot: [31.0, 56.0], shadow_size: [61.0, 5.0], shadow_pivot: [18.0, 1.0], hit: [25.0, 54.0, 12.0, 5.0], frames: 1 };
pub const KURU_AGAC_1: Prop = Prop { file: "orman/kuru_agac_1", size: [70.0, 56.0], pivot: [35.0, 51.0], shadow_size: [60.0, 7.0], shadow_pivot: [23.0, 1.0], hit: [29.0, 49.0, 12.0, 5.0], frames: 1 };
pub const KUTUK_2: Prop = Prop { file: "orman/kutuk_2", size: [28.0, 19.0], pivot: [14.0, 13.0], shadow_size: [25.0, 9.0], shadow_pivot: [12.0, 4.0], hit: [3.0, 9.0, 22.0, 8.0], frames: 1 };
pub const KUTUK_1: Prop = Prop { file: "orman/kutuk_1", size: [28.0, 19.0], pivot: [14.0, 13.0], shadow_size: [25.0, 9.0], shadow_pivot: [12.0, 4.0], hit: [3.0, 9.0, 22.0, 8.0], frames: 1 };
pub const LANET_CAMI_1: Prop = Prop { file: "orman/lanet_cami_1", size: [36.0, 57.0], pivot: [18.0, 53.0], shadow_size: [34.0, 16.0], shadow_pivot: [14.0, 7.0], hit: [1.0, 46.0, 34.0, 16.0], frames: 1 };
pub const MANTAR_2: Prop = Prop { file: "orman/mantar_2", size: [26.0, 18.0], pivot: [13.0, 15.0], shadow_size: [24.0, 7.0], shadow_pivot: [10.0, 3.0], hit: [2.0, 11.0, 23.0, 7.0], frames: 1 };
pub const MANTAR_3: Prop = Prop { file: "orman/mantar_3", size: [26.0, 18.0], pivot: [13.0, 15.0], shadow_size: [24.0, 7.0], shadow_pivot: [10.0, 3.0], hit: [2.0, 11.0, 23.0, 7.0], frames: 1 };
pub const MANTAR_1: Prop = Prop { file: "orman/mantar_1", size: [26.0, 18.0], pivot: [13.0, 15.0], shadow_size: [24.0, 7.0], shadow_pivot: [10.0, 3.0], hit: [2.0, 11.0, 23.0, 7.0], frames: 1 };
pub const MEZAR_TASI_2: Prop = Prop { file: "orman/mezar_tasi_2", size: [22.0, 25.0], pivot: [11.0, 21.0], shadow_size: [21.0, 6.0], shadow_pivot: [10.0, 2.0], hit: [2.0, 20.0, 17.0, 4.0], frames: 1 };
pub const MEZAR_TASI_3: Prop = Prop { file: "orman/mezar_tasi_3", size: [22.0, 25.0], pivot: [11.0, 21.0], shadow_size: [21.0, 6.0], shadow_pivot: [10.0, 2.0], hit: [2.0, 20.0, 17.0, 4.0], frames: 1 };
pub const MEZAR_TASI_1: Prop = Prop { file: "orman/mezar_tasi_1", size: [22.0, 25.0], pivot: [11.0, 21.0], shadow_size: [22.0, 6.0], shadow_pivot: [10.0, 2.0], hit: [2.0, 20.0, 17.0, 4.0], frames: 1 };
pub const YUZLU_AGAC_1: Prop = Prop { file: "orman/yuzlu_agac_1", size: [60.0, 63.0], pivot: [30.0, 54.0], shadow_size: [61.0, 11.0], shadow_pivot: [18.0, 3.0], hit: [13.0, 51.0, 34.0, 10.0], frames: 1 };
pub const CALI_1: Prop = Prop { file: "cevre/cali_1", size: [28.0, 18.0], pivot: [14.0, 15.0], shadow_size: [28.0, 9.0], shadow_pivot: [12.0, 3.0], hit: [1.0, 12.0, 26.0, 8.0], frames: 1 };
pub const CALI_2: Prop = Prop { file: "cevre/cali_2", size: [28.0, 19.0], pivot: [14.0, 16.0], shadow_size: [28.0, 9.0], shadow_pivot: [12.0, 3.0], hit: [1.0, 13.0, 26.0, 8.0], frames: 1 };
pub const CALI_3: Prop = Prop { file: "cevre/cali_3", size: [30.0, 18.0], pivot: [15.0, 15.0], shadow_size: [28.0, 9.0], shadow_pivot: [12.0, 3.0], hit: [2.0, 12.0, 27.0, 8.0], frames: 1 };
pub const CADIR: Prop = Prop { file: "cevre/cadir", size: [50.0, 56.0], pivot: [25.0, 43.0], shadow_size: [46.0, 24.0], shadow_pivot: [23.0, 11.0], hit: [3.0, 32.0, 44.0, 23.0], frames: 1 };
pub const KUYU: Prop = Prop { file: "cevre/kuyu", size: [40.0, 52.0], pivot: [20.0, 45.0], shadow_size: [47.0, 15.0], shadow_pivot: [13.0, 6.0], hit: [6.0, 39.0, 28.0, 13.0], frames: 1 };
pub const VARIL: Prop = Prop { file: "cevre/varil", size: [16.0, 23.0], pivot: [8.0, 19.0], shadow_size: [17.0, 8.0], shadow_pivot: [6.0, 3.0], hit: [1.0, 16.0, 14.0, 7.0], frames: 1 };
pub const LAMBA: Prop = Prop { file: "cevre/lamba", size: [24.0, 34.0], pivot: [12.0, 31.0], shadow_size: [24.0, 6.0], shadow_pivot: [4.0, 2.0], hit: [8.0, 29.0, 8.0, 4.0], frames: 1 };
pub const HARABE_DUVAR: Prop = Prop { file: "cevre/harabe_duvar", size: [50.0, 35.0], pivot: [25.0, 28.0], shadow_size: [51.0, 8.0], shadow_pivot: [23.0, 2.0], hit: [1.0, 26.0, 48.0, 8.0], frames: 1 };
pub const SUTUN: Prop = Prop { file: "cevre/sutun", size: [18.0, 52.0], pivot: [9.0, 47.0], shadow_size: [31.0, 11.0], shadow_pivot: [8.0, 4.0], hit: [1.0, 43.0, 16.0, 8.0], frames: 1 };
pub const KIRIK_SUTUN: Prop = Prop { file: "cevre/kirik_sutun", size: [48.0, 28.0], pivot: [24.0, 21.0], shadow_size: [38.0, 10.0], shadow_pivot: [13.0, 4.0], hit: [11.0, 17.0, 37.0, 10.0], frames: 1 };
pub const ANIT_MEZAR: Prop = Prop { file: "cevre/anit_mezar", size: [56.0, 58.0], pivot: [28.0, 48.0], shadow_size: [67.0, 20.0], shadow_pivot: [27.0, 9.0], hit: [1.0, 39.0, 54.0, 18.0], frames: 1 };
pub const DEMIR_CIT: Prop = Prop { file: "cevre/demir_cit", size: [38.0, 22.0], pivot: [19.0, 20.0], shadow_size: [41.0, 2.0], shadow_pivot: [17.0, 0.0], hit: [1.0, 19.0, 36.0, 3.0], frames: 1 };
pub const LAHIT: Prop = Prop { file: "cevre/lahit", size: [24.0, 29.0], pivot: [12.0, 20.0], shadow_size: [24.0, 15.0], shadow_pivot: [9.0, 7.0], hit: [3.0, 12.0, 20.0, 16.0], frames: 1 };
pub const ACIK_MEZAR: Prop = Prop { file: "cevre/acik_mezar", size: [38.0, 27.0], pivot: [19.0, 19.0], shadow_size: [33.0, 14.0], shadow_pivot: [12.0, 6.0], hit: [0.0, 0.0, 0.0, 0.0], frames: 1 };
pub const HEYKEL: Prop = Prop { file: "cevre/heykel", size: [20.0, 42.0], pivot: [10.0, 36.0], shadow_size: [24.0, 10.0], shadow_pivot: [9.0, 4.0], hit: [1.0, 32.0, 18.0, 9.0], frames: 1 };
pub const MUM: Prop = Prop { file: "cevre/mum", size: [12.0, 13.0], pivot: [6.0, 10.0], shadow_size: [10.0, 3.0], shadow_pivot: [4.0, 1.0], hit: [0.0, 0.0, 0.0, 0.0], frames: 1 };
pub const DEVRIK_KUTUK: Prop = Prop { file: "cevre/devrik_kutuk", size: [42.0, 18.0], pivot: [21.0, 16.0], shadow_size: [39.0, 7.0], shadow_pivot: [19.0, 3.0], hit: [1.0, 13.0, 38.0, 7.0], frames: 1 };
pub const SAZLIK: Prop = Prop { file: "cevre/sazlik", size: [18.0, 17.0], pivot: [9.0, 15.0], shadow_size: [17.0, 4.0], shadow_pivot: [6.0, 1.0], hit: [0.0, 0.0, 0.0, 0.0], frames: 1 };
pub const ULU_AGAC: Prop = Prop { file: "cevre/ulu_agac", size: [66.0, 71.0], pivot: [33.0, 62.0], shadow_size: [63.0, 17.0], shadow_pivot: [18.0, 5.0], hit: [16.0, 58.0, 33.0, 12.0], frames: 1 };
pub const ARABA: Prop = Prop { file: "cevre/araba", size: [56.0, 27.0], pivot: [28.0, 21.0], shadow_size: [41.0, 9.0], shadow_pivot: [14.0, 3.0], hit: [13.0, 17.0, 41.0, 9.0], frames: 1 };
pub const SANDIK_TAHTA: Prop = Prop { file: "cevre/sandik_tahta", size: [18.0, 21.0], pivot: [9.0, 16.0], shadow_size: [20.0, 8.0], shadow_pivot: [8.0, 3.0], hit: [1.0, 12.0, 16.0, 8.0], frames: 1 };
pub const KAFES: Prop = Prop { file: "cevre/kafes", size: [20.0, 36.0], pivot: [10.0, 30.0], shadow_size: [26.0, 10.0], shadow_pivot: [9.0, 4.0], hit: [1.0, 26.0, 18.0, 8.0], frames: 1 };
pub const KURUKAFA_YIGINI: Prop = Prop { file: "cevre/kurukafa_yigini", size: [24.0, 15.0], pivot: [12.0, 10.0], shadow_size: [21.0, 5.0], shadow_pivot: [10.0, 1.0], hit: [0.0, 0.0, 0.0, 0.0], frames: 1 };
pub const KRISTAL: Prop = Prop { file: "cevre/kristal", size: [20.0, 23.0], pivot: [10.0, 20.0], shadow_size: [22.0, 7.0], shadow_pivot: [8.0, 3.0], hit: [1.0, 17.0, 18.0, 7.0], frames: 1 };
pub const KAMP_ATESI: Prop = Prop { file: "cevre/kamp_atesi", size: [30.0, 29.0], pivot: [15.0, 22.0], shadow_size: [28.0, 13.0], shadow_pivot: [13.0, 6.0], hit: [2.0, 16.0, 27.0, 12.0], frames: 6 };
/// Koşu ortasında beliren sunak (bkz. events.rs); haritaya dizilmez
pub const SUNAK: Prop = Prop { file: "cevre/sunak", size: [38.0, 45.0], pivot: [19.0, 37.0], shadow_size: [41.0, 13.0], shadow_pivot: [17.0, 6.0], hit: [0.0, 0.0, 0.0, 0.0], frames: 6 };
/// Harita kenarındaki demir çit ve zindan duvarı: önden (üst/alt) ve yandan (sol/sağ)
pub const SINIR_CIT_ON: Prop = Prop { file: "cevre/sinir_cit_on", size: [44.0, 45.0], pivot: [22.0, 34.0], shadow_size: [0.0, 0.0], shadow_pivot: [0.0, 0.0], hit: [0.0, 0.0, 0.0, 0.0], frames: 1 };
pub const SINIR_CIT_YAN: Prop = Prop { file: "cevre/sinir_cit_yan", size: [44.0, 45.0], pivot: [22.0, 34.0], shadow_size: [0.0, 0.0], shadow_pivot: [0.0, 0.0], hit: [0.0, 0.0, 0.0, 0.0], frames: 1 };
pub const SINIR_DUVAR_ON: Prop = Prop { file: "cevre/sinir_duvar_on", size: [42.0, 45.0], pivot: [21.0, 34.0], shadow_size: [0.0, 0.0], shadow_pivot: [0.0, 0.0], hit: [0.0, 0.0, 0.0, 0.0], frames: 1 };
pub const SINIR_DUVAR_YAN: Prop = Prop { file: "cevre/sinir_duvar_yan", size: [42.0, 45.0], pivot: [21.0, 34.0], shadow_size: [0.0, 0.0], shadow_pivot: [0.0, 0.0], hit: [0.0, 0.0, 0.0, 0.0], frames: 1 };
pub const MESALE: Prop = Prop { file: "cevre/mesale", size: [12.0, 40.0], pivot: [6.0, 37.0], shadow_size: [15.0, 5.0], shadow_pivot: [4.0, 2.0], hit: [4.0, 36.0, 4.0, 3.0], frames: 6 };
