//! Redmoon Vigil (Kızıl Ay Nöbeti) — survivors-like oyun.

// Sürüm derlemesi çift tıklayınca arkada konsol penceresi açmasın
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use bevy::prelude::*;

mod abilities;
mod arsenal;
mod beam;
mod bounds;
mod bond;
mod branches;
mod bosses;
mod brazier;
mod chars;
mod chest;
mod dash;
mod events;
mod combat;
mod controls;
mod enemy;
mod fx;
mod glow;
mod goals;
mod ground;
mod heroes;
mod holy;
mod hud;
mod icons;
mod input;
mod juice;
mod items;
mod landscape;
mod lang;
mod levelup;
mod lobby;
mod menu;
mod moon;
mod pacts;
mod pickups;
mod player;
mod props;
mod rings;
mod rng;
mod roster;
mod respawn;
mod rumble;
mod save;
mod scoreboard;
mod secret;
mod settings;
mod sheets;
mod sfx;
mod skills;
mod special;
mod spatial;
mod sprites;
mod stages;
mod strips;
mod summons;
mod tales;
mod ui;
mod story;
mod vfx;
mod weapons;
mod world;

/// Oyunun ana durumları.
///
/// Akış: MainMenu (⇄ SkillTree) → CharacterSelect → StageSelect → Starting → Playing ⇄ LevelUp / Paused
///       Playing → GameOver (ölüm) veya Victory (boss yenildi) → MainMenu / Starting
#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum GameState {
    #[default]
    MainMenu,
    /// Giriş hikayesi (ilk açılışta ve ana menüden)
    Story,
    /// Görevler ve hatıralar (ana menüden)
    Goals,
    /// Kahramanlar ve nasıl açıldıkları (ana menüden)
    Heroes,
    /// Güçlendirme dükkânı (altınla kalıcı güçlendirme)
    SkillTree,
    /// Ayarlar (ana menüden ya da duraklatmadan açılır)
    Settings,
    /// Kontroller ve tuş atama (Ayarlar içinden)
    Controls,
    CharacterSelect,
    StageSelect,
    /// Yeni koşu hazırlanıyor (her şey sıfırlanır), hemen Playing'e geçer.
    Starting,
    Playing,
    /// Seviye atlama ekranı — oyun durur.
    LevelUp,
    /// Kızıl Ay Antlaşması ekranı — oyun durur.
    Pact,
    /// Esc ile duraklatma — oyun durur.
    Paused,
    GameOver,
    /// Bölüm sonu canavarı yenildi.
    Victory,
}

/// Bir koşuya ait her entity bu işareti taşır; yeni koşuda ve menüye dönünce hepsi silinir.
#[derive(Component)]
pub struct GameEntity;

/// Koşunun süresi (sadece Playing durumunda ilerler).
#[derive(Resource, Default)]
pub struct RunClock {
    pub elapsed: f32,
}

impl RunClock {
    pub fn minute(&self) -> u32 {
        (self.elapsed / 60.0) as u32
    }
}

/// Bir karedeki sistem sırası (rapor bölüm 16.5).
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum GameSet {
    Input,
    Movement,
    Spatial,
    Weapons,
    Collision,
    Damage,
    Pickup,
}

/// Oyunun piksel yazı tipi (Movix arayüz takımından, Türkçe harfleri tam).
/// Keskin durması için boyutlar `ui` modülünde ekran pikselinin tam katına yuvarlanır.
const FONT: &[u8] = include_bytes!("../assets/fonts/Redmoon.ttf");

