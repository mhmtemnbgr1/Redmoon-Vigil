//! Oyuncu başına koşu istatistikleri ve oyun sonu sıralama tablosu.
//!
//! Silahlar `DamageMsg` ile kimin hangi silahla vurduğunu bildirir; burada
//! öldürme, verilen/alınan hasar, elit, XP, altın ve hayatta kalma süresi tutulur.
//! Ölüm / zafer ekranında tablo seçili ölçüte göre sıralanır (Sol/Sağ ile değişir).

use crate::input::{Action, Inputs};
use crate::items::Inventory;
use crate::player::{PLAYER_COLORS, Player};
use crate::stages::Selection;
use crate::weapons::{ALL_WEAPONS, WeaponKind};
use crate::{GameState, RunClock};
use bevy::prelude::*;

const GOLD: Color = Color::srgb(1.0, 0.85, 0.3);
const GREY: Color = Color::srgb(0.76, 0.73, 0.80);

#[derive(Default, Clone)]
pub struct PStats {
    pub kills: u32,
    pub elites: u32,
    /// Verilen hasar (düşmanın kalan canıyla sınırlı, taşan hasar sayılmaz)
    pub damage: f32,
    pub taken: f32,
    /// Alınan hasarın kaynağı: temas, mermi, alan
    pub taken_by: [f32; 3],
    pub xp: u32,
    pub gold: u32,
    pub by_weapon: [f32; crate::weapons::ALL_WEAPONS.len()],
    /// Düştüğü an (saniye); hiç düşmediyse None
    pub downed_at: Option<f32>,
    /// Kırılan fener ve alınan iksir (görevler için)
    pub lanterns: u32,
    pub potions: u32,
}

#[derive(Resource, Default)]
pub struct RunStats(pub [PStats; 3]);

impl RunStats {
    pub fn get(&mut self, id: u8) -> &mut PStats {
        &mut self.0[(id as usize).min(2)]
    }
}

pub fn weapon_index(k: WeaponKind) -> usize {
    ALL_WEAPONS.iter().position(|w| *w == k).unwrap_or(0)
}

/// Tablonun yeri (bitiş ekranı bunu boş bir düğüm olarak koyar, içini burası doldurur)
#[derive(Component)]
pub struct ScoreSlot;

#[derive(Component)]
struct SortButton(usize);

/// Sıralanabilir ölçütler
#[derive(Clone, Copy, PartialEq)]
enum Metric {
    Damage,
    Kills,
    Dps,
    Elites,
    Xp,
    Gold,
    Survived,
    Taken,
}

const METRICS: [Metric; 8] =
    [Metric::Damage, Metric::Kills, Metric::Dps, Metric::Elites, Metric::Xp, Metric::Gold, Metric::Survived, Metric::Taken];

impl Metric {
    fn title(self) -> &'static str {
        match self {
            Metric::Damage => crate::lang::t("Hasar", "Damage"),
            Metric::Kills => crate::lang::t("Öldürme", "Kills"),
            Metric::Dps => crate::lang::t("Hasar/sn", "DPS"),
            Metric::Elites => crate::lang::t("Elit", "Elites"),
            Metric::Xp => "XP",
            Metric::Gold => crate::lang::t("Altın", "Gold"),
            Metric::Survived => crate::lang::t("Hayatta", "Survived"),
            Metric::Taken => crate::lang::t("Alınan", "Taken"),
        }
    }
}

/// Bir oyuncunun tabloya giden satırı
struct Row {
    id: u8,
    hero: &'static str,
    best_weapon: String,
    survived: f32,
    s: PStats,
}

impl Row {
    fn value(&self, m: Metric) -> f32 {
        match m {
            Metric::Damage => self.s.damage,
            Metric::Kills => self.s.kills as f32,
            Metric::Dps => self.s.damage / self.survived.max(1.0),
            Metric::Elites => self.s.elites as f32,
            Metric::Xp => self.s.xp as f32,
            Metric::Gold => self.s.gold as f32,
            Metric::Survived => self.survived,
            Metric::Taken => self.s.taken,
        }
    }

    fn text(&self, m: Metric) -> String {
        let v = self.value(m);
        match m {
            Metric::Survived => crate::menu::fmt_time(v),
            Metric::Dps => format!("{v:.1}"),
            _ => big(v),
        }
    }
}

