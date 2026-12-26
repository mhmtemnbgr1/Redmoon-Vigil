//! Güçlendirmeler (Vampire Survivors'taki "PowerUps" sistemi).
//!
//! Koşularda toplanan altınla ana menüdeki dükkândan kalıcı güçlendirme alınır.
//! Değerler ve fiyat formülü Vampire Survivors topluluk wiki'sindeki PowerUp sayfasından:
//!
//!   fiyat = başlangıç × (1 + bu güçlendirmeden alınmış kademe)
//!         + ⌊20 × 1.1^(toplam alınmış kademe + 1)⌋     (hiç alım yoksa bu ek ücret 0)
//!
//! Yani her alım, diğer bütün güçlendirmeleri de biraz pahalandırır. "Hepsini iade et"
//! harcanan altının tamamını geri verir ve fiyatlar sıfırlanır.
//!
//! Kontroller: ok tuşları seçer, Enter/Space alır (fareyle seçili kutuya tekrar tıklamak da alır),
//! R hepsini iade eder, Esc ana menüye döner.

use crate::GameState;
use crate::input::{Action, Inputs};
use crate::player::Stats;
use crate::save::SaveData;
use crate::sfx::{PlaySfx, Sfx};
use crate::sprites::{Art, Cell};
use crate::weapons::EVOLUTIONS;
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;

#[derive(Clone, Copy)]
pub enum Effect {
    Might,
    Armor,
    MaxHealth,
    Recovery,
    Cooldown,
    Area,
    Speed,
    Duration,
    Amount,
    MoveSpeed,
    Magnet,
    Luck,
    Growth,
    Greed,
    Curse,
    Revival,
    Omni,
    Charm,
    Defang,
    Reroll,
    Skip,
    Banish,
    Preserve,
}

pub struct PowerUp {
    /// Kayıt dosyasındaki kimlik (değiştirilmemeli)
    pub id: &'static str,
    pub name: &'static str,
    /// Kademe başına etki
    pub desc: &'static str,
    pub effect: Effect,
    pub max_rank: u8,
    pub initial_cost: u32,
    pub icon: Cell,
}

const fn pu(id: &'static str, name: &'static str, desc: &'static str, effect: Effect, max_rank: u8, initial_cost: u32, icon: Cell) -> PowerUp {
    PowerUp { id, name, desc, effect, max_rank, initial_cost, icon }
}

const fn ic(sheet: &'static str, col: u32, row: u32) -> Cell {
    Cell::still(sheet, col, row)
}

