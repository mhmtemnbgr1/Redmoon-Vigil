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
    /// Seviye ekranı fotoğraflanana kadar bot seçim yapmaz
    pub hold_levelup: bool,
    /// Antlaşma ekranı fotoğraflanana kadar bot seçim yapmaz (VAMPIR_PACT=1)
    pub hold_pact: bool,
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
            hold_levelup: std::env::var_os("VAMPIR_ARSENAL").is_some(),
            hold_pact: std::env::var_os("VAMPIR_PACT").is_some(),
        })
        .add_systems(Startup, start)
        .add_systems(OnEnter(GameState::Playing), (boss_jump, arsenal_jump, bestiary))
        .add_systems(Update, levelup_shot.run_if(in_state(GameState::LevelUp)))
        .add_systems(Update, pact_shot.run_if(in_state(GameState::Pact)))
        .add_systems(Update, shots.run_if(in_state(GameState::Playing)))
        .add_systems(Update, menu_shots.run_if(
            in_state(GameState::MainMenu)
                .or_else(in_state(GameState::Story))
                .or_else(in_state(GameState::Goals))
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
    sel.party = (0..n).map(|i| PartySlot { device: Device::Bot(i), hero: (hero + i as usize) % 4, name: String::new() }).collect();
    sel.stage = std::env::var("VAMPIR_STAGE").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
    sel.tier = std::env::var("VAMPIR_TIER").ok().and_then(|v| v.parse().ok()).unwrap_or(0).min(crate::stages::MAX_TIER);
    // Basamak satırı fotoğraflanabilsin (test modunda kayıt yazılmaz)
    if sel.tier > 0 {
        save.tiers = [sel.tier; crate::stages::STAGES.len()];
    }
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
    // Denge ölçümü: güçlendirmesiz, doğrudan oyuna (bkz. bot.rs)
    if crate::bot::enabled() {
        time.set_relative_speed(1.0);
        test.shots.clear();
        test.paused_once = true;
        next.set(GameState::Starting);
        return;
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
        GameState::Goals => "menu_gorevler",
        _ => "menu_bolum",
    };
    if *frames == 30 {
        let path = format!("{}/{}.png", test.dir, name);
        commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path));
    }
    if *frames == 60 {
        *frames = 0;
        next.set(match state.get() {
            GameState::MainMenu => GameState::Goals,
            GameState::Goals => GameState::Story,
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
    // Düşman vitrininde oyuncu durur ki saldırılar görülsün
    if std::env::var_os("VAMPIR_BESTIARY").is_some() {
        return Vec2::ZERO;
    }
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
    gold: Res<crate::pickups::RunGold>,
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
                    "P{} sv{} oldurme{} hasar{:.0} alinan{:.0} temas{:.0} mermi{:.0} alan{:.0} dustu{}",
                    i + 1,
                    progress.get(i as u8).level,
                    s.kills,
                    s.damage,
                    s.taken,
                    s.taken_by[0],
                    s.taken_by[1],
                    s.taken_by[2],
                    s.downed_at.map(|t| format!("{t:.0}")).unwrap_or("-".into())
                )
            })
            .collect();
        info!("DENGE sure={:.0} altin={} | {}", clock.elapsed, gold.0, per.join(" | "));
    }
    if *frames == 10 && !crate::bot::enabled() {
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
    if *frames == 20 && !crate::bot::enabled() {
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
/// VAMPIR_BOSS=ara: aynısı bölüm ortasındaki boss için.
fn boss_jump(
    mut clock: ResMut<RunClock>,
    mut players: Query<&mut crate::player::PlayerState, With<crate::player::Player>>,
    sel: Res<Selection>,
    mut test: ResMut<TestMode>,
    mut done: Local<bool>,
) {
    if *done || std::env::var_os("VAMPIR_BOSS").is_none() {
        return;
    }
    *done = true;
    let mid = std::env::var("VAMPIR_BOSS").is_ok_and(|v| v == "ara");
    let t0 = if mid { crate::stages::MID_BOSS_AT } else { sel.stage().boss_minute as f32 * 60.0 } - 6.0;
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

/// VAMPIR_ARSENAL=<seviye>: kahramanın dört silahını birden verip 4. dakikaya atlar
/// (silah efektlerini ve seviye ekranını fotoğraflamak için).
fn arsenal_jump(
    mut clock: ResMut<RunClock>,
    mut players: Query<(&mut crate::items::Inventory, &mut crate::player::PlayerState), With<crate::player::Player>>,
    mut test: ResMut<TestMode>,
    mut done: Local<bool>,
) {
    let Some(level) = std::env::var("VAMPIR_ARSENAL").ok().and_then(|v| v.parse::<u8>().ok()) else { return };
    if *done {
        return;
    }
    *done = true;
    for (mut inv, mut state) in &mut players {
        for &kind in inv.pool {
            if inv.weapon_level(kind).is_none() {
                inv.weapons.push(crate::items::WeaponSlot { kind, level: 1, timer: 0.5, evolved: false, mark: crate::items::Mark::None, branch: 0 });
            }
        }
        // VAMPIR_BRANCH=1|2: 4. seviye ve üstündeki silahlara o dalı ver
        let branch = std::env::var("VAMPIR_BRANCH").ok().and_then(|v| v.parse::<u8>().ok()).unwrap_or(0).min(2);
        for slot in &mut inv.weapons {
            slot.level = level.clamp(1, crate::weapons::WEAPON_MAX_LEVEL);
            if slot.level >= crate::branches::BRANCH_LEVEL {
                slot.branch = branch;
            }
        }
        // Uzun süre fotoğraf çekilebilsin
        state.invuln = 1.0e6;
    }
    // VAMPIR_AT=<sn>: atlanacak dakika (kalabalık sahneler için ileri alınabilir)
    let t0 = std::env::var("VAMPIR_AT").ok().and_then(|v| v.parse::<f32>().ok()).unwrap_or(240.0);
    clock.elapsed = t0;
    test.shots = [4.0, 12.0, 24.0, 40.0, 56.0].iter().map(|s| t0 + s).collect();
    test.next_shot = 0;
    test.exit_after = t0 + 58.0;
    test.paused_once = true;
}

/// VAMPIR_BESTIARY=1: yeni düşman türlerini oyuncunun çevresine dizip fotoğraflar.
fn bestiary(
    mut commands: Commands,
    art: Res<crate::enemy::EnemyArt>,
    mut rng: ResMut<crate::rng::Rng>,
    mut players: Query<(&Transform, &mut crate::player::PlayerState), With<crate::player::Player>>,
    mut test: ResMut<TestMode>,
    mut clock: ResMut<RunClock>,
    mut done: Local<bool>,
) {
    if *done || std::env::var_os("VAMPIR_BESTIARY").is_none() {
        return;
    }
    *done = true;
    let mut at = Vec2::ZERO;
    for (t, mut state) in &mut players {
        state.invuln = 1.0e6;
        at = t.translation.truncate();
    }
    use crate::enemy::EnemyKind::*;
    for (i, kind) in [Boar, Bloat, Slime, Slimeling, Witch, Shade].into_iter().enumerate() {
        let a = i as f32 / 6.0 * std::f32::consts::TAU;
        // Can çarpanı yüksek: fotoğraf çekilene kadar ölmesinler
        let pos = at + Vec2::new(a.cos() * 300.0, a.sin() * 210.0);
        crate::enemy::spawn_enemy(&mut commands, &art, &mut rng, kind, pos, crate::enemy::EnemyAi::Chase, 60.0, 0.0);
    }
    // Saldırılar oyunun ilerisinde sıklaşır: 6. dakikadan bak
    clock.elapsed = 360.0;
    test.shots = [1.8, 2.8, 3.6, 4.6, 6.0].iter().map(|s| 360.0 + s).collect();
    test.next_shot = 0;
    test.exit_after = 368.0;
    test.paused_once = true;
}

/// İlk seviye ekranını (yetenek ağacıyla) fotoğraflar.
fn pact_shot(mut commands: Commands, mut test: ResMut<TestMode>, mut frames: Local<u32>) {
    if !test.hold_pact {
        return;
    }
    *frames += 1;
    if *frames == 30 {
        let path = format!("{}/pakt.png", test.dir);
        commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path));
    }
    if *frames == 60 {
        test.hold_pact = false;
    }
}

fn levelup_shot(mut commands: Commands, mut test: ResMut<TestMode>, mut frames: Local<u32>) {
    if !test.hold_levelup {
        return;
    }
    *frames += 1;
    if *frames == 30 {
        let path = format!("{}/seviye.png", test.dir);
        commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path));
    }
    if *frames == 60 {
        test.hold_levelup = false;
    }
}
