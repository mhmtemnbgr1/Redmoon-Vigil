//! Menüler: ana menü → oyuncu lobisi (lobby.rs) → bölüm seçimi → oyun. Ayrıca krediler paneli.
//!
//! Her menü klavye ve kolla gezilebilir: Yukarı/Aşağı seç, Onay gir, Geri çık.
//! Ek olarak 1-5 rakam tuşları ve fare de çalışır.

use crate::GameState;
use crate::input::{Action, Inputs};
use crate::save::SaveData;
use crate::settings::SettingsReturn;
use crate::sprites::Art;
use crate::stages::{STAGES, Selection};
use bevy::app::AppExit;
use bevy::prelude::*;

use crate::ui::{EDGE, GOLD, PANEL as OPTION_BG, PANEL_FOCUS as OPTION_FOCUS, PANEL_LOCKED as OPTION_LOCKED, RADIUS};
const GREY: Color = Color::srgb(0.76, 0.73, 0.80);

#[derive(Component)]
struct MenuOption {
    index: usize,
    locked: bool,
}

/// Menüde seçili (odaklı) seçenek
#[derive(Resource, Default)]
struct Focus(usize);

#[derive(Component)]
struct CreditsPanel;

/// Krediler paneli açıkken diğer ekranlar girdiyi yok saysın diye dışarıya açık işaret
#[derive(Component)]
pub struct CreditsOpen;

pub struct MenuPlugin;

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        let menus = in_state(GameState::MainMenu).or_else(in_state(GameState::StageSelect));
        app.init_resource::<Focus>()
            .add_systems(OnEnter(GameState::MainMenu), (reset_focus, main_menu).chain())
            .add_systems(Update, main_menu_input.run_if(in_state(GameState::MainMenu)))
            .add_systems(OnEnter(GameState::StageSelect), (reset_focus, stage_menu).chain())
            .add_systems(Update, stage_menu_input.run_if(in_state(GameState::StageSelect)))
            .add_systems(Update, paint_options.run_if(menus))
            .add_systems(
                Update,
                toggle_credits.run_if(
                    in_state(GameState::MainMenu)
                        .or_else(in_state(GameState::GameOver))
                        .or_else(in_state(GameState::Victory)),
                ),
            )
            .add_systems(OnExit(GameState::MainMenu), close_credits)
            .add_systems(OnExit(GameState::GameOver), close_credits)
            .add_systems(OnExit(GameState::Victory), close_credits);
    }
}

fn reset_focus(mut focus: ResMut<Focus>) {
    focus.0 = 0;
}

fn close_credits(mut commands: Commands, open: Query<Entity, With<CreditsPanel>>) {
    for e in &open {
        commands.entity(e).despawn();
    }
}

// ---------- Ortak parçalar ----------

/// Menüdeki bir seçenek.
struct Item {
    head: String,
    desc: String,
    locked: bool,
    /// Varsa seçeneğin solunda büyük gösterilir (ör. boss görseli)
    image: Option<ImageNode>,
}

impl Item {
    fn text(head: impl Into<String>) -> Self {
        Self { head: head.into(), desc: String::new(), locked: false, image: None }
    }
}

