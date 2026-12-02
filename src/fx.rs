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

/// Oyuncu efektlerinin saydamlık çarpanı (0.2 - 1.0)
pub fn alpha() -> f32 {
    FX_ALPHA.load(std::sync::atomic::Ordering::Relaxed) as f32 / 10.0
}

/// Mermi / efekt görünümleri
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Fx {
    /// Oyuncunun Sihirli Ok'u: kuyruklu büyü mermisi
    MagicBolt,
    /// Okçu oku
    Arrow,
    /// İskelet kemiği / Liç kemik halkası: dönen hilal
    Bone,
    /// Nekromant: alevli kafatası
    Skull,
    /// Ateş iblisi, iblis, ejderha: ateş topu
    Fireball,
    /// Ateş iblisinin alev mermisi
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
    /// Yıldırım Asası: gökten inen yıldırım (tabanı hedefte)
    Bolt,
    /// Patlamalar (48x48)
    BlastFire,
    BlastFrost,
    BlastDark,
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
            Fx::Bone => (e(0, 25), 28.0, 0.0, 0.0),
            Fx::Skull => (e(0, 23), 28.0, 0.0, 0.0),
            Fx::Fireball => (e(1, 24), 24.0, 0.0, 0.0),
            Fx::Flame => (e(1, 21), 28.0, 0.0, 0.0),
            Fx::Web => (e(0, 24), 22.0, 0.0, 0.0),
            Fx::Blood => (e(5, 24), 22.0, 0.0, 0.0),
            Fx::Ice => (e(2, 21), 26.0, 0.0, 6.0),
            Fx::Shadow => (e(3, 24), 24.0, 0.0, 0.0),
            Fx::Spark => (e(6, 21), 28.0, 0.0, 0.0),
            Fx::Holy => (e(7, 22), 64.0, 0.0, 0.0),
            Fx::Bolt => (e(6, 21), 560.0, 0.0, 0.0),
            // Patlamalar 3x3 hücrelik; hücre konumu sol üst köşe
            Fx::BlastFire => (e(0, 0), 96.0, 0.0, 0.0),
            Fx::BlastFrost => (e(3, 6), 96.0, 0.0, 0.0),
            Fx::BlastDark => (e(0, 3), 96.0, 0.0, 0.0),
        }
    }

    fn big(self) -> bool {
        matches!(self, Fx::BlastFire | Fx::BlastFrost | Fx::BlastDark)
    }

    pub(crate) fn world_pixels(self) -> bool {
        matches!(self, Fx::Ice | Fx::BlastFire | Fx::BlastFrost | Fx::Bolt | Fx::Holy | Fx::Blood | Fx::MagicBolt | Fx::Skull | Fx::BlastDark | Fx::Web | Fx::Spark | Fx::Bone | Fx::Flame)
    }
}

const ALL_FX: [Fx; 16] = [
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
    Fx::Bolt,
    Fx::BlastFire,
    Fx::BlastFrost,
    Fx::BlastDark,
];

/// Pixlender paketindeki efekt sayfası (varsa DawnLike hücresinin yerine kullanılır)
fn sheet_of(fx: Fx) -> Option<&'static str> {
    match fx {
        Fx::Bone => Some("efektler/kemik_14_three_quarter_3b"),
        Fx::Web => Some("efektler/ag_26_three_quarter_3b"),
        Fx::Flame => Some("efektler/alev_13_three_quarter_3b"),
        Fx::Spark => Some("efektler/kivilcim_12_three_quarter_3b"),
        Fx::Arrow => Some("efektler/ok_14_three_quarter_3b"),
        Fx::Fireball => Some("efektler/ates_topu_16_three_quarter_3b"),
        Fx::Shadow => Some("efektler/karanlik_mermi_16_three_quarter_3b"),
        Fx::BlastFire => Some("efektler/ates_patlama_24_three_quarter_3b"),
        Fx::Skull => Some("efektler/alevli_kafatasi_14_three_quarter_3b"),
        Fx::Blood => Some("efektler/kan_kuresi_12_three_quarter_3b"),
        Fx::MagicBolt => Some("efektler/buyu_mermisi_16_three_quarter_3b"),
        Fx::BlastDark => Some("efektler/karanlik_patlama_24_three_quarter_3b"),
        Fx::Ice => Some("efektler/buz_kristali_12_three_quarter_3b"),
        Fx::BlastFrost => Some("efektler/buz_patlama_24_three_quarter_3b"),
        Fx::Holy => Some("efektler/iyilesme_alani_yesil_24_three_quarter_3b"),
        Fx::Bolt => Some("efektler/yildirim_288_three_quarter_3b"),
    }
}

