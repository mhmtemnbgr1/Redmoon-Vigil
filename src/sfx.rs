//! Ses efektleri ve müzik.
//! Ses çalmak isteyen sistem `PlaySfx` mesajı yazar; aynı ses çok sık tekrarlanmasın diye
//! her sesin kısa bir bekleme süresi var (yüzlerce düşman aynı karede ölünce kulak yırtılmasın).

use crate::GameState;
use crate::save::SaveData;
use bevy::audio::Volume;
use bevy::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sfx {
    Hit,
    Death,
    Gem,
    LevelUp,
    Chest,
    Heal,
    Hurt,
    GameOver,
    Victory,
}

const ALL: [Sfx; 9] =
    [Sfx::Hit, Sfx::Death, Sfx::Gem, Sfx::LevelUp, Sfx::Chest, Sfx::Heal, Sfx::Hurt, Sfx::GameOver, Sfx::Victory];

impl Sfx {
    fn index(self) -> usize {
        ALL.iter().position(|s| *s == self).unwrap_or(0)
    }

    /// (dosya, ses seviyesi, iki çalma arası en kısa süre)
    fn spec(self) -> (&'static str, f32, f32) {
        match self {
            // Sürekli çalanlar kısık ve seyrek: kalabalıkta kulak yormasın
            Sfx::Hit => ("audio/sfx/owlish_8bit/hit1.wav", 0.07, 0.14),
            Sfx::Death => ("audio/sfx/owlish_8bit/plop.wav", 0.12, 0.09),
            Sfx::Gem => ("audio/sfx/owlish_8bit/collect1.wav", 0.12, 0.07),
            Sfx::LevelUp => ("audio/sfx/owlish_8bit/Powerup.wav", 0.6, 0.2),
            Sfx::Chest => ("audio/sfx/owlish_8bit/bonus.wav", 0.7, 0.3),
            Sfx::Heal => ("audio/sfx/owlish_8bit/Powerup2.wav", 0.5, 0.3),
            Sfx::Hurt => ("audio/sfx/owlish_8bit/ouch.wav", 0.5, 0.3),
            Sfx::GameOver => ("audio/sfx/owlish_8bit/fail.wav", 0.7, 1.0),
            Sfx::Victory => ("audio/sfx/owlish_8bit/Powerup2.wav", 0.8, 1.0),
        }
    }
}

#[derive(Message)]
pub struct PlaySfx(pub Sfx);

/// `Some(yol)` müziği değiştirir, `None` susturur.
#[derive(Message)]
pub struct PlayMusic(pub Option<&'static str>);

#[derive(Resource)]
struct SfxBank {
    handles: Vec<Handle<AudioSource>>,
    cooldown: Vec<f32>,
}

#[derive(Component)]
pub struct MusicPlayer;

/// Ayarlardaki müzik sesine göre doğrusal ses seviyesi
pub fn music_volume(save: &SaveData) -> f32 {
    0.35 * save.music_volume as f32 / 10.0
}

#[derive(Resource, Default)]
struct CurrentMusic(Option<&'static str>);

pub struct SfxPlugin;

impl Plugin for SfxPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<PlaySfx>()
            .add_message::<PlayMusic>()
            .init_resource::<CurrentMusic>()
            .add_systems(Startup, load)
            .add_systems(Update, (play_sfx, play_music))
            // Menülerde hikâyenin karanlık temalı müziği çalar (sessiz kalmasın)
            .add_systems(OnEnter(GameState::MainMenu), |mut m: MessageWriter<PlayMusic>| {
                m.write(PlayMusic(Some(crate::story::STORY_MUSIC)));
            })
            .add_systems(OnEnter(GameState::GameOver), |mut m: MessageWriter<PlayMusic>, mut s: MessageWriter<PlaySfx>| {
                m.write(PlayMusic(None));
                s.write(PlaySfx(Sfx::GameOver));
            })
            .add_systems(OnEnter(GameState::Victory), |mut m: MessageWriter<PlayMusic>, mut s: MessageWriter<PlaySfx>| {
                m.write(PlayMusic(None));
                s.write(PlaySfx(Sfx::Victory));
            });
    }
}

fn load(mut commands: Commands, server: Res<AssetServer>) {
    commands.insert_resource(SfxBank {
        handles: ALL.iter().map(|s| server.load(s.spec().0)).collect(),
        cooldown: vec![0.0; ALL.len()],
    });
}

fn play_sfx(
    mut commands: Commands,
    time: Res<Time>,
    save: Res<SaveData>,
    mut bank: ResMut<SfxBank>,
    mut reader: MessageReader<PlaySfx>,
) {
    let dt = time.delta_secs();
    for cd in bank.cooldown.iter_mut() {
        *cd -= dt;
    }
    for PlaySfx(sfx) in reader.read() {
        let i = sfx.index();
        if bank.cooldown[i] > 0.0 {
            continue;
        }
        let (_, volume, gap) = sfx.spec();
        bank.cooldown[i] = gap;
        let volume = volume * save.sfx_volume as f32 / 10.0;
        if volume <= 0.0 {
            continue;
        }
        commands.spawn((
            AudioPlayer::new(bank.handles[i].clone()),
            PlaybackSettings::DESPAWN.with_volume(Volume::Linear(volume)),
        ));
    }
}

fn play_music(
    mut commands: Commands,
    server: Res<AssetServer>,
    save: Res<SaveData>,
    mut current: ResMut<CurrentMusic>,
    mut reader: MessageReader<PlayMusic>,
    playing: Query<Entity, With<MusicPlayer>>,
) {
    let Some(PlayMusic(track)) = reader.read().last() else { return };
    if current.0 == *track {
        return;
    }
    current.0 = *track;
    for e in &playing {
        commands.entity(e).despawn();
    }
    if let Some(path) = track {
        commands.spawn((
            MusicPlayer,
            AudioPlayer::new(server.load(*path)),
            PlaybackSettings::LOOP.with_volume(Volume::Linear(music_volume(&save))),
        ));
    }
}
