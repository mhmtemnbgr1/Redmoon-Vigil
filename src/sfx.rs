//! Ses efektleri ve müzik.
//! Ses çalmak isteyen sistem `PlaySfx` mesajı yazar; aynı ses çok sık tekrarlanmasın diye
//! her sesin kısa bir bekleme süresi var (yüzlerce düşman aynı karede ölünce kulak yırtılmasın).

use crate::GameState;
use crate::rng::Rng;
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

    /// (ad, varyant sayısı, ses seviyesi, iki çalma arası en kısa süre)
    /// Dosyalar Pixlender'dan: `audio/sfx/pixlender/<ad>_<1..n>.wav`.
    fn spec(self) -> (&'static str, usize, f32, f32) {
        match self {
            // Sürekli çalanlar kısık ve seyrek: kalabalıkta kulak yormasın
            Sfx::Hit => ("vurus", 4, 0.07, 0.14),
            Sfx::Death => ("olum", 4, 0.12, 0.09),
            Sfx::Gem => ("xp_tasi", 4, 0.12, 0.07),
            Sfx::LevelUp => ("seviye", 1, 0.6, 0.2),
            Sfx::Chest => ("sandik", 1, 0.7, 0.3),
            Sfx::Heal => ("iyilesme", 1, 0.5, 0.3),
            Sfx::Hurt => ("can_yanma", 3, 0.5, 0.3),
            Sfx::GameOver => ("yenilgi", 1, 0.7, 1.0),
            Sfx::Victory => ("zafer", 1, 0.8, 1.0),
        }
    }

    fn files(self) -> impl Iterator<Item = String> {
        let (name, variants, ..) = self.spec();
        (1..=variants).map(move |n| format!("audio/sfx/pixlender/{name}_{n}.wav"))
    }
}

/// Sıradaki varyant: rastgele, ama az önce çalanın aynısı değil.
fn next_variant(rng: &mut Rng, last: usize, count: usize) -> usize {
    if count < 2 { 0 } else { (last + 1 + rng.index(count - 1)) % count }
}

#[derive(Message)]
pub struct PlaySfx(pub Sfx);

/// `Some(yol)` müziği değiştirir, `None` susturur.
#[derive(Message)]
pub struct PlayMusic(pub Option<&'static str>);

#[derive(Resource)]
struct SfxBank {
    /// Ses başına varyantlar
    handles: Vec<Vec<Handle<AudioSource>>>,
    cooldown: Vec<f32>,
    last: Vec<usize>,
    /// Oyununkinden ayrı: ses, bölümün rastgele akışını değiştirmesin
    rng: Rng,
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
        handles: ALL.iter().map(|s| s.files().map(|f| server.load(f)).collect()).collect(),
        cooldown: vec![0.0; ALL.len()],
        last: vec![0; ALL.len()],
        rng: Rng::new(41),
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
        let (_, variants, volume, gap) = sfx.spec();
        bank.cooldown[i] = gap;
        let volume = volume * save.sfx_volume as f32 / 10.0;
        if volume <= 0.0 {
            continue;
        }
        let bank = &mut *bank;
        bank.last[i] = next_variant(&mut bank.rng, bank.last[i], variants);
        commands.spawn((
            AudioPlayer::new(bank.handles[i][bank.last[i]].clone()),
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_sound_file_exists() {
        for sfx in ALL {
            for file in sfx.files() {
                let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets").join(&file);
                assert!(path.is_file(), "{sfx:?}: {file} yok");
            }
        }
    }

    #[test]
    fn variants_never_repeat_and_all_play() {
        let (mut rng, mut last, mut heard) = (Rng::new(1), 0, [false; 4]);
        for _ in 0..200 {
            let next = next_variant(&mut rng, last, 4);
            assert_ne!(next, last);
            heard[next] = true;
            last = next;
        }
        assert_eq!(heard, [true; 4]);
        assert_eq!(next_variant(&mut rng, 0, 1), 0);
    }
}
