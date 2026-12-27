//! Saldırı efektleri: mermi görselleri, isabet kıvılcımları ve patlamalar.
//!
//! Pixlender efekt sayfaları kullanılır; özel sayfası olmayan türler DawnLike'ın
//! `Objects/Effect0/1.png` ve `Items/Ammo.png` hücrelerinden çizilir.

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

    fn world_pixels(self) -> bool {
        matches!(self, Fx::Ice | Fx::BlastFrost)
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
        Fx::Ice => Some("efektler/buz_kristali_12_three_quarter_3b"),
        Fx::BlastFrost => Some("efektler/buz_patlama_24_three_quarter_3b"),
        Fx::Holy => Some("efektler/iyilesme_alani_yesil_24_three_quarter_3b"),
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
    /// Buz tam 2× çizilir; diğer sayfalar tam sayı katına yuvarlanır.
    fn make(&self, fx: Fx, size: f32) -> ((Sprite, Anchor), Anim2) {
        match self {
            FxLook::Cell(art) => ((art.sprite(size), Anchor::CENTER), Anim2::new(art, 0.0)),
            FxLook::Sheet(clip) => {
                let biggest = clip.info.frame[0].max(clip.info.frame[1]) as f32;
                // Çok büyütülünce pikseller kaba durur: en fazla 4 kat
                let scale = if fx.world_pixels() { crate::ground::SCALE } else { (size / biggest).round().clamp(1.0, 4.0) };
                // Buz kristalinin yön satırını `projectile` seçer.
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
        let (sprite, anim) = look.make(fx, size * scale);
        // Yeni sayfalarda görsel zaten sağa bakar ve dönmez
        let (rot, spin) = if matches!(look, FxLook::Sheet(_)) { (0.0, 0.0) } else { (rot, spin) };
        (sprite, anim, rot, spin)
    }

    /// Buz kristalinde pikseli döndürmek yerine sayfanın sekiz yönünden birini seçer.
    pub fn projectile(&self, fx: Fx, dir: Vec2) -> ((Sprite, Anchor), Anim2, Quat, f32) {
        if fx == Fx::Ice {
            if let FxLook::Sheet(clip) = &self.0[&fx] {
                // Sağ=0, ön-sağ=1, ön=2 ... arka-sağ=7; dünya y ekseni yukarı.
                let row = (-(dir.to_angle() / (PI / 4.0)).round() as i32).rem_euclid(8) as u32;
                return (clip.sprite(crate::ground::SCALE, clip.row_index(row, 0)), Anim2::sheet(clip, row), Quat::IDENTITY, 0.0);
            }
        }
        let (sprite, anim, rot, spin) = self.sprite(fx, 1.0);
        (sprite, anim, Quat::from_rotation_z(dir.to_angle() + rot), spin)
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
    let (sprite, anim) = look.make(fx, size);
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn clip(fx: Fx) -> Clip {
        Clip { image: default(), layout: default(), info: crate::sheets::sheet(sheet_of(fx).unwrap()) }
    }

    #[test]
    fn buz_mermisi_sekiz_yonde_donmeden_iki_kat_cizilir() {
        let clip = clip(Fx::Ice);
        let art = FxArt(HashMap::from([(Fx::Ice, FxLook::Sheet(clip.clone()))]));
        for row in 0..8 {
            let dir = Vec2::from_angle(-(row as f32) * PI / 4.0);
            let ((sprite, _), _, rotation, spin) = art.projectile(Fx::Ice, dir);
            assert_eq!(sprite.custom_size, Some(Vec2::new(34.0, 18.0)));
            assert_eq!(sprite.texture_atlas.unwrap().index, clip.row_index(row, 0));
            assert_eq!(rotation, Quat::IDENTITY);
            assert_eq!(spin, 0.0);
        }
    }

    #[test]
    fn buz_patlamasi_alan_buyuklugunden_ve_zamandan_bagimsiz_iki_kat_kalir() {
        let mut app = App::new();
        app.insert_resource(Time::<()>::default())
            .insert_resource(FxArt(HashMap::from([(Fx::BlastFrost, FxLook::Sheet(clip(Fx::BlastFrost)))])))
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
