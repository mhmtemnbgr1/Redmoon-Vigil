//! Ayarlar: müzik sesi, efekt sesi, titreşim, tam ekran, hasar sayıları, dil. Kayıt dosyasında saklanır.
//!
//! Kontroller: yukarı/aşağı seç, sol/sağ değiştir, Enter aç/kapat, fareyle tıklamak değeri
//! bir adım artırır, Esc geldiğin ekrana döner (ana menü ya da duraklatma).

use crate::GameState;
use crate::input::{Action, Inputs};
use crate::lang::t;
use crate::rumble::{Buzz, RumbleMsg};
use crate::save::SaveData;
use crate::sfx::{MusicPlayer, music_volume};
use bevy::audio::Volume;
use bevy::prelude::*;
use bevy::window::{MonitorSelection, PrimaryWindow, WindowMode};

/// Kontroller ekranından dönülürken imlecin yerinde kalması için
#[derive(Resource, Default)]
pub struct KeepCursor(pub bool);

/// Ayarlar kapanınca dönülecek ekran
#[derive(Resource)]
pub struct SettingsReturn(pub GameState);

#[derive(Resource, Default)]
struct Cursor(usize);

#[derive(Resource, Default)]
struct Dirty(bool);

#[derive(Component)]
struct SettingsUi;

#[derive(Component)]
struct Row(usize);

const ROWS: usize = 10;
const GOLD: Color = Color::srgb(1.0, 0.85, 0.3);
const GREY: Color = Color::srgb(0.76, 0.73, 0.80);

pub struct SettingsPlugin;

impl Plugin for SettingsPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(SettingsReturn(GameState::MainMenu))
            .init_resource::<Cursor>()
            .init_resource::<Dirty>()
            .init_resource::<KeepCursor>()
            .add_systems(OnEnter(GameState::Settings), |mut d: ResMut<Dirty>, mut c: ResMut<Cursor>, mut keep: ResMut<KeepCursor>| {
                d.0 = true;
                // Kontroller ekranından dönülüyorsa imleç orada kalsın, değilse başa dönsün
                if !keep.0 {
                    c.0 = 0;
                }
                keep.0 = false;
            })
            .add_systems(
                Update,
                (input, draw.run_if(|d: Res<Dirty>| d.0)).chain().run_if(in_state(GameState::Settings)),
            )
            .add_systems(Update, apply.run_if(resource_changed::<SaveData>));
    }
}

/// Kayıttaki ayarları pencereye ve müziğe uygular.
fn apply(
    save: Res<SaveData>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
    mut music: Query<&mut AudioSink, With<MusicPlayer>>,
) {
    crate::fx::set_alpha(save.fx_alpha);
    if let Ok(mut w) = windows.single_mut() {
        let mode = if save.fullscreen { WindowMode::BorderlessFullscreen(MonitorSelection::Current) } else { WindowMode::Windowed };
        if w.mode != mode {
            w.mode = mode;
        }
    }
    for mut sink in &mut music {
        sink.set_volume(Volume::Linear(music_volume(&save)));
    }
}

fn label(save: &SaveData, row: usize) -> (String, String) {
    let bar = |v: u8| format!("<  {}  >", "|".repeat(v as usize) + &".".repeat(10 - v as usize));
    let onoff = |b: bool| format!("<  {}  >", if b { t("AÇIK", "ON") } else { t("KAPALI", "OFF") });
    match row {
        0 => (t("Müzik sesi", "Music volume").into(), bar(save.music_volume)),
        1 => (t("Efekt sesi", "Effects volume").into(), bar(save.sfx_volume)),
        2 => (t("Kol titreşimi", "Controller rumble").into(), bar(save.rumble)),
        3 => (t("Tam ekran", "Fullscreen").into(), onoff(save.fullscreen)),
        4 => (t("Hasar sayıları", "Damage numbers").into(), onoff(save.damage_numbers)),
        5 => (t("Silah efektleri görünürlüğü", "Weapon effects visibility").into(), bar(save.fx_alpha)),
        6 => (t("Ekran sarsıntısı", "Screen shake").into(), onoff(save.screen_shake)),
        7 => ("Dil / Language".into(), format!("<  {}  >", save.language.name())),
        8 => (t("Kontroller ve tuş atama", "Controls & key bindings").into(), ">".into()),
        _ => (t("Geri", "Back").into(), String::new()),
    }
}