/// Bir efektin görseli
enum FxLook {
    Cell(Art),
    Sheet(Clip),
}

impl FxLook {
    /// Dünya pikseli kullanan efektler tam 2× çizilir; diğerleri tam sayı katına yuvarlanır.
    fn make(&self, fx: Fx, size: f32) -> ((Sprite, Anchor), Anim2) {
        match self {
            FxLook::Cell(art) => {
                let mut sprite = art.sprite(size);
                if fx.world_pixels() {
                    sprite.custom_size = Some(art.rect.size() * crate::ground::SCALE);
                }
                ((sprite, Anchor::CENTER), Anim2::new(art, 0.0))
            }
            FxLook::Sheet(clip) => {
                let biggest = clip.info.frame[0].max(clip.info.frame[1]) as f32;
                // Çok büyütülünce pikseller kaba durur: en fazla 4 kat
                let scale = if fx.world_pixels() { crate::ground::SCALE } else { (size / biggest).round().clamp(1.0, 4.0) };
                // Yönlü mermilerin satırını `projectile` seçer.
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

    /// Sabit ölçekli mermilerde pikseli döndürmek yerine sekiz yönden birini seçer.
    pub fn projectile(&self, fx: Fx, dir: Vec2) -> ((Sprite, Anchor), Anim2, Quat, f32) {
        if matches!(fx, Fx::Ice | Fx::Blood | Fx::MagicBolt | Fx::Skull | Fx::Flame) {
            if let FxLook::Sheet(clip) = &self.0[&fx] {
                // Sağ=0, ön-sağ=1, ön=2 ... arka-sağ=7; dünya y ekseni yukarı.
                let row = (-(dir.to_angle() / (PI / 4.0)).round() as i32).rem_euclid(8) as u32;
                return (clip.sprite(crate::ground::SCALE, clip.row_index(row, 0)), Anim2::sheet(clip, row), Quat::IDENTITY, 0.0);
            }
        }
        let (sprite, anim, rot, spin) = self.sprite(fx, 1.0);
        let rotation = if matches!(fx, Fx::Bone | Fx::Web) { Quat::IDENTITY } else { Quat::from_rotation_z(dir.to_angle() + rot) };
        (sprite, anim, rotation, spin)
    }
}

/// Kendi etrafında döner (örneğin bumerang); kemik ve ağ sayfa kareleriyle döner.
#[derive(Component)]
pub struct Spin(pub f32);

/// Kısa ömürlü efekt: büyüyüp söner
#[derive(Component)]
struct Burst {
    life: f32,
    max: f32,
    size: f32,
    /// Büyüyerek söner; sabit piksel ölçekli efektler büyümez.
    grow: bool,
    /// Ateşin ve kıvılcımın sönüşünü sayfanın kareleri çizer.
    fade: bool,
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
        let (sprite, anim) = art.0[&msg.fx].make(msg.fx, msg.size);
        let life = match msg.fx {
            Fx::Holy => 0.6,
            // 5 kare, 18 fps
            Fx::Bolt => 0.3,
            Fx::BlastFire | Fx::BlastDark | Fx::Spark => crate::sheets::sheet(sheet_of(msg.fx).unwrap()).durations.iter().sum(),
            f if f.big() => 0.45,
            _ => 0.22,
        };
        commands.spawn((
            Burst { life, max: life, size: msg.size, grow: msg.fx != Fx::Bolt && !msg.fx.world_pixels(), fade: !matches!(msg.fx, Fx::BlastFire | Fx::Spark) },
            GameEntity,
            sprite,
            anim,
            Transform::from_translation(msg.pos.extend(if msg.fx.big() { 9.5 } else { 9.0 })),
        ));
    }
}

fn tick_bursts(mut commands: Commands, time: Res<Time>, mut q: Query<(Entity, &mut Burst, &mut Sprite, &mut Transform)>) {
    for (e, mut b, mut sprite, mut t) in &mut q {
        b.life -= time.delta_secs();
        if b.life <= 0.0 {
            commands.entity(e).despawn();
            continue;
        }
        let k = 1.0 - b.life / b.max;
        if b.grow {
            t.scale = Vec3::splat(0.7 + k * 0.5);
        }
        let opacity = if b.fade { (1.0 - k * k).clamp(0.0, 1.0) } else { 1.0 };
        sprite.color = Color::WHITE.with_alpha(opacity * alpha());
        let _ = b.size;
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
    fn yeni_efekt_sayfalari_yuklenir_ve_json_bilgileriyle_eslesir() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin {
            file_path: format!("{}/assets", env!("CARGO_MANIFEST_DIR")),
            ..default()
        }, bevy::image::ImagePlugin::default_nearest()))
            .init_asset::<TextureAtlasLayout>()
            .register_asset_loader(bevy::image::ImageLoader::new(bevy::image::CompressedImageFormats::NONE));
        let mut loaded = Vec::new();
        for (fx, source) in [
            (Fx::Arrow, include_str!("../assets/chars/efektler/ok_14_three_quarter_3b.json")),
            (Fx::Fireball, include_str!("../assets/chars/efektler/ates_topu_16_three_quarter_3b.json")),
            (Fx::Shadow, include_str!("../assets/chars/efektler/karanlik_mermi_16_three_quarter_3b.json")),
            (Fx::BlastFire, include_str!("../assets/chars/efektler/ates_patlama_24_three_quarter_3b.json")),
            (Fx::Holy, include_str!("../assets/chars/efektler/iyilesme_alani_yesil_24_three_quarter_3b.json")),
            (Fx::Bone, include_str!("../assets/chars/efektler/kemik_14_three_quarter_3b.json")),
            (Fx::Web, include_str!("../assets/chars/efektler/ag_26_three_quarter_3b.json")),
            (Fx::Flame, include_str!("../assets/chars/efektler/alev_13_three_quarter_3b.json")),
            (Fx::Spark, include_str!("../assets/chars/efektler/kivilcim_12_three_quarter_3b.json")),
            (Fx::Ice, include_str!("../assets/chars/efektler/buz_kristali_12_three_quarter_3b.json")),
            (Fx::Bolt, include_str!("../assets/chars/efektler/yildirim_288_three_quarter_3b.json")),
            (Fx::BlastFrost, include_str!("../assets/chars/efektler/buz_patlama_24_three_quarter_3b.json")),
            (Fx::Skull, include_str!("../assets/chars/efektler/alevli_kafatasi_14_three_quarter_3b.json")),
            (Fx::Blood, include_str!("../assets/chars/efektler/kan_kuresi_12_three_quarter_3b.json")),
            (Fx::MagicBolt, include_str!("../assets/chars/efektler/buyu_mermisi_16_three_quarter_3b.json")),
            (Fx::BlastDark, include_str!("../assets/chars/efektler/karanlik_patlama_24_three_quarter_3b.json")),
        ] {
            let json: serde_json::Value = serde_json::from_str(source).unwrap();
            let info = clip(fx).info;
            assert_eq!(info.frame, serde_json::from_value::<[u32; 2]>(json["frame_size"].clone()).unwrap());
            assert_eq!(info.pivot, serde_json::from_value::<[f32; 2]>(json["pivot"].clone()).unwrap());
            assert_eq!(info.durations, serde_json::from_value::<Vec<f32>>(json["durations"].clone()).unwrap());
            assert_eq!(info.frames as u64, json["frames"].as_u64().unwrap());
            assert_eq!(info.dirs as usize, json["directions"].as_array().unwrap().len());
            assert_eq!(info.looping, json["loop"].as_bool().unwrap());
            assert_eq!(info.res, json["resolution"].as_f64().unwrap() as f32);
            assert!(info.effect);
            let world = app.world_mut();
            let server = world.resource::<AssetServer>().clone();
            let sheet = Clip::load(info, &server, &mut world.resource_mut::<Assets<TextureAtlasLayout>>());
            let atlas = world.resource::<Assets<TextureAtlasLayout>>().get(&sheet.layout).unwrap();
            assert_eq!(atlas.textures.len(), (info.frames * info.dirs) as usize);
            assert_eq!(atlas.textures[0].size(), UVec2::from(info.frame));
            loaded.push(sheet);
        }
        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        loop {
            app.update();
            let images = app.world().resource::<Assets<Image>>();
            if loaded.iter().all(|c| images.get(&c.image).is_some()) { break; }
            assert!(std::time::Instant::now() < deadline, "efekt PNG'leri yüklenemedi");
            std::thread::sleep(Duration::from_millis(10));
        }
        for sheet in loaded {
            let image = app.world().resource::<Assets<Image>>().get(&sheet.image).unwrap();
            assert_eq!(image.size(), UVec2::new(sheet.info.frame[0] * sheet.info.frames, sheet.info.frame[1] * sheet.info.dirs));
        }
    }

