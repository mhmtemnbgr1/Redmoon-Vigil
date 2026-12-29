//! Saldırı efektleri: mermi görselleri, isabet kıvılcımları ve patlamalar.
//!
//! Hepsi Movix ile üretilen efekt sayfaları (`assets/chars/efektler`).

use crate::sprites::{Anim2, Clip};
use crate::{GameEntity, GameState};
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy::sprite::Anchor;
use std::f32::consts::PI;

static FX_ALPHA: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(10);

/// Ayarlardaki "silah efektleri görünürlüğü" (2-10)
pub fn set_alpha(v: u8) {
    FX_ALPHA.store(v.clamp(2, 10), std::sync::atomic::Ordering::Relaxed);
}

/// En görünür ayarda bile oyuncu efektleri biraz saydam: düşmanlar ve atışları okunsun
const FX_MAX: f32 = 0.7;

/// Oyuncu efektlerinin saydamlık çarpanı (ayar 2-10 → 0.14 - 0.7)
pub fn alpha() -> f32 {
    FX_ALPHA.load(std::sync::atomic::Ordering::Relaxed) as f32 / 10.0 * FX_MAX
}

/// Mermi / efekt görünümleri
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Fx {
    /// Oyuncunun Sihirli Ok'u: kuyruklu mavi küre
    MagicBolt,
    /// Okçu oku
    Arrow,
    /// İskelet kemiği / Liç kemik halkası: dönen hilal
    Bone,
    /// Nekromant: alevli kafatası
    Skull,
    /// Ateş iblisi, iblis, ejderha: ateş topu
    Fireball,
    /// Örümcek ağı
    Web,
    /// Vampir Lordu: kan küresi
    Blood,
    /// Liç: buz kristali
    Ice,
    /// Ruh Biçen: karanlık küre
    Shadow,
    /// İsabet kıvılcımı
    Spark,
    /// Rahip'in Kutsal Işığı
    Holy,
    /// Patlamalar (48x48)
    BlastFire,
    BlastFrost,
    BlastDark,
    /// Yıldırım Asası: gökten inen şimşek (Movix)
    Lightning,
    /// Şifa Alanı'nda iyileşen oyuncunun üstündeki oklar (Movix)
    Heal,
    // Konuk bossların mermileri (bkz. bosses.rs)
    Leaf,
    Feather,
    Pumpkin,
    Coin,
    /// Ağıt Kraliçesi'nin çığlığı
    Wail,
    Eye,
    /// Minotor'un baltası
    Axe,
    /// Çağırıcı'nın ruh feneri mermisi
    Spirit,
}

impl Fx {
    /// Mermi olarak ekrandaki yaklaşık boy (piksel); sayfa tam sayı katına yuvarlanır
    fn size(self) -> f32 {
        match self {
            Fx::Fireball | Fx::Shadow => 24.0,
            Fx::Bone | Fx::Skull | Fx::Spark => 28.0,
            Fx::MagicBolt | Fx::Arrow | Fx::Web | Fx::Blood => 32.0,
            Fx::Leaf | Fx::Feather | Fx::Pumpkin | Fx::Coin | Fx::Wail | Fx::Eye | Fx::Spirit => 32.0,
            Fx::Axe => 64.0,
            Fx::Ice => 52.0,
            Fx::Holy | Fx::Heal => 64.0,
            Fx::BlastFire | Fx::BlastFrost | Fx::BlastDark => 96.0,
            Fx::Lightning => 144.0,
        }
    }

    fn sheet(self) -> &'static str {
        match self {
            Fx::MagicBolt => "efektler/rv_sihir_oku_16_three_quarter",
            Fx::Arrow => "efektler/ok_14_three_quarter_3b",
            Fx::Bone => "efektler/rv_kemik_16_three_quarter",
            Fx::Skull => "efektler/rv_kurukafa_16_three_quarter",
            Fx::Fireball => "efektler/ates_topu_16_three_quarter_3b",
            Fx::Web => "efektler/rv_ag_16_three_quarter",
            Fx::Blood => "efektler/rv_kan_16_three_quarter",
            Fx::Ice => "efektler/buz_kristali_12_three_quarter_3b",
            Fx::Shadow => "efektler/karanlik_mermi_16_three_quarter_3b",
            Fx::Spark => "efektler/rv_kivilcim_16_three_quarter",
            Fx::Holy => "efektler/iyilesme_alani_yesil_24_three_quarter_3b",
            Fx::BlastFire => "efektler/bomba_patlama_32_three_quarter",
            Fx::BlastFrost => "efektler/buz_patlama_24_three_quarter_3b",
            Fx::BlastDark => "efektler/rv_karanlik_patlama_48_three_quarter",
            Fx::Lightning => "efektler/simsek_carpma_48_three_quarter",
            Fx::Heal => "efektler/iyilesme_32_three_quarter",
            Fx::Leaf => "efektler/rv_yaprak",
            Fx::Feather => "efektler/rv_tuy",
            Fx::Pumpkin => "efektler/rv_balkabagi",
            Fx::Coin => "efektler/rv_altin",
            Fx::Wail => "efektler/rv_agit",
            Fx::Eye => "efektler/rv_goz",
            Fx::Axe => "efektler/rv_balta",
            Fx::Spirit => "efektler/rv_ruh",
        }
    }

    fn big(self) -> bool {
        matches!(self, Fx::BlastFire | Fx::BlastFrost | Fx::BlastDark)
    }

    fn world_pixels(self) -> bool {
        matches!(self, Fx::Ice | Fx::BlastFrost)
    }
}