fn main() {
    let seed = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0x1234_5678);

    App::new()
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Redmoon Vigil".into(),
                        resolution: (1280u32, 720u32).into(),
                        ..default()
                    }),
                    ..default()
                })
                // Piksel sanat bulanıklaşmasın
                .set(ImagePlugin::default_nearest())
                .set(AssetPlugin { file_path: asset_root(), ..default() }),
        )
        .insert_resource(ClearColor(Color::srgb(0.05, 0.05, 0.07)))
        .init_state::<GameState>()
        .init_resource::<RunClock>()
        .init_resource::<stages::Selection>()
        .insert_resource(save::SaveData::load())
        .insert_resource(rng::Rng::new(seed))
        .configure_sets(
            Update,
            (
                GameSet::Input,
                GameSet::Movement,
                GameSet::Spatial,
                GameSet::Weapons,
                GameSet::Collision,
                GameSet::Damage,
                GameSet::Pickup,
            )
                .chain()
                .run_if(in_state(GameState::Playing)),
        )
        .add_plugins((
            world::WorldPlugin,
            spatial::SpatialPlugin,
            player::PlayerPlugin,
            enemy::EnemyPlugin,
            weapons::WeaponsPlugin,
            combat::CombatPlugin,
            pickups::PickupsPlugin,
            levelup::LevelUpPlugin,
            hud::HudPlugin,
            secret::SecretPlugin,
            sprites::SpritesPlugin,
        ))
        .add_plugins((input::InputPlugin, lobby::LobbyPlugin, controls::ControlsPlugin, scoreboard::ScoreboardPlugin, story::StoryPlugin, rumble::RumblePlugin, abilities::AbilitiesPlugin, fx::FxPlugin, holy::HolyPlugin, chars::CharsPlugin, glow::GlowPlugin, brazier::BrazierPlugin, dash::DashPlugin, events::EventsPlugin, respawn::RespawnPlugin))
        .add_plugins((rings::RingsPlugin, bosses::BossesPlugin, summons::SummonsPlugin))
        .add_plugins((strips::StripsPlugin, ui::UiThemePlugin, arsenal::ArsenalPlugin))
        .add_plugins((moon::MoonPlugin, bond::BondPlugin, special::SpecialPlugin, pacts::PactsPlugin, goals::GoalsPlugin, roster::RosterPlugin))
        .add_plugins((menu::MenuPlugin, skills::SkillsPlugin, settings::SettingsPlugin, sfx::SfxPlugin, juice::JuicePlugin, vfx::VfxPlugin))
        .add_systems(Startup, (setup_camera, install_font, load_bindings))
        .add_systems(Update, set_window_icon)
        .add_systems(OnEnter(GameState::Starting), start_run)
        .add_systems(OnEnter(GameState::MainMenu), cleanup_run)
        .add_systems(Update, tick_clock.in_set(GameSet::Input))
        .run();
}

/// `assets` klasörünü bulur: önce exe'nin yanı (dağıtılan oyun), sonra çalışılan klasör,
/// en son derleme sırasındaki proje klasörü (exe doğrudan target\debug'dan açılınca).
fn asset_root() -> String {
    let candidates = [
        std::env::current_exe().ok().and_then(|e| e.parent().map(|d| d.join("assets"))),
        std::env::current_dir().ok().map(|d| d.join("assets")),
        Some(std::path::PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/assets"))),
    ];
    candidates
        .into_iter()
        .flatten()
        .find(|p| p.is_dir())
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_else(|| "assets".into())
}

/// Kamera yakınlaştırması: 1'den küçük = daha yakın, karakterler daha büyük görünür.
const CAMERA_ZOOM: f32 = 0.7;

/// Pencere simgesi (64x64 ham RGBA, assets/icon.png'den üretildi)
const ICON_RGBA: &[u8] = include_bytes!("icon_64.rgba");

/// Pencere oluşunca simgesini bir kez ayarlar (winit penceresine sadece ana iş parçacığından erişilir).
fn set_window_icon(
    _main_thread: bevy::ecs::system::NonSendMarker,
    primary: Query<Entity, With<bevy::window::PrimaryWindow>>,
    mut done: Local<bool>,
) {
    if *done {
        return;
    }
    let Ok(entity) = primary.single() else { return };
    *done = bevy::winit::WINIT_WINDOWS.with_borrow(|windows| {
        let Some(window) = windows.get_window(entity) else { return false };
        match winit::window::Icon::from_rgba(ICON_RGBA.to_vec(), 64, 64) {
            Ok(icon) => window.set_window_icon(Some(icon)),
            Err(e) => warn!("Pencere simgesi yüklenemedi: {e}"),
        }
        true
    });
}

fn setup_camera(mut commands: Commands) {
    commands.spawn((
        Camera2d,
        Projection::Orthographic(OrthographicProjection { scale: CAMERA_ZOOM, ..OrthographicProjection::default_2d() }),
    ));
}

/// Varsayılan font tutamacına kendi fontumuzu yerleştirir; böylece tüm yazılar onu kullanır.
fn install_font(mut fonts: ResMut<Assets<Font>>) {
    if let Err(e) = fonts.insert(AssetId::default(), Font::from_bytes(FONT.to_vec())) {
        warn!("Font yüklenemedi: {e:?}");
    }
}

/// Kayıttaki tuş atamalarını yükler.
fn load_bindings(save: Res<save::SaveData>, mut bindings: ResMut<input::Bindings>) {
    *bindings = input::Bindings::from_strings(&save.bind_keys, &save.bind_pad);
}

fn cleanup_run(mut commands: Commands, old: Query<Entity, With<GameEntity>>) {
    for e in &old {
        commands.entity(e).despawn();
    }
}

fn start_run(
    mut commands: Commands,
    old: Query<Entity, With<GameEntity>>,
    mut clock: ResMut<RunClock>,
    sel: Res<stages::Selection>,
    mut music: MessageWriter<sfx::PlayMusic>,
    mut next: ResMut<NextState<GameState>>,
) {
    for e in &old {
        commands.entity(e).despawn();
    }
    clock.elapsed = 0.0;
    music.write(sfx::PlayMusic(Some(sel.stage().music)));
    next.set(GameState::Playing);
}

fn tick_clock(time: Res<Time>, mut clock: ResMut<RunClock>) {
    clock.elapsed += time.delta_secs();
}
