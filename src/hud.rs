//! HUD, duraklatma, ölüm ve zafer ekranları (rapor bölüm 14).

use crate::combat::KillCount;
use crate::enemy::{Boss, Endless, Enemy, Spawner};
use crate::icons;
use crate::input::{Action, Inputs};
use crate::items::Inventory;
use crate::player::{Downed, PLAYER_COLORS, Player, Stats, Health};
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use crate::settings::SettingsReturn;
use crate::sprites::{Art, Cell};
use crate::pickups::{Progress, RunGold};
use crate::save::SaveData;
use crate::stages::{STAGES, Selection};
use crate::{GameState, RunClock};
use bevy::prelude::*;

const GOLD: Color = Color::srgb(1.0, 0.85, 0.3);
const GREY: Color = Color::srgb(0.7, 0.7, 0.75);

#[derive(Component)]
struct HudRoot;
#[derive(Component)]
struct XpFill;
#[derive(Component)]
struct LevelText;
#[derive(Component)]
struct TimerText;
#[derive(Component)]
struct SubText;
#[derive(Component)]
struct GoldText;
#[derive(Component)]
struct KillText;
/// Silah ve pasif ikonlarının durduğu kutu (envanter değişince yeniden çizilir)
#[derive(Component)]
struct SlotsBox;
/// Sol üstteki oyuncu paneli: can dolgusu, can yazısı, seviye yazısı, tecrübe dolgusu (oyuncu no)
#[derive(Component)]
struct PanelHp(u8);
#[derive(Component)]
struct PanelHpText(u8);
#[derive(Component)]
struct PanelLevel(u8);
#[derive(Component)]
struct PanelXp(u8);
#[derive(Component)]
struct BossBar;
#[derive(Component)]
struct BossFill;
#[derive(Component)]
struct BossName;

/// Ekranın ortasında birkaç saniye görünen büyük mesaj (EVRİM!, DİRİLDİN! ...)
#[derive(Message)]
pub struct ShowBanner(pub String, pub Color);

#[derive(Component)]
struct Banner(f32);

pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<ShowBanner>()
            .add_systems(Startup, spawn_hud)
            .add_systems(Update, (show_banner, fade_banner).run_if(in_state(GameState::Playing)))
            .add_systems(Update, (update_hud, update_slots, update_panels, update_boss_bar, hud_visibility))
            .add_systems(Update, pause_key.run_if(in_state(GameState::Playing)))
            .add_systems(OnEnter(GameState::Paused), show_pause)
            .add_systems(Update, pause_menu_input.run_if(in_state(GameState::Paused)))
            .add_systems(OnEnter(GameState::GameOver), (crate::goals::judge, record_run, show_game_over).chain())
            .add_systems(OnEnter(GameState::Victory), (crate::goals::judge, record_victory, show_victory).chain())
            .add_systems(
                Update,
                (end_screen_input).run_if(in_state(GameState::GameOver).or_else(in_state(GameState::Victory))),
            );
    }
}

fn fmt_time(secs: f32) -> String {
    let s = secs.max(0.0) as u32;
    format!("{:02}:{:02}", s / 60, s % 60)
}

// ---------- HUD ----------