    #[test]
    fn yeni_mermiler_sekiz_yonde_pivotta_donmeden_iki_kat_cizilir() {
        for fx in [Fx::Blood, Fx::MagicBolt, Fx::Skull, Fx::Flame] {
            let clip = clip(fx);
            let art = FxArt(HashMap::from([(fx, FxLook::Sheet(clip.clone()))]));
            for row in 0..8 {
                let dir = Vec2::from_angle(-(row as f32) * PI / 4.0);
                let ((sprite, anchor), _, rotation, spin) = art.projectile(fx, dir);
                assert_eq!(sprite.custom_size, Some(Vec2::from(clip.info.frame.map(|v| v as f32)) * 2.0));
                assert_eq!(anchor, clip.anchor());
                assert_eq!(sprite.texture_atlas.unwrap().index, clip.row_index(row, 0));
                assert_eq!(rotation, Quat::IDENTITY);
                assert_eq!(spin, 0.0);
                let mut world = World::new();
                crate::abilities::bolt(&mut world.commands(), &art, Vec2::ZERO, dir, 200.0, 10.0, fx);
                world.flush();
                let (bolt, transform) = world.query::<(&crate::enemy::EnemyBolt, &Transform)>().single(&world).unwrap();
                assert!(!bolt.pulse);
                assert_eq!(transform.rotation, Quat::IDENTITY);
                assert_eq!(transform.scale, Vec3::ONE);
            }
            for scale in [0.5, 1.0, 4.0] {
                assert_eq!(art.sprite(fx, scale).0.0.custom_size,
                    Some(Vec2::from(clip.info.frame.map(|v| v as f32)) * 2.0));
            }
        }
    }