/// Tam ekran menü iskeleti: (logo), başlık, alt başlık, seçenekler, alt not.
#[allow(clippy::too_many_arguments)]
fn spawn_menu(
    commands: &mut Commands,
    state: GameState,
    logo: Option<Handle<Image>>,
    title: &str,
    subtitle: &str,
    options: Vec<Item>,
    footer: &str,
    backdrop: ImageNode,
) {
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
                row_gap: Val::Px(9.0),
                ..default()
            },
            backdrop,
            GlobalZIndex(10),
        ))
        .with_children(|root| {
            if let Some(logo) = logo {
                root.spawn((ImageNode::new(logo), Node { width: Val::Px(96.0), height: Val::Px(96.0), ..default() }));
            }
            root.spawn((Text(title.into()), TextFont::from_font_size(48.0), TextColor(GOLD)));
            if !subtitle.is_empty() {
                root.spawn((Text(subtitle.into()), TextFont::from_font_size(18.0), TextColor(GREY)));
            }
            root.spawn(Node { height: Val::Px(6.0), ..default() });
            for (i, item) in options.into_iter().enumerate() {
                let locked = item.locked;
                root.spawn((
                    MenuOption { index: i, locked },
                    Interaction::default(),
                    Node {
                        width: Val::Px(660.0),
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        padding: UiRect::all(Val::Px(10.0)),
                        column_gap: Val::Px(16.0),
                        border: UiRect::all(Val::Px(2.0)),
                        border_radius: BorderRadius::all(Val::Px(RADIUS)),
                        ..default()
                    },
                    BackgroundColor(if locked { OPTION_LOCKED } else { OPTION_BG }),
                    BorderColor::all(EDGE),
                ))
                .with_children(|row| {
                    if let Some(image) = item.image {
                        let tint = if locked { Color::srgb(0.12, 0.12, 0.15) } else { Color::WHITE };
                        row.spawn((ImageNode { color: tint, ..image }, Node { width: Val::Px(80.0), height: Val::Px(80.0), ..default() }));
                    }
                    row.spawn(Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(4.0), ..default() })
                        .with_children(|b| {
                            let lock = if locked { crate::lang::t("  (kilitli)", "  (locked)") } else { "" };
                            b.spawn((
                                Text(format!("[{}]  {}{}", i + 1, item.head, lock)),
                                TextFont::from_font_size(22.0),
                                TextColor(if locked { GREY } else { Color::WHITE }),
                            ));
                            if !item.desc.is_empty() {
                                b.spawn((Text(item.desc), TextFont::from_font_size(15.0), TextColor(GREY)));
                            }
                        });
                });
            }
            root.spawn(Node { height: Val::Px(8.0), ..default() });
            root.spawn((Text(footer.into()), TextFont::from_font_size(14.0), TextColor(GREY)));
        });
}

/// Odak / fare / rakam tuşu ile seçilen seçenek. Kilitliler atlanır.
fn chosen(inputs: &Inputs, focus: &mut Focus, options: &Query<(&Interaction, &MenuOption)>) -> Option<usize> {
    let mut list: Vec<(usize, bool)> = options.iter().map(|(_, o)| (o.index, o.locked)).collect();
    list.sort();
    let n = list.len();
    if n == 0 {
        return None;
    }
    let step = |from: usize, d: isize| -> usize {
        let mut i = from as isize;
        for _ in 0..n {
            i = (i + d).rem_euclid(n as isize);
            if !list[i as usize].1 {
                return i as usize;
            }
        }
        from
    };
    if inputs.just(Action::Up) {
        focus.0 = step(focus.0, -1);
    }
    if inputs.just(Action::Down) {
        focus.0 = step(focus.0, 1);
    }
    // Fare üstüne gelince odaklansın
    for (i, o) in options.iter() {
        if *i == Interaction::Hovered && !o.locked {
            focus.0 = o.index;
        }
    }
    let mut pick = inputs.any.number;
    if inputs.just(Action::Confirm) {
        pick = Some(focus.0);
    }
    if let Some((_, o)) = options.iter().find(|(i, _)| **i == Interaction::Pressed) {
        pick = Some(o.index);
    }
    let pick = pick?;
    let ok = list.iter().any(|(i, locked)| *i == pick && !locked);
    ok.then_some(pick)
}

/// Odaklı seçeneği vurgular.
fn paint_options(focus: Res<Focus>, mut q: Query<(&MenuOption, &mut BackgroundColor, &mut BorderColor)>) {
    for (o, mut bg, mut border) in &mut q {
        let focused = o.index == focus.0 && !o.locked;
        bg.0 = if o.locked { OPTION_LOCKED } else if focused { OPTION_FOCUS } else { OPTION_BG };
        *border = BorderColor::all(if focused { GOLD } else { EDGE });
    }
}

pub fn fmt_time(secs: f32) -> String {
    let s = secs as u32;
    format!("{:02}:{:02}", s / 60, s % 60)
}

// ---------- Ana menü ----------