fn spawn_hud(mut commands: Commands, server: Res<AssetServer>) {
    let gold_icon = Art::load(icons::GOLD, &server).ui();
    commands
        .spawn((
            HudRoot,
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                ..default()
            },
            Visibility::Hidden,
        ))
        .with_children(|root| {
            // XP barı (en üstte tam genişlik) ve sağ ucunda seviye
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(0.0),
                    left: Val::Px(0.0),
                    width: Val::Percent(100.0),
                    height: Val::Px(22.0),
                    border: UiRect::bottom(Val::Px(3.0)),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.07, 0.04, 0.08)),
                BorderColor::all(Color::srgb(0.62, 0.45, 0.18)),
            ))
            .with_children(|p| {
                p.spawn((
                    XpFill,
                    Node { width: Val::Percent(0.0), height: Val::Percent(100.0), ..default() },
                    BackgroundColor(Color::srgb(0.18, 0.42, 0.85)),
                ));
                p.spawn((
                    LevelText,
                    Text::default(),
                    TextFont::from_font_size(14.0),
                    TextColor(Color::WHITE),
                    Node { position_type: PositionType::Absolute, right: Val::Px(10.0), top: Val::Px(0.0), ..default() },
                ));
            });

            // Ortada büyük süre, altında bölüm adı ve boss sayacı (koyu panelde: zeminde kaybolmasın)
            root.spawn(Node {
                position_type: PositionType::Absolute,
                top: Val::Px(26.0),
                width: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                ..default()
            })
            .with_children(|row| {
                row.spawn((
                    Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        padding: UiRect::axes(Val::Px(18.0), Val::Px(2.0)),
                        border_radius: BorderRadius::all(Val::Px(crate::ui::RADIUS)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.05, 0.03, 0.07, 0.62)),
                ))
                .with_children(|c| {
                    c.spawn((TimerText, Text::default(), TextFont::from_font_size(30.0), TextColor(Color::WHITE)));
                    c.spawn((SubText, Text::default(), TextFont::from_font_size(13.0), TextColor(Color::srgb(0.82, 0.8, 0.86))));
                });
            });

            // Sağ üst: altın ve öldürme
            root.spawn(Node {
                position_type: PositionType::Absolute,
                top: Val::Px(26.0),
                right: Val::Px(16.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::End,
                row_gap: Val::Px(4.0),
                ..default()
            })
            .with_children(|c| {
                c.spawn(Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: Val::Px(6.0), ..default() })
                    .with_children(|r| {
                        r.spawn((gold_icon, Node { width: Val::Px(24.0), height: Val::Px(24.0), ..default() }));
                        r.spawn((GoldText, Text::default(), TextFont::from_font_size(20.0), TextColor(GOLD)));
                    });
                c.spawn((KillText, Text::default(), TextFont::from_font_size(16.0), TextColor(Color::WHITE)));
            });

            // Sol üst: oyuncu panelleri (can barı, seviye) ve altlarında silah ve pasif ikonları
            root.spawn((
                SlotsBox,
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(26.0),
                    left: Val::Px(12.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(4.0),
                    ..default()
                },
            ));

            // Boss can barı (boss yokken gizli)
            root.spawn((
                BossBar,
                Visibility::Hidden,
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(100.0),
                    left: Val::Percent(25.0),
                    width: Val::Percent(50.0),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(4.0),
                    ..default()
                },
            ))
            .with_children(|b| {
                b.spawn((BossName, Text::default(), TextFont::from_font_size(18.0), TextColor(Color::srgb(1.0, 0.4, 0.4))));
                b.spawn((
                    Node { width: Val::Percent(100.0), height: Val::Px(12.0), ..default() },
                    BackgroundColor(Color::srgb(0.2, 0.0, 0.0)),
                ))
                .with_children(|bar| {
                    bar.spawn((
                        BossFill,
                        Node { width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() },
                        BackgroundColor(Color::srgb(0.85, 0.1, 0.15)),
                    ));
                });
            });
        });
}

/// HUD sadece oyun sırasında (ve üstünde menü açılan durumlarda) görünür.
fn hud_visibility(state: Res<State<GameState>>, mut q: Query<&mut Visibility, With<HudRoot>>) {
    let show = matches!(
        state.get(),
        GameState::Playing | GameState::LevelUp | GameState::Pact | GameState::Paused | GameState::GameOver | GameState::Victory
    );
    for mut v in &mut q {
        *v = if show { Visibility::Inherited } else { Visibility::Hidden };
    }
}

#[allow(clippy::too_many_arguments)]
fn update_hud(
    progress: Res<Progress>,
    clock: Res<RunClock>,
    kills: Res<KillCount>,
    sel: Res<Selection>,
    gold: Res<RunGold>,
    party: Query<&Player>,
    spawner: Res<Spawner>,
    live_bosses: Query<(), With<Boss>>,
    blessings: Res<crate::events::Blessings>,
    mut fill: Query<&mut Node, With<XpFill>>,
    mut texts: ParamSet<(
        Query<&mut Text, With<LevelText>>,
        Query<&mut Text, With<TimerText>>,
        Query<&mut Text, With<SubText>>,
        Query<&mut Text, With<GoldText>>,
        Query<&mut Text, With<KillText>>,
    )>,
) {
    // Tek oyuncuda üst çubuk o oyuncunun; ortak oyunda herkesin çubuğu sol üstteki panelinde
    let multi = party.iter().count() > 1;
    let me = progress.get(0);
    if let Ok(mut n) = fill.single_mut() {
        n.width = if multi { Val::Percent(0.0) } else { Val::Percent(me.xp as f32 / me.next.max(1) as f32 * 100.0) };
    }
    let stage = sel.stage();
    let boss_in = spawner.next_boss_at(stage) - clock.elapsed;
    let sub = if !live_bosses.is_empty() {
        format!("{}   •   {}", crate::lang::tx(stage.name), crate::lang::t("BOSS GELDİ!", "THE BOSS IS HERE!"))
    } else if spawner.bosses == 0 {
        format!("{}   •   Boss: {}", crate::lang::tx(stage.name), fmt_time(boss_in))
    } else {
        format!("{}   •   {}: {}", crate::lang::tx(stage.name), crate::lang::t("Sıradaki boss", "Next boss"), fmt_time(boss_in))
    };
    if let Ok(mut t) = texts.p0().single_mut() {
        let sv = crate::lang::t("SV", "LV");
        t.0 = if multi {
            let mut ids: Vec<u8> = party.iter().map(|p| p.id).collect();
            ids.sort();
            ids.iter().map(|id| format!("{} {sv} {}", sel.name(*id), progress.get(*id).level)).collect::<Vec<_>>().join("   ")
        } else {
            format!("{sv} {}", me.level)
        };
    }
    if let Ok(mut t) = texts.p1().single_mut() {
        t.0 = fmt_time(clock.elapsed);
    }
    if let Ok(mut t) = texts.p2().single_mut() {
        let status = blessings.status();
        t.0 = if status.is_empty() { sub } else { format!("{sub}   •   {status}") };
    }
    if let Ok(mut t) = texts.p3().single_mut() {
        t.0 = gold.0.to_string();
    }
    if let Ok(mut t) = texts.p4().single_mut() {
        t.0 = format!("{}: {}", crate::lang::t("Öldürme", "Kills"), kills.0);
    }
}

