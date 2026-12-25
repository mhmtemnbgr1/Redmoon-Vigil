//! Saldırı efektleri: mermi görselleri, isabet kıvılcımları ve patlamalar.
//!
//! Hepsi DawnLike'ın `Objects/Effect0/1.png` (iki karelik animasyon) ve `Items/Ammo.png`
//! sayfalarından gelir; oyunun geri kalanıyla aynı çizim tarzındadır.

use crate::sprites::{Anim2, Art, Cell, Clip};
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

/// Oyuncu efektlerinin saydamlık çarpanı (0.2 - 1.0)
pub fn alpha() -> f32 {
    FX_ALPHA.load(std::sync::atomic::Ordering::Relaxed) as f32 / 10.0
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
    /// Ejderha nefesi: alev
    Flame,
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
}

impl Fx {
    /// (görsel, ekrandaki boyut, görselin sağa bakması için dönüş, kendi etrafında dönme hızı)
    fn look(self) -> (Cell, f32, f32, f32) {
        let e = |c, r| Cell::anim("Objects/Effect", c, r);
        match self {
            // Yatay kuyruklu küre: kafası sağda
            Fx::MagicBolt => (e(5, 18), 32.0, 0.0, 0.0),
            // Ok: ucu sol alta (225°) bakıyor
            Fx::Arrow => (Cell::still("Items/Ammo", 0, 2), 32.0, -1.25 * PI, 0.0),
            Fx::Bone => (e(0, 25), 28.0, 0.0, 12.0),
            Fx::Skull => (e(0, 23), 28.0, 0.0, 0.0),
            Fx::Fireball => (e(1, 24), 24.0, 0.0, 0.0),
            Fx::Flame => (e(1, 21), 28.0, 0.0, 0.0),
            Fx::Web => (e(0, 24), 22.0, 0.0, 4.0),
            Fx::Blood => (e(5, 24), 22.0, 0.0, 0.0),
            Fx::Ice => (e(2, 21), 52.0, 0.0, 6.0),
            Fx::Shadow => (e(3, 24), 24.0, 0.0, 0.0),
            Fx::Spark => (e(6, 21), 28.0, 0.0, 0.0),
            Fx::Holy => (e(7, 22), 64.0, 0.0, 0.0),
            // Patlamalar 3x3 hücrelik; hücre konumu sol üst köşe
            Fx::BlastFire => (e(0, 0), 96.0, 0.0, 0.0),
            Fx::BlastFrost => (e(3, 6), 96.0, 0.0, 0.0),
            Fx::BlastDark => (e(0, 3), 96.0, 0.0, 0.0),
            // Yalnızca sayfadan çizilirler (hücre kullanılmaz)
            Fx::Lightning => (e(6, 21), 144.0, 0.0, 0.0),
            Fx::Heal => (e(6, 21), 64.0, 0.0, 0.0),
        }
    }

    fn big(self) -> bool {
        matches!(self, Fx::BlastFire | Fx::BlastFrost | Fx::BlastDark)
    }
}

const ALL_FX: [Fx; 17] = [
    Fx::Holy,
    Fx::MagicBolt,
    Fx::Arrow,
    Fx::Bone,
    Fx::Skull,
    Fx::Fireball,
    Fx::Flame,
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

/// Efekt sayfası (Pixlender ya da Movix) (varsa DawnLike hücresinin yerine kullanılır)
fn sheet_of(fx: Fx) -> Option<&'static str> {
    match fx {
        Fx::Arrow => Some("efektler/ok_14_three_quarter_3b"),
        Fx::Fireball => Some("efektler/ates_topu_16_three_quarter_3b"),
        Fx::Shadow => Some("efektler/karanlik_mermi_16_three_quarter_3b"),
        Fx::BlastFire => Some("efektler/bomba_patlama_32_three_quarter"),
        Fx::Ice => Some("efektler/buz_oku_28_three_quarter"),
        Fx::Lightning => Some("efektler/simsek_carpma_48_three_quarter"),
        Fx::Heal => Some("efektler/iyilesme_32_three_quarter"),
        _ => None,
    }
}

/// Bir efektin görseli
enum FxLook {
    Cell(Art),
    Sheet(Clip),
}

