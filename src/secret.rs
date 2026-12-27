//! Gizli sürpriz: Ay Tilkisi.
//!
//! Kural: 5. dakikadan itibaren her dakika başında %3 ihtimalle (koşu başına en fazla bir kez)
//! ekranın kenarında Ay Tilkisi belirir, zikzak çizerek kaçar ve 20 saniye sonra kaybolur.
//! Zararsızdır. Yakalanırsa büyük bir XP taşı düşürür ve ekranda bir mesaj çıkar.
//! (Nasıl çıktığını oyuncuya söylemiyoruz.)

use crate::chars::{CharAnim, CharSet};
use crate::enemy::{Enemy, EnemyAi, Knockback};
use crate::player::{Downed, Player, centroid};
use crate::rng::Rng;
use crate::{GameEntity, GameSet, GameState, RunClock};
use bevy::prelude::*;

const FIRST_MINUTE: u32 = 5;
const CHANCE_PER_MINUTE: f32 = 0.03;
const LIFETIME: f32 = 20.0;
const XP_REWARD: u32 = 100;
/// Ekrandaki boyu: kurtla aynı ölçek
const HEIGHT: f32 = 48.0;

#[derive(Component)]
pub struct MoonFox {
    life: f32,
}

#[derive(Message)]
pub struct MoonFoxCaught;

#[derive(Resource)]
struct MoonFoxArt(CharSet);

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
        app.add_message::<MoonFoxCaught>()
            .init_resource::<SecretState>()
            .add_systems(Startup, load)
            .add_systems(OnEnter(GameState::Starting), |mut s: ResMut<SecretState>| *s = SecretState::default())
            .add_systems(Update, (maybe_spawn, lifetime).in_set(GameSet::Pickup))
            .add_systems(Update, (show_banner, fade_banner).run_if(in_state(GameState::Playing)));
    }
}

fn load(mut commands: Commands, server: Res<AssetServer>, mut layouts: ResMut<Assets<TextureAtlasLayout>>) {
    commands.insert_resource(MoonFoxArt(crate::chars::moon_fox_set(&server, &mut layouts)));
}

fn maybe_spawn(
    mut commands: Commands,
    clock: Res<RunClock>,
    art: Res<MoonFoxArt>,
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
    let anim = CharAnim::new(&art.0, HEIGHT, 0.0);
    let (sprite, anchor) = anim.sprite();
    commands.spawn((
        MoonFox { life: LIFETIME },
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
        sprite,
        anchor,
        anim,
        Transform::from_translation(pos.extend(6.0)),
    ));
}

/// Ömür bitince kaybolur; son 3 saniyede yanıp söner.
fn lifetime(mut commands: Commands, time: Res<Time>, mut q: Query<(Entity, &mut MoonFox, &mut Sprite)>) {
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

fn show_banner(mut commands: Commands, mut caught: MessageReader<MoonFoxCaught>) {
    for _ in caught.read() {
        commands.spawn((
            Banner(3.0),
            GameEntity,
            Text(crate::lang::t("AY TİLKİSİNİ YAKALADIN!", "YOU CAUGHT THE MOON FOX!").into()),
            TextFont::from_font_size(36.0),
            TextColor(Color::srgb(0.6, 0.9, 1.0)),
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