/// Envanter değişince sol üstteki ikon yuvalarını yeniden çizer (oyuncu başına bir grup).
fn update_slots(
    sel: Res<crate::stages::Selection>,
    mut commands: Commands,
    server: Res<AssetServer>,
    players: Query<(&Player, &Inventory, Has<Downed>)>,
    slots: Query<(Entity, Option<&Children>), With<SlotsBox>>,
    mut last: Local<(Option<Entity>, String)>,
) {
    let Ok((root, children)) = slots.single() else { return };
    // Silah zamanlayıcıları envanteri her karede "değişti" gösterir: yalnız görünen içerik
    // değişince yeniden çiz, yoksa paneller hiç dolamadan silinip baştan kuruluyor
    let mut seen: Vec<String> = players
        .iter()
        .map(|(p, inv, down)| {
            let w: Vec<_> = inv.weapons.iter().map(|w| (w.kind as u32, w.level, w.evolved, w.mark == crate::items::Mark::Blessed)).collect();
            let s: Vec<_> = inv.passives.iter().map(|(k, l)| (*k as u32, *l)).collect();
            format!("{} {down} {w:?} {s:?}", p.id)
        })
        .collect();
    seen.sort();
    let key = (Some(root), seen.join(";"));
    if *last == key && children.is_some_and(|c| !c.is_empty()) {
        return;
    }
    *last = key;
    for c in children.into_iter().flatten() {
        commands.entity(*c).despawn();
    }
    let mut list: Vec<_> = players.iter().collect();
    list.sort_by_key(|(p, _, _)| p.id);
    let multi = list.len() > 1;
    // En uzun isme göre ortak genişlik: can barları alt alta hizalı dursun
    let name_w = list.iter().map(|(p, _, _)| sel.name(p.id).chars().count()).max().unwrap_or(2) as f32 * 11.0;
    commands.entity(root).with_children(|col| {
        for (p, inv, down) in list {
            let frame = |evolved: bool, blessed: bool| {
                if evolved {
                    GOLD
                } else if blessed {
                    Color::srgb(1.0, 1.0, 0.75)
                } else {
                    Color::srgb(0.3, 0.27, 0.4)
                }
            };
            let weapons: Vec<(Cell, String, Color)> = inv
                .weapons
                .iter()
                .map(|w| {
                    let level = if w.evolved { "E".into() } else { w.level.to_string() };
                    (icons::weapon(w.kind), level, frame(w.evolved, w.mark == crate::items::Mark::Blessed))
                })
                .collect();
            let passives: Vec<(Cell, String, Color)> = inv
                .passives
                .iter()
                .map(|(k, l)| (icons::passive(*k), l.to_string(), frame(false, false)))
                .collect();
            col.spawn(Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(3.0), margin: UiRect::bottom(Val::Px(8.0)), ..default() })
                .with_children(|group| {
                    panel(group, p.id, sel.name(p.id), name_w, down, multi);
                    for row in [weapons, passives] {
                        group.spawn(Node { flex_direction: FlexDirection::Row, column_gap: Val::Px(3.0), ..default() })
                            .with_children(|r| {
                                for (cell, level, border) in row {
                                    slot(r, &server, cell, level, border, down);
                                }
                            });
                    }
                });
        }
    });
}

const PANEL_BAR: f32 = 190.0;

