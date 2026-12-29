//! Movix ile çizilen efekt şeritleri: `assets/chars/efektler/rv_*.png`, kareler yan yana tek sıra.
//! Kare boyu, pivot ve süreler aşağıdaki tabloda.

use crate::GameState;
use crate::abilities::EnemyHazard;
use crate::enemy::EnemyBolt;
use bevy::prelude::*;
use bevy::sprite::Anchor;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Art {
    Whip,
    Sword,
    Frost,
    Quake,
    Pillar,
    Lance,
    Shield,
    Boomerang,
    Trap,
    Pool,
    Ready,
    Danger,
    IceZone,
    RainZone,
    /// Çağırıcı'nın kuzgunu ve feneri
    Raven,
    Lantern,
    /// Çağırma mührü: ölüler (Nekromant) ve ruhlar (Çağırıcı)
    CallDead,
    CallSpirit,
    /// Dikişli Dev'in kancası, Mimik Kral'ın dili
    Hook,
    Chain,
    Tongue,
    TongueTip,
}

struct Def {
    art: Art,
    name: &'static str,
    frame: (u32, u32),
    pivot: (f32, f32),
    durations: &'static [f32],
    looping: bool,
}

const fn d(art: Art, name: &'static str, frame: (u32, u32), pivot: (f32, f32), durations: &'static [f32], looping: bool) -> Def {
    Def { art, name, frame, pivot, durations, looping }
}

/// Sıra `Art` ile aynı olmalı
const DEFS: [Def; 22] = [
    d(Art::Whip, "kirbac", (96, 40), (8.0, 22.0), &[0.05, 0.035, 0.035, 0.07, 0.06, 0.07], false),
    d(Art::Sword, "kilic", (56, 56), (28.0, 28.0), &[0.04, 0.04, 0.05, 0.06, 0.07], false),
    d(Art::Frost, "don", (128, 128), (64.0, 64.0), &[0.05, 0.05, 0.06, 0.06, 0.07, 0.08, 0.09], false),
    d(Art::Quake, "deprem", (32, 32), (16.0, 24.0), &[0.05, 0.05, 0.06, 0.07, 0.08, 0.1], false),
    d(Art::Pillar, "sutun", (32, 64), (16.0, 56.0), &[0.06, 0.04, 0.06, 0.07, 0.07, 0.08, 0.09], false),
    d(Art::Lance, "mizrak", (32, 12), (16.0, 6.0), &[0.07; 4], true),
    d(Art::Shield, "kalkan", (26, 26), (13.0, 13.0), &[0.06; 4], true),
    d(Art::Boomerang, "bumerang", (26, 26), (13.0, 13.0), &[0.055; 4], true),
    d(Art::Trap, "kapan", (30, 22), (15.0, 11.0), &[0.2; 2], false),
    d(Art::Pool, "su_alani", (64, 64), (32.0, 32.0), &[0.09; 8], true),
    d(Art::Ready, "hazir", (40, 24), (20.0, 16.0), &[0.08; 8], true),
    d(Art::Danger, "tehlike", (16, 16), (8.0, 8.0), &[0.09; 4], true),
    d(Art::IceZone, "buz_alani", (64, 64), (32.0, 32.0), &[0.1; 8], true),
    d(Art::RainZone, "ok_alani", (128, 128), (64.0, 64.0), &[0.08; 8], true),
    d(Art::Raven, "kuzgun", (24, 20), (12.0, 10.0), &[0.07; 4], true),
    d(Art::Lantern, "fener", (20, 38), (10.0, 34.0), &[0.14; 4], true),
    d(Art::CallDead, "cagri_olu", (48, 32), (24.0, 20.0), &[0.09; 8], false),
    d(Art::CallSpirit, "cagri_ruh", (48, 32), (24.0, 20.0), &[0.07; 8], false),
    d(Art::Hook, "kanca", (20, 16), (3.0, 8.0), &[0.1], true),
    d(Art::Chain, "zincir", (10, 8), (5.0, 4.0), &[0.1], true),
    d(Art::Tongue, "dil", (10, 8), (5.0, 4.0), &[0.1], true),
    d(Art::TongueTip, "dil_ucu", (18, 16), (4.0, 8.0), &[0.1], true),
];

#[derive(Resource)]
pub struct Strips(Vec<(Handle<Image>, Handle<TextureAtlasLayout>)>);

impl Strips {
    /// `index`. karede duran görsel, `scale` kat büyütülmüş
    pub fn frame(&self, art: Art, index: usize, scale: f32) -> (Sprite, Anchor) {
        let def = &DEFS[art as usize];
        let (image, layout) = self.0[art as usize].clone();
        let size = Vec2::new(def.frame.0 as f32, def.frame.1 as f32);
        let sprite = Sprite {
            image,
            texture_atlas: Some(TextureAtlas { layout, index }),
            custom_size: Some(size * scale),
            color: Color::WHITE.with_alpha(crate::fx::alpha()),
            ..default()
        };
        (sprite, Anchor(Vec2::new(def.pivot.0 / size.x - 0.5, 0.5 - def.pivot.1 / size.y)))
    }

    /// Oynayan görsel: döngü değilse son karede varlık silinir
    pub fn play(&self, art: Art, scale: f32) -> (Sprite, Anchor, StripAnim) {
        let (sprite, anchor) = self.frame(art, 0, scale);
        (sprite, anchor, StripAnim { art, frame: 0, timer: 0.0 })
    }
}

#[derive(Component)]
pub struct StripAnim {
    art: Art,
    frame: usize,
    timer: f32,
}

pub struct StripsPlugin;

