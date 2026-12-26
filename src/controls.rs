//! Kontroller ve tuş atama ekranı (Ayarlar > Kontroller).
//!
//! Tabloda her eylemin klavye tuşu ve kol tuşu (Xbox / PlayStation) görünür.
//! Bir hücreye gelip Onay'a basınca "Bir tuşa bas…" çıkar; basılan tuş atanır.
//! Aynı tuş başka bir eylemde varsa ikisi yer değiştirir (çakışma olmaz).
//! Klavye hücresinde Esc iptal eder (Geri ve Duraklat'a Esc atanabilir).
//! Ok tuşları, Boşluk ve sol çubuk atamadan bağımsız her zaman çalışır.

use crate::GameState;
use crate::input::{ACTIONS, Action, BINDABLE_KEYS, BINDABLE_PAD, Bindings, Inputs, key_name, pad_name};
use crate::save::SaveData;
use crate::settings::KeepCursor;
use bevy::prelude::*;

const GOLD: Color = Color::srgb(1.0, 0.85, 0.3);
const GREY: Color = Color::srgb(0.76, 0.73, 0.80);
/// Eylem satırları + "Varsayılanlara dön" + "Geri"
const ROWS: usize = ACTIONS.len() + 2;

#[derive(Resource, Default)]
struct Ui {
    row: usize,
    /// 0 = klavye, 1 = kol
    col: usize,
    /// Tuş bekleniyor mu (ve bu karede yeni mi başladı)
    listening: bool,
    just_started: bool,
    dirty: bool,
}

#[derive(Component)]
struct ControlsUi;

#[derive(Component)]
struct CellButton {
    row: usize,
    col: usize,
}

pub struct ControlsPlugin;

impl Plugin for ControlsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Ui>()
            .add_systems(OnEnter(GameState::Controls), |mut ui: ResMut<Ui>| {
                *ui = Ui { dirty: true, ..default() };
            })
            .add_systems(Update, (input, draw).chain().run_if(in_state(GameState::Controls)));
    }
}

/// Atamaları kayda yazar.
fn persist(bindings: &Bindings, save: &mut SaveData) {
    for a in ACTIONS {
        save.bind_keys.insert(a.id().to_string(), format!("{:?}", bindings.key(a)));
        save.bind_pad.insert(a.id().to_string(), format!("{:?}", bindings.pad(a)));
    }
    save.store();
}

/// Escape aynı anda hem Geri hem Duraklat olabilir; diğer çakışmalarda yer değiştir.
fn shares_ok(a: Action, b: Action) -> bool {
    matches!((a, b), (Action::Back, Action::Pause) | (Action::Pause, Action::Back))
}

#[allow(clippy::too_many_arguments)]
fn input(
    inputs: Res<Inputs>,
    keys: Res<ButtonInput<KeyCode>>,
    pads: Query<&Gamepad>,
    cells: Query<(&Interaction, &CellButton), Changed<Interaction>>,
    mut ui: ResMut<Ui>,
    mut bindings: ResMut<Bindings>,
    mut save: ResMut<SaveData>,
    mut keep: ResMut<KeepCursor>,
    mut next: ResMut<NextState<GameState>>,
) {
    // ----- Tuş bekleniyor -----
    if ui.listening {
        // Başlatan basış hemen atanmasın
        if ui.just_started {
            ui.just_started = false;
            return;
        }
        let action = ACTIONS[ui.row];
        if ui.col == 0 {
            if keys.just_pressed(KeyCode::Escape) && !matches!(action, Action::Back | Action::Pause) {
                ui.listening = false;
                ui.dirty = true;
                return;
            }
            if let Some(k) = BINDABLE_KEYS.iter().copied().find(|k| keys.just_pressed(*k)) {
                let old = bindings.key(action);
                for other in ACTIONS {
                    if other != action && bindings.key(other) == k && !shares_ok(action, other) {
                        bindings.set_key(other, old);
                    }
                }
                bindings.set_key(action, k);
                persist(&bindings, &mut save);
                ui.listening = false;
                ui.dirty = true;
            }
        } else {
            if keys.just_pressed(KeyCode::Escape) {
                ui.listening = false;
                ui.dirty = true;
                return;
            }
            let pressed = pads.iter().find_map(|p| BINDABLE_PAD.iter().copied().find(|b| p.just_pressed(*b)));
            if let Some(b) = pressed {
                let old = bindings.pad(action);
                for other in ACTIONS {
                    if other != action && bindings.pad(other) == b && !shares_ok(action, other) {
                        bindings.set_pad(other, old);
                    }
                }
                bindings.set_pad(action, b);
                persist(&bindings, &mut save);
                ui.listening = false;
                ui.dirty = true;
            }
        }
        return;
    }

    // ----- Gezinme -----
    if inputs.just(Action::Back) {
        keep.0 = true;
        next.set(GameState::Settings);
        return;
    }
    let before = (ui.row, ui.col);
    if inputs.just(Action::Up) {
        ui.row = (ui.row + ROWS - 1) % ROWS;
    }
    if inputs.just(Action::Down) {
        ui.row = (ui.row + 1) % ROWS;
    }
    if inputs.just(Action::Left) {
        ui.col = 0;
    }
    if inputs.just(Action::Right) {
        ui.col = 1;
    }
    let mut confirm = inputs.just(Action::Confirm);
    for (i, c) in &cells {
        if *i == Interaction::Pressed {
            ui.row = c.row;
            ui.col = c.col;
            confirm = true;
        }
    }
    if (ui.row, ui.col) != before {
        ui.dirty = true;
    }
    if !confirm {
        return;
    }
    match ui.row {
        r if r < ACTIONS.len() => {
            ui.listening = true;
            ui.just_started = true;
        }
        r if r == ACTIONS.len() => {
            *bindings = Bindings::default();
            persist(&bindings, &mut save);
        }
        _ => {
            keep.0 = true;
            next.set(GameState::Settings);
            return;
        }
    }
    ui.dirty = true;
}

