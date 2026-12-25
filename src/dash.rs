//! Atılma (dash): kısa, hızlı bir sıçrama; sırasında hasar alınmaz.
//!
//! Klavyede Shift (ya da atanan tuş), kolda RT / R2. Baktığın yöne atılırsın: kalkışta toz,
//! yol boyunca ışık çizgisi ve soluk izler, varışta kıvılcım. Bekleme 20 sn; dolarken karakterin
//! altında mavi bir çubuk dolar, dolunca karakter kısaca parlar.

use crate::input::{Action, Device, Inputs};
use crate::player::{Downed, Player, PlayerState};
use crate::{GameEntity, GameSet, GameState};
use bevy::prelude::*;
use bevy::sprite::Anchor;

const DASH_TIME: f32 = 0.15;
const DASH_SPEED: f32 = 950.0;
const COOLDOWN: f32 = 20.0;
/// Atılma sırasında ve hemen sonrasında dokunulmazlık
const INVULN: f32 = 0.3;
const TRAIL_EVERY: f32 = 0.02;
const TRAIL_LIFE: f32 = 0.45;
const STREAK_LIFE: f32 = 0.5;
/// Atılma hazır olunca karakterin parlama süresi
const READY_FLASH: f32 = 0.18;

#[derive(Component, Default)]
pub struct Dash {
    cd: f32,
    t: f32,
    dir: Vec2,
    trail: f32,
    /// Hazır olunca kısa parlama
    ready: f32,
}

/// Atılmanın yol boyunca bıraktığı ışık çizgisi
#[derive(Component)]
struct Streak(f32);

/// Atılmanın ardında kalan soluk iz
#[derive(Component)]
struct Afterimage(f32);

/// Bekleme çubuğu
#[derive(Component)]
struct DashBar(Entity);

pub struct DashPlugin;

impl Plugin for DashPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(|trigger: On<Add<Player>>, mut commands: Commands| {
            let owner = trigger.event().entity;
            commands.entity(owner).insert(Dash::default());
            commands.spawn((
                DashBar(owner),
                GameEntity,
                Sprite::from_color(Color::srgb(0.55, 0.8, 1.0), Vec2::new(34.0, 3.0)),
                Transform::from_xyz(0.0, 0.0, 12.0),
                Visibility::Hidden,
            ));
        })
        .add_systems(Update, dash.after(crate::player::player_move).in_set(GameSet::Movement))
        .add_systems(Update, (fade_trail, fade_streaks, bars).run_if(in_state(GameState::Playing)));
    }
}