/// "P1 [can barı] Sv 5", ortak oyunda altında tecrübe çubuğu
fn panel(group: &mut ChildSpawnerCommands, id: u8, name: String, name_w: f32, down: bool, multi: bool) {
    let color = if down { GREY } else { PLAYER_COLORS[id as usize % 3] };
    group.spawn(Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: Val::Px(6.0), ..default() })
        .with_children(|row| {
            row.spawn((Text(name), TextFont::from_font_size(18.0), TextColor(color), Node { min_width: Val::Px(name_w), ..default() }));
            row.spawn(Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(2.0), ..default() }).with_children(|bars| {
                bars.spawn((
                    Node {
                        width: Val::Px(PANEL_BAR),
                        height: Val::Px(18.0),
                        border: UiRect::all(Val::Px(2.0)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.16, 0.02, 0.04)),
                    BorderColor::all(color),
                ))
                .with_children(|bar| {
                    bar.spawn((
                        PanelHp(id),
                        Node { position_type: PositionType::Absolute, left: Val::Px(0.0), top: Val::Px(0.0), width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() },
                        BackgroundColor(Color::srgb(0.75, 0.12, 0.15)),
                    ));
                    bar.spawn((PanelHpText(id), Text::default(), TextFont::from_font_size(11.0), TextColor(Color::WHITE)));
                });
                if multi {
                    bars.spawn((Node { width: Val::Px(PANEL_BAR), height: Val::Px(5.0), ..default() }, BackgroundColor(Color::srgb(0.05, 0.08, 0.2))))
                        .with_children(|bar| {
                            bar.spawn((
                                PanelXp(id),
                                Node { width: Val::Percent(0.0), height: Val::Percent(100.0), ..default() },
                                BackgroundColor(Color::srgb(0.3, 0.6, 1.0)),
                            ));
                        });
                }
            });
            row.spawn((PanelLevel(id), Text::default(), TextFont::from_font_size(14.0), TextColor(Color::WHITE)));
        });
}

#[allow(clippy::type_complexity)]
fn update_panels(
    progress: Res<Progress>,
    players: Query<(&Player, &Health, Has<Downed>)>,
    mut hp_fill: Query<(&PanelHp, &mut Node), Without<PanelXp>>,
    mut xp_fill: Query<(&PanelXp, &mut Node), Without<PanelHp>>,
    mut hp_text: Query<(&PanelHpText, &mut Text), Without<PanelLevel>>,
    mut levels: Query<(&PanelLevel, &mut Text), Without<PanelHpText>>,
) {
    for (p, hp, down) in &players {
        let cur = if down { 0.0 } else { hp.cur.max(0.0) };
        for (_, mut n) in hp_fill.iter_mut().filter(|(f, _)| f.0 == p.id) {
            n.width = Val::Percent((cur / hp.max.max(1.0)).clamp(0.0, 1.0) * 100.0);
        }
        let lv = progress.get(p.id);
        for (_, mut n) in xp_fill.iter_mut().filter(|(f, _)| f.0 == p.id) {
            n.width = Val::Percent((lv.xp as f32 / lv.next.max(1) as f32).clamp(0.0, 1.0) * 100.0);
        }
        for (_, mut t) in hp_text.iter_mut().filter(|(f, _)| f.0 == p.id) {
            let text = format!("{:.0}/{:.0}", cur.ceil(), hp.max);
            if t.0 != text {
                t.0 = text;
            }
        }
        for (_, mut t) in levels.iter_mut().filter(|(f, _)| f.0 == p.id) {
            let text = format!("{} {}", crate::lang::t("Sv", "Lv"), lv.level);
            if t.0 != text {
                t.0 = text;
            }
        }
    }
}

fn slot(r: &mut ChildSpawnerCommands, server: &AssetServer, cell: Cell, level: String, border: Color, down: bool) {
    let size = 30.0;
    r.spawn((
        Node { width: Val::Px(size + 4.0), height: Val::Px(size + 4.0), border: UiRect::all(Val::Px(2.0)), ..default() },
        BackgroundColor(Color::srgba(0.08, 0.07, 0.12, 0.85)),
        BorderColor::all(border),
    ))
    .with_children(|s| {
        let mut img = Art::load(cell, server).ui();
        if down {
            img.color = Color::srgba(0.4, 0.4, 0.4, 0.6);
        }
        s.spawn((img, Node { width: Val::Px(size), height: Val::Px(size), ..default() }));
        s.spawn((
            Text(level),
            TextFont::from_font_size(10.0),
            TextColor(GOLD),
            Node { position_type: PositionType::Absolute, right: Val::Px(1.0), bottom: Val::Px(-2.0), ..default() },
        ));
    });
}

