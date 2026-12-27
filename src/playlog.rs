//! Oyun günlüğü: gerçek koşuların küçük bir dökümü, denge ayarı için.
//!
//! Bot ölçümü gerçek oyuncuyu anlatmıyor; burada seviyelerin ne zaman geldiği, hangi kartın
//! seçilip hangisinin bırakıldığı, dakika dakika alınan hasar ve koşunun nasıl bittiği tutulur.
//! Dosya yalnız bu bilgisayarda kalır (kayıt dosyasının yanında), hiçbir yere gönderilmez.

use crate::pickups::Progress;
use crate::player::{Health, Player};
use crate::scoreboard::RunStats;
use crate::stages::Selection;
use crate::{GameState, RunClock};
use bevy::prelude::*;
use std::io::Write;

const PATH: &str = "redmoon_vigil_gunluk.txt";
/// Dosya bu boyutu geçince baştan başlar
const LIMIT: u64 = 2_000_000;

#[derive(Resource, Default)]
pub struct PlayLog {
    lines: Vec<String>,
    /// Sonucu (zafer, ölüm, bırakma) henüz yazılmamış bir koşu var
    open: bool,
    /// Son yazılan dakika ve o andaki (temas, mermi, alan) toplamları
    minute: u32,
    taken: [[f32; 3]; 3],
}

impl PlayLog {
    /// Zaman damgalı bir satır ekler
    pub fn note(&mut self, time: f32, text: impl AsRef<str>) {
        let s = time as u32;
        self.lines.push(format!("{:02}:{:02} {}", s / 60, s % 60, text.as_ref()));
        self.flush();
    }

    /// Koşu sonuçlanmadan çıkılırsa nasıl bittiğini yazar
    fn abandon(&mut self, time: f32, how: &str) {
        if self.open {
            self.open = false;
            self.note(time, how);
        }
    }

    fn flush(&mut self) {
        if self.lines.is_empty() {
            return;
        }
        // Otomatik testte gerçek günlüğe karışma: test klasörüne yaz
        let path = match std::env::var_os("VAMPIR_TEST") {
            Some(dir) => std::path::Path::new(&dir).join(PATH),
            None => PATH.into(),
        };
        if std::fs::metadata(&path).is_ok_and(|m| m.len() > LIMIT) {
            let _ = std::fs::remove_file(&path);
        }
        let text = self.lines.join("\n") + "\n";
        let written = std::fs::OpenOptions::new().create(true).append(true).open(&path).and_then(|mut f| f.write_all(text.as_bytes()));
        if let Err(e) = written {
            warn!("Oyun günlüğü yazılamadı: {e}");
        }
        self.lines.clear();
    }
}

pub struct PlayLogPlugin;

impl Plugin for PlayLogPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PlayLog>()
            .add_systems(OnEnter(GameState::Starting), begin)
            .add_systems(Update, every_minute.run_if(in_state(GameState::Playing)))
            .add_systems(OnEnter(GameState::GameOver), finish)
            .add_systems(OnEnter(GameState::Victory), finish)
            // Pencere oyun sırasında kapatılırsa koşunun nasıl bittiği de görünsün
            .add_systems(Last, |mut exit: MessageReader<AppExit>, mut log: ResMut<PlayLog>, clock: Res<RunClock>| {
                if exit.read().next().is_some() {
                    log.abandon(clock.elapsed, "KAPATILDI");
                }
            })
            // Duraklatmadan ana menüye dönülürse de yazılsın
            .add_systems(OnEnter(GameState::MainMenu), |mut log: ResMut<PlayLog>, clock: Res<RunClock>| {
                log.abandon(clock.elapsed, "BIRAKILDI");
            });
    }
}

fn begin(mut log: ResMut<PlayLog>, sel: Res<Selection>) {
    *log = PlayLog { open: true, ..default() };
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let heroes: Vec<&str> = sel.party.iter().map(|s| crate::tales::tale(s.hero).name).collect();
    log.lines.push(format!("=== KOŞU unix={now} bolum={} zorluk={} kahraman={}", sel.stage + 1, sel.tier, heroes.join(",")));
    log.flush();
}

fn every_minute(
    mut log: ResMut<PlayLog>,
    clock: Res<RunClock>,
    progress: Res<Progress>,
    run: Res<RunStats>,
    players: Query<(&Player, &Health)>,
) {
    let minute = clock.minute();
    if minute <= log.minute {
        return;
    }
    log.minute = minute;
    for (p, hp) in &players {
        let i = (p.id as usize).min(2);
        let now = run.0[i].taken_by;
        let d: Vec<f32> = (0..3).map(|k| now[k] - log.taken[i][k]).collect();
        log.taken[i] = now;
        let line = format!(
            "P{} sv={} can={:.0}/{:.0} bu_dakika_hasar temas={:.0} mermi={:.0} alan={:.0}",
            i + 1,
            progress.get(p.id).level,
            hp.cur,
            hp.max,
            d[0],
            d[1],
            d[2]
        );
        log.note(clock.elapsed, line);
    }
}

fn finish(
    mut log: ResMut<PlayLog>,
    clock: Res<RunClock>,
    state: Res<State<GameState>>,
    progress: Res<Progress>,
    run: Res<RunStats>,
    sel: Res<Selection>,
) {
    let result = if *state.get() == GameState::Victory { "ZAFER" } else { "ÖLÜM" };
    for i in 0..sel.party.len().min(3) {
        let s = &run.0[i];
        let line = format!(
            "{result} P{} sv={} oldurme={} alinan={:.0} (temas={:.0} mermi={:.0} alan={:.0}) iksir={} fener={}",
            i + 1,
            progress.get(i as u8).level,
            s.kills,
            s.taken,
            s.taken_by[0],
            s.taken_by[1],
            s.taken_by[2],
            s.potions,
            s.lanterns
        );
        log.note(clock.elapsed, line);
    }
    log.open = false;
}