#[allow(clippy::type_complexity)]
fn dash(
    mut commands: Commands,
    time: Res<Time>,
    inputs: Res<Inputs>,
    clock: Res<crate::RunClock>,
    glow: Res<crate::glow::Glow>,
    mut puffs: MessageWriter<crate::vfx::SpawnPuff>,
    mut bursts: MessageWriter<crate::fx::BurstMsg>,
    mut q: Query<(&Player, &mut PlayerState, &mut Dash, &mut Transform, &mut Sprite, &Anchor), Without<Downed>>,
    brain: Option<Res<crate::bot::BotBrain>>,
    mut sfx: MessageWriter<crate::sfx::PlaySfx>,
) {
    let dt = time.delta_secs();
    for (p, mut state, mut d, mut t, mut sprite, anchor) in &mut q {
        if d.cd > 0.0 {
            d.cd -= dt;
            if d.cd <= 0.0 {
                d.cd = 0.0;
                d.ready = READY_FLASH;
            }
        }
        // Hazır parlaması: karakter kısaca beyaz-mavi parlar
        if d.ready > 0.0 && d.t <= 0.0 {
            d.ready -= dt;
            sprite.color = Color::srgb(0.75, 0.95, 1.0);
        }
        let want = match p.device {
            // Denge botu sıkışınca atılır; ekran görüntüsü botu yalnızca VAMPIR_DASH verilirse
            Device::Bot(n) => match &brain {
                Some(b) => b.dash[(n as usize).min(2)],
                None => std::env::var_os("VAMPIR_DASH").is_some() && (clock.elapsed + n as f32 * 1.3) % 3.0 < dt,
            },
            dev => inputs.device(dev).just(Action::Dash),
        };
        if want && d.cd <= 0.0 && d.t <= 0.0 {
            d.t = DASH_TIME;
            d.cd = COOLDOWN;
            d.dir = state.facing.normalize_or(Vec2::X);
            state.invuln = state.invuln.max(INVULN);
            if matches!(p.device, Device::Bot(_)) {
                info!("ATILMA {:.2}", clock.elapsed);
            }
            sfx.write(crate::sfx::PlaySfx(crate::sfx::Sfx::Dash));
            let start = t.translation.truncate();
            // Kalkışta toz bulutu
            puffs.write(crate::vfx::SpawnPuff { pos: start - d.dir * 10.0 + Vec2::new(0.0, -14.0), size: 56.0 });
            // Yol boyunca ışık çizgisi
            let length = DASH_SPEED * DASH_TIME;
            commands.spawn((
                Streak(STREAK_LIFE),
                GameEntity,
                Sprite {
                    image: glow.soft.clone(),
                    color: Color::srgba(0.75, 0.92, 1.0, 0.95 * crate::fx::alpha()),
                    custom_size: Some(Vec2::new(length + 60.0, 40.0)),
                    ..default()
                },
                Transform::from_translation((start + d.dir * length * 0.5).extend(t.translation.z - 0.6))
                    .with_rotation(Quat::from_rotation_z(d.dir.to_angle())),
            ));
        }
        if d.t <= 0.0 {
            // Atılmanın dokunulmazlığı hasar kırmızısıyla karışmasın
            if COOLDOWN - d.cd < INVULN + 0.05 {
                sprite.color = Color::srgb(0.8, 0.93, 1.0);
            }
            continue;
        }
        d.t -= dt;
        if d.t <= 0.0 {
            // Varışta kıvılcım
            bursts.write(crate::fx::BurstMsg { fx: crate::fx::Fx::Spark, pos: t.translation.truncate() + d.dir * DASH_SPEED * dt, size: 46.0 });
        }
        t.translation += (d.dir * DASH_SPEED * dt).extend(0.0);
        sprite.color = Color::srgba(0.85, 0.92, 1.0, 0.85);
        d.trail -= dt;
        if d.trail <= 0.0 {
            d.trail = TRAIL_EVERY;
            let mut ghost = sprite.clone();
            ghost.color = Color::srgba(0.45, 0.85, 1.0, 0.8);
            commands.spawn((
                Afterimage(TRAIL_LIFE),
                GameEntity,
                ghost,
                *anchor,
                Transform::from_translation(t.translation - Vec3::Z * 0.5),
            ));
        }
    }
}

fn fade_trail(mut commands: Commands, time: Res<Time>, mut q: Query<(Entity, &mut Afterimage, &mut Sprite)>) {
    for (e, mut a, mut s) in &mut q {
        a.0 -= time.delta_secs();
        if a.0 <= 0.0 {
            commands.entity(e).despawn();
            continue;
        }
        s.color.set_alpha(0.8 * a.0 / TRAIL_LIFE);
    }
}

fn fade_streaks(mut commands: Commands, time: Res<Time>, mut q: Query<(Entity, &mut Streak, &mut Sprite, &mut Transform)>) {
    for (e, mut st, mut s, mut t) in &mut q {
        st.0 -= time.delta_secs();
        if st.0 <= 0.0 {
            commands.entity(e).despawn();
            continue;
        }
        let k = st.0 / STREAK_LIFE;
        s.color.set_alpha(0.95 * k * crate::fx::alpha());
        // Sönerken incelir
        t.scale.y = 0.4 + 0.6 * k;
    }
}

fn bars(
    players: Query<(&Dash, &Transform, Has<Downed>), With<Player>>,
    mut bars: Query<(&DashBar, &mut Transform, &mut Sprite, &mut Visibility), Without<Player>>,
) {
    for (b, mut t, mut s, mut vis) in &mut bars {
        let Ok((d, pt, down)) = players.get(b.0) else { continue };
        if down || d.cd <= 0.0 {
            *vis = Visibility::Hidden;
            continue;
        }
        *vis = Visibility::Inherited;
        let ratio = 1.0 - d.cd / COOLDOWN;
        s.custom_size = Some(Vec2::new(34.0 * ratio, 3.0));
        t.translation = (pt.translation.truncate() + Vec2::new(-17.0 * (1.0 - ratio), -40.0)).extend(12.0);
    }
}
