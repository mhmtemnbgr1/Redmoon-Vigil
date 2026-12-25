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
    Coin,
    LevelUp,
    Chest,
    Heal,
    Hurt,
    GameOver,
    Victory,
    // Silahlar (Aura sessiz: sürekli vuruşunu `Hit` duyurur)
    Bolt,
    Knife,
    Thunder,
    Flask,
    Boomerang,
    Fireball,
    Blast,
    Whip,
    Orbit,
    // Eylemler
    Dash,
    Shrine,
    Blessing,
    Evolve,
    Bond,
    // Özel güçler
    Ready,
    Volley,
    TimeSpell,
    Charge,
    GreatHeal,
    // Boss
    Roar,
    Slam,
    EnemyShot,
    Warn,
    // Menü
    UiMove,
    UiOk,
    UiBack,
}

const ALL: [Sfx; 36] = {
    use Sfx::*;
    [
        Hit, Death, Gem, Coin, LevelUp, Chest, Heal, Hurt, GameOver, Victory, Bolt, Knife, Thunder, Flask, Boomerang,
        Fireball, Blast, Whip, Orbit, Dash, Shrine, Blessing, Evolve, Bond, Ready, Volley, TimeSpell, Charge, GreatHeal, Roar, Slam, EnemyShot, Warn, UiMove, UiOk, UiBack,
    ]
};

/// Aynı anda en fazla bu kadar "sık çalan" ses; kalabalıkta önemli sesler boğulmasın
const MAX_CHATTER: usize = 14;

struct Spec {
    path: &'static str,
    volume: f32,
    /// İki çalma arası en kısa süre
    gap: f32,
    /// Rastgele perde oynaması (aynı ses kulak yormasın)
    jitter: f32,
    /// Sık çalan ses: kalabalıkta atlanabilir
    chatter: bool,
}

/// Çok sık duyulan sesler
const fn often(path: &'static str, volume: f32, gap: f32) -> Spec {
    Spec { path, volume, gap, jitter: 0.08, chatter: true }
}

/// Tek tek duyulması gereken sesler
const fn once(path: &'static str, volume: f32, gap: f32) -> Spec {
    Spec { path, volume, gap, jitter: 0.0, chatter: false }
}

macro_rules! rv {
    ($name:literal) => {
        concat!("audio/sfx/redmoon/", $name, ".wav")
    };
}

impl Sfx {
    fn index(self) -> usize {
        ALL.iter().position(|s| *s == self).unwrap_or(0)
    }

    /// Dosyalar Movix ile üretildi (bkz. CREDITS.md)
    fn spec(self) -> Spec {
        match self {
            Sfx::Hit => often(rv!("hit"), 0.13, 0.08),
            Sfx::Death => often(rv!("kill"), 0.16, 0.07),
            Sfx::Gem => Spec { jitter: 0.0, ..often(rv!("gem"), 0.2, 0.05) },
            Sfx::Coin => often(rv!("coin"), 0.22, 0.08),
            Sfx::Bolt => often(rv!("bolt"), 0.11, 0.12),
            Sfx::Knife => often(rv!("knife"), 0.12, 0.12),
            Sfx::Thunder => often(rv!("thunder"), 0.24, 0.2),
            Sfx::Flask => often(rv!("flask"), 0.2, 0.2),
            Sfx::Boomerang => often(rv!("boomerang"), 0.15, 0.2),
            Sfx::Fireball => often(rv!("fireball"), 0.15, 0.15),
            Sfx::Blast => often(rv!("blast"), 0.22, 0.18),
            Sfx::Whip => often(rv!("whip"), 0.22, 0.12),
            Sfx::EnemyShot => often(rv!("bossbolt"), 0.25, 0.25),
            Sfx::Slam => often(rv!("slam"), 0.45, 0.25),
            Sfx::Orbit => once(rv!("orbit"), 0.25, 0.5),
            Sfx::LevelUp => once(rv!("levelup"), 0.55, 0.2),
            Sfx::Chest => once(rv!("chest"), 0.65, 0.3),
            Sfx::Heal => once(rv!("heal"), 0.45, 0.3),
            Sfx::Hurt => once(rv!("hurt"), 0.5, 0.3),
            Sfx::Dash => once(rv!("dash"), 0.4, 0.1),
            Sfx::Shrine => once(rv!("shrine"), 0.55, 1.0),
            Sfx::Blessing => once(rv!("blessing"), 0.65, 0.5),
            Sfx::Evolve => once(rv!("evolve"), 0.75, 0.5),
            Sfx::Bond => once(rv!("bond"), 0.35, 0.8),
            Sfx::Ready => once(rv!("ready"), 0.45, 0.3),
            Sfx::Volley => once(rv!("volley"), 0.6, 0.3),
            Sfx::TimeSpell => once(rv!("timespell"), 0.65, 0.3),
            Sfx::Charge => once(rv!("charge"), 0.6, 0.3),
            Sfx::GreatHeal => once(rv!("greatheal"), 0.6, 0.3),
            Sfx::Roar => once(rv!("roar"), 0.85, 1.0),
            Sfx::Warn => once(rv!("warn"), 0.6, 1.0),
            Sfx::UiMove => once(rv!("ui_move"), 0.3, 0.04),
            Sfx::UiOk => once(rv!("ui_ok"), 0.4, 0.08),
            Sfx::UiBack => once(rv!("ui_back"), 0.4, 0.08),
            Sfx::GameOver => once("audio/music/redmoon/yenilgi.wav", 0.6, 1.0),
            Sfx::Victory => once("audio/music/redmoon/zafer.wav", 0.6, 1.0),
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
    /// Art arda toplanan taşlar yükselen nota çalar: (seri, son taştan beri geçen süre)
    gem_streak: (u32, f32),
    /// Perde oynaması için küçük sayaç (oyunun rastgeleliğine dokunmaz)
    noise: u32,
}

/// Çalmakta olan "sık" ses
#[derive(Component)]
struct Chatter;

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
            .add_systems(Update, (boss_sounds, menu_sounds))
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
        handles: ALL.iter().map(|s| server.load(s.spec().path)).collect(),
        cooldown: vec![0.0; ALL.len()],
        gem_streak: (0, 0.0),
        noise: 0x9e37_79b9,
    });
}

