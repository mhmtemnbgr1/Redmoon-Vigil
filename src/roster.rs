//! Kahraman kilitleri ve ana menüdeki Kahramanlar ekranı.
//!
//! - Koşullar `heroes::Unlock` içinde; ilerleme kayıttan okunur, bir koşuda bitirmek gerekmez.
//! - Kilitli kahramanın yalnız gölgesi görünür; altında nasıl açılacağı ve ne kadar kaldığı yazar.
//! - Yeni açılan kahraman koşu sırasında (boss ile açıldıysa) ve bitiş ekranında duyurulur.

use crate::GameState;
use crate::heroes::HEROES;
use crate::input::{Action, Inputs};
use crate::save::SaveData;
use crate::ui::{EDGE, GOLD, PANEL, PANEL_LOCKED};
use bevy::prelude::*;

const GREY: Color = Color::srgb(0.76, 0.73, 0.80);
const GREEN: Color = Color::srgb(0.6, 1.0, 0.6);
/// Kilitli kahramanın gölgesi
pub const SHADOW: Color = Color::srgb(0.34, 0.31, 0.46);

/// Bir boss yenildi (konuk, ara ya da bölüm sonu)
#[derive(Message)]
pub struct BossDown;

pub struct RosterPlugin;

impl Plugin for RosterPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<BossDown>()
            .add_systems(Last, count_bosses)
            .add_systems(OnEnter(GameState::Heroes), open)
            .add_systems(Update, leave.run_if(in_state(GameState::Heroes)));
    }
}

fn hero_line(hero: usize) -> String {
    let name = crate::lang::upper(crate::lang::tx(HEROES[hero].name));
    format!("{} {name}", crate::lang::t("YENİ KAHRAMAN:", "NEW HERO:"))
}

/// Yenilen bossları sayar; sayı bir kahramanı açtıysa hemen haber verir.
fn count_bosses(mut downs: MessageReader<BossDown>, mut save: ResMut<SaveData>, mut banner: MessageWriter<crate::hud::ShowBanner>) {
    let n = downs.read().count() as u32;
    if n == 0 {
        return;
    }
    let before = save.open_heroes();
    save.bosses += n;
    save.store();
    for hero in fresh(before, save.open_heroes()) {
        banner.write(crate::hud::ShowBanner(hero_line(hero), GOLD));
    }
}

fn fresh(before: u8, after: u8) -> impl Iterator<Item = usize> {
    (0..HEROES.len()).filter(move |i| after & !before & (1 << i) != 0)
}

/// Koşu bitince (kayıt işlendikten sonra) yeni açılan kahramanları bitiş ekranının başına yazar.
pub fn announce(mut save: ResMut<SaveData>, mut report: ResMut<crate::goals::Report>) {
    let open = save.open_heroes();
    let new: Vec<usize> = fresh(save.heroes_known, open).collect();
    if new.is_empty() {
        return;
    }
    save.heroes_known |= open;
    save.store();
    for hero in new.into_iter().rev() {
        report.0.insert(0, (hero_line(hero), 24.0, GOLD));
    }
}

fn leave(inputs: Res<Inputs>, mut next: ResMut<NextState<GameState>>) {
    if [Action::Back, Action::Pause, Action::Confirm].into_iter().any(|a| inputs.just(a)) {
        next.set(GameState::MainMenu);
    }
}

fn open(mut commands: Commands, save: Res<SaveData>, chars: Res<crate::chars::CharArt>, server: Res<AssetServer>) {
    let count = save.open_heroes().count_ones();
    commands
        .spawn((
            DespawnOnExit(GameState::Heroes),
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
            root.spawn((Text(crate::lang::t("KAHRAMANLAR", "HEROES").into()), TextFont::from_font_size(46.0), TextColor(GOLD)));
            root.spawn((
                Text(format!("{}: {count} / {}", crate::lang::t("Açık", "Unlocked"), HEROES.len())),
                TextFont::from_font_size(18.0),
                TextColor(GREY),
            ));
            root.spawn(Node { flex_direction: FlexDirection::Row, column_gap: Val::Px(12.0), ..default() }).with_children(|row| {
                for i in 0..HEROES.len() {
                    row.spawn((
                        Node {
                            width: Val::Px(234.0),
                            height: Val::Px(470.0),
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            row_gap: Val::Px(10.0),
                            padding: UiRect::all(Val::Px(12.0)),
                            border: UiRect::all(Val::Px(2.0)),
                            ..default()
                        },
                        BackgroundColor(if save.hero_unlocked(i) { PANEL } else { PANEL_LOCKED }),
                        BorderColor::all(if save.hero_unlocked(i) { GOLD } else { EDGE }),
                    ))
                    .with_children(|card| hero_card(card, i, &save, &chars));
                }
            });
            root.spawn((
                Text(crate::lang::t("Geri (Esc / B): ana menü", "Back (Esc / B): main menu").into()),
                TextFont::from_font_size(14.0),
                TextColor(GREY),
            ));
        });
}