/// Vampire Survivors wiki değerleri (fiyat, kademe, etki).
pub const POWERUPS: [PowerUp; 23] = [
    pu("might", "Güç", "+%5 hasar", Effect::Might, 5, 200, ic("Items/Ring", 2, 0)),
    pu("armor", "Zırh", "Gelen hasar -1", Effect::Armor, 3, 600, ic("Items/Armor", 0, 0)),
    pu("maxhp", "Maks. Can", "+%10 maksimum can", Effect::MaxHealth, 3, 200, ic("Items/Flesh", 6, 0)),
    pu("recovery", "İyileşme", "+0.1 can/sn", Effect::Recovery, 5, 200, ic("Items/Potion", 0, 0)),
    pu("cooldown", "Bekleme", "Silahlar %2.5 daha hızlı", Effect::Cooldown, 2, 900, ic("Items/Scroll", 3, 0)),
    pu("area", "Alan", "+%5 saldırı alanı", Effect::Area, 2, 300, ic("Items/Book", 6, 0)),
    pu("speed", "Mermi Hızı", "Mermiler %10 daha hızlı", Effect::Speed, 2, 300, ic("Items/Ammo", 0, 1)),
    pu("duration", "Süre", "Silah etkileri %15 daha uzun", Effect::Duration, 2, 300, ic("Items/Light", 3, 0)),
    pu("amount", "Miktar", "Tüm silahlara +1 mermi", Effect::Amount, 1, 5000, ic("Items/Ammo", 0, 0)),
    pu("movespeed", "Hareket Hızı", "+%5 hareket hızı", Effect::MoveSpeed, 2, 600, ic("Items/Boot", 3, 0)),
    pu("magnet", "Mıknatıs", "+%25 toplama yarıçapı", Effect::Magnet, 2, 300, ic("Items/Rock", 0, 0)),
    pu("luck", "Şans", "+%10 şans (4. seçenek ihtimali)", Effect::Luck, 3, 600, ic("Items/Amulet", 5, 0)),
    pu("growth", "Gelişim", "+%3 tecrübe", Effect::Growth, 5, 900, ic("Items/Book", 1, 0)),
    pu("greed", "Açgözlülük", "+%10 altın", Effect::Greed, 5, 200, ic("Items/Money", 0, 1)),
    pu("curse", "Lanet", "Düşmanlar %10 güçlü ve kalabalık, ama +%10 altın", Effect::Curse, 5, 1666, ic("Items/Hat", 2, 0)),
    pu("revival", "Diriliş", "Ölünce bir kez %50 canla dirilirsin", Effect::Revival, 1, 10000, ic("Items/Amulet", 6, 0)),
    pu("omni", "Her Şey", "+%2 hasar, alan, süre ve mermi hızı", Effect::Omni, 5, 1000, ic("Items/Ring", 4, 0)),
    pu("charm", "Cazibe", "+20 düşman (daha çok tecrübe)", Effect::Charm, 5, 10000, ic("Items/Music", 0, 1)),
    pu("defang", "Dişsizleştir", "Düşmanın %3 ihtimalle zararsız doğması", Effect::Defang, 5, 10, ic("Items/Glove", 3, 0)),
    pu("reroll", "Yenile", "+2 seçenek yenileme hakkı (R)", Effect::Reroll, 5, 1000, ic("Items/Scroll", 0, 0)),
    pu("skip", "Atla", "+2 seçim atlama hakkı (S, tecrübe verir)", Effect::Skip, 5, 100, ic("Items/Boot", 1, 0)),
    pu("banish", "Yasakla", "+2 yasaklama hakkı (B + 1-4)", Effect::Banish, 5, 100, ic("Items/Rock", 1, 0)),
    pu("preserve", "Koru", "%10 ihtimalle yenile/atla/yasakla harcanmaz", Effect::Preserve, 5, 500, ic("Items/Key", 0, 0)),
];

impl Effect {
    fn apply(self, s: &mut Stats, rank: u8) {
        let r = rank as f32;
        let n = rank as u32;
        match self {
            Effect::Might => s.might += 0.05 * r,
            Effect::Armor => s.armor += r,
            // Can ve mıknatıs bonusu VS'deki gibi çarpımsal birikir (3 kademe can = +%33.1)
            Effect::MaxHealth => s.max_hp *= 1.1f32.powi(rank as i32),
            Effect::Recovery => s.recovery += 0.1 * r,
            Effect::Cooldown => s.cooldown += 0.025 * r,
            Effect::Area => s.area += 0.05 * r,
            Effect::Speed => s.speed += 0.10 * r,
            Effect::Duration => s.duration += 0.15 * r,
            Effect::Amount => s.amount += n,
            Effect::MoveSpeed => s.move_speed += 0.05 * r,
            Effect::Magnet => s.magnet = (1.0 + s.magnet) * 1.25f32.powi(rank as i32) - 1.0,
            Effect::Luck => s.luck += 0.10 * r,
            Effect::Growth => s.growth += 0.03 * r,
            Effect::Greed => s.greed += 0.10 * r,
            Effect::Curse => {
                // Risk/ödül: düşmanlar güçlenir ama altın kazancı da artar
                s.curse += 0.10 * r;
                s.greed += 0.10 * r;
            }
            Effect::Revival => s.revival += n,
            Effect::Omni => {
                s.might += 0.02 * r;
                s.area += 0.02 * r;
                s.duration += 0.02 * r;
                s.speed += 0.02 * r;
            }
            Effect::Charm => s.charm += 20 * n,
            Effect::Defang => s.defang += 0.03 * r,
            Effect::Reroll => s.rerolls += 2 * n,
            Effect::Skip => s.skips += 2 * n,
            Effect::Banish => s.banishes += 2 * n,
            Effect::Preserve => s.preserve += 0.10 * r,
        }
    }
}