    #[test]
    fn kemik_ve_ag_karelerle_doner_pikselleri_donmez_ve_nabizla_buyumez() {
        for (fx, frames, size) in [(Fx::Bone, 8, Vec2::splat(26.0)), (Fx::Web, 4, Vec2::new(54.0, 56.0))] {
            let clip = clip(fx);
            assert_eq!(clip.info.frames, frames);
            assert!(clip.info.looping);
            if fx == Fx::Bone {
                let period: f32 = clip.info.durations.iter().sum();
                assert!((2.0 * PI / period - 12.0).abs() < 0.02);
            }
            let art = FxArt(HashMap::from([(fx, FxLook::Sheet(clip.clone()))]));
            for angle in [0.0, 0.3, PI / 4.0, PI, -2.1] {
                let dir = Vec2::from_angle(angle);
                let ((sprite, anchor), _, rotation, spin) = art.projectile(fx, dir);
                assert_eq!(sprite.custom_size, Some(size));
                assert_eq!(anchor, clip.anchor());
                assert_eq!(rotation, Quat::IDENTITY);
                assert_eq!(spin, 0.0);
            }
            let mut app = App::new();
            app.insert_resource(Time::<()>::default())
                .insert_resource(State::new(GameState::Playing))
                .add_plugins(crate::sprites::SpritesPlugin);
            crate::abilities::bolt(&mut app.world_mut().commands(), &art, Vec2::ZERO,
                Vec2::new(1.0, 2.0).normalize(), 200.0, 10.0, fx);
            app.world_mut().flush();
            for step in 0..frames * 3 {
                app.update();
                let world = app.world_mut();
                let (sprite, transform, bolt, spin) = world.query::<(&Sprite, &Transform, &crate::enemy::EnemyBolt, Option<&Spin>)>()
                    .single(world).unwrap();
                assert_eq!(sprite.texture_atlas.as_ref().unwrap().index, (step % frames) as usize);
                assert_eq!(sprite.custom_size, Some(size));
                assert_eq!(transform.rotation, Quat::IDENTITY);
                assert_eq!(transform.scale, Vec3::ONE);
                assert!(spin.is_none());
                assert!(!bolt.pulse);
                assert_eq!(bolt.hit_radius, if fx == Fx::Web { 24.0 } else { crate::player::PLAYER_RADIUS + 7.0 });
                world.resource_mut::<Time>().advance_by(Duration::from_secs_f32(clip.info.durations[(step % frames) as usize] + 0.000001));
            }
        }
    }