/// Boss gelişi ve düşman mermileri: ilgili kod nerede olursa olsun yeni doğanlardan duyulur
fn boss_sounds(
    bosses: Query<(), Added<crate::enemy::Boss>>,
    bolts: Query<(), Added<crate::enemy::EnemyBolt>>,
    mut sfx: MessageWriter<PlaySfx>,
) {
    if !bosses.is_empty() {
        sfx.write(PlaySfx(Sfx::Warn));
        sfx.write(PlaySfx(Sfx::Roar));
    }
    if !bolts.is_empty() {
        sfx.write(PlaySfx(Sfx::EnemyShot));
    }
}

/// Bütün menü ekranlarında gezinme, onay ve geri sesi (klavye, gamepad ve fare)
fn menu_sounds(
    state: Res<State<GameState>>,
    inputs: Res<crate::input::Inputs>,
    buttons: Query<&Interaction, Changed<Interaction>>,
    mut sfx: MessageWriter<PlaySfx>,
) {
    use crate::input::Action;
    if matches!(state.get(), GameState::Playing | GameState::Starting) {
        return;
    }
    if inputs.just(Action::Confirm) || buttons.iter().any(|i| *i == Interaction::Pressed) {
        sfx.write(PlaySfx(Sfx::UiOk));
    } else if inputs.just(Action::Back) {
        sfx.write(PlaySfx(Sfx::UiBack));
    } else if [Action::Up, Action::Down, Action::Left, Action::Right].into_iter().any(|a| inputs.just(a))
        || buttons.iter().any(|i| *i == Interaction::Hovered)
    {
        sfx.write(PlaySfx(Sfx::UiMove));
    }
}

fn play_sfx(
    mut commands: Commands,
    time: Res<Time>,
    save: Res<SaveData>,
    mut bank: ResMut<SfxBank>,
    mut reader: MessageReader<PlaySfx>,
    chatter: Query<(), With<Chatter>>,
) {
    let dt = time.delta_secs();
    bank.gem_streak.1 += dt;
    if bank.gem_streak.1 > 0.7 {
        bank.gem_streak.0 = 0;
    }
    let mut playing = chatter.iter().count();
    for cd in bank.cooldown.iter_mut() {
        *cd -= dt;
    }
    for PlaySfx(sfx) in reader.read() {
        let i = sfx.index();
        if bank.cooldown[i] > 0.0 {
            continue;
        }
        let spec = sfx.spec();
        bank.cooldown[i] = spec.gap;
        let volume = spec.volume * save.sfx_volume as f32 / 10.0;
        if volume <= 0.0 || (spec.chatter && playing >= MAX_CHATTER) {
            continue;
        }
        let speed = if *sfx == Sfx::Gem {
            let n = bank.gem_streak.0.min(14);
            bank.gem_streak = (bank.gem_streak.0 + 1, 0.0);
            1.0 + n as f32 * 0.035
        } else {
            bank.noise ^= bank.noise << 13;
            bank.noise ^= bank.noise >> 17;
            bank.noise ^= bank.noise << 5;
            1.0 + ((bank.noise % 1000) as f32 / 500.0 - 1.0) * spec.jitter
        };
        let mut voice = commands.spawn((
            AudioPlayer::new(bank.handles[i].clone()),
            PlaybackSettings::DESPAWN.with_volume(Volume::Linear(volume)).with_speed(speed),
        ));
        if spec.chatter {
            voice.insert(Chatter);
            playing += 1;
        }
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