fn update_boss_bar(
    boss: Query<(&Enemy, &Boss)>,
    mut bar: Query<&mut Visibility, With<BossBar>>,
    mut fill: Query<&mut Node, With<BossFill>>,
    mut name: Query<&mut Text, With<BossName>>,
) {
    let Ok(mut vis) = bar.single_mut() else { return };
    match boss.iter().next() {
        Some((e, b)) => {
            *vis = Visibility::Inherited;
            if let Ok(mut n) = fill.single_mut() {
                n.width = Val::Percent((e.hp / b.max_hp).clamp(0.0, 1.0) * 100.0);
            }
            if let Ok(mut t) = name.single_mut() {
                t.0 = b.name.to_uppercase();
            }
        }
        None => *vis = Visibility::Hidden,
    }
}

// ---------- Ortak ekran ----------

fn spawn_overlay(commands: &mut Commands, state: GameState, bg: Color, lines: Vec<(String, f32, Color)>) {
    spawn_overlay_with(commands, state, bg, lines, false);
}

/// `table` ise son satırdan (tuş yardımı) önce oyuncu sıralama tablosunun yeri konur.
fn spawn_overlay_with(commands: &mut Commands, state: GameState, bg: Color, lines: Vec<(String, f32, Color)>, table: bool) {
    let n = lines.len();
    commands
        .spawn((
            DespawnOnExit(state),
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                row_gap: Val::Px(14.0),
                ..default()
            },
            BackgroundColor(bg),
            GlobalZIndex(20),
        ))
        .with_children(|p| {
            for (i, (text, size, color)) in lines.into_iter().enumerate() {
                if table && i + 1 == n {
                    p.spawn((crate::scoreboard::ScoreSlot, Node::default()));
                }
                p.spawn((Text(text), TextFont::from_font_size(size), TextColor(color), TextLayout::justify(Justify::Center)));
            }
        });
}

// ---------- Duraklatma ----------

fn pause_key(inputs: Res<Inputs>, mut next: ResMut<NextState<GameState>>) {
    // Herhangi bir aygıttan Duraklat (Esc / Start)
    if inputs.just(Action::Pause) {
        next.set(GameState::Paused);
    }
}

fn pct(v: f32) -> String {
    let p = (v * 100.0).round() as i32;
    if crate::lang::en() { if p >= 0 { format!("+{p}%") } else { format!("-{}%", -p) } } else if p >= 0 { format!("+%{p}") } else { format!("-%{}", -p) }
}

fn stat_lines(s: &Stats) -> Vec<(&'static str, String)> {
    vec![
        ("Maks. can", format!("{:.0}", s.max_hp)),
        ("İyileşme", format!("{:.1}/{}", s.recovery, crate::lang::t("sn", "s"))),
        ("Zırh", format!("{:.0}", s.armor)),
        ("Hareket hızı", pct(s.move_speed)),
        ("Güç", pct(s.might)),
        ("Alan", pct(s.area)),
        ("Mermi hızı", pct(s.speed)),
        ("Süre", pct(s.duration)),
        ("Miktar", format!("+{}", s.amount)),
        ("Bekleme", pct(-s.cooldown)),
        ("Şans", pct(s.luck)),
        ("Gelişim", pct(s.growth)),
        ("Açgözlülük", pct(s.greed)),
        ("Mıknatıs", pct(s.magnet)),
        ("Lanet", pct(s.curse)),
        ("Diriliş", format!("{}", s.revival)),
    ]
}

