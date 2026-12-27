//! Gizli sürpriz: Platino.
//!
//! DawnLike'ın yazarı DragonDePlatino, tileset'i kullanan herkesten kendi maskotu "Platino"yu
//! oyunda iyi saklanmış bir sürpriz olarak kullanmasını rica ediyor (bkz. CREDITS.md).
//!
//! Kural: 5. dakikadan itibaren her dakika başında %3 ihtimalle (koşu başına en fazla bir kez)
//! ekranın kenarında Platino belirir, zikzak çizerek kaçar ve 20 saniye sonra kaybolur.
//! Zararsızdır. Yakalanırsa büyük bir XP taşı düşürür ve ekranda bir mesaj çıkar.
//! (Nasıl çıktığını oyuncuya söylemiyoruz.)

use crate::enemy::{Enemy, EnemyAi, Knockback};
use crate::player::{Downed, Player, centroid};
use crate::rng::Rng;
use crate::sprites::{Anim2, Art, Cell, Waddle};
use crate::{GameEntity, GameSet, GameState, RunClock};
use bevy::prelude::*;

/// Reptile sayfasında Platino'nun hücresi (3. sütun, 12. satır)
const PLATINO: Cell = Cell::anim("Characters/Reptile", 3, 12);
const FIRST_MINUTE: u32 = 5;
const CHANCE_PER_MINUTE: f32 = 0.03;
const LIFETIME: f32 = 20.0;
const XP_REWARD: u32 = 100;

#[derive(Component)]
pub struct Platino {
    life: f32,
}

#[derive(Message)]
pub struct PlatinoCaught;

#[derive(Resource)]
struct PlatinoArt(Art);

#[derive(Resource, Default)]
struct SecretState {
    seen_this_run: bool,
    last_checked_minute: u32,
}

#[derive(Component)]
struct Banner(f32);

pub struct SecretPlugin;

impl Plugin for SecretPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<PlatinoCaught>()
            .init_resource::<SecretState>()
            .add_systems(Startup, |mut commands: Commands, server: Res<AssetServer>| {
                commands.insert_resource(PlatinoArt(Art::load(PLATINO, &server)));
            })
            .add_systems(OnEnter(GameState::Starting), |mut s: ResMut<SecretState>| *s = SecretState::default())
            .add_systems(Update, (maybe_spawn, lifetime).in_set(GameSet::Pickup))
            .add_systems(Update, (show_banner, fade_banner).run_if(in_state(GameState::Playing)));
    }
}

fn maybe_spawn(
    mut commands: Commands,
    clock: Res<RunClock>,
    art: Res<PlatinoArt>,
    mut state: ResMut<SecretState>,
    mut rng: ResMut<Rng>,
    player: Query<&Transform, (With<Player>, Without<Downed>)>,
) {
    let minute = clock.minute();
    if state.seen_this_run || minute < FIRST_MINUTE || minute <= state.last_checked_minute {
        return;
    }
    state.last_checked_minute = minute;
    if rng.f32() >= CHANCE_PER_MINUTE {
        return;
    }
    let Some(center) = centroid(player.iter().map(|t| t.translation.truncate())) else { return };
    state.seen_this_run = true;

    // Ekranın kenarına yakın, görülebilecek bir yerde belirsin
    let pos = crate::bounds::clamp(crate::bounds::spawn_near(center, rng.unit_vec() * 380.0), 60.0);
    commands.spawn((
        Platino { life: LIFETIME },
        Enemy {
            hp: 60.0,
            damage: 0.0, // zararsız
            speed: 120.0,
            radius: 12.0,
            xp: XP_REWARD,
            kb_resist: 0.5,
            base_color: Color::WHITE,
        },
        EnemyAi::Flee,
        Knockback::default(),
        GameEntity,
        art.0.sprite(32.0),
        Anim2::new(&art.0, 0.0),
        Waddle::new(0.0),
        Transform::from_translation(pos.extend(6.0)),
    ));
}

/// Ömür bitince kaybolur; son 3 saniyede yanıp söner.
fn lifetime(mut commands: Commands, time: Res<Time>, mut q: Query<(Entity, &mut Platino, &mut Sprite)>) {
    for (e, mut g, mut s) in &mut q {
        g.life -= time.delta_secs();
        if g.life <= 0.0 {
            commands.entity(e).despawn();
            continue;
        }
        let visible = g.life > 3.0 || (g.life * 8.0) as i32 % 2 == 0;
        s.color = if visible { Color::WHITE } else { Color::NONE };
    }
}

fn show_banner(mut commands: Commands, mut caught: MessageReader<PlatinoCaught>) {
    for _ in caught.read() {
        commands.spawn((
            Banner(3.0),
            GameEntity,
            Text(crate::lang::t("PLATINO'YU YAKALADIN!", "YOU CAUGHT PLATINO!").into()),
            TextFont::from_font_size(36.0),
            TextColor(Color::srgb(0.6, 1.0, 0.5)),
            Node {
                position_type: PositionType::Absolute,
                top: Val::Percent(30.0),
                width: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                ..default()
            },
            TextLayout::justify(Justify::Center),
        ));
    }
}

fn fade_banner(mut commands: Commands, time: Res<Time>, mut q: Query<(Entity, &mut Banner, &mut TextColor)>) {
    for (e, mut b, mut c) in &mut q {
        b.0 -= time.delta_secs();
        c.0.set_alpha(b.0.clamp(0.0, 1.0));
        if b.0 <= 0.0 {
            commands.entity(e).despawn();
        }
    }
}