fn hero_card(card: &mut bevy::ecs::hierarchy::ChildSpawnerCommands, i: usize, save: &SaveData, chars: &crate::chars::CharArt) {
    let hero = &HEROES[i];
    let open = save.hero_unlocked(i);
    let (portrait, size) = chars.hero(i).portrait();
    card.spawn((
        ImageNode { color: if open { Color::WHITE } else { SHADOW }, ..portrait },
        Node { width: Val::Px(120.0 * size.x / size.y), height: Val::Px(120.0), ..default() },
    ));
    let mut line = |text: String, size: f32, color: Color| {
        card.spawn((Text(text), TextFont::from_font_size(size), TextColor(color), TextLayout::justify(Justify::Center)));
    };
    let tale = crate::tales::tale(i);
    line(crate::lang::tx(hero.name).into(), 24.0, if open { Color::WHITE } else { GREY });
    line(format!("{}, {}", tale.name, crate::tales::pick(tale.tag)), 14.0, Color::srgb(0.85, 0.78, 1.0));
    line(hero.pool.iter().map(|w| w.name()).collect::<Vec<_>>().join("\n"), 14.0, GREY);
    if open {
        line(crate::lang::t("AÇIK", "UNLOCKED").into(), 18.0, GREEN);
    } else {
        lock_note(card, i, save);
    }
}

/// "KİLİTLİ", koşul ve ilerleme çubuğu: lobide de aynısı görünür
pub fn lock_note(parent: &mut bevy::ecs::hierarchy::ChildSpawnerCommands, hero: usize, save: &SaveData) {
    let (value, target) = HEROES[hero].unlock.progress(save);
    let mut line = |text: String, size: f32, color: Color| {
        parent.spawn((Text(text), TextFont::from_font_size(size), TextColor(color), TextLayout::justify(Justify::Center)));
    };
    line(crate::lang::t("KİLİTLİ", "LOCKED").into(), 18.0, Color::srgb(1.0, 0.45, 0.4));
    line(HEROES[hero].unlock.text(), 15.0, GOLD);
    parent
        .spawn((
            Node { width: Val::Px(170.0), height: Val::Px(14.0), border: UiRect::all(Val::Px(2.0)), flex_shrink: 0.0, ..default() },
            BackgroundColor(Color::srgb(0.06, 0.04, 0.1)),
            BorderColor::all(EDGE),
        ))
        .with_children(|bar| {
            bar.spawn((
                Node { width: Val::Percent(100.0 * value as f32 / target as f32), height: Val::Percent(100.0), ..default() },
                BackgroundColor(GOLD),
            ));
        });
    parent.spawn((Text(format!("{value} / {target}")), TextFont::from_font_size(15.0), TextColor(Color::WHITE)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn oyun_avci_ve_buyucuyle_baslar_digerleri_sonradan_acilir() {
        let mut save = SaveData::default();
        assert_eq!(save.open_heroes(), 0b00011);
        save.bosses = 4;
        assert!(!save.hero_unlocked(4));
        save.bosses = 5;
        assert_eq!(save.open_heroes(), 0b10011);
        save.cleared = 1;
        assert_eq!(save.open_heroes(), 0b10111);
        save.cleared = 2;
        assert_eq!(save.open_heroes(), 0b11111);
    }

    #[test]
    fn yeni_kahraman_bir_kez_duyurulur() {
        let mut app = App::new();
        app.insert_resource(SaveData { cleared: 1, no_store: true, ..default() })
            .init_resource::<crate::goals::Report>()
            .add_systems(Update, announce);
        app.update();
        assert_eq!(app.world().resource::<crate::goals::Report>().0.len(), 1);
        app.update();
        assert_eq!(app.world().resource::<crate::goals::Report>().0.len(), 1);
    }
}
