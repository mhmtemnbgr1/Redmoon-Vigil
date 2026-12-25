//! Vuruş hissi: ekran sarsıntısı, hasar alınca kızıl kenar, ölüm parçacıkları ve boss ölürken
//! kısa duraklama. Oyun kuralları değişmez; denge botu koşarken hepsi kapalıdır.

use crate::player::{Downed, Health, Player};
use crate::save::SaveData;
use crate::{GameEntity, GameState};
use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

#[derive(Message, Clone, Copy)]
pub enum Juice {
    /// Bir oyuncu hasar aldı
    Hurt,
    /// Yerdeki tehlikeli alan patladı (yarıçapıyla)
    Slam(f32),
    /// Elit öldü ya da büyük patlama
    BigBlast,
    /// Boss öldü
    BossDown,
    /// Sıradan bir düşman öldü
    Kill(Vec2),
}

/// En büyük sarsıntı (dünya pikseli)
const MAX_SHAKE: f32 = 9.0;
/// Aynı anda en fazla bu kadar parçacık
const MAX_BITS: usize = 160;
const BITS_PER_KILL: usize = 5;
/// Boss ölünce oyun bu süre boyunca (gerçek saniye) ağır çekime girer
const STOP_TIME: f32 = 0.22;
const STOP_SPEED: f32 = 0.15;

#[derive(Resource, Default)]
struct Feel {
    trauma: f32,
    /// Kameraya bu karede eklenen kayma (bir sonraki karenin başında geri alınır)
    offset: Vec2,
    hurt: f32,
    /// Ağır çekim: (kalan gerçek süre, önceki oyun hızı)
    stop: Option<(f32, f32)>,
    noise: u32,
}

impl Feel {
    /// -1..1 arası; oyunun rastgeleliğine dokunmasın diye kendi sayacı
    fn rand(&mut self) -> f32 {
        self.noise ^= self.noise << 13;
        self.noise ^= self.noise >> 17;
        self.noise ^= self.noise << 5;
        (self.noise % 2000) as f32 / 1000.0 - 1.0
    }
}

#[derive(Component)]
struct Bit {
    vel: Vec2,
    life: f32,
}

#[derive(Component)]
struct Edge;

pub struct JuicePlugin;

impl Plugin for JuicePlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Juice>()
            .insert_resource(Feel { noise: 0x2545_f491, ..default() })
            .add_systems(Startup, setup_edge)
            .add_systems(First, unshake)
            .add_systems(Update, (react, bits, edge, slow_motion))
            .add_systems(PostUpdate, shake.before(TransformSystems::Propagate));
    }
}

/// Ortası saydam, kenarları kızıl bir doku
fn setup_edge(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    const N: u32 = 64;
    let mut data = Vec::with_capacity((N * N * 4) as usize);
    for y in 0..N {
        for x in 0..N {
            let p = Vec2::new(x as f32, y as f32) / (N - 1) as f32 * 2.0 - Vec2::ONE;
            let a = ((p.length() - 0.65) / 0.65).clamp(0.0, 1.0);
            data.extend_from_slice(&[170, 10, 20, (a * a * (3.0 - 2.0 * a) * 255.0) as u8]);
        }
    }
    let mut image = Image::new(
        Extent3d { width: N, height: N, depth_or_array_layers: 1 },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::linear();
    commands.spawn((
        Edge,
        Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() },
        // `Stretch`: yoksa kare doku oranını korur ve geniş ekranın yanları boş kalır
        ImageNode {
            image: images.add(image),
            color: Color::WHITE.with_alpha(0.0),
            image_mode: bevy::ui::widget::NodeImageMode::Stretch,
            ..default()
        },
        // Oyunun üstünde, bütün yazı ve çubukların altında
        GlobalZIndex(-1),
        bevy::picking::Pickable::IGNORE,
    ));
}