const ALL_FX: [Fx; 24] = [
    Fx::Leaf,
    Fx::Feather,
    Fx::Pumpkin,
    Fx::Coin,
    Fx::Wail,
    Fx::Eye,
    Fx::Axe,
    Fx::Spirit,
    Fx::Holy,
    Fx::MagicBolt,
    Fx::Arrow,
    Fx::Bone,
    Fx::Skull,
    Fx::Fireball,
    Fx::Web,
    Fx::Blood,
    Fx::Ice,
    Fx::Shadow,
    Fx::Spark,
    Fx::BlastFire,
    Fx::BlastFrost,
    Fx::BlastDark,
    Fx::Lightning,
    Fx::Heal,
];

/// Buz tam 2× çizilir; diğer sayfalar tam sayı katına yuvarlanır.
fn make(clip: &Clip, fx: Fx, size: f32) -> ((Sprite, Anchor), Anim2) {
    let biggest = clip.info.frame[0].max(clip.info.frame[1]) as f32;
    // Çok büyütülünce pikseller kaba durur: en fazla 4 kat
    let scale = if fx.world_pixels() { crate::ground::SCALE } else { (size / biggest).round().clamp(1.0, 4.0) };
    // Buz kristalinin yön satırını `projectile` seçer.
    (clip.sprite(scale, 0), Anim2::sheet(clip, 0))
}

#[derive(Resource)]
pub struct FxArt(HashMap<Fx, Clip>);

impl FxArt {
    /// Mermi gibi kullanılacak görsel (sağa bakar): (sprite, animasyon)
    pub fn sprite(&self, fx: Fx, scale: f32) -> ((Sprite, Anchor), Anim2) {
        make(&self.0[&fx], fx, fx.size() * scale)
    }

    /// Uçuş yönüne çevrilmiş mermi. Buz kristalinde pikseli döndürmek yerine sayfanın sekiz
    /// yönünden biri seçilir; alevli kurukafa, balkabağı ve altın hep dik durur, balta kendi döner.
    pub fn projectile(&self, fx: Fx, dir: Vec2) -> ((Sprite, Anchor), Anim2, Quat) {
        if fx == Fx::Ice {
            let clip = &self.0[&fx];
            // Sağ=0, ön-sağ=1, ön=2 ... arka-sağ=7; dünya y ekseni yukarı.
            let row = (-(dir.to_angle() / (PI / 4.0)).round() as i32).rem_euclid(8) as u32;
            return (clip.sprite(crate::ground::SCALE, clip.row_index(row, 0)), Anim2::sheet(clip, row), Quat::IDENTITY);
        }
        let (sprite, anim) = self.sprite(fx, 1.0);
        let rotation = if matches!(fx, Fx::Skull | Fx::Pumpkin | Fx::Coin | Fx::Axe) { Quat::IDENTITY } else { Quat::from_rotation_z(dir.to_angle()) };
        (sprite, anim, rotation)
    }
}

/// Kısa ömürlü efekt: sayfa animasyonu bitince silinir
#[derive(Component)]
struct Burst {
    life: f32,
}

/// Efekt isteği
#[derive(Message, Clone, Copy)]
pub struct BurstMsg {
    pub fx: Fx,
    pub pos: Vec2,
    /// Ekrandaki boyut (piksel)
    pub size: f32,
}

/// Aynı anda ekranda en fazla bu kadar kıvılcım (kalabalıkta performans)
const MAX_SPARKS: usize = 40;

pub struct FxPlugin;

impl Plugin for FxPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<BurstMsg>()
            .add_systems(Startup, load)
            .add_systems(Update, (spawn_bursts, tick_bursts).run_if(in_state(GameState::Playing)));
    }
}