fn show_pause(mut commands: Commands, sel: Res<Selection>, players: Query<(&Player, &Stats, &Inventory)>) {
    let mut list: Vec<_> = players.iter().collect();
    list.sort_by_key(|(p, _, _)| p.id);
    let multi = list.len() > 1;

    commands
        .spawn((
            DespawnOnExit(GameState::Paused),
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                row_gap: Val::Px(16.0),
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.75)),
            GlobalZIndex(20),
        ))
        .with_children(|root| {
            root.spawn((Text(crate::lang::t("DURAKLATILDI", "PAUSED").into()), TextFont::from_font_size(48.0), TextColor(GOLD)));
            root.spawn(Node { flex_direction: FlexDirection::Row, column_gap: Val::Px(40.0), ..default() })
                .with_children(|row| {
                    // Sol: menü
                    row.spawn(Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(10.0), ..default() })
                        .with_children(|m| {
                            for (i, label) in [crate::lang::t("Devam et", "Resume"), crate::lang::t("Ayarlar", "Settings"), crate::lang::t("Ana menü", "Main menu")].iter().enumerate() {
                                m.spawn((
                                    PauseButton(i),
                                    Interaction::default(),
                                    Node {
                                        width: Val::Px(240.0),
                                        padding: UiRect::all(Val::Px(12.0)),
                                        border: UiRect::all(Val::Px(2.0)),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgb(0.16, 0.13, 0.22)),
                                    BorderColor::all(Color::NONE),
                                ))
                                .with_children(|b| {
                                    b.spawn((Text(format!("[{}]  {}", i + 1, label)), TextFont::from_font_size(22.0), TextColor(Color::WHITE)));
                                });
                            }
                        });
                    // Her oyuncu için: statlar + eşyalar
                    for (p, stats, inv) in &list {
                        let title = if multi { format!("{} {}", sel.name(p.id), crate::lang::t("STATLAR", "STATS")) } else { crate::lang::t("STATLAR", "STATS").to_string() };
                        let color = if multi { PLAYER_COLORS[p.id as usize % 3] } else { GOLD };
                        let items = inv
                            .weapons
                            .iter()
                            .map(|w| format!("{}  {}{}", w.display_name(), crate::lang::t("Sv.", "Lv."), w.level))
                            .chain(inv.passives.iter().map(|(k, l)| format!("{}  {}{}", k.name(), crate::lang::t("Sv.", "Lv."), l)))
                            .collect::<Vec<_>>()
                            .join("\n");
                        row.spawn((
                            Node { flex_direction: FlexDirection::Column, padding: UiRect::all(Val::Px(10.0)), row_gap: Val::Px(2.0), ..default() },
                            BackgroundColor(Color::srgba(0.1, 0.09, 0.15, 0.9)),
                        ))
                        .with_children(|c| {
                            c.spawn((Text(title), TextFont::from_font_size(16.0), TextColor(color)));
                            for (name, value) in stat_lines(stats) {
                                c.spawn(Node { width: Val::Px(200.0), justify_content: JustifyContent::SpaceBetween, ..default() })
                                    .with_children(|r| {
                                        r.spawn((Text(crate::lang::tx(name).into()), TextFont::from_font_size(13.0), TextColor(GREY)));
                                        r.spawn((Text(value), TextFont::from_font_size(13.0), TextColor(Color::WHITE)));
                                    });
                            }
                            c.spawn((Text(items), TextFont::from_font_size(12.0), TextColor(Color::srgb(0.85, 0.85, 0.9))));
                            // Etkin uyum ve çatışmalar
                            for (link, n) in crate::items::active_links(inv) {
                                let (tag, color) = if link.synergy {
                                    (crate::lang::t("UYUM", "SYNERGY"), Color::srgb(0.4, 1.0, 0.5))
                                } else {
                                    (crate::lang::t("ÇATIŞMA", "CONFLICT"), Color::srgb(1.0, 0.4, 0.4))
                                };
                                c.spawn((
                                    Text(format!("{tag} {} x{n}: {}", crate::lang::tx(link.name), crate::lang::tx(link.desc))),
                                    TextFont::from_font_size(12.0),
                                    TextColor(color),
                                ));
                            }
                        });
                    }
                });
            root.spawn((Text(crate::lang::t("Yukarı/aşağı + Onay: seç   Duraklat / Geri: devam", "Up/down + Confirm: select   Pause / Back: resume").into()), TextFont::from_font_size(14.0), TextColor(GREY)));
        });
}

#[derive(Component)]
struct PauseButton(usize);

fn pause_menu_input(
    inputs: Res<Inputs>,
    mut focus: Local<usize>,
    mut entered: Local<bool>,
    mut buttons: Query<(&Interaction, &PauseButton, &mut BackgroundColor, &mut BorderColor)>,
    mut back: ResMut<SettingsReturn>,
    mut next: ResMut<NextState<GameState>>,
) {
    // Duraklatmayı açan basış, aynı karede menüyü kapatmasın
    if !*entered {
        *entered = true;
        *focus = 0;
        return;
    }
    let mut choice = None;
    if inputs.just(Action::Pause) || inputs.just(Action::Back) {
        choice = Some(0);
    }
    if inputs.just(Action::Up) {
        *focus = (*focus + 2) % 3;
    }
    if inputs.just(Action::Down) {
        *focus = (*focus + 1) % 3;
    }
    if inputs.just(Action::Confirm) {
        choice = Some(*focus);
    }
    if let Some(n) = inputs.any.number.filter(|n| *n < 3) {
        choice = Some(n);
    }
    for (i, b, mut bg, mut border) in &mut buttons {
        match i {
            Interaction::Pressed => choice = Some(b.0),
            Interaction::Hovered => *focus = b.0,
            Interaction::None => {}
        }
        let focused = b.0 == *focus;
        bg.0 = if focused { Color::srgb(0.32, 0.25, 0.46) } else { Color::srgb(0.16, 0.13, 0.22) };
        *border = BorderColor::all(if focused { GOLD } else { Color::NONE });
    }
    if choice.is_some() {
        *entered = false;
    }
    match choice {
        Some(0) => next.set(GameState::Playing),
        Some(1) => {
            back.0 = GameState::Paused;
            next.set(GameState::Settings);
        }
        Some(2) => next.set(GameState::MainMenu),
        _ => {}
    }
}

