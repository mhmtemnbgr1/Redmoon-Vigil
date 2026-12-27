//! Oyuncu lobisi (1-3 kişilik yerel ortak oyun).
//!
//! - Her aygıt (klavye ya da bir oyun kolu) Onay'a basarak katılır (en fazla 3 oyuncu).
//! - Katılan oyuncu önce adını yazar (klavye) ya da yön tuşlarıyla harf seçer (kol).
//! - Sonra Sol/Sağ ile kahramanını seçer, Onay ile hazır olur, Geri ile bir adım döner.
//! - Herkes hazır olunca bölüm seçimine geçilir.
//! Tek kişilik oyun için: Onay (katıl) + Onay (hazır).

use crate::GameState;
use crate::heroes::HEROES;
use crate::input::{Action, Device, Frame, Inputs, device_name};
use crate::player::PLAYER_COLORS;
use crate::save::SaveData;
use crate::stages::{PartySlot, Selection};
use bevy::input::ButtonState;
use bevy::input::keyboard::KeyboardInput;
use bevy::prelude::*;

const MAX_PLAYERS: usize = 3;
pub const NAME_MAX: usize = 10;
/// Kolla harf seçerken dönülen sıra
const LETTERS: &str = "ABCÇDEFGĞHIİJKLMNOÖPQRSŞTUÜVWXYZ0123456789 ";
const GOLD: Color = Color::srgb(1.0, 0.85, 0.3);
const GREY: Color = Color::srgb(0.76, 0.73, 0.80);

struct Slot {
    device: Device,
    hero: usize,
    ready: bool,
    name: String,
    /// İsim yazılıyor (kahraman seçiminden önce)
    naming: bool,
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

/// İsim adımında bir karede olanlar
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Step {
    Nothing,
    Changed,
    Done,
    Leave,
}

/// İsimde kullanılabilen karakterler (oyun yazı tipinde hepsi var)
fn allowed(c: char) -> bool {
    c.is_ascii_alphanumeric() || "çğıöşüÇĞİÖŞÜ ".contains(c)
}

/// Klavyeyle yazma: harfler eklenir, Geri Sil siler, Enter onaylar, Esc ayrılır
fn type_name<'a>(name: &mut String, keys: impl IntoIterator<Item = (KeyCode, Option<&'a str>)>) -> Step {
    let mut step = Step::Nothing;
    for (key, text) in keys {
        match key {
            KeyCode::Enter | KeyCode::NumpadEnter => return Step::Done,
            KeyCode::Escape => return Step::Leave,
            KeyCode::Backspace => {
                if name.pop().is_some() {
                    step = Step::Changed;
                }
            }
            _ => {
                for c in text.unwrap_or("").chars().filter(|c| allowed(*c)) {
                    if name.chars().count() < NAME_MAX && !(c == ' ' && name.is_empty()) {
                        name.push(c);
                        step = Step::Changed;
                    }
                }
            }
        }
    }
    step
}

/// Kolla yazma: yukarı/aşağı son harfi değiştirir, sağ yeni harf açar, sol siler
fn pick_letter(name: &mut String, f: &Frame) -> Step {
    if f.just(Action::Confirm) {
        return Step::Done;
    }
    if f.just(Action::Back) {
        return Step::Leave;
    }
    let turn = if f.just(Action::Up) { 1 } else if f.just(Action::Down) { -1 } else { 0 };
    if turn != 0 {
        let letters: Vec<char> = LETTERS.chars().collect();
        let next = match name.pop() {
            Some(last) => {
                let at = letters.iter().position(|c| *c == last).map_or(0, |i| i as isize + turn);
                letters[at.rem_euclid(letters.len() as isize) as usize]
            }
            None => letters[0],
        };
        name.push(next);
    } else if f.just(Action::Right) && name.chars().count() < NAME_MAX {
        name.push(LETTERS.chars().next().unwrap_or('A'));
    } else if f.just(Action::Left) && name.pop().is_some() {
    } else {
        return Step::Nothing;
    }
    Step::Changed
}