fn rank(save: &SaveData, p: &PowerUp) -> u8 {
    save.rank(p.id).min(p.max_rank)
}

/// Fiyat ölçeği: VS fiyatlarının aynısı. %60'ken savaş güçlendirmelerinin hepsi ~9 koşuda alınıyordu
const PRICE_SCALE: f32 = 1.0;

fn total_bought(save: &SaveData) -> u32 {
    POWERUPS.iter().map(|p| rank(save, p) as u32).sum()
}

/// Bir sonraki kademenin fiyatı (VS formülü)
pub fn price(save: &SaveData, p: &PowerUp) -> u32 {
    let total = total_bought(save);
    let initial = ((p.initial_cost as f32 * PRICE_SCALE).round() as u32).max(5);
    let base = initial * (1 + rank(save, p) as u32);
    let fee = if total == 0 { 0 } else { (20.0 * 1.1f64.powi(total as i32 + 1)).floor() as u32 };
    base + fee
}

/// Alınmış güçlendirmeleri statlara uygular.
pub fn apply_powerups(save: &SaveData, stats: &mut Stats) {
    for p in &POWERUPS {
        let r = rank(save, p);
        if r > 0 {
            p.effect.apply(stats, r);
        }
    }
}

// ---------- Dükkân ekranı ----------

const COLS: usize = 6;
const GOLD: Color = Color::srgb(1.0, 0.85, 0.3);
const GREY: Color = Color::srgb(0.76, 0.73, 0.80);
const TILE_BG: Color = crate::ui::PANEL;
const TILE_MAX: Color = Color::srgb(0.12, 0.2, 0.14);

#[derive(Resource, Default)]
struct Cursor(usize);

/// Ekran yeniden çizilmeli mi
#[derive(Resource, Default)]
struct Dirty(bool);

#[derive(Component)]
struct ShopUi;

#[derive(Component)]
struct Tile(usize);

pub struct SkillsPlugin;

impl Plugin for SkillsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Cursor>()
            .init_resource::<Dirty>()
            .add_systems(OnEnter(GameState::SkillTree), |mut d: ResMut<Dirty>| d.0 = true)
            .add_systems(
                Update,
                (input, draw.run_if(|d: Res<Dirty>| d.0)).chain().run_if(in_state(GameState::SkillTree)),
            );
    }
}