/// 12345 → "12.3K"
fn big(v: f32) -> String {
    if v >= 100_000.0 {
        format!("{:.0}K", v / 1000.0)
    } else if v >= 10_000.0 {
        format!("{:.1}K", v / 1000.0)
    } else {
        format!("{:.0}", v)
    }
}

#[derive(Resource)]
struct Board {
    sort: usize,
    dirty: bool,
}

pub struct ScoreboardPlugin;

impl Plugin for ScoreboardPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<RunStats>()
            .insert_resource(Board { sort: 0, dirty: false })
            .add_systems(OnEnter(GameState::Starting), |mut s: ResMut<RunStats>| *s = RunStats::default())
            .add_systems(OnEnter(GameState::GameOver), |mut b: ResMut<Board>| b.dirty = true)
            .add_systems(OnEnter(GameState::Victory), |mut b: ResMut<Board>| b.dirty = true)
            .add_systems(
                Update,
                (sort_input, draw).chain().run_if(in_state(GameState::GameOver).or_else(in_state(GameState::Victory))),
            );
    }
}

fn sort_input(inputs: Res<Inputs>, buttons: Query<(&Interaction, &SortButton), Changed<Interaction>>, mut b: ResMut<Board>) {
    let n = METRICS.len();
    if inputs.just(Action::Right) {
        b.sort = (b.sort + 1) % n;
        b.dirty = true;
    }
    if inputs.just(Action::Left) {
        b.sort = (b.sort + n - 1) % n;
        b.dirty = true;
    }
    for (i, s) in &buttons {
        if *i == Interaction::Pressed && b.sort != s.0 {
            b.sort = s.0;
            b.dirty = true;
        }
    }
}

const COL_RANK: f32 = 44.0;
const COL_NAME: f32 = 240.0;
const COL_NUM: f32 = 92.0;
const COL_WEAPON: f32 = 170.0;

fn cell(p: &mut ChildSpawnerCommands, width: f32, text: String, size: f32, color: Color, left: bool) {
    p.spawn(Node {
        width: Val::Px(width),
        justify_content: if left { JustifyContent::FlexStart } else { JustifyContent::FlexEnd },
        ..default()
    })
    .with_children(|c| {
        c.spawn((Text(text), TextFont::from_font_size(size), TextColor(color)));
    });
}

use bevy::ecs::hierarchy::ChildSpawnerCommands;