fn draw(
    mut commands: Commands,
    save: Res<SaveData>,
    cursor: Res<Cursor>,
    mut dirty: ResMut<Dirty>,
    old: Query<Entity, With<SettingsUi>>,
) {
    dirty.0 = false;
    for e in &old {
        commands.entity(e).despawn();
    }
    commands
        .spawn((
            SettingsUi,
            DespawnOnExit(GameState::Settings),
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                row_gap: Val::Px(8.0),
                ..default()
            },
            BackgroundColor(Color::srgba(0.04, 0.03, 0.07, 0.97)),
            GlobalZIndex(30),
        ))
        .with_children(|root| {
            root.spawn((Text(t("AYARLAR", "SETTINGS").into()), TextFont::from_font_size(44.0), TextColor(GOLD)));
            root.spawn(Node { height: Val::Px(10.0), ..default() });
            for row in 0..ROWS {
                let (name, value) = label(&save, row);
                let selected = cursor.0 == row;
                root.spawn((
                    Row(row),
                    Interaction::default(),
                    Node {
                        width: Val::Px(560.0),
                        flex_direction: FlexDirection::Row,
                        justify_content: JustifyContent::SpaceBetween,
                        padding: UiRect::axes(Val::Px(18.0), Val::Px(8.0)),
                        border: UiRect::all(Val::Px(2.0)),
                        ..default()
                    },
                    BackgroundColor(if selected { Color::srgb(0.28, 0.22, 0.4) } else { Color::srgb(0.14, 0.12, 0.2) }),
                    BorderColor::all(if selected { GOLD } else { Color::NONE }),
                ))
                .with_children(|r| {
                    r.spawn((Text(name), TextFont::from_font_size(22.0), TextColor(Color::WHITE)));
                    r.spawn((Text(value), TextFont::from_font_size(22.0), TextColor(GOLD)));
                });
            }
            root.spawn(Node { height: Val::Px(6.0), ..default() });
            root.spawn((
                Text(t("Yukarı/aşağı: seç   Sol/sağ: değiştir   Onay: aç/kapat   Geri: çık", "Up/down: select   Left/right: change   Confirm: toggle   Back: exit").into()),
                TextFont::from_font_size(14.0),
                TextColor(GREY),
            ));
        });
}

#[allow(clippy::too_many_arguments)]
fn input(
    inputs: Res<Inputs>,
    rows: Query<(&Interaction, &Row), Changed<Interaction>>,
    mut cursor: ResMut<Cursor>,
    mut save: ResMut<SaveData>,
    back: Res<SettingsReturn>,
    mut next: ResMut<NextState<GameState>>,
    mut dirty: ResMut<Dirty>,
    mut buzz: MessageWriter<RumbleMsg>,
) {
    if inputs.just(Action::Back) {
        save.store();
        next.set(back.0);
        return;
    }
    let before = cursor.0;
    if inputs.just(Action::Up) && cursor.0 > 0 {
        cursor.0 -= 1;
    }
    if inputs.just(Action::Down) && cursor.0 + 1 < ROWS {
        cursor.0 += 1;
    }
    // -1 / +1 / aç-kapat
    let mut delta: i32 = 0;
    if inputs.just(Action::Left) {
        delta = -1;
    }
    if inputs.just(Action::Right) || inputs.just(Action::Confirm) {
        delta = 1;
    }
    for (i, r) in &rows {
        if *i == Interaction::Pressed {
            cursor.0 = r.0;
            delta = 1;
        }
    }
    let mut changed = cursor.0 != before;

    if delta != 0 {
        let step = |v: u8| -> u8 {
            // Fareyle/sağ okla 10'u geçince 0'a sar, sol okla 0'ın altına inme
            if delta > 0 { (v + 1) % 11 } else { v.saturating_sub(1) }
        };
        match cursor.0 {
            0 => save.music_volume = step(save.music_volume),
            1 => save.sfx_volume = step(save.sfx_volume),
            2 => {
                save.rumble = step(save.rumble);
                // Yeni gücü hemen hissettir
                buzz.write(RumbleMsg::all(Buzz::Test));
            }
            3 => save.fullscreen = !save.fullscreen,
            4 => save.damage_numbers = !save.damage_numbers,
            5 => {
                // %20 ile %100 arası; sağa basınca en üstten en alta sarar
                save.fx_alpha = if delta > 0 { if save.fx_alpha >= 10 { 2 } else { save.fx_alpha + 1 } } else { save.fx_alpha.saturating_sub(1).max(2) };
            }
            6 => save.screen_shake = !save.screen_shake,
            7 => {
                save.language = save.language.toggle();
                crate::lang::set(save.language);
            }
            8 => {
                if delta > 0 {
                    next.set(GameState::Controls);
                    return;
                }
            }
            _ => {
                if delta > 0 {
                    save.store();
                    next.set(back.0);
                    return;
                }
            }
        }
        changed = true;
    }
    if changed {
        dirty.0 = true;
    }
}