fn main_menu(mut commands: Commands, save: Res<SaveData>, server: Res<AssetServer>) {
    spawn_menu(
        &mut commands,
        GameState::MainMenu,
        Some(server.load("icon.png")),
        "REDMOON VIGIL",
        crate::lang::t("Kızıl Ay Nöbeti  •  Şafağa kadar hayatta kal  •  1-3 oyuncu", "Survive until dawn  •  1-3 players"),
        vec![
            Item::text(crate::lang::t("Oyna", "Play")),
            Item { desc: format!("{}: {}", crate::lang::t("Altın", "Gold"), save.gold), ..Item::text(crate::lang::t("Güçlendirmeler", "Power-ups")) },
            Item { desc: crate::lang::t("Ses, ekran, dil ve tuş atamaları", "Sound, display, language and controls").into(), ..Item::text(crate::lang::t("Ayarlar", "Settings")) },
            Item { desc: crate::lang::t("Kızıl ay ve dört nöbetçinin hikayeleri", "The red moon and the tales of the four watchers").into(), ..Item::text(crate::lang::t("Hikaye", "Story")) },
            Item {
                desc: format!("{}: {} / {}", crate::lang::t("Tamamlanan", "Completed"), save.goals.count_ones(), crate::goals::GOALS.len()),
                ..Item::text(crate::lang::t("Görevler ve Hatıralar", "Goals and Memories"))
            },
            Item::text(crate::lang::t("Krediler", "Credits")),
            Item::text(crate::lang::t("Çıkış", "Quit")),
        ],
        crate::lang::t("Klavye: WASD + Enter  •  Kol: sol çubuk + A / Çarpı  •  Esc / Start: duraklat        v0.4", "Keyboard: WASD + Enter  •  Pad: left stick + A / Cross  •  Esc / Start: pause        v0.4"),
        crate::ui::backdrop(&server),
    );
}

#[allow(clippy::too_many_arguments)]
fn main_menu_input(
    inputs: Res<Inputs>,
    mut focus: ResMut<Focus>,
    options: Query<(&Interaction, &MenuOption)>,
    credits: Query<(), With<CreditsPanel>>,
    mut commands: Commands,
    mut next: ResMut<NextState<GameState>>,
    mut back: ResMut<SettingsReturn>,
    mut exit: MessageWriter<AppExit>,
) {
    if !credits.is_empty() {
        return;
    }
    match chosen(&inputs, &mut focus, &options) {
        Some(0) => next.set(GameState::CharacterSelect),
        Some(1) => next.set(GameState::SkillTree),
        Some(2) => {
            back.0 = GameState::MainMenu;
            next.set(GameState::Settings);
        }
        Some(3) => next.set(GameState::Story),
        Some(4) => next.set(GameState::Goals),
        Some(5) => spawn_credits(&mut commands),
        Some(6) => {
            exit.write(AppExit::Success);
        }
        _ => {}
    }
}

// ---------- Bölüm seçimi ----------

fn stage_menu(mut commands: Commands, save: Res<SaveData>, server: Res<AssetServer>) {
    let options = STAGES
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let locked = !save.stage_unlocked(i);
            let desc = if locked {
                crate::lang::t("Önceki bölümü bitirince açılır", "Unlocks after clearing the previous stage").to_string()
            } else {
                let best = if save.best[i] > 0.0 { format!("  •  {}: {}", crate::lang::t("En iyi", "Best"), fmt_time(save.best[i])) } else { String::new() };
                if crate::lang::en() { format!("{}  •  Boss: minute {}{}", crate::lang::tx(s.desc), s.boss_minute, best) } else { format!("{}  •  Boss: {}. dakika{}", s.desc, s.boss_minute, best) }
            };
            // Bölümün boss'unu göster: ne ile karşılaşacağın belli olsun
            let image = Some(Art::load(s.boss.cell(), &server).ui());
            Item { head: crate::lang::tx(s.name).into(), desc, locked, image }
        })
        .collect();
    spawn_menu(&mut commands, GameState::StageSelect, None, crate::lang::t("BÖLÜM SEÇ", "SELECT STAGE"), "", options, crate::lang::t("Onay: başla   Geri: oyuncu seçimine dön", "Confirm: start   Back: player select"), crate::ui::backdrop(&server));
    // Zorluk basamağı: bir bölüm bitirilince belirir
    if save.tiers.iter().any(|t| *t > 0) {
        commands.spawn((
            DespawnOnExit(GameState::StageSelect),
            TierLabel,
            Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), top: Val::Px(24.0), justify_content: JustifyContent::Center, ..default() },
            Text::new(""),
            TextLayout::justify(Justify::Center),
            TextFont::from_font_size(18.0),
            TextColor(GOLD),
            GlobalZIndex(11),
        ));
    }
}

/// Bölüm ekranındaki zorluk satırı
#[derive(Component)]
struct TierLabel;

