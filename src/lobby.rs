//! Oyuncu lobisi (1-3 kişilik yerel ortak oyun).
//!
//! - Her aygıt (klavye ya da bir oyun kolu) Onay'a basarak katılır (en fazla 3 oyuncu).
//! - Katılan oyuncu Sol/Sağ ile kahramanını seçer, Onay ile hazır olur, Geri ile ayrılır.
//! - Herkes hazır olunca bölüm seçimine geçilir.
//! Tek kişilik oyun için: Onay (katıl) + Onay (hazır).

use crate::GameState;
use crate::heroes::HEROES;
use crate::input::{Action, Device, Inputs, device_name};
use crate::player::PLAYER_COLORS;
use crate::save::SaveData;
use crate::stages::{PartySlot, Selection};
use bevy::prelude::*;

const MAX_PLAYERS: usize = 3;
const GOLD: Color = Color::srgb(1.0, 0.85, 0.3);
const GREY: Color = Color::srgb(0.76, 0.73, 0.80);

struct Slot {
    device: Device,
    hero: usize,
    ready: bool,
}

#[derive(Resource, Default)]
struct Lobby {
    slots: Vec<Slot>,
    dirty: bool,
}

#[derive(Component)]
struct LobbyUi;

pub struct LobbyPlugin;

impl Plugin for LobbyPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Lobby>()
            .add_systems(OnEnter(GameState::CharacterSelect), |mut l: ResMut<Lobby>| {
                l.slots.clear();
                l.dirty = true;
            })
            .add_systems(Update, (input, draw).chain().run_if(in_state(GameState::CharacterSelect)));
    }
}

fn unlocked(save: &SaveData, hero: usize) -> bool {
    save.cleared >= HEROES[hero].unlock_after
}

/// Açık kahramanlar arasında bir sonraki (d = +1 / -1)
fn cycle(save: &SaveData, from: usize, d: isize) -> usize {
    let n = HEROES.len() as isize;
    let mut i = from as isize;
    for _ in 0..n {
        i = (i + d).rem_euclid(n);
        if unlocked(save, i as usize) {
            return i as usize;
        }
    }
    from
}

fn input(
    inputs: Res<Inputs>,
    save: Res<SaveData>,
    mut lobby: ResMut<Lobby>,
    mut sel: ResMut<Selection>,
    mut next: ResMut<NextState<GameState>>,
) {
    let mut changed = false;
    for (device, f) in inputs.per_device.clone() {
        let idx = lobby.slots.iter().position(|s| s.device == device);
        match idx {
            None => {
                if f.just(Action::Confirm) && lobby.slots.len() < MAX_PLAYERS {
                    lobby.slots.push(Slot { device, hero: cycle(&save, HEROES.len() - 1, 1), ready: false });
                    changed = true;
                } else if f.just(Action::Back) && lobby.slots.is_empty() {
                    next.set(GameState::MainMenu);
                    return;
                }
            }
            Some(i) => {
                let slot = &mut lobby.slots[i];
                if slot.ready {
                    if f.just(Action::Back) {
                        slot.ready = false;
                        changed = true;
                    }
                } else if f.just(Action::Confirm) {
                    slot.ready = true;
                    changed = true;
                } else if f.just(Action::Back) {
                    lobby.slots.remove(i);
                    changed = true;
                } else if f.just(Action::Left) {
                    slot.hero = cycle(&save, slot.hero, -1);
                    changed = true;
                } else if f.just(Action::Right) {
                    slot.hero = cycle(&save, slot.hero, 1);
                    changed = true;
                }
            }
        }
    }
    if changed {
        lobby.dirty = true;
    }
    if !lobby.slots.is_empty() && lobby.slots.iter().all(|s| s.ready) {
        sel.party = lobby.slots.iter().map(|s| PartySlot { device: s.device, hero: s.hero }).collect();
        next.set(GameState::StageSelect);
    }
}

