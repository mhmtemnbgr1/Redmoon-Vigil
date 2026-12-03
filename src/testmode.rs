//! Otomatik test modu (geliştirici aracı).
//!
//! `VAMPIR_TEST=<klasör>` ortam değişkeniyle açılırsa: menüyü atlar, seçili kahramanla 1. bölüme
//! girer, karakteri daireler çizerek yürütür, seviye atlamalarında 1. seçeneği alır, belirli
//! anlarda ekran görüntüsünü o klasöre kaydeder ve sonunda oyunu kapatır.
//! `VAMPIR_HERO=0..3` kahramanı, `VAMPIR_SPEED` zaman hızını seçer (varsayılan 2).
//! Normal oyunda hiçbir etkisi yoktur.

use crate::save::SaveData;
use crate::input::Device;
use crate::stages::{PartySlot, Selection};
use crate::{GameState, RunClock};
use bevy::app::AppExit;
use bevy::prelude::*;
use bevy::render::view::window::screenshot::{Screenshot, save_to_disk};

#[derive(Resource)]
pub struct TestMode {
    dir: String,
    /// Oyun saniyesi cinsinden ekran görüntüsü anları
    shots: Vec<f32>,
    next_shot: usize,
    exit_after: f32,
    paused_once: bool,
}

pub struct TestModePlugin;

impl Plugin for TestModePlugin {
    fn build(&self, app: &mut App) {
        let Ok(dir) = std::env::var("VAMPIR_TEST") else { return };
        let _ = std::fs::create_dir_all(&dir);
        app.insert_resource(TestMode {
            dir,
            shots: vec![4.0, 15.0, 35.0, 65.0, 100.0],
            next_shot: 0,
            exit_after: 104.0,
            paused_once: false,
        })
        .add_systems(Startup, start)
        .add_systems(OnEnter(GameState::Playing), boss_jump)
        .add_systems(Update, shots.run_if(in_state(GameState::Playing)))
        .add_systems(Update, new_fx_shots.run_if(in_state(GameState::Playing)))
        .add_systems(Update, breath_shot.run_if(in_state(GameState::Playing)))
        .add_systems(Update, menu_shots.run_if(
            in_state(GameState::MainMenu)
                .or_else(in_state(GameState::Story))
                .or_else(in_state(GameState::Settings))
                .or_else(in_state(GameState::Controls))
                .or_else(in_state(GameState::SkillTree))
                .or_else(in_state(GameState::CharacterSelect))
                .or_else(in_state(GameState::StageSelect)),
        ))
        .add_systems(Update, pause_shot.run_if(in_state(GameState::Paused)))
        .add_systems(Update, game_over_shot.run_if(in_state(GameState::GameOver)))
        .add_systems(Update, victory_shot.run_if(in_state(GameState::Victory)))
        .add_systems(Update, weak_bosses.run_if(in_state(GameState::Playing)));
    }
}

/// Nefes atlas yerine parça dikdörtgenleriyle çizilir; etkin parçayı ayrıca yakala.
fn breath_shot(
    mut commands: Commands,
    test: Res<TestMode>,
    cameras: Query<&Transform, With<Camera2d>>,
    parts: Query<(&crate::beam::BeamVisual, &Visibility, &GlobalTransform)>,
    mut captured: Local<bool>,
) {
    if *captured { return; }
    let Ok(camera) = cameras.single() else { return };
    if parts.iter().any(|(part, visibility, transform)| {
        part.is_art() && *visibility != Visibility::Hidden
            && transform.translation().truncate().distance(camera.translation.truncate()) < 160.0
    }) {
        *captured = true;
        commands.spawn(Screenshot::primary_window())
            .observe(save_to_disk(format!("{}/efekt_nefes.png", test.dir)));
    }
}

/// Kısa efektler periyodik karelerin arasına düşmesin: kadraj ortasına geldiklerinde kaydet.
fn new_fx_shots(
    mut commands: Commands,
    test: Res<TestMode>,
    server: Res<AssetServer>,
    cameras: Query<&Transform, With<Camera2d>>,
    sprites: Query<(&Sprite, &Transform), With<crate::sprites::Anim2>>,
    mut captured: Local<[bool; 6]>,
) {
    if captured.iter().all(|done| *done) { return; }
    let Ok(camera) = cameras.single() else { return };
    for (sprite, transform) in &sprites {
        // Tek oyunculu kamerada bile bütün efektin ekranda kalacağı merkez bölge.
        if transform.translation.truncate().distance(camera.translation.truncate()) > 160.0 { continue; }
        let Some(path) = server.get_path(sprite.image.id()) else { continue };
        let Some(stem) = path.path().file_stem().and_then(|s| s.to_str()) else { continue };
        let (index, name) = match stem {
            "kan_kuresi_12_three_quarter_3b" => (0, "kan_kuresi"),
            "buyu_mermisi_16_three_quarter_3b" => (1, "buyu_mermisi"),
            "karanlik_patlama_24_three_quarter_3b" => (2, "karanlik_patlama"),
            "alevli_kafatasi_14_three_quarter_3b" => (3, "alevli_kafatasi"),
            "alev_13_three_quarter_3b" => (4, "alev"),
            "kivilcim_12_three_quarter_3b" => (5, "kivilcim"),
            _ => continue,
        };
        // Patlamanın ilk karesi yalnızca küçük bir kıvılcım; açılmış hâlini yakala.
        if index == 2 && sprite.texture_atlas.as_ref().is_none_or(|atlas| atlas.index < 3) { continue; }
        if !captured[index] {
            captured[index] = true;
            commands.spawn(Screenshot::primary_window())
                .observe(save_to_disk(format!("{}/efekt_{name}.png", test.dir)));
        }
    }
}