    #[test]
    fn karanlik_patlama_buyumeden_iki_kat_kalir() {
        assert!(!clip(Fx::BlastDark).info.looping);
        assert_eq!(clip(Fx::BlastDark).info.frames, 7);
        sabit_patlama(Fx::BlastDark, Vec2::new(48.0, 46.0));
    }

    #[test]
    fn kivilcim_bes_kareyi_bir_kez_iki_kat_oynatir_sonra_silinir_ve_siniri_korur() {
        let clip = clip(Fx::Spark);
        assert_eq!(clip.info.frames, 5);
        assert!(!clip.info.looping);
        let mut app = App::new();
        app.insert_resource(Time::<()>::default())
            .insert_resource(State::new(GameState::Playing))
            .insert_resource(FxArt(HashMap::from([(Fx::Spark, FxLook::Sheet(clip.clone()))])))
            .add_message::<BurstMsg>()
            .add_plugins(crate::sprites::SpritesPlugin)
            .add_systems(Update, spawn_bursts.before(crate::GameSet::Movement))
            .add_systems(PostUpdate, tick_bursts);
        for i in 0..MAX_SPARKS * 3 {
            let size = [26.0, 48.0, 56.0][i % 3];
            app.world_mut().write_message(BurstMsg { fx: Fx::Spark, pos: Vec2::ZERO, size });
        }
        for frame in 0..5 {
            app.update();
            let world = app.world_mut();
            assert_eq!(world.query::<&Burst>().iter(world).count(), MAX_SPARKS);
            for (sprite, anchor, transform, burst) in world.query::<(&Sprite, &Anchor, &Transform, &Burst)>().iter(world) {
                assert_eq!(sprite.texture_atlas.as_ref().unwrap().index, frame);
                assert_eq!(sprite.custom_size, Some(Vec2::new(24.0, 28.0)));
                assert_eq!(*anchor, clip.anchor());
                assert_eq!(transform.scale, Vec3::ONE);
                assert_eq!(sprite.color.alpha(), alpha());
                assert!((burst.max - clip.info.durations.iter().sum::<f32>()).abs() < 0.000001);
            }
            world.resource_mut::<Time>().advance_by(Duration::from_secs_f32(clip.info.durations[frame] + 0.000001));
        }
        app.update();
        assert_eq!(app.world_mut().query::<&Burst>().iter(app.world()).count(), 0);
    }