fn draw(
    mut commands: Commands,
    save: Res<SaveData>,
    cursor: Res<Cursor>,
    server: Res<AssetServer>,
    mut dirty: ResMut<Dirty>,
    old: Query<Entity, With<ShopUi>>,
) {
    dirty.0 = false;
    for e in &old {
        commands.entity(e).despawn();
    }
    let sel = &POWERUPS[cursor.0];
    let refund = save.spent;

    commands
        .spawn((
            ShopUi,
            DespawnOnExit(GameState::SkillTree),
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(8.0),
                ..default()
            },
            crate::ui::backdrop(&server),
            GlobalZIndex(10),
        ))
        .with_children(|root| {
            // Üst boşluk (kök düğüme `padding` verilirse arka plan resmi de içeri çekiliyor)
            root.spawn(Node { height: Val::Px(2.0), ..default() });
            root.spawn((Text(crate::lang::t("GÜÇLENDİRMELER", "POWER-UPS").into()), TextFont::from_font_size(40.0), TextColor(GOLD)));
            root.spawn((Text(format!("{}: {}", crate::lang::t("Altın", "Gold"), save.gold)), TextFont::from_font_size(22.0), TextColor(GOLD)));

            root.spawn(Node { flex_direction: FlexDirection::Row, column_gap: Val::Px(24.0), ..default() })
                .with_children(|row| {
                    // Sol: ızgara
                    row.spawn(Node {
                        display: Display::Grid,
                        grid_template_columns: RepeatedGridTrack::px(COLS as u16, 104.0),
                        row_gap: Val::Px(8.0),
                        column_gap: Val::Px(8.0),
                        ..default()
                    })
                    .with_children(|grid| {
                        for (i, p) in POWERUPS.iter().enumerate() {
                            tile(grid, &save, &server, i, p, i == cursor.0);
                        }
                    });
                    // Sağ: seçili güçlendirmenin ayrıntısı
                    detail(row, &save, &server, sel);
                });

            root.spawn((
                Text(crate::lang::t("SİLAH EVRİMLERİ (elitin sandığını açınca)", "WEAPON EVOLUTIONS (open an elite's chest)").into()),
                TextFont::from_font_size(13.0),
                TextColor(GREY),
            ));
            // Her kahramanın tarifleri kendi sütununda
            root.spawn(Node { flex_direction: FlexDirection::Row, column_gap: Val::Px(24.0), ..default() }).with_children(|cols| {
                for hero in &crate::heroes::HEROES {
                    let recipes = EVOLUTIONS
                        .iter()
                        .filter(|e| hero.pool.contains(&e.weapon))
                        .map(|e| format!("{} + {}\n= {}", e.weapon.name(), e.passive.name(), crate::lang::tx(e.name)))
                        .collect::<Vec<_>>()
                        .join("\n");
                    cols.spawn((
                        Text(format!("{}\n{recipes}", crate::lang::tx(hero.name).to_uppercase())),
                        TextFont::from_font_size(11.0),
                        TextColor(GREY),
                        TextLayout::justify(Justify::Center),
                    ));
                }
            });
            root.spawn((
                Text(format!(
                    "Yön: seç   Onay: satın al   Yenile (R / Y): hepsini iade et ({refund} altın)   Geri: çık"
                )),
                TextFont::from_font_size(14.0),
                TextColor(GREY),
            ));
        });
}

/// Kademe göstergesi: dolu/boş küçük kutular
fn pips(parent: &mut ChildSpawnerCommands, rank: u8, max: u8, full: Color) {
    parent
        .spawn(Node { flex_direction: FlexDirection::Row, column_gap: Val::Px(3.0), ..default() })
        .with_children(|r| {
            for i in 0..max {
                r.spawn((
                    Node { width: Val::Px(8.0), height: Val::Px(8.0), ..default() },
                    BackgroundColor(if i < rank { full } else { Color::srgb(0.3, 0.28, 0.36) }),
                ));
            }
        });
}