#[allow(clippy::too_many_arguments)]
fn input(
    inputs: Res<Inputs>,
    mut typed: MessageReader<KeyboardInput>,
    mut save: ResMut<SaveData>,
    mut lobby: ResMut<Lobby>,
    mut sel: ResMut<Selection>,
    mut next: ResMut<NextState<GameState>>,
) {
    let mut changed = false;
    // Her karede okunur: birikip sonradan isme yazılmasın
    let typed: Vec<KeyboardInput> = typed.read().filter(|k| k.state == ButtonState::Pressed).cloned().collect();
    for (device, f) in inputs.per_device.clone() {
        let idx = lobby.slots.iter().position(|s| s.device == device);
        match idx {
            None => {
                if f.just(Action::Confirm) && lobby.slots.len() < MAX_PLAYERS {
                    let name = save.names[lobby.slots.len()].clone();
                    lobby.slots.push(Slot { device, hero: cycle(&save, HEROES.len() - 1, 1), ready: false, name, naming: true });
                    changed = true;
                } else if f.just(Action::Back) && lobby.slots.is_empty() {
                    next.set(GameState::MainMenu);
                    return;
                }
            }
            Some(i) if lobby.slots[i].naming => {
                let slot = &mut lobby.slots[i];
                let step = match device {
                    Device::Keyboard => type_name(&mut slot.name, typed.iter().map(|k| (k.key_code, k.text.as_deref()))),
                    _ => pick_letter(&mut slot.name, &f),
                };
                match step {
                    Step::Nothing => continue,
                    Step::Changed => {}
                    Step::Done => {
                        slot.name = slot.name.trim().to_string();
                        slot.naming = false;
                    }
                    Step::Leave => {
                        lobby.slots.remove(i);
                    }
                }
                changed = true;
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
                    slot.naming = true;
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
        for (i, s) in lobby.slots.iter().enumerate() {
            save.names[i] = s.name.clone();
        }
        save.store();
        sel.party = lobby.slots.iter().map(|s| PartySlot { device: s.device, hero: s.hero, name: s.name.clone() }).collect();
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
                                Some(s) if !s.naming && !s.name.is_empty() => format!("{}  •  {}", s.name, device_name(s.device, &pads)),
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
                                Some(s) if s.naming => name_box(c, s, color),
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
                                    let status = if s.ready { crate::lang::t("HAZIR!", "READY!") } else { crate::lang::t("Onay: hazır   Geri: isim", "Confirm: ready   Back: name") };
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
                Text(format!("{}{extra}", crate::lang::t("Sol/Sağ: kahraman   Onay: hazır   Geri: bir adım geri / ana menü", "Left/Right: hero   Confirm: ready   Back: one step back / main menu"))),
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

/// İsim adımı: yazılan isim ve o aygıtın tuşları
fn name_box(c: &mut bevy::ecs::hierarchy::ChildSpawnerCommands, s: &Slot, color: Color) {
    c.spawn((Text(crate::lang::t("ADIN NE?", "YOUR NAME?").into()), TextFont::from_font_size(30.0), TextColor(GOLD)));
    c.spawn((
        Node {
            width: Val::Px(300.0),
            height: Val::Px(56.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border: UiRect::all(Val::Px(3.0)),
            margin: UiRect::vertical(Val::Px(14.0)),
            ..default()
        },
        BackgroundColor(Color::srgb(0.06, 0.04, 0.1)),
        BorderColor::all(color),
    ))
    .with_children(|field| {
        field.spawn((Text(format!("{}_", s.name)), TextFont::from_font_size(28.0), TextColor(Color::WHITE)));
    });
    let help = match s.device {
        Device::Keyboard => crate::lang::t("Adını yaz\n\nEnter: tamam\nGeri Sil: sil\nEsc: ayrıl", "Type your name\n\nEnter: done\nBackspace: erase\nEsc: leave"),
        _ => crate::lang::t("Yukarı/Aşağı: harf\nSağ: yeni harf\nSol: sil\n\nA / Çarpı: tamam\nB / Daire: ayrıl", "Up/Down: letter\nRight: new letter\nLeft: erase\n\nA / Cross: done\nB / Circle: leave"),
    };
    c.spawn((Text(help.into()), TextFont::from_font_size(17.0), TextColor(GREY), TextLayout::justify(Justify::Center)));
    c.spawn((
        Text(crate::lang::t("Boş bırakırsan numaran görünür", "Leave empty to show your number").into()),
        TextFont::from_font_size(13.0),
        TextColor(GREY),
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn typed(name: &str, keys: &[(KeyCode, Option<&str>)]) -> (String, Step) {
        let mut name = name.to_string();
        let step = type_name(&mut name, keys.iter().copied());
        (name, step)
    }

    #[test]
    fn klavyeyle_isim_yazilir_silinir_ve_onaylanir() {
        let keys = [(KeyCode::KeyE, Some("E")), (KeyCode::Space, Some(" ")), (KeyCode::Semicolon, Some("ş")), (KeyCode::Minus, Some("="))];
        assert_eq!(typed("", &keys), ("E ş".into(), Step::Changed));
        assert_eq!(typed("Ali", &[(KeyCode::Backspace, None)]).0, "Al");
        assert_eq!(typed("Ali", &[(KeyCode::Enter, Some("\r"))]), ("Ali".into(), Step::Done));
        assert_eq!(typed("", &[(KeyCode::Escape, None)]).1, Step::Leave);
        assert_eq!(typed("abcdefghij", &[(KeyCode::KeyK, Some("k"))]), ("abcdefghij".into(), Step::Nothing));
    }
}