impl FxLook {
    /// `size` ekrandaki boyut: sayfalar keskin kalsın diye tam sayı katına yuvarlanır
    fn make(&self, size: f32) -> ((Sprite, Anchor), Anim2) {
        match self {
            FxLook::Cell(art) => ((art.sprite(size), Anchor::CENTER), Anim2::new(art, 0.0)),
            FxLook::Sheet(clip) => {
                let biggest = clip.info.frame[0].max(clip.info.frame[1]) as f32;
                // Çok büyütülünce pikseller kaba durur: en fazla 4 kat
                let scale = (size / biggest).round().clamp(1.0, 4.0);
                // Satır 0 sağa bakar; mermi yönüne göre döndürülür
                (clip.sprite(scale, 0), Anim2::sheet(clip, 0))
            }
        }
    }
}

#[derive(Resource)]
pub struct FxArt(HashMap<Fx, FxLook>);

impl FxArt {
    /// Mermi gibi kullanılacak görsel: (sprite, animasyon, dönüş düzeltmesi, dönme hızı)
    pub fn sprite(&self, fx: Fx, scale: f32) -> ((Sprite, Anchor), Anim2, f32, f32) {
        let (_, size, rot, spin) = fx.look();
        let look = &self.0[&fx];
        let (sprite, anim) = look.make(size * scale);
        // Yeni sayfalarda görsel zaten sağa bakar ve dönmez
        let (rot, spin) = if matches!(look, FxLook::Sheet(_)) { (0.0, 0.0) } else { (rot, spin) };
        (sprite, anim, rot, spin)
    }
}

/// Kendi etrafında döner (kemik, ağ)
#[derive(Component)]
pub struct Spin(pub f32);

/// Kısa ömürlü efekt: büyüyüp söner
#[derive(Component)]
struct Burst {
    life: f32,
    max: f32,
    /// Sayfa animasyonu büyüyüp sönmeyi kendi içinde çiziyor
    sheet: bool,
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
            .add_systems(Update, (spawn_bursts, tick_bursts, spin).run_if(in_state(GameState::Playing)));
    }
}

fn load(mut commands: Commands, server: Res<AssetServer>, mut layouts: ResMut<Assets<TextureAtlasLayout>>) {
    let map = ALL_FX
        .iter()
        .map(|fx| {
            if let Some(key) = sheet_of(*fx) {
                return (*fx, FxLook::Sheet(Clip::load(crate::sheets::sheet(key), &server, &mut layouts)));
            }
            let (cell, ..) = fx.look();
            let mut art = Art::load(cell, &server);
            if fx.big() {
                // 48x48'lik patlama
                let x = cell.col as f32 * 16.0;
                let y = cell.row as f32 * 16.0;
                art.rect = Rect::new(x, y, x + 48.0, y + 48.0);
            }
            (*fx, FxLook::Cell(art))
        })
        .collect();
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
    let look = &art.0[&fx];
    let (sprite, anim) = look.make(size);
    let (sheet, life) = match look {
        FxLook::Sheet(clip) => (true, clip.info.durations.iter().sum()),
        FxLook::Cell(_) => (false, match fx {
            Fx::Holy => 0.6,
            f if f.big() => 0.45,
            _ => 0.22,
        }),
    };
    (Burst { life, max: life, sheet }, GameEntity, sprite, anim)
}

/// İyileşen oyuncunun üstünde, onunla birlikte hareket eden şifa efekti
pub fn spawn_heal(commands: &mut Commands, art: &FxArt, player: Entity) {
    // Sayfanın pivotu halkanın merkezi: oyuncunun ayağının hizasına
    commands.spawn((burst(art, Fx::Heal, 64.0), ChildOf(player), Transform::from_xyz(0.0, -26.0, 0.5)));
}

fn tick_bursts(mut commands: Commands, time: Res<Time>, mut q: Query<(Entity, &mut Burst, &mut Sprite, &mut Transform)>) {
    for (e, mut b, mut sprite, mut t) in &mut q {
        b.life -= time.delta_secs();
        if b.life <= 0.0 {
            commands.entity(e).despawn();
            continue;
        }
        if b.sheet {
            sprite.color = Color::WHITE.with_alpha(alpha());
            continue;
        }
        let k = 1.0 - b.life / b.max;
        t.scale = Vec3::splat(0.7 + k * 0.5);
        sprite.color = Color::WHITE.with_alpha((1.0 - k * k).clamp(0.0, 1.0) * alpha());
    }
}

fn spin(time: Res<Time>, mut q: Query<(&Spin, &mut Transform)>) {
    for (s, mut t) in &mut q {
        t.rotate_z(s.0 * time.delta_secs());
    }
}