fn stage_menu_input(
    inputs: Res<Inputs>,
    mut focus: ResMut<Focus>,
    options: Query<(&Interaction, &MenuOption)>,
    mut sel: ResMut<Selection>,
    mut next: ResMut<NextState<GameState>>,
    mut story: ResMut<crate::story::StoryRequest>,
    save: Res<SaveData>,
    mut label: Query<&mut Text, With<TierLabel>>,
) {
    // Odaktaki bölümde açılan basamağa kadar sol/sağ ile zorluk seçilir
    let open = save.tiers.get(focus.0).copied().unwrap_or(0);
    let mut tier = sel.tier;
    if inputs.just(Action::Left) {
        tier = tier.min(open).saturating_sub(1);
    }
    if inputs.just(Action::Right) {
        tier = (tier + 1).min(open);
    }
    if tier != sel.tier {
        sel.tier = tier;
    }
    let shown = sel.tier.min(open);
    for mut text in &mut label {
        let new = if open == 0 {
            crate::lang::t("Bu bölümü bitirince zorluk basamakları açılır", "Clear this stage to unlock difficulty tiers").to_string()
        } else if crate::lang::en() {
            format!("< Difficulty {shown} / {open} >   enemy HP +{}%, damage +{}%, end gold +{}%", shown as u32 * 25, shown as u32 * 15, shown as u32 * 25)
        } else {
            format!("< Zorluk {shown} / {open} >   düşman canı +%{}, hasarı +%{}, bitiş altını +%{}", shown as u32 * 25, shown as u32 * 15, shown as u32 * 25)
        };
        if text.0 != new {
            text.0 = new;
        }
    }
    if inputs.just(Action::Back) {
        next.set(GameState::CharacterSelect);
    } else if let Some(i) = chosen(&inputs, &mut focus, &options) {
        sel.stage = i;
        sel.tier = sel.tier.min(save.tiers.get(i).copied().unwrap_or(0));
        // Partide hikayesi anlatılmamış kahraman varsa önce onu dinle
        next.set(if story.for_party(&sel, &save) { GameState::Story } else { GameState::Starting });
    }
}

// ---------- Krediler ----------

/// Kullanılan asset'ler. DawnLike CC-BY 4.0 (isim zorunlu), font OFL, geri kalanı CC0.
const CREDITS: &str = "\
GÖRSEL
DawnLike 16x16 Universal Rogue-like Tileset v1.81
DragonDePlatino  •  palet: DawnBringer  •  CC-BY 4.0
opengameart.org/content/dawnlike-16x16-universal-rogue-like-tileset-v181
Free VFX Asset Pack  •  CC0
Karakter animasyonları: Quaternius Universal Animation Library  •  CC0

SES
8-bit Sound Effect Pack  •  Owlish Media  •  CC0

MÜZİK
Chiptune Battle Music  •  Chipped Urgency
8 bit battle loop  •  Level & Battle Theme Loops
Dark Forest Theme (cynicmusic, pixelsphere.org)  •  CC0

FONT
Redmoon piksel yazı tipi  •  Movix ile çizildi

Asset'ler OpenGameArt.org ve Google Fonts üzerinden.
Teşekkürler!";

fn spawn_credits(commands: &mut Commands) {
    commands
        .spawn((
            CreditsPanel,
            CreditsOpen,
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
            BackgroundColor(Color::srgba(0.02, 0.02, 0.05, 0.97)),
            GlobalZIndex(40),
        ))
        .with_children(|p| {
            p.spawn((Text(crate::lang::t("KREDİLER", "CREDITS").into()), TextFont::from_font_size(40.0), TextColor(GOLD)));
            p.spawn((
                Text(CREDITS.into()),
                TextFont::from_font_size(18.0),
                TextColor(Color::WHITE),
                TextLayout::justify(Justify::Center),
            ));
            p.spawn((Text(crate::lang::t("Geri / Onay: kapat", "Back / Confirm: close").into()), TextFont::from_font_size(14.0), TextColor(GREY)));
        });
}

/// Krediler paneli: C tuşu açar/kapatır; açıkken Geri ya da Onay kapatır.
fn toggle_credits(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    inputs: Res<Inputs>,
    open: Query<Entity, With<CreditsPanel>>,
    mut opened_this_frame: Local<bool>,
) {
    if let Ok(e) = open.single() {
        // Açıldığı karede aynı Onay basışıyla hemen kapanmasın
        if *opened_this_frame {
            *opened_this_frame = false;
            return;
        }
        if inputs.just(Action::Back) || inputs.just(Action::Confirm) || keys.just_pressed(KeyCode::KeyC) {
            commands.entity(e).despawn();
        }
    } else {
        *opened_this_frame = true;
        if keys.just_pressed(KeyCode::KeyC) {
            spawn_credits(&mut commands);
        }
    }
}