    #[test]
    fn yildirim_istek_boyutundan_bagimsiz_iki_kat_ve_pivotta_cizilir() {
        let look = FxLook::Sheet(clip(Fx::Bolt));
        for size in [1.0, 560.0, 2000.0] {
            let ((sprite, anchor), _) = look.make(Fx::Bolt, size);
            assert_eq!(sprite.custom_size, Some(Vec2::new(178.0, 570.0)));
            assert_eq!(anchor.0, Vec2::new(20.0 / 89.0 - 0.5, 0.5 - 280.0 / 285.0));
        }
    }

    #[test]
    fn buz_mermisi_sekiz_yonde_donmeden_iki_kat_cizilir() {
        let clip = clip(Fx::Ice);
        let art = FxArt(HashMap::from([(Fx::Ice, FxLook::Sheet(clip.clone()))]));
        for row in 0..8 {
            let dir = Vec2::from_angle(-(row as f32) * PI / 4.0);
            let ((sprite, _), _, rotation, spin) = art.projectile(Fx::Ice, dir);
            assert_eq!(sprite.custom_size, Some(Vec2::new(30.0, 22.0)));
            assert_eq!(sprite.texture_atlas.unwrap().index, clip.row_index(row, 0));
            assert_eq!(rotation, Quat::IDENTITY);
            assert_eq!(spin, 0.0);
        }
    }

    #[test]
    fn buz_patlamasi_alan_buyuklugunden_ve_zamandan_bagimsiz_iki_kat_kalir() {
        sabit_patlama(Fx::BlastFrost, Vec2::new(54.0, 50.0));
    }

    #[test]
    fn ates_patlamasi_iki_kat_cizilir_ve_sonerken_zeminle_karismaz() {
        sabit_patlama(Fx::BlastFire, Vec2::splat(52.0));
    }

    #[test]
    fn sifa_alan_isteginden_ve_zamandan_bagimsiz_iki_kat_kalir() {
        assert!(clip(Fx::Holy).info.looping);
        sabit_patlama(Fx::Holy, Vec2::new(50.0, 52.0));
    }

    fn sabit_patlama(fx: Fx, expected: Vec2) {
        let mut app = App::new();
        app.insert_resource(Time::<()>::default())
            .insert_resource(FxArt(HashMap::from([(fx, FxLook::Sheet(clip(fx)))])))
            .add_message::<BurstMsg>()
            .add_systems(Update, (spawn_bursts, tick_bursts).chain());
        for size in [96.0, 144.0, 464.0] {
            app.world_mut().write_message(BurstMsg { fx, pos: Vec2::ZERO, size });
        }
        app.update();
        for _ in 0..4 {
            app.world_mut().resource_mut::<Time>().advance_by(Duration::from_secs_f32(0.1));
            app.update();
            let world = app.world_mut();
            assert_eq!(world.query::<&Burst>().iter(world).count(), 3);
            for (sprite, transform) in world.query::<(&Sprite, &Transform)>().iter(world) {
                assert_eq!(sprite.custom_size, Some(expected));
                assert_eq!(transform.scale, Vec3::ONE);
                if fx == Fx::BlastFire {
                    assert_eq!(sprite.color.alpha(), alpha());
                }
            }
        }
    }
}