fn start(
    mut test: ResMut<TestMode>,
    mut save: ResMut<SaveData>,
    mut sel: ResMut<Selection>,
    mut next: ResMut<NextState<GameState>>,
    mut time: ResMut<Time<Virtual>>,
) {
    // VAMPIR_PLAYERS kadar bot (1-3), her biri farklı kahramanla
    let hero: usize = std::env::var("VAMPIR_HERO").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
    let n: u8 = std::env::var("VAMPIR_PLAYERS").ok().and_then(|v| v.parse().ok()).unwrap_or(1).clamp(1, 3);
    sel.party = (0..n).map(|i| PartySlot { device: Device::Bot(i), hero: (hero + i as usize) % 4 }).collect();
    sel.stage = std::env::var("VAMPIR_STAGE").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
    let speed = std::env::var("VAMPIR_SPEED").ok().and_then(|v| v.parse().ok()).unwrap_or(2.0);
    time.set_relative_speed(speed);
    // VAMPIR_LEN: test süresi (oyun saniyesi)
    if let Some(len) = std::env::var("VAMPIR_LEN").ok().and_then(|v| v.parse::<f32>().ok()) {
        test.exit_after = len;
        test.shots = vec![len * 0.3, len * 0.6, len * 0.9];
    }
    // VAMPIR_LANG=en: İngilizce
    if std::env::var("VAMPIR_LANG").is_ok_and(|v| v == "en") {
        save.language = crate::lang::Lang::En;
        crate::lang::set(save.language);
    }
    // Test için sadece bellekte: biraz altın ve birkaç yetenek (dosyaya yazılmaz)
    save.gold = 2500;
    for (id, r) in [("might", 2), ("maxhp", 3), ("magnet", 2), ("reroll", 1), ("revival", 0)] {
        save.skills.insert(id.to_string(), r);
    }
    // Önce menüleri fotoğrafla (ana menü başlangıç ekranı), sonra oyuna gir
    let _ = &mut next;
}

/// Kahraman ve bölüm seçim ekranlarının görüntüsünü alıp oyuna geçer.
fn menu_shots(
    mut commands: Commands,
    test: Res<TestMode>,
    state: Res<State<GameState>>,
    mut frames: Local<u32>,
    mut next: ResMut<NextState<GameState>>,
) {
    *frames += 1;
    let name = match state.get() {
        GameState::MainMenu => "menu_ana",
        GameState::Story => "menu_hikaye",
        GameState::Settings => "menu_ayarlar",
        GameState::Controls => "menu_kontroller",
        GameState::SkillTree => "menu_agac",
        GameState::CharacterSelect => "menu_kahraman",
        _ => "menu_bolum",
    };
    if *frames == 30 {
        let path = format!("{}/{}.png", test.dir, name);
        commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path));
    }
    if *frames == 60 {
        *frames = 0;
        next.set(match state.get() {
            GameState::MainMenu => GameState::Story,
            GameState::Story => GameState::Settings,
            GameState::Settings => GameState::Controls,
            GameState::Controls => GameState::SkillTree,
            GameState::SkillTree => GameState::CharacterSelect,
            GameState::CharacterSelect => GameState::StageSelect,
            _ => GameState::Starting,
        });
    }
}

/// Test modunda botun yürüyüş yönü: geniş daireler (her bot farklı fazda).
pub fn auto_direction(clock: &RunClock, bot: u8) -> Vec2 {
    Vec2::from_angle(clock.elapsed * 0.35 + bot as f32 * 2.1)
}

fn shots(
    mut commands: Commands,
    clock: Res<RunClock>,
    mut next: ResMut<NextState<GameState>>,
    mut test: ResMut<TestMode>,
    mut exit: MessageWriter<AppExit>,
) {
    // 25. saniyede duraklatma ekranını da fotoğrafla
    if clock.elapsed >= 25.0 && !test.paused_once {
        test.paused_once = true;
        next.set(GameState::Paused);
        return;
    }
    if let Some(&at) = test.shots.get(test.next_shot) {
        if clock.elapsed >= at {
            let path = format!("{}/shot_{:03}s.png", test.dir, at as u32);
            commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path));
            test.next_shot += 1;
        }
    }
    if clock.elapsed >= test.exit_after {
        // Bitiş ekranını (sıralama tablosu) da fotoğraflamak için oyunu bitir
        let _ = &mut exit;
        next.set(GameState::GameOver);
    }
}