impl Plugin for StripsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, load)
            .add_systems(Update, (dress_bolts, bolt_tails, dress_ice, animate).run_if(in_state(GameState::Playing)));
    }
}

fn load(mut commands: Commands, server: Res<AssetServer>, mut layouts: ResMut<Assets<TextureAtlasLayout>>) {
    let list = DEFS
        .iter()
        .map(|d| {
            let size = UVec2::new(d.frame.0, d.frame.1);
            (
                server.load(format!("chars/efektler/rv_{}.png", d.name)),
                layouts.add(TextureAtlasLayout::from_grid(size, d.durations.len() as u32, 1, None, None)),
            )
        })
        .collect();
    commands.insert_resource(Strips(list));
}

fn animate(mut commands: Commands, time: Res<Time>, mut q: Query<(Entity, &mut StripAnim, &mut Sprite)>) {
    let dt = time.delta_secs();
    for (e, mut a, mut sprite) in &mut q {
        let def = &DEFS[a.art as usize];
        a.timer += dt;
        while a.timer >= def.durations[a.frame] {
            a.timer -= def.durations[a.frame];
            if a.frame + 1 < def.durations.len() {
                a.frame += 1;
            } else if def.looping {
                a.frame = 0;
            } else {
                commands.entity(e).despawn();
                break;
            }
        }
        if let Some(atlas) = &mut sprite.texture_atlas {
            atlas.index = a.frame;
        }
    }
}

/// Düşman mermisinin z'si: kendi silahlarımızın (8-9.6) hep üstünde
const BOLT_Z: f32 = 10.8;

/// Mermi kuyruğu: atışın hangi yönden (kimden) geldiğini gösterir
#[derive(Component)]
struct BoltTail(Entity);

/// Kuyruğun mermiden geriye uzaklığı
const TAIL_BACK: f32 = 28.0;

/// Düşman mermileri kendi mermilerimizin arasında kaybolmasın: en üstte çizilir, altında dolu
/// kırmızı bir yuvarlak ve arkasında kırmızı bir iz taşır
fn dress_bolts(mut commands: Commands, glow: Res<crate::glow::Glow>, mut q: Query<(Entity, &mut Transform, &EnemyBolt), Added<EnemyBolt>>) {
    for (e, mut t, bolt) in &mut q {
        t.translation.z = BOLT_Z;
        commands.entity(e).with_child((
            Sprite { image: glow.orb.clone(), custom_size: Some(Vec2::splat(32.0)), ..default() },
            Transform::from_xyz(0.0, 0.0, -0.3),
        ));
        let dir = bolt.vel.normalize_or(Vec2::X);
        commands.spawn((
            BoltTail(e),
            crate::GameEntity,
            Sprite { image: glow.soft.clone(), color: Color::srgba(1.0, 0.12, 0.22, 0.75), custom_size: Some(Vec2::new(56.0, 14.0)), ..default() },
            Transform::from_translation((t.translation.truncate() - dir * TAIL_BACK).extend(BOLT_Z - 0.5))
                .with_rotation(Quat::from_rotation_z(dir.to_angle())),
        ));
    }
}

fn bolt_tails(mut commands: Commands, bolts: Query<(&Transform, &EnemyBolt), Without<BoltTail>>, mut q: Query<(Entity, &BoltTail, &mut Transform)>) {
    for (e, tail, mut t) in &mut q {
        let Ok((bt, bolt)) = bolts.get(tail.0) else {
            commands.entity(e).despawn();
            continue;
        };
        let dir = bolt.vel.normalize_or(Vec2::X);
        t.translation = (bt.translation.truncate() - dir * TAIL_BACK).extend(BOLT_Z - 0.5);
    }
}

/// Lich'in yavaşlatan buz alanı düz bir daire olmasın: üstüne kaynayan buz çizilir
fn dress_ice(mut commands: Commands, strips: Res<Strips>, q: Query<(Entity, &EnemyHazard), Added<EnemyHazard>>) {
    for (e, h) in &q {
        if h.poison() {
            // Cadı'nın zehri: kaynayan yeşil birikinti
            let (mut look, anchor, anim) = strips.play(Art::Pool, 1.0);
            look.custom_size = Some(Vec2::splat(64.0 / 30.0));
            // Soluk: üst üste binen birikintiler ekranı kaplamasın
            look.color = Color::srgba(0.5, 0.8, 0.3, 0.3);
            commands.entity(e).with_child((look, anchor, anim, Transform::from_xyz(0.0, 0.0, 0.0001)));
        } else if h.slow > 0.0 && h.linger > 0.5 {
            let (mut look, anchor, anim) = strips.play(Art::IceZone, 1.0);
            // Ebeveyn yarıçap kadar ölçekli; 64px karede buz yarıçapı ~30px
            look.custom_size = Some(Vec2::splat(64.0 / 30.0));
            look.color.set_alpha(0.8);
            commands.entity(e).with_child((look, anchor, anim, Transform::from_xyz(0.0, 0.0, 0.0001)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tanimlar_sirayla_ve_dosyalari_var() {
        for (i, d) in DEFS.iter().enumerate() {
            assert_eq!(d.art as usize, i);
            let path = format!("{}/assets/chars/efektler/rv_{}.png", env!("CARGO_MANIFEST_DIR"), d.name);
            let bytes = std::fs::read(&path).expect(&path);
            // PNG başlığındaki genişlik ve yükseklik tanımla uyuşmalı
            let at = |o: usize| u32::from_be_bytes(bytes[o..o + 4].try_into().unwrap());
            assert_eq!((at(16), at(20)), (d.frame.0 * d.durations.len() as u32, d.frame.1), "{}", d.name);
        }
    }
}