fn cell(
    parent: &mut bevy::ecs::hierarchy::ChildSpawnerCommands,
    row: usize,
    col: usize,
    text: String,
    focused: bool,
    listening: bool,
    width: f32,
) {
    parent
        .spawn((
            CellButton { row, col },
            Interaction::default(),
            Node {
                width: Val::Px(width),
                padding: UiRect::axes(Val::Px(10.0), Val::Px(5.0)),
                border: UiRect::all(Val::Px(2.0)),
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(if listening {
                Color::srgb(0.45, 0.32, 0.1)
            } else if focused {
                Color::srgb(0.32, 0.25, 0.46)
            } else {
                Color::srgb(0.14, 0.12, 0.2)
            }),
            BorderColor::all(if focused { GOLD } else { Color::NONE }),
        ))
        .with_children(|c| {
            c.spawn((Text(text), TextFont::from_font_size(16.0), TextColor(Color::WHITE)));
        });
}

fn draw(mut commands: Commands, mut ui: ResMut<Ui>, bindings: Res<Bindings>, old: Query<Entity, With<ControlsUi>>) {
    if !ui.dirty {
        return;
    }
    ui.dirty = false;
    for e in &old {
        commands.entity(e).despawn();
    }
    commands
        .spawn((
            ControlsUi,
            DespawnOnExit(GameState::Controls),
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                row_gap: Val::Px(4.0),
                ..default()
            },
            BackgroundColor(Color::srgba(0.04, 0.03, 0.07, 0.98)),
            GlobalZIndex(31),
        ))
        .with_children(|root| {
            root.spawn((Text(crate::lang::t("KONTROLLER", "CONTROLS").into()), TextFont::from_font_size(40.0), TextColor(GOLD)));
            root.spawn((
                Text(crate::lang::t("Hareket: WASD / ok tuşları / sol çubuk   •   Saldırılar otomatik   •   1-3 oyuncu: klavye + kollar", "Move: WASD / arrow keys / left stick   •   Attacks are automatic   •   1-3 players: keyboard + pads").into()),
                TextFont::from_font_size(14.0),
                TextColor(GREY),
            ));
            root.spawn(Node { height: Val::Px(8.0), ..default() });
            // Başlık satırı
            root.spawn(Node { flex_direction: FlexDirection::Row, column_gap: Val::Px(8.0), ..default() })
                .with_children(|r| {
                    for (t, w) in [(crate::lang::t("Eylem", "Action"), 180.0), (crate::lang::t("Klavye", "Keyboard"), 200.0), (crate::lang::t("Kol (Xbox / PlayStation)", "Pad (Xbox / PlayStation)"), 260.0)] {
                        r.spawn((Node { width: Val::Px(w), ..default() },))
                            .with_children(|c| {
                                c.spawn((Text(t.into()), TextFont::from_font_size(15.0), TextColor(GOLD)));
                            });
                    }
                });
            for (row, action) in ACTIONS.iter().enumerate() {
                root.spawn(Node { flex_direction: FlexDirection::Row, column_gap: Val::Px(8.0), align_items: AlignItems::Center, ..default() })
                    .with_children(|r| {
                        r.spawn(Node { width: Val::Px(180.0), ..default() }).with_children(|c| {
                            c.spawn((Text(action.name().into()), TextFont::from_font_size(16.0), TextColor(Color::WHITE)));
                        });
                        for col in 0..2 {
                            let focused = ui.row == row && ui.col == col;
                            let listening = focused && ui.listening;
                            let text = if listening {
                                crate::lang::t("Bir tuşa bas...", "Press a key...").to_string()
                            } else if col == 0 {
                                key_name(bindings.key(*action))
                            } else {
                                pad_name(bindings.pad(*action))
                            };
                            cell(r, row, col, text, focused, listening, if col == 0 { 200.0 } else { 260.0 });
                        }
                    });
            }
            root.spawn(Node { height: Val::Px(8.0), ..default() });
            for (i, label) in [crate::lang::t("Varsayılanlara dön", "Reset to defaults"), crate::lang::t("Geri", "Back")].iter().enumerate() {
                let row = ACTIONS.len() + i;
                let focused = ui.row == row;
                cell(root, row, ui.col, label.to_string(), focused, false, 300.0);
            }
            root.spawn(Node { height: Val::Px(6.0), ..default() });
            let help = if ui.listening {
                if ui.col == 0 { crate::lang::t("Klavyede bir tuşa bas   (Esc: iptal)", "Press a keyboard key   (Esc: cancel)") } else { crate::lang::t("Kolda bir tuşa bas   (klavyede Esc: iptal)", "Press a pad button   (Esc on keyboard: cancel)") }
            } else {
                crate::lang::t("Yukarı/aşağı: eylem   Sol/sağ: klavye / kol   Onay: değiştir   Geri: çık", "Up/down: action   Left/right: keyboard / pad   Confirm: change   Back: exit")
            };
            root.spawn((Text(help.into()), TextFont::from_font_size(14.0), TextColor(GREY)));
        });
}