/// Test sırasında ölünürse ölüm ekranını kaydedip kapanır.
fn game_over_shot(
    mut commands: Commands,
    test: Res<TestMode>,
    clock: Res<RunClock>,
    progress: Res<crate::pickups::Progress>,
    run: Res<crate::scoreboard::RunStats>,
    sel: Res<Selection>,
    mut frames: Local<u32>,
    mut exit: MessageWriter<AppExit>,
) {
    *frames += 1;
    if *frames == 1 {
        // Denge ölçümü için özet
        let n = sel.party.len();
        let per: Vec<String> = (0..n)
            .map(|i| {
                let s = &run.0[i];
                format!(
                    "P{} sv{} oldurme{} hasar{:.0} alinan{:.0} dustu{}",
                    i + 1,
                    progress.get(i as u8).level,
                    s.kills,
                    s.damage,
                    s.taken,
                    s.downed_at.map(|t| format!("{t:.0}")).unwrap_or("-".into())
                )
            })
            .collect();
        info!("DENGE sure={:.0} | {}", clock.elapsed, per.join(" | "));
    }
    if *frames == 10 {
        let path = format!("{}/shot_oldu.png", test.dir);
        commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path));
    }
    if *frames == 40 {
        exit.write(AppExit::Success);
    }
}

/// Zafer ekranını fotoğraflayıp oyuna devam eder (sonsuz modu da test etmek için).
fn victory_shot(
    mut commands: Commands,
    test: Res<TestMode>,
    clock: Res<RunClock>,
    mut frames: Local<u32>,
    mut next: ResMut<NextState<GameState>>,
) {
    *frames += 1;
    if *frames == 20 {
        let path = format!("{}/shot_zafer_{:03}s.png", test.dir, clock.elapsed as u32);
        commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path));
    }
    if *frames == 40 {
        *frames = 0;
        info!("TEST zafer {:.0} sn, devam", clock.elapsed);
        next.set(GameState::Playing);
    }
}

/// VAMPIR_BOSSKILL=1: bosslar doğar doğmaz neredeyse ölü (zafer ve sonsuz modu hızlı test etmek için)
fn weak_bosses(mut q: Query<&mut crate::enemy::Enemy, Added<crate::enemy::Boss>>, clock: Res<RunClock>) {
    if std::env::var_os("VAMPIR_BOSSKILL").is_none() {
        return;
    }
    for mut e in &mut q {
        e.hp = 5.0;
        info!("TEST boss geldi {:.0} sn", clock.elapsed);
    }
}

/// Duraklatma ekranını fotoğraflayıp oyuna döner.
fn pause_shot(
    mut commands: Commands,
    test: Res<TestMode>,
    mut frames: Local<u32>,
    mut next: ResMut<NextState<GameState>>,
) {
    *frames += 1;
    if *frames == 20 {
        let path = format!("{}/oyun_duraklat.png", test.dir);
        commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path));
    }
    if *frames == 40 {
        *frames = 0;
        next.set(GameState::Playing);
    }
}

/// VAMPIR_BOSS=1: koşu başlayınca saati boss'tan 6 sn öncesine al, fotoğrafları boss dövüşüne kaydır.
fn boss_jump(
    mut clock: ResMut<RunClock>,
    mut spawner: ResMut<crate::enemy::Spawner>,
    mut players: Query<&mut crate::player::PlayerState, With<crate::player::Player>>,
    sel: Res<Selection>,
    mut test: ResMut<TestMode>,
    mut done: Local<bool>,
) {
    if *done || std::env::var_os("VAMPIR_BOSS").is_none() {
        return;
    }
    *done = true;
    // 30 sn'lik boss testinde uzaktan saldıranın mermisi de görülebilsin.
    spawner.ranged_timer = 1.0;
    let t0 = sel.stage().boss_minute as f32 * 60.0 - 6.0;
    clock.elapsed = t0;
    // VAMPIR_LEN verilmişse boss'tan sonra o kadar sürer (sonsuz modu görmek için)
    let len = std::env::var("VAMPIR_LEN").ok().and_then(|v| v.parse::<f32>().ok()).unwrap_or(40.0);
    // VAMPIR_NSHOTS: boss sırasında kaç fotoğraf (varsayılan 5)
    let n = std::env::var("VAMPIR_NSHOTS").ok().and_then(|v| v.parse::<u32>().ok()).unwrap_or(5).max(1);
    test.shots = (1..=n).map(|i| t0 + len * i as f32 / (n as f32 + 0.5)).collect();
    test.next_shot = 0;
    test.exit_after = t0 + len;
    // Duraklatma fotoğrafını atla
    test.paused_once = true;
    // Botlar 1. seviyede: boss saldırıları görülebilsin diye ölümsüz olsunlar
    for mut st in &mut players {
        st.invuln = 1.0e6;
    }
}
