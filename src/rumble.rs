//! Kol titreşimi: oyundaki önemli anlarda kolu titretir.
//!
//! Hasar alma, düşme, dirilme, sandık ve evrim o oyuncunun koluna gider; seviye atlama,
//! boss gelişi, zafer ve ölüm bütün kollara. Ayarlardaki "Titreşim" (0-10) gücü ölçekler,
//! 0 kapatır. Klavyeyle oynayan oyuncuya titreşim gitmez.

use crate::GameState;
use crate::enemy::Boss;
use crate::input::Device;
use crate::player::Player;
use crate::save::SaveData;
use bevy::input::gamepad::{GamepadRumbleIntensity, GamepadRumbleRequest};
use bevy::prelude::*;
use std::time::Duration;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Buzz {
    /// Düşman ya da mermi değdi
    Hurt,
    /// Can bitti, oyuncu düştü
    Down,
    /// Diriliş hakkıyla geri döndü
    Revive,
    LevelUp,
    Chest,
    Evolve,
    BossArrives,
    Victory,
    GameOver,
    /// Ayarlarda titreşim gücü değişince deneme
    Test,
}

impl Buzz {
    /// (güçlü motor, zayıf motor, süre ms)
    fn shape(self) -> (f32, f32, u64) {
        match self {
            Buzz::Hurt => (0.45, 0.25, 140),
            Buzz::Down => (1.0, 0.6, 650),
            Buzz::Revive => (0.2, 0.7, 450),
            Buzz::LevelUp => (0.0, 0.45, 180),
            Buzz::Chest => (0.3, 0.6, 300),
            Buzz::Evolve => (0.8, 0.8, 550),
            Buzz::BossArrives => (0.9, 0.4, 900),
            Buzz::Victory => (0.4, 0.8, 800),
            Buzz::GameOver => (1.0, 0.5, 700),
            Buzz::Test => (0.6, 0.6, 250),
        }
    }
}

/// Titreşim isteği: `player` Some ise sadece o oyuncunun koluna, None ise bütün kollara.
#[derive(Message, Clone, Copy)]
pub struct RumbleMsg {
    pub player: Option<u8>,
    pub buzz: Buzz,
}

impl RumbleMsg {
    pub fn to(player: u8, buzz: Buzz) -> Self {
        Self { player: Some(player), buzz }
    }

    pub fn all(buzz: Buzz) -> Self {
        Self { player: None, buzz }
    }
}

pub struct RumblePlugin;

impl Plugin for RumblePlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<RumbleMsg>()
            .add_systems(Update, send_rumble)
            .add_systems(OnEnter(GameState::LevelUp), |mut r: MessageWriter<RumbleMsg>| {
                r.write(RumbleMsg::all(Buzz::LevelUp));
            })
            .add_systems(OnEnter(GameState::Victory), |mut r: MessageWriter<RumbleMsg>| {
                r.write(RumbleMsg::all(Buzz::Victory));
            })
            .add_systems(OnEnter(GameState::GameOver), |mut r: MessageWriter<RumbleMsg>| {
                r.write(RumbleMsg::all(Buzz::GameOver));
            })
            .add_observer(|_: On<Add<Boss>>, mut r: MessageWriter<RumbleMsg>| {
                r.write(RumbleMsg::all(Buzz::BossArrives));
            });
    }
}

fn send_rumble(
    mut reader: MessageReader<RumbleMsg>,
    mut out: MessageWriter<GamepadRumbleRequest>,
    save: Res<SaveData>,
    players: Query<&Player>,
    pads: Query<Entity, With<Gamepad>>,
) {
    let power = save.rumble as f32 / 10.0;
    for msg in reader.read() {
        if power <= 0.0 {
            continue;
        }
        let (strong, weak, ms) = msg.buzz.shape();
        let intensity = GamepadRumbleIntensity { strong_motor: (strong * power).min(1.0), weak_motor: (weak * power).min(1.0) };
        // Tek oyuncuda bağlı her kol o oyuncunundur (klavyeyle katılıp kolla oynayabilir)
        let solo = players.iter().count() <= 1;
        let targets: Vec<Entity> = match msg.player {
            Some(id) if !solo => players
                .iter()
                .filter(|p| p.id == id)
                .filter_map(|p| match p.device {
                    Device::Gamepad(e) => Some(e),
                    _ => None,
                })
                .collect(),
            _ => pads.iter().collect(),
        };
        for gamepad in targets {
            out.write(GamepadRumbleRequest::Add { duration: Duration::from_millis(ms), intensity, gamepad });
        }
    }
}