// ---------- Ölüm ve zafer ----------

/// Bölüm bitirme ödülü (boss altını dahil)
pub fn victory_bonus(stage: usize) -> u32 {
    120 + 80 * stage as u32
}

/// Hayatta kalma ödülü: dakika başına 10 altın (erken ölünse de emek boşa gitmesin)
pub fn survival_bonus(clock: &RunClock) -> u32 {
    survival_for(clock.elapsed)
}

pub fn survival_for(seconds: f32) -> u32 {
    (seconds.max(0.0) / 60.0 * 10.0) as u32
}

fn record_run(clock: Res<RunClock>, sel: Res<Selection>, endless: Res<Endless>, mut gold: ResMut<RunGold>, mut save: ResMut<SaveData>) {
    let i = sel.stage;
    if i < save.best.len() && clock.elapsed > save.best[i] {
        save.best[i] = clock.elapsed;
    }
    // Zaferde kasaya konan altın ve süre ikinci kez sayılmaz
    gold.0 += (survival_for(clock.elapsed - endless.banked_time) as f32 * crate::stages::tier_gold(sel.tier)) as u32;
    save.gold += gold.0.saturating_sub(endless.banked_gold);
    save.store();
}

fn record_victory(
    clock: Res<RunClock>,
    sel: Res<Selection>,
    mut endless: ResMut<Endless>,
    mut gold: ResMut<RunGold>,
    mut save: ResMut<SaveData>,
) {
    let i = sel.stage;
    endless.victory_now = false;
    if i < save.best.len() && clock.elapsed > save.best[i] {
        save.best[i] = clock.elapsed;
    }
    gold.0 += ((victory_bonus(i) + survival_bonus(&clock)) as f32 * crate::stages::tier_gold(sel.tier)) as u32;
    // Bu basamakta kazanmak bir üstünü açar
    if let Some(t) = save.tiers.get_mut(i) {
        *t = (*t).max((sel.tier + 1).min(crate::stages::MAX_TIER));
    }
    save.gold += gold.0;
    save.cleared = save.cleared.max(i + 1);
    save.store();
    // Oyun sürecek: buraya kadarki altın kasada
    endless.banked_gold = gold.0;
    endless.banked_time = clock.elapsed;
}

fn summary(clock: &RunClock, progress: &Progress, kills: &KillCount, gold: &RunGold) -> String {
    let level = progress.top_level();
    format!(
        "{} {}   •   {} {}   •   {} {}   •   {} {}",
        crate::lang::t("Süre", "Time"),
        fmt_time(clock.elapsed),
        crate::lang::t("Seviye", "Level"),
        level,
        crate::lang::t("Öldürme", "Kills"),
        kills.0,
        crate::lang::t("Kazanılan altın", "Gold earned"),
        gold.0
    )
}

fn show_game_over(
    mut commands: Commands,
    progress: Res<Progress>,
    clock: Res<RunClock>,
    kills: Res<KillCount>,
    gold: Res<RunGold>,
    endless: Res<Endless>,
    sel: Res<Selection>,
    report: Res<crate::goals::Report>,
) {
    let survived = survival_for(clock.elapsed - endless.banked_time);
    // Düşen her kahramanın son sözü
    let fallen: Vec<&str> = sel.party.iter().map(|s| crate::tales::pick(crate::tales::tale(s.hero).fallen)).collect();
    let mut lines = vec![
        (crate::lang::t("ÖLDÜN", "YOU DIED").into(), 56.0, Color::srgb(0.9, 0.15, 0.15)),
        (fallen.join("\n"), 18.0, Color::srgb(0.85, 0.78, 1.0)),
        (summary(&clock, &progress, &kills, &gold), 22.0, Color::WHITE),
        (if crate::lang::en() { format!("Survival bonus included: +{survived} gold") } else { format!("Hayatta kalma ödülü dahil: +{survived} altın") }, 16.0, GOLD),
    ];
    // Boss'a / rekora ne kaldı, biten görevler, sıradaki görev
    lines.extend(report.0.iter().cloned());
    lines.push((crate::lang::t("Onay (Enter / A): tekrar dene    Geri (Esc / B): ana menü    C: krediler", "Confirm (Enter / A): retry    Back (Esc / B): main menu    C: credits").into(), 18.0, GREY));
    spawn_overlay_with(&mut commands, GameState::GameOver, Color::srgba(0.1, 0.0, 0.0, 0.85), lines, true);
}

