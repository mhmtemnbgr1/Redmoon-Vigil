//! Kızıl Ay: arada bir ay kızarır; düşmanlar hızlanır, güçlenir ve kalabalıklaşır. Süreyi
//! atlatan takım sandık kazanır. Boss varken ya da boss gelmek üzereyken başlamaz.
//!
//! Etkiler `events::Blessings` içinde durur (hız, hasar ve kalabalık çarpanları oradan okunur);
//! burada zamanlama ve ekrandaki görüntüsü var.

use crate::enemy::{Boss, Spawner};
use crate::events::Blessings;
use crate::hud::ShowBanner;
use crate::pickups::{Loot, LootMsg};
use crate::player::{Downed, Player, centroid};
use crate::sfx::{PlaySfx, Sfx};
use crate::stages::Selection;
use crate::{GameSet, GameState, RunClock};
use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

/// İlk Kızıl Ay (sn)
const FIRST: f32 = 180.0;
/// Bir başlangıçtan sonrakine (sn)
const EVERY: f32 = 240.0;
pub const DURATION: f32 = 45.0;
/// Boss bu kadar yakınsa ay ertelenir
const BOSS_MARGIN: f32 = 55.0;
/// Ekrandaki kızıllığın en koyu hâli
const TINT: f32 = 0.09;

#[derive(Resource)]
struct NextMoon(f32);

#[derive(Component)]
struct Tint;

#[derive(Component)]
struct MoonIcon;

pub struct MoonPlugin;

impl Plugin for MoonPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(NextMoon(FIRST))
            .add_systems(Startup, setup)
            .add_systems(OnEnter(GameState::Starting), |mut n: ResMut<NextMoon>| n.0 = FIRST)
            .add_systems(Update, tick.in_set(GameSet::Pickup))
            .add_systems(Update, show);
    }
}

#[allow(clippy::too_many_arguments)]
fn tick(
    time: Res<Time>,
    clock: Res<RunClock>,
    sel: Res<Selection>,
    spawner: Res<Spawner>,
    bosses: Query<(), With<Boss>>,
    party: Query<&Transform, (With<Player>, Without<Downed>)>,
    mut next: ResMut<NextMoon>,
    mut b: ResMut<Blessings>,
    mut drops: MessageWriter<LootMsg>,
    mut banner: MessageWriter<ShowBanner>,
    mut sfx: MessageWriter<PlaySfx>,
) {
    if b.moon > 0.0 {
        b.moon -= time.delta_secs();
        if b.moon > 0.0 {
            return;
        }
        b.moon = 0.0;
        // Ödül: tek oyuncuya bir, takıma iki sandık
        if let Some(c) = centroid(party.iter().map(|t| t.translation.truncate())) {
            let n = if sel.party.len() > 1 { 2 } else { 1 };
            for i in 0..n {
                drops.write(LootMsg { pos: c + Vec2::new(-40.0 + 80.0 * i as f32, 60.0), kind: Loot::Chest });
            }
            for i in 0..sel.party.len() {
                drops.write(LootMsg { pos: c + Vec2::new(-30.0 + 30.0 * i as f32, -60.0), kind: Loot::Potion });
            }
        }
        info!("KIZIL AY bitti {:.0}", clock.elapsed);
        banner.write(ShowBanner(
            crate::lang::t("Ay soldu. Sandığın hazır!", "The moon fades. Claim your chest!").into(),
            Color::srgb(1.0, 0.85, 0.3),
        ));
        sfx.write(PlaySfx(Sfx::Blessing));
        return;
    }
    if clock.elapsed < next.0 {
        return;
    }
    let boss_soon = spawner.next_boss_at(sel.stage()) - clock.elapsed;
    if !bosses.is_empty() || (0.0..BOSS_MARGIN).contains(&boss_soon) {
        next.0 = clock.elapsed + 5.0;
        return;
    }
    next.0 = clock.elapsed + EVERY;
    b.moon = DURATION;
    info!("KIZIL AY basladi {:.0}", clock.elapsed);
    banner.write(ShowBanner(
        crate::lang::t("KIZIL AY YÜKSELİYOR! Dayan, sandık kazan", "THE RED MOON RISES! Survive to earn a chest").into(),
        Color::srgb(1.0, 0.3, 0.25),
    ));
    sfx.write(PlaySfx(Sfx::Warn));
    sfx.write(PlaySfx(Sfx::Roar));
}

/// Kraterli piksel ay
fn moon_image() -> Image {
    const N: u32 = 16;
    let craters = [(5.0, 5.0, 2.2), (10.5, 9.0, 1.8), (6.0, 11.0, 1.3)];
    let mut data = Vec::with_capacity((N * N * 4) as usize);
    for y in 0..N {
        for x in 0..N {
            let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
            let d = p.distance(Vec2::splat(8.0));
            let px: [u8; 4] = if d > 7.5 {
                [0, 0, 0, 0]
            } else if craters.iter().any(|&(cx, cy, r)| p.distance(Vec2::new(cx, cy)) < r) {
                [120, 14, 22, 255]
            } else if d > 6.2 && p.x + p.y > 16.0 {
                [150, 18, 28, 255]
            } else {
                [208, 36, 42, 255]
            };
            data.extend_from_slice(&px);
        }
    }
    let mut image = Image::new(
        Extent3d { width: N, height: N, depth_or_array_layers: 1 },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::nearest();
    image
}

fn setup(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    commands.spawn((
        Tint,
        Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() },
        BackgroundColor(Color::NONE),
        // Oyunun üstünde, hasar kenarının ve arayüzün altında
        GlobalZIndex(-2),
        bevy::picking::Pickable::IGNORE,
    ));
    commands.spawn((
        MoonIcon,
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(20.0),
            left: Val::Percent(50.0),
            margin: UiRect::left(Val::Px(-118.0)),
            width: Val::Px(48.0),
            height: Val::Px(48.0),
            ..default()
        },
        ImageNode::new(images.add(moon_image())),
        Visibility::Hidden,
        bevy::picking::Pickable::IGNORE,
    ));
}

fn show(
    time: Res<Time<Real>>,
    state: Res<State<GameState>>,
    b: Res<Blessings>,
    mut strength: Local<f32>,
    mut tint: Query<&mut BackgroundColor, With<Tint>>,
    mut icon: Query<&mut Visibility, With<MoonIcon>>,
) {
    let in_run = matches!(state.get(), GameState::Playing | GameState::LevelUp | GameState::Pact | GameState::Paused);
    let on = in_run && b.moon > 0.0;
    let dt = time.delta_secs();
    *strength = if !in_run { 0.0 } else if on { (*strength + dt).min(1.0) } else { (*strength - dt).max(0.0) };
    for mut c in &mut tint {
        c.0 = Color::srgba(0.45, 0.0, 0.04, TINT * *strength);
    }
    for mut v in &mut icon {
        *v = if on { Visibility::Inherited } else { Visibility::Hidden };
    }
}