fn load(mut commands: Commands, server: Res<AssetServer>, mut layouts: ResMut<Assets<TextureAtlasLayout>>) {
    let map = ALL_FX.iter().map(|fx| (*fx, Clip::load(crate::sheets::sheet(fx.sheet()), &server, &mut layouts))).collect();
    commands.insert_resource(FxArt(map));
}

fn spawn_bursts(mut commands: Commands, art: Res<FxArt>, mut reader: MessageReader<BurstMsg>, live: Query<(), With<Burst>>) {
    let mut count = live.iter().count();
    for msg in reader.read() {
        if msg.fx == Fx::Spark && count >= MAX_SPARKS {
            continue;
        }
        count += 1;
        let z = match msg.fx {
            Fx::Lightning => 9.6,
            f if f.big() => 9.5,
            _ => 9.0,
        };
        commands.spawn((burst(&art, msg.fx, msg.size), Transform::from_translation(msg.pos.extend(z))));
    }
}

fn burst(art: &FxArt, fx: Fx, size: f32) -> impl Bundle {
    let clip = &art.0[&fx];
    let (sprite, anim) = make(clip, fx, size);
    (Burst { life: clip.info.durations.iter().sum() }, GameEntity, sprite, anim)
}

/// İyileşen oyuncunun üstünde, onunla birlikte hareket eden şifa efekti
pub fn spawn_heal(commands: &mut Commands, art: &FxArt, player: Entity) {
    // Sayfanın pivotu halkanın merkezi: oyuncunun ayağının hizasına
    commands.spawn((burst(art, Fx::Heal, 64.0), ChildOf(player), Transform::from_xyz(0.0, -26.0, 0.5)));
}

fn tick_bursts(mut commands: Commands, time: Res<Time>, mut q: Query<(Entity, &mut Burst, &mut Sprite)>) {
    for (e, mut b, mut sprite) in &mut q {
        b.life -= time.delta_secs();
        if b.life <= 0.0 {
            commands.entity(e).despawn();
            continue;
        }
        sprite.color = Color::WHITE.with_alpha(alpha());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn clip(fx: Fx) -> Clip {
        Clip { image: default(), layout: default(), info: crate::sheets::sheet(fx.sheet()) }
    }

    #[test]
    fn her_efektin_sayfasi_tanimla_uyusuyor() {
        for fx in ALL_FX {
            let info = crate::sheets::sheet(fx.sheet());
            let path = format!("{}/assets/chars/{}.png", env!("CARGO_MANIFEST_DIR"), info.key);
            let bytes = std::fs::read(&path).expect(&path);
            let at = |o: usize| u32::from_be_bytes(bytes[o..o + 4].try_into().unwrap());
            assert_eq!((at(16), at(20)), (info.frame[0] * info.frames, info.frame[1] * info.dirs), "{}", info.key);
        }
    }

    #[test]
    fn buz_mermisi_sekiz_yonde_donmeden_iki_kat_cizilir() {
        let clip = clip(Fx::Ice);
        let art = FxArt(HashMap::from([(Fx::Ice, clip.clone())]));
        for row in 0..8 {
            let dir = Vec2::from_angle(-(row as f32) * PI / 4.0);
            let ((sprite, _), _, rotation) = art.projectile(Fx::Ice, dir);
            assert_eq!(sprite.custom_size, Some(Vec2::new(34.0, 18.0)));
            assert_eq!(sprite.texture_atlas.unwrap().index, clip.row_index(row, 0));
            assert_eq!(rotation, Quat::IDENTITY);
        }
    }

    #[test]
    fn buz_patlamasi_alan_buyuklugunden_ve_zamandan_bagimsiz_iki_kat_kalir() {
        let mut app = App::new();
        app.insert_resource(Time::<()>::default())
            .insert_resource(FxArt(HashMap::from([(Fx::BlastFrost, clip(Fx::BlastFrost))])))
            .add_message::<BurstMsg>()
            .add_systems(Update, (spawn_bursts, tick_bursts).chain());
        for size in [96.0, 144.0, 464.0] {
            app.world_mut().write_message(BurstMsg { fx: Fx::BlastFrost, pos: Vec2::ZERO, size });
        }
        app.update();
        for _ in 0..4 {
            app.world_mut().resource_mut::<Time>().advance_by(Duration::from_secs_f32(0.1));
            app.update();
            let world = app.world_mut();
            assert_eq!(world.query::<&Burst>().iter(world).count(), 3);
            for (sprite, transform) in world.query::<(&Sprite, &Transform)>().iter(world) {
                assert_eq!(sprite.custom_size, Some(Vec2::new(58.0, 52.0)));
                assert_eq!(transform.scale, Vec3::ONE);
            }
        }
    }
}