fn draw(
    mut commands: Commands,
    mut lobby: ResMut<Lobby>,
    save: Res<SaveData>,
    chars: Res<crate::chars::CharArt>,
    server: Res<AssetServer>,
    pads: Query<(Entity, &Gamepad)>,
    old: Query<Entity, With<LobbyUi>>,
) {
    if !lobby.dirty {
        return;
    }
    lobby.dirty = false;
    for e in &old {
        commands.entity(e).despawn();
    }
    let pad_count = pads.iter().count();
    commands
        .spawn((
            LobbyUi,
            DespawnOnExit(GameState::CharacterSelect),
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
            crate::ui::backdrop(&server),
            GlobalZIndex(10),
        ))
        .with_children(|root| {
            root.spawn((Text(crate::lang::t("OYUNCULAR", "PLAYERS").into()), TextFont::from_font_size(46.0), TextColor(GOLD)));
            root.spawn((
                Text(if crate::lang::en() { format!("Connected pads: {pad_count}   •   Keyboard and each pad can be a separate player (up to 3)") } else { format!("Bağlı kol: {pad_count}   •   Klavye ve her kol ayrı bir oyuncu olabilir (en fazla 3)") }),
                TextFont::from_font_size(15.0),
                TextColor(GREY),
            ));
            root.spawn(Node { flex_direction: FlexDirection::Row, column_gap: Val::Px(20.0), ..default() })
                .with_children(|row| {
                    for i in 0..MAX_PLAYERS {
                        let color = PLAYER_COLORS[i];
                        let slot = lobby.slots.get(i);
                        row.spawn((
                            Node {
                                width: Val::Px(400.0),
                                height: Val::Px(540.0),
                                flex_direction: FlexDirection::Column,
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::Center,
                                row_gap: Val::Px(8.0),
                                padding: UiRect::all(Val::Px(10.0)),
                                border: UiRect::all(Val::Px(3.0)),
                                border_radius: BorderRadius::all(Val::Px(crate::ui::RADIUS)),
                                ..default()
                            },
                            BackgroundColor(crate::ui::PANEL),
                            BorderColor::all(match slot {
                                Some(s) if s.ready => color,
                                Some(_) => Color::srgb(0.5, 0.45, 0.6),
                                None => Color::srgb(0.25, 0.22, 0.3),
                            }),
                        ))
                        .with_children(|c| {
                            let head = match slot {
                                Some(s) => format!("P{}  •  {}", i + 1, device_name(s.device, &pads)),
                                None => format!("P{}", i + 1),
                            };
                            c.spawn((Text(head), TextFont::from_font_size(24.0), TextColor(color)));
                            match slot {
                                None => {
                                    c.spawn((
                                        Text(crate::lang::t("Katılmak için\nOnay'a bas\n\nKlavye: Enter\nKol: A / Çarpı", "Press Confirm\nto join\n\nKeyboard: Enter\nPad: A / Cross").into()),
                                        TextFont::from_font_size(17.0),
                                        TextColor(GREY),
                                        TextLayout::justify(Justify::Center),
                                    ));
                                }
                                Some(s) => {
                                    let hero = &HEROES[s.hero];
                                    // Oyundaki 8 yönlü görselin önden bekleme karesi (oranı korunur)
                                    let (portrait, size) = chars.hero(s.hero).portrait();
                                    c.spawn((
                                        portrait,
                                        Node { width: Val::Px(72.0 * size.x / size.y), height: Val::Px(72.0), ..default() },
                                    ));
                                    let arrows = if s.ready { crate::lang::tx(hero.name).to_string() } else { format!("<   {}   >", crate::lang::tx(hero.name)) };
                                    c.spawn((Text(arrows), TextFont::from_font_size(24.0), TextColor(Color::WHITE)));
                                    let tale = crate::tales::tale(s.hero);
                                    c.spawn((
                                        Text(format!("{}, {}", tale.name, crate::tales::pick(tale.tag))),
                                        TextFont::from_font_size(13.0),
                                        TextColor(Color::srgb(0.85, 0.78, 1.0)),
                                        TextLayout::justify(Justify::Center),
                                    ));
                                    let (power, what) = crate::special::describe(s.hero.min(3));
                                    c.spawn((
                                        Text(format!("{}: {power}\n{what}", crate::lang::t("Özel güç", "Special"))),
                                        TextFont::from_font_size(13.0),
                                        TextColor(Color::srgb(1.0, 0.82, 0.25)),
                                        TextLayout::justify(Justify::Center),
                                    ));
                                    c.spawn((
                                        Text(format!(
                                            "{}\n{}: {}\n{}: {}",
                                            crate::lang::tx(hero.desc),
                                            crate::lang::t("Silahları", "Weapons"),
                                            hero.pool.iter().map(|k| k.name()).collect::<Vec<_>>().join(", "),
                                            crate::lang::t("Yetenekleri", "Talents"),
                                            hero.passives.iter().map(|p| p.name()).collect::<Vec<_>>().join(", ")
                                        )),
                                        TextFont::from_font_size(13.0),
                                        TextColor(GREY),
                                        TextLayout::justify(Justify::Center),
                                    ));
                                    let status = if s.ready { crate::lang::t("HAZIR!", "READY!") } else { crate::lang::t("Onay: hazır   Geri: ayrıl", "Confirm: ready   Back: leave") };
                                    c.spawn((
                                        Text(status.into()),
                                        TextFont::from_font_size(if s.ready { 24.0 } else { 14.0 }),
                                        TextColor(if s.ready { color } else { GREY }),
                                    ));
                                }
                            }
                        });
                    }
                });
            let locked = (0..HEROES.len()).filter(|i| !unlocked(&save, *i)).count();
            let extra = if locked > 0 { if crate::lang::en() { format!("   •   {locked} heroes locked (clear stages to unlock)") } else { format!("   •   {locked} kahraman kilitli (bölüm bitirerek açılır)") } } else { String::new() };
            root.spawn((
                Text(format!("{}{extra}", crate::lang::t("Sol/Sağ: kahraman   Onay: hazır   Geri: ayrıl / ana menü", "Left/Right: hero   Confirm: ready   Back: leave / main menu"))),
                TextFont::from_font_size(14.0),
                TextColor(GREY),
            ));
            root.spawn((
                Text(crate::lang::t("Herkes hazır olunca bölüm seçimi açılır", "Stage select opens when everyone is ready").into()),
                TextFont::from_font_size(14.0),
                TextColor(GOLD),
            ));
        });
}