#[allow(clippy::too_many_arguments)]
fn draw(
    mut commands: Commands,
    mut b: ResMut<Board>,
    stats: Res<RunStats>,
    clock: Res<RunClock>,
    sel: Res<Selection>,
    slots: Query<Entity, With<ScoreSlot>>,
    players: Query<(&Player, &Inventory)>,
) {
    if !b.dirty {
        return;
    }
    let Ok(slot) = slots.single() else { return };
    b.dirty = false;
    commands.entity(slot).despawn_children();

    let metric = METRICS[b.sort];
    let mut rows: Vec<Row> = players
        .iter()
        .map(|(p, inv)| {
            let s = stats.0[(p.id as usize).min(2)].clone();
            let hero = sel
                .party
                .get(p.id as usize)
                .and_then(|slot| crate::heroes::HEROES.get(slot.hero))
                .map(|h| crate::lang::tx(h.name))
                .unwrap_or("?");
            // En çok hasar veren silah (evrimleşmişse yeni adıyla)
            let best_weapon = ALL_WEAPONS
                .iter()
                .copied()
                .filter(|k| s.by_weapon[weapon_index(*k)] > 0.0)
                .max_by(|a, b| s.by_weapon[weapon_index(*a)].total_cmp(&s.by_weapon[weapon_index(*b)]))
                .map(|k| {
                    let share = s.by_weapon[weapon_index(k)] / s.damage.max(1.0) * 100.0;
                    let name = inv.weapons.iter().find(|w| w.kind == k).map(|w| w.display_name()).unwrap_or(k.name());
                    if crate::lang::en() { format!("{name} {share:.0}%") } else { format!("{name} %{share:.0}") }
                })
                .unwrap_or_else(|| "-".into());
            Row { id: p.id, hero, best_weapon, survived: s.downed_at.unwrap_or(clock.elapsed), s }
        })
        .collect();
    rows.sort_by(|a, b| b.value(metric).total_cmp(&a.value(metric)).then(a.id.cmp(&b.id)));

    // Her ölçütün en iyisi altın renkte (Alınan hasarda en az olan)
    let best = |m: Metric| -> f32 {
        let it = rows.iter().map(|r| r.value(m));
        if m == Metric::Taken { it.fold(f32::MAX, f32::min) } else { it.fold(f32::MIN, f32::max) }
    };
    let bests: Vec<f32> = METRICS.iter().map(|m| best(*m)).collect();
    let multi = rows.len() > 1;

    commands.entity(slot).with_children(|root| {
        root.spawn((
            Node {
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(Val::Px(14.0)),
                row_gap: Val::Px(6.0),
                border: UiRect::all(Val::Px(2.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.05, 0.04, 0.09, 0.92)),
            BorderColor::all(Color::srgb(0.3, 0.26, 0.42)),
        ))
        .with_children(|t| {
            // Başlık satırı: ölçüt başlıkları tıklanabilir, seçili olan vurgulu
            t.spawn(Node { flex_direction: FlexDirection::Row, column_gap: Val::Px(6.0), align_items: AlignItems::Center, ..default() })
                .with_children(|r| {
                    cell(r, COL_RANK, "#".into(), 15.0, GREY, true);
                    cell(r, COL_NAME, crate::lang::t("Oyuncu", "Player").into(), 15.0, GREY, true);
                    for (i, m) in METRICS.iter().enumerate() {
                        let on = i == b.sort;
                        r.spawn((
                            SortButton(i),
                            Interaction::default(),
                            Node {
                                width: Val::Px(COL_NUM),
                                justify_content: JustifyContent::FlexEnd,
                                padding: UiRect::axes(Val::Px(4.0), Val::Px(2.0)),
                                border: UiRect::bottom(Val::Px(2.0)),
                                ..default()
                            },
                            BorderColor::all(if on { GOLD } else { Color::NONE }),
                        ))
                        .with_children(|c| {
                            c.spawn((Text(m.title().to_string()), TextFont::from_font_size(15.0), TextColor(if on { GOLD } else { GREY })));
                        });
                    }
                    cell(r, COL_WEAPON, crate::lang::t("En iyi silah", "Best weapon").into(), 15.0, GREY, false);
                });
            for (rank, row) in rows.iter().enumerate() {
                let color = PLAYER_COLORS[(row.id as usize).min(2)];
                t.spawn((
                    Node {
                        flex_direction: FlexDirection::Row,
                        column_gap: Val::Px(6.0),
                        align_items: AlignItems::Center,
                        padding: UiRect::axes(Val::Px(0.0), Val::Px(4.0)),
                        ..default()
                    },
                    BackgroundColor(if rank == 0 && multi { Color::srgba(1.0, 0.85, 0.3, 0.10) } else { Color::NONE }),
                ))
                .with_children(|r| {
                    let rank_color = match rank {
                        0 => GOLD,
                        1 => Color::srgb(0.8, 0.82, 0.88),
                        _ => Color::srgb(0.8, 0.55, 0.35),
                    };
                    cell(r, COL_RANK, format!("{}.", rank + 1), 20.0, rank_color, true);
                    let down = if row.s.downed_at.is_some() { crate::lang::t("  (düştü)", "  (down)") } else { "" };
                    cell(r, COL_NAME, format!("{} {}{down}", sel.name(row.id), row.hero), 17.0, color, true);
                    for (i, m) in METRICS.iter().enumerate() {
                        // Herkes 0 ise (ör. kimse elit öldürmediyse) vurgulama
                        let is_best = multi && row.value(*m) == bests[i] && (bests[i] > 0.0 || *m == Metric::Taken);
                        let c = if is_best { GOLD } else { Color::WHITE };
                        cell(r, COL_NUM, row.text(*m), 17.0, c, false);
                    }
                    cell(r, COL_WEAPON, row.best_weapon.clone(), 14.0, Color::srgb(0.75, 0.75, 0.85), false);
                });
            }
            let hint = if multi {
                crate::lang::t("Sol/Sağ ya da başlığa tıkla: sıralama ölçütü   •   Altın renk: o ölçütte en iyisi", "Left/Right or click a header: sort by   •   Gold: best in that column")
            } else {
                crate::lang::t("Sol/Sağ ya da başlığa tıkla: sıralama ölçütü", "Left/Right or click a header: sort by")
            };
            t.spawn((Text(hint.into()), TextFont::from_font_size(13.0), TextColor(GREY)));
        });
    });
}