fn tile(grid: &mut ChildSpawnerCommands, save: &SaveData, server: &AssetServer, i: usize, p: &PowerUp, selected: bool) {
    let r = rank(save, p);
    let maxed = r >= p.max_rank;
    grid.spawn((
        Tile(i),
        Interaction::default(),
        Node {
            width: Val::Px(104.0),
            height: Val::Px(86.0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            row_gap: Val::Px(2.0),
            border: UiRect::all(Val::Px(2.0)),
            ..default()
        },
        BackgroundColor(if maxed { TILE_MAX } else { TILE_BG }),
        BorderColor::all(if selected { GOLD } else { Color::srgb(0.25, 0.22, 0.32) }),
    ))
    .with_children(|t| {
        t.spawn((Art::load(p.icon, server).ui(), Node { width: Val::Px(40.0), height: Val::Px(40.0), ..default() }));
        t.spawn((Text(crate::lang::tx(p.name).into()), TextFont::from_font_size(12.0), TextColor(Color::WHITE)));
        pips(t, r, p.max_rank, if maxed { Color::srgb(0.5, 1.0, 0.5) } else { GOLD });
    });
}

fn detail(row: &mut ChildSpawnerCommands, save: &SaveData, server: &AssetServer, p: &PowerUp) {
    let r = rank(save, p);
    let maxed = r >= p.max_rank;
    let cost = price(save, p);
    let (status, color) = if maxed {
        (crate::lang::t("MAKSİMUM", "MAXED").to_string(), Color::srgb(0.5, 1.0, 0.5))
    } else if save.gold >= cost {
        (if crate::lang::en() { format!("Price: {cost} gold\nConfirm: buy") } else { format!("Fiyat: {cost} altın\nOnay: satın al") }, GOLD)
    } else {
        (if crate::lang::en() { format!("Price: {cost} gold\n(not enough gold)") } else { format!("Fiyat: {cost} altın\n(altının yetmiyor)") }, Color::srgb(0.9, 0.4, 0.4))
    };
    row.spawn((
        Node {
            width: Val::Px(320.0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            padding: UiRect::all(Val::Px(16.0)),
            row_gap: Val::Px(10.0),
            ..default()
        },
        BackgroundColor(Color::srgb(0.1, 0.09, 0.15)),
    ))
    .with_children(|d| {
        d.spawn((Art::load(p.icon, server).ui(), Node { width: Val::Px(96.0), height: Val::Px(96.0), ..default() }));
        d.spawn((Text(crate::lang::tx(p.name).to_uppercase()), TextFont::from_font_size(26.0), TextColor(GOLD)));
        d.spawn((Text(format!("{} {r} / {}", crate::lang::t("Kademe", "Rank"), p.max_rank)), TextFont::from_font_size(16.0), TextColor(Color::WHITE)));
        d.spawn((
            Text(format!("{}: {}", crate::lang::t("Her kademe", "Each rank"), crate::lang::tx(p.desc))),
            TextFont::from_font_size(15.0),
            TextColor(GREY),
            TextLayout::justify(Justify::Center),
        ));
        d.spawn((Text(status), TextFont::from_font_size(18.0), TextColor(color), TextLayout::justify(Justify::Center)));
    });
}

#[allow(clippy::too_many_arguments)]
fn input(
    inputs: Res<Inputs>,
    tiles: Query<(&Interaction, &Tile), Changed<Interaction>>,
    mut cursor: ResMut<Cursor>,
    mut save: ResMut<SaveData>,
    mut next: ResMut<NextState<GameState>>,
    mut sfx: MessageWriter<PlaySfx>,
    mut dirty: ResMut<Dirty>,
) {
    if inputs.just(Action::Back) {
        next.set(GameState::MainMenu);
        return;
    }
    let n = POWERUPS.len();
    let mut buy = inputs.just(Action::Confirm);
    let before = cursor.0;

    for (i, t) in &tiles {
        if *i == Interaction::Pressed {
            // Seçili kutuya tekrar tıklamak satın alır
            if cursor.0 == t.0 {
                buy = true;
            }
            cursor.0 = t.0;
        }
    }
    if inputs.just(Action::Left) && cursor.0 > 0 {
        cursor.0 -= 1;
    }
    if inputs.just(Action::Right) && cursor.0 + 1 < n {
        cursor.0 += 1;
    }
    if inputs.just(Action::Up) && cursor.0 >= COLS {
        cursor.0 -= COLS;
    }
    if inputs.just(Action::Down) && cursor.0 + COLS < n {
        cursor.0 += COLS;
    }
    let mut changed = cursor.0 != before;

    if buy {
        let p = &POWERUPS[cursor.0];
        let r = rank(&save, p);
        let cost = price(&save, p);
        if r < p.max_rank && save.gold >= cost {
            save.gold -= cost;
            save.spent += cost;
            save.skills.insert(p.id.to_string(), r + 1);
            save.store();
            sfx.write(PlaySfx(Sfx::Chest));
            changed = true;
        }
    }

    // Yenile tuşu (R / Y): hepsini iade et
    if inputs.just(Action::Reroll) && (save.spent > 0 || !save.skills.is_empty()) {
        save.gold += save.spent;
        save.spent = 0;
        save.skills.clear();
        save.store();
        changed = true;
    }

    if changed {
        dirty.0 = true;
    }
}