fn show_victory(
    mut commands: Commands,
    progress: Res<Progress>,
    clock: Res<RunClock>,
    kills: Res<KillCount>,
    gold: Res<RunGold>,
    sel: Res<Selection>,
    report: Res<crate::goals::Report>,
) {
    let mut lines = vec![
        (crate::lang::t("BÖLÜM TAMAMLANDI!", "STAGE CLEARED!").into(), 52.0, GOLD),
        (if crate::lang::en() { format!("{} cleansed", crate::lang::tx(sel.stage().name)) } else { format!("{} temizlendi", sel.stage().name) }, 24.0, Color::WHITE),
        (crate::story::stage_outro(sel.stage).into(), 18.0, Color::srgb(0.85, 0.8, 1.0)),
        (
            sel.party
                .iter()
                .map(|s| {
                    let t = crate::tales::tale(s.hero);
                    crate::tales::pick(t.victory[sel.stage.min(t.victory.len() - 1)])
                })
                .collect::<Vec<_>>()
                .join("\n"),
            18.0,
            Color::srgb(1.0, 0.82, 0.55),
        ),
        (summary(&clock, &progress, &kills, &gold), 20.0, Color::WHITE),
        (if crate::lang::en() { format!("Stage reward included: +{} gold", victory_bonus(sel.stage)) } else { format!("Bölüm ödülü dahil: +{} altın", victory_bonus(sel.stage)) }, 18.0, GOLD),
    ];
    if let Some(next) = STAGES.get(sel.stage + 1) {
        lines.push((format!("{}: {}", crate::lang::t("Yeni bölüm açıldı", "New stage unlocked"), crate::lang::tx(next.name)), 20.0, Color::srgb(0.6, 1.0, 0.6)));
    } else {
        lines.push((crate::lang::t("Tüm bölümleri bitirdin. Tebrikler!", "You cleared every stage. Congratulations!").into(), 20.0, Color::srgb(0.6, 1.0, 0.6)));
    }
    lines.extend(report.0.iter().take(2).cloned());
    lines.push((
        crate::lang::t("Gece bitmedi: devam edersen her 5 dakikada daha güçlü bir boss gelir", "The night is not over: keep going and a stronger boss comes every 5 minutes").into(),
        18.0,
        Color::srgb(1.0, 0.6, 0.5),
    ));
    lines.push((crate::lang::t("Onay (Enter / A): DEVAM ET    R: baştan    Geri (Esc / B): ana menü    C: krediler", "Confirm (Enter / A): CONTINUE    R: restart    Back (Esc / B): main menu    C: credits").into(), 18.0, GREY));
    spawn_overlay_with(&mut commands, GameState::Victory, Color::srgba(0.0, 0.05, 0.1, 0.9), lines, true);
}

fn end_screen_input(
    keys: Res<ButtonInput<KeyCode>>,
    inputs: Res<Inputs>,
    credits: Query<(), With<crate::menu::CreditsOpen>>,
    state: Res<State<GameState>>,
    sel: Res<Selection>,
    mut music: MessageWriter<crate::sfx::PlayMusic>,
    mut next: ResMut<NextState<GameState>>,
) {
    if !credits.is_empty() {
        return;
    }
    let victory = *state.get() == GameState::Victory;
    // Zaferde Onay: oyuna devam (sonsuz mod)
    if victory && inputs.just(Action::Confirm) {
        music.write(crate::sfx::PlayMusic(Some(sel.stage().music)));
        next.set(GameState::Playing);
        return;
    }
    // Onay / R: tekrar oyna, Geri / M: ana menü
    if inputs.just(Action::Confirm) || keys.just_pressed(KeyCode::KeyR) {
        next.set(GameState::Starting);
    } else if inputs.just(Action::Back) || keys.just_pressed(KeyCode::KeyM) {
        next.set(GameState::MainMenu);
    }
}

// ---------- Ekran ortası mesajı ----------

fn show_banner(mut commands: Commands, mut reader: MessageReader<ShowBanner>, old: Query<Entity, With<Banner>>) {
    for ShowBanner(text, color) in reader.read() {
        for e in &old {
            commands.entity(e).despawn();
        }
        commands.spawn((
            Banner(2.5),
            crate::GameEntity,
            Text(text.clone()),
            TextFont::from_font_size(40.0),
            TextColor(*color),
            Node {
                position_type: PositionType::Absolute,
                top: Val::Percent(26.0),
                width: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                ..default()
            },
            TextLayout::justify(Justify::Center),
            GlobalZIndex(5),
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