fn react(
    mut commands: Commands,
    mut feel: ResMut<Feel>,
    mut reader: MessageReader<Juice>,
    mut time: ResMut<Time<Virtual>>,
    existing: Query<(), With<Bit>>,
) {
    if crate::bot::enabled() {
        reader.clear();
        return;
    }
    let mut count = existing.iter().count();
    for msg in reader.read() {
        match *msg {
            Juice::Hurt => {
                feel.trauma = (feel.trauma + 0.35).min(1.0);
                feel.hurt = 1.0;
            }
            // Küçük alanlar ekranı oynatmaz
            Juice::Slam(radius) => feel.trauma = (feel.trauma + ((radius - 50.0) / 250.0).clamp(0.0, 0.35)).min(1.0),
            Juice::BigBlast => feel.trauma = (feel.trauma + 0.4).min(1.0),
            Juice::BossDown => {
                feel.trauma = 1.0;
                if feel.stop.is_none() {
                    let normal = time.relative_speed();
                    time.set_relative_speed(normal * STOP_SPEED);
                    feel.stop = Some((STOP_TIME, normal));
                }
            }
            Juice::Kill(pos) => {
                for i in 0..BITS_PER_KILL {
                    if count >= MAX_BITS {
                        break;
                    }
                    count += 1;
                    let vel = Vec2::new(feel.rand() * 120.0, feel.rand() * 90.0 + 50.0);
                    let color = if i % 3 == 0 { Color::srgb(0.85, 0.82, 0.72) } else { Color::srgb(0.6, 0.07, 0.11) };
                    let size = 4.0 + feel.rand().abs() * 2.0;
                    commands.spawn((
                        Bit { vel, life: 0.3 + feel.rand().abs() * 0.15 },
                        GameEntity,
                        Sprite::from_color(color, Vec2::splat(size)),
                        Transform::from_translation(pos.extend(6.8)),
                    ));
                }
            }
        }
    }
}

fn bits(
    mut commands: Commands,
    time: Res<Time>,
    state: Res<State<GameState>>,
    mut q: Query<(Entity, &mut Bit, &mut Transform, &mut Sprite)>,
) {
    if *state.get() != GameState::Playing {
        return;
    }
    let dt = time.delta_secs();
    for (e, mut b, mut t, mut s) in &mut q {
        b.life -= dt;
        if b.life <= 0.0 {
            commands.entity(e).despawn();
            continue;
        }
        b.vel.y -= 420.0 * dt;
        t.translation += (b.vel * dt).extend(0.0);
        s.color.set_alpha((b.life / 0.2).min(1.0));
    }
}

/// Hasar alınca kızıl kenar parlar; canı çeyreğin altına düşen varsa hafifçe nabız atar.
fn edge(
    time: Res<Time>,
    real: Res<Time<Real>>,
    state: Res<State<GameState>>,
    mut feel: ResMut<Feel>,
    party: Query<&Health, (With<Player>, Without<Downed>)>,
    mut q: Query<&mut ImageNode, With<Edge>>,
) {
    let playing = *state.get() == GameState::Playing;
    feel.hurt = if playing { (feel.hurt - time.delta_secs() * 2.5).max(0.0) } else { 0.0 };
    let low = playing && !crate::bot::enabled() && party.iter().any(|h| h.cur < h.max * 0.25);
    let pulse = if low { 0.25 + 0.12 * (real.elapsed_secs() * 4.0).sin() } else { 0.0 };
    let alpha = (feel.hurt * 0.6).max(pulse);
    for mut node in &mut q {
        node.color = Color::WHITE.with_alpha(alpha);
    }
}

fn slow_motion(real: Res<Time<Real>>, mut feel: ResMut<Feel>, mut time: ResMut<Time<Virtual>>) {
    if let Some((left, normal)) = feel.stop {
        let left = left - real.delta_secs();
        if left <= 0.0 {
            time.set_relative_speed(normal);
            feel.stop = None;
        } else {
            feel.stop = Some((left, normal));
        }
    }
}

fn unshake(mut feel: ResMut<Feel>, mut cam: Query<&mut Transform, With<Camera2d>>) {
    if feel.offset == Vec2::ZERO {
        return;
    }
    if let Ok(mut c) = cam.single_mut() {
        c.translation -= feel.offset.extend(0.0);
    }
    feel.offset = Vec2::ZERO;
}

fn shake(
    real: Res<Time<Real>>,
    save: Res<SaveData>,
    state: Res<State<GameState>>,
    mut feel: ResMut<Feel>,
    mut cam: Query<&mut Transform, With<Camera2d>>,
) {
    if *state.get() != GameState::Playing || !save.screen_shake {
        feel.trauma = 0.0;
        return;
    }
    feel.trauma = (feel.trauma - real.delta_secs() * 2.2).max(0.0);
    if feel.trauma <= 0.0 {
        return;
    }
    let power = feel.trauma * feel.trauma * MAX_SHAKE;
    let offset = Vec2::new(feel.rand(), feel.rand()) * power;
    if let Ok(mut c) = cam.single_mut() {
        c.translation += offset.extend(0.0);
        feel.offset = offset;
    }
}
