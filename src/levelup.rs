//! Seviye atlama ekranı (rapor bölüm 10.3): 3 seçenek (Şans ile 4), ağırlıklı rastgele.
//!
//! Vampire Survivors'taki gibi:
//! - Yukarı/aşağı + Onay, 1-4 ya da fare: seç
//! - Yenile: seçenekleri yenile (Yenile hakkı)
//! - Atla: bu seçimi atla, biraz tecrübe al (Atla hakkı)
//! - Yasakla, sonra bir seçenek: o eşyayı bu koşu boyunca havuzdan çıkar (Yasakla hakkı)
//! Koru güçlendirmesi bu hakların bazen harcanmamasını sağlar.
//!
//! Ortak oyunda herkesin seviyesi kendinedir: sadece seviye atlayan oyuncular sırayla seçer
//! ve sadece sırası gelen oyuncunun aygıtı kabul edilir.

use crate::icons;
use crate::input::{Action, Device, Frame, Inputs};
use crate::items::{Inventory, MAX_PASSIVES, MAX_WEAPONS, PassiveKind, WeaponSlot, links_of, owns};
use crate::pickups::Progress;
use crate::player::{Downed, Health, HeroBase, PLAYER_COLORS, Player, PlayerState, Stats};
use crate::rng::Rng;
use crate::sfx::{PlaySfx, Sfx};
use crate::sprites::Art;
use crate::testmode::TestMode;
use crate::weapons::{WEAPON_MAX_LEVEL, WeaponKind};
use crate::GameState;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;

#[derive(Clone, Copy)]
enum Choice {
    NewWeapon(WeaponKind),
    UpWeapon(usize),
    /// 4. seviyeye çıkarken iki daldan biri (silah sırası, dal)
    Branch(usize, u8),
    NewPassive(PassiveKind),
    UpPassive(usize),
    /// Her şey maksimumsa
    Heal,
}

/// Yasaklanabilir eşya
#[derive(Clone, Copy, PartialEq, Eq)]
enum Ban {
    Weapon(WeaponKind),
    Passive(PassiveKind),
}

/// Bu koşuda oyuncu başına yasaklanan eşyalar
#[derive(Resource, Default)]
struct Banished(HashMap<Entity, Vec<Ban>>);

/// Ekranın anlık durumu
#[derive(Resource, Default)]
struct Screen {
    /// Sırası gelen oyuncular (önde olan seçiyor)
    queue: Vec<Entity>,
    offer: Vec<Choice>,
    focus: usize,
    banish_mode: bool,
    /// Ekran yeniden çizilmeli mi
    dirty: bool,
}

#[derive(Component)]
struct LevelUpUi;

#[derive(Component)]
struct OptionButton(usize);

const CARD: Color = Color::srgb(0.16, 0.13, 0.22);
const CARD_FOCUS: Color = Color::srgb(0.32, 0.25, 0.46);
const CARD_BAN: Color = Color::srgb(0.35, 0.1, 0.12);
const CARD_BAN_FOCUS: Color = Color::srgb(0.55, 0.15, 0.18);
const GOLD: Color = Color::srgb(1.0, 0.85, 0.3);
const GREY: Color = Color::srgb(0.7, 0.7, 0.75);

pub struct LevelUpPlugin;

impl Plugin for LevelUpPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Screen>()
            .init_resource::<Banished>()
            .add_systems(OnEnter(GameState::Starting), |mut b: ResMut<Banished>| b.0.clear())
            .add_systems(OnEnter(GameState::LevelUp), enter)
            .add_systems(OnExit(GameState::LevelUp), |mut c: Commands, ui: Query<Entity, With<LevelUpUi>>| {
                for e in &ui {
                    c.entity(e).despawn();
                }
            })
            .add_systems(Update, (pick, draw).chain().run_if(in_state(GameState::LevelUp)));
    }
}

fn ban_of(c: Choice, inv: &Inventory) -> Option<Ban> {
    match c {
        Choice::NewWeapon(k) => Some(Ban::Weapon(k)),
        Choice::UpWeapon(i) | Choice::Branch(i, _) => Some(Ban::Weapon(inv.weapons[i].kind)),
        Choice::NewPassive(k) => Some(Ban::Passive(k)),
        Choice::UpPassive(i) => Some(Ban::Passive(inv.passives[i].0)),
        Choice::Heal => None,
    }
}

fn build_offer(inv: &Inventory, stats: &Stats, banned: &[Ban], rng: &mut Rng) -> Vec<Choice> {
    // (seçenek, ağırlık) — sahip olunanların yükseltmesi biraz daha olası
    let mut pool: Vec<(Choice, f32)> = Vec::new();
    for (i, w) in inv.weapons.iter().enumerate() {
        if w.level < WEAPON_MAX_LEVEL {
            pool.push((Choice::UpWeapon(i), 1.5));
        }
    }
    // Yeni silah yalnızca kahramanın kendi havuzundan
    if inv.weapons.len() < MAX_WEAPONS {
        for &k in inv.pool {
            if inv.weapon_level(k).is_none() {
                pool.push((Choice::NewWeapon(k), 1.0));
            }
        }
    }
    for (i, (k, lvl)) in inv.passives.iter().enumerate() {
        if *lvl < k.max_level() {
            pool.push((Choice::UpPassive(i), 1.2));
        }
    }
    if inv.passives.len() < MAX_PASSIVES {
        for &k in inv.passive_pool {
            if !inv.passives.iter().any(|(p, _)| *p == k) {
                pool.push((Choice::NewPassive(k), 0.8));
            }
        }
    }
    pool.retain(|(c, _)| ban_of(*c, inv).is_none_or(|b| !banned.contains(&b)));

    let n = if rng.f32() < stats.luck { 4 } else { 3 };
    let mut out = Vec::new();
    while out.len() < n && !pool.is_empty() {
        let total: f32 = pool.iter().map(|(_, w)| w).sum();
        let mut r = rng.f32() * total;
        let mut idx = pool.len() - 1;
        for (i, (_, w)) in pool.iter().enumerate() {
            if r < *w {
                idx = i;
                break;
            }
            r -= w;
        }
        match pool.swap_remove(idx).0 {
            // Dal seçimi iki kart birden gelir: biri alınınca öbürü kapanır
            Choice::UpWeapon(i) if needs_branch(&inv.weapons[i]) => {
                if out.len() + 2 <= 4 {
                    out.extend([Choice::Branch(i, 1), Choice::Branch(i, 2)]);
                }
            }
            choice => out.push(choice),
        }
    }
    if out.is_empty() {
        out.push(Choice::Heal);
    }
    out
}

/// Bu yükseltme silahı dal seçilecek seviyeye mi çıkarıyor
fn needs_branch(w: &WeaponSlot) -> bool {
    w.branch == 0 && w.level + 1 >= crate::branches::BRANCH_LEVEL
}

/// Bir pasifin uyum/çatışma satırları: (metin, renk). Eşi sende varsa vurgulanır.
fn link_lines(k: PassiveKind, inv: &Inventory) -> Vec<(String, Color)> {
    links_of(k)
        // Yalnız bu kahramanın ağacındaki eşler
        .filter(|l| inv.passive_pool.contains(&l.other(k)))
        .map(|l| {
            let other = l.other(k);
            let have = owns(inv, other);
            let tag = if l.synergy { crate::lang::t("UYUM", "SYNERGY") } else { crate::lang::t("ÇATIŞMA", "CONFLICT") };
            let mark = if have { crate::lang::t("  (sende var!)", "  (you have it!)") } else { "" };
            let color = match (l.synergy, have) {
                (true, true) => Color::srgb(0.4, 1.0, 0.5),
                (true, false) => Color::srgb(0.35, 0.65, 0.4),
                (false, true) => Color::srgb(1.0, 0.4, 0.4),
                (false, false) => Color::srgb(0.65, 0.35, 0.35),
            };
            (if crate::lang::en() { format!("{tag} {}: with {} {}{mark}", crate::lang::tx(l.name), other.name(), crate::lang::tx(l.desc)) } else { format!("{tag} {}: {} ile {}{mark}", l.name, other.name(), l.desc) }, color)
        })
        .collect()
}

/// Seçeneğin uyum/çatışma satırları (pasif değilse boş)
fn choice_links(c: Choice, inv: &Inventory) -> Vec<(String, Color)> {
    match c {
        Choice::NewPassive(k) => link_lines(k, inv),
        Choice::UpPassive(i) => link_lines(inv.passives[i].0, inv),
        _ => Vec::new(),
    }
}

/// Seçeneğin evrim tarifi satırları: hangi silah + pasif neye dönüşür (sende varsa altın renk)
fn evo_lines(c: Choice, inv: &Inventory) -> Vec<(String, Color)> {
    use crate::weapons::EVOLUTIONS;
    let mut out = Vec::new();
    let line = |w: WeaponKind, p: PassiveKind, name: &'static str, have: bool| {
        let mark = if have { crate::lang::t("  (eşi sende var!)", "  (you have the pair!)") } else { "" };
        let text = if crate::lang::en() {
            format!("EVOLUTION: {} lv {} + {} -> {} (open a chest){mark}", w.name(), WEAPON_MAX_LEVEL, p.name(), crate::lang::tx(name))
        } else {
            format!("EVRİM: {} {}. seviye + {} -> {} (sandık aç){mark}", w.name(), WEAPON_MAX_LEVEL, p.name(), name)
        };
        (text, if have { GOLD } else { Color::srgb(0.75, 0.65, 0.4) })
    };
    let weapon = match c {
        Choice::NewWeapon(k) => Some(k),
        Choice::UpWeapon(i) => Some(inv.weapons[i].kind),
        _ => None,
    };
    if let Some(k) = weapon {
        for e in EVOLUTIONS.iter().filter(|e| e.weapon == k) {
            out.push(line(k, e.passive, e.name, owns(inv, e.passive)));
        }
    }
    let passive = match c {
        Choice::NewPassive(k) => Some(k),
        Choice::UpPassive(i) => Some(inv.passives[i].0),
        _ => None,
    };
    if let Some(k) = passive {
        // Yalnızca bu kahramanın alabileceği silahlar
        for e in EVOLUTIONS.iter().filter(|e| e.passive == k && inv.pool.contains(&e.weapon)) {
            out.push(line(e.weapon, k, e.name, inv.weapon_level(e.weapon).is_some()));
        }
    }
    out
}

/// (başlık, açıklama, ikon, yeni mi)
fn describe(c: Choice, inv: &Inventory) -> (String, String, crate::sprites::Cell, bool) {
    match c {
        Choice::NewWeapon(k) => (k.name().into(), k.desc().into(), icons::weapon(k), true),
        Choice::UpWeapon(i) => {
            let w = &inv.weapons[i];
            (format!("{}  {}{}/{}", w.kind.name(), crate::lang::t("Sv.", "Lv."), w.level + 1, WEAPON_MAX_LEVEL), w.kind.level_desc(w.level + 1), icons::weapon(w.kind), false)
        }
        Choice::Branch(i, b) => {
            let w = &inv.weapons[i];
            let (name, desc) = crate::branches::info(w.kind, b);
            (format!("{} — {name}  {}{}/{}", w.kind.name(), crate::lang::t("Sv.", "Lv."), w.level + 1, WEAPON_MAX_LEVEL), desc.into(), icons::weapon(w.kind), false)
        }
        Choice::NewPassive(k) => (k.name().into(), k.desc().into(), icons::passive(k), true),
        Choice::UpPassive(i) => {
            let (k, lvl) = inv.passives[i];
            (format!("{}  {}{}/{}", k.name(), crate::lang::t("Sv.", "Lv."), lvl + 1, k.max_level()), k.desc().into(), icons::passive(k), false)
        }
        Choice::Heal => (crate::lang::t("Şifalı İksir", "Healing Potion").into(), crate::lang::t("30 can yeniler", "Restores 30 HP").into(), icons::POTION, false),
    }
}

/// Günlük için seçenek adları
fn names(offer: &[Choice], inv: &Inventory) -> String {
    offer.iter().map(|c| describe(*c, inv).0).collect::<Vec<_>>().join(", ")
}

/// Yaşayan oyuncuları sıraya koyar ve öndekine seçenek hazırlar.
fn refill_and_offer(
    screen: &mut Screen,
    progress: &Progress,
    players: &Query<(Entity, &Player, &mut Inventory, &mut Stats, &HeroBase, &mut PlayerState, &mut Health), Without<Downed>>,
    banned: &Banished,
    rng: &mut Rng,
) {
    if screen.queue.is_empty() {
        // Bekleyen seviyesi olan yaşayan oyuncular, oyuncu sırasıyla
        let mut list: Vec<(u8, Entity)> =
            players.iter().filter(|(_, p, ..)| progress.get(p.id).pending > 0).map(|(e, p, ..)| (p.id, e)).collect();
        list.sort();
        screen.queue = list.into_iter().map(|(_, e)| e).collect();
    }
    screen.focus = 0;
    screen.banish_mode = false;
    screen.dirty = true;
    screen.offer.clear();
    if let Some(&who) = screen.queue.first() {
        if let Ok((_, _, inv, stats, ..)) = players.get(who) {
            let none = Vec::new();
            let b = banned.0.get(&who).unwrap_or(&none);
            screen.offer = build_offer(&inv, &stats, b, rng);
        }
    }
}

#[allow(clippy::type_complexity)]
fn enter(
    mut screen: ResMut<Screen>,
    players: Query<(Entity, &Player, &mut Inventory, &mut Stats, &HeroBase, &mut PlayerState, &mut Health), Without<Downed>>,
    banned: Res<Banished>,
    progress: Res<Progress>,
    mut rng: ResMut<Rng>,
    mut sfx: MessageWriter<PlaySfx>,
) {
    sfx.write(PlaySfx(Sfx::LevelUp));
    screen.queue.clear();
    refill_and_offer(&mut screen, &progress, &players, &banned, &mut rng);
}

/// Kalan haklar
struct Counts {
    rerolls: u32,
    skips: u32,
    banishes: u32,
}

fn counts(stats: &Stats, state: &PlayerState) -> Counts {
    Counts {
        rerolls: stats.rerolls.saturating_sub(state.rerolls_used),
        skips: stats.skips.saturating_sub(state.skips_used),
        banishes: stats.banishes.saturating_sub(state.banishes_used),
    }
}

/// Koru güçlendirmesi: bu kez hak harcanmasın mı?
fn preserved(stats: &Stats, rng: &mut Rng) -> bool {
    rng.f32() < stats.preserve
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn pick(
    inputs: Res<Inputs>,
    buttons: Query<(&Interaction, &OptionButton), Changed<Interaction>>,
    mut players: Query<(Entity, &Player, &mut Inventory, &mut Stats, &HeroBase, &mut PlayerState, &mut Health), Without<Downed>>,
    mut progress: ResMut<Progress>,
    mut screen: ResMut<Screen>,
    mut banned: ResMut<Banished>,
    mut rng: ResMut<Rng>,
    mut next: ResMut<NextState<GameState>>,
    test: Option<Res<TestMode>>,
    (mut log, clock): (ResMut<crate::playlog::PlayLog>, Res<crate::RunClock>),
) {
    let Some(&who) = screen.queue.first() else {
        next.set(GameState::Playing);
        return;
    };
    let Ok((_, player, ..)) = players.get(who) else {
        // Oyuncu artık yok (düştü): sıradakine geç
        screen.queue.remove(0);
        refill_after_pick(&mut screen, &mut progress, &players, &banned, &mut rng, &mut next);
        return;
    };
    // Sadece sırası gelen oyuncunun aygıtı (tek kişide klavye ve tüm kollar)
    let solo = players.iter().count() < 2;
    let f: Frame = if solo { inputs.any } else { inputs.device(player.device) };
    let keyboard_turn = solo || player.device == Device::Keyboard;

    let n = screen.offer.len().max(1);
    if f.just(Action::Up) {
        screen.focus = (screen.focus + n - 1) % n;
        screen.dirty = true;
    }
    if f.just(Action::Down) {
        screen.focus = (screen.focus + 1) % n;
        screen.dirty = true;
    }

    let player_id = player.id;
    let (_, _, inv, stats, _, state, _) = players.get(who).unwrap();
    let c = counts(&stats, &state);
    let mut chosen = if keyboard_turn { f.number.filter(|i| *i < 4) } else { None };
    if f.just(Action::Confirm) {
        chosen = Some(screen.focus);
    }
    for (i, b) in &buttons {
        if *i == Interaction::Pressed {
            chosen = Some(b.0);
        }
    }
    if test.is_some_and(|t| !t.hold_levelup) {
        // Denge botu makul bir oyuncu gibi seçer: silah yükselt, yeni silah al, yoksa ilk seçenek
        chosen = Some(if crate::bot::enabled() {
            let offer = &screen.offer;
            offer
                .iter()
                .position(|c| matches!(c, Choice::UpWeapon(_) | Choice::Branch(..)))
                .or_else(|| offer.iter().position(|c| matches!(c, Choice::NewWeapon(_))))
                .unwrap_or(0)
        } else {
            0
        });
    }
    let reroll = f.just(Action::Reroll) && c.rerolls > 0;
    let skip = f.just(Action::Skip) && c.skips > 0;
    let banish_toggle = f.just(Action::Banish) && (screen.banish_mode || c.banishes > 0);
    let _ = inv;

    let (_, _, mut inv, mut stats, base, mut state, mut hp) = players.get_mut(who).unwrap();

    if reroll {
        if !preserved(&stats, &mut rng) {
            state.rerolls_used += 1;
        }
        let none = Vec::new();
        log.note(clock.elapsed, format!("P{} yenile, geçilen: {}", player_id + 1, names(&screen.offer, &inv)));
        screen.offer = build_offer(&inv, &stats, banned.0.get(&who).unwrap_or(&none), &mut rng);
        screen.focus = 0;
        screen.banish_mode = false;
        screen.dirty = true;
        return;
    }
    if banish_toggle {
        screen.banish_mode = !screen.banish_mode;
        screen.dirty = true;
        return;
    }

    if skip {
        // Atla: seçim yapmadan geç, bir sonraki seviyenin %10'u kadar tecrübe al
        if !preserved(&stats, &mut rng) {
            state.skips_used += 1;
        }
        log.note(clock.elapsed, format!("P{} atla, geçilen: {}", player_id + 1, names(&screen.offer, &inv)));
        let lv = progress.get_mut(player_id);
        lv.xp += lv.next / 10;
    } else {
        let Some(idx) = chosen else { return };
        let Some(&choice) = screen.offer.get(idx) else { return };

        // Yasaklama modunda seçilen eşya havuzdan çıkar, seçenekler yenilenir (seçim hakkı gitmez)
        if screen.banish_mode {
            if let Some(b) = ban_of(choice, &inv) {
                banned.0.entry(who).or_default().push(b);
                if !preserved(&stats, &mut rng) {
                    state.banishes_used += 1;
                }
            }
            let list = banned.0.get(&who).cloned().unwrap_or_default();
            screen.offer = build_offer(&inv, &stats, &list, &mut rng);
            screen.focus = 0;
            screen.banish_mode = false;
            screen.dirty = true;
            return;
        }

        let level = progress.get(player_id);
        let level = (level.level + 1).saturating_sub(level.pending).max(1);
        if matches!(choice, Choice::Heal) {
            log.note(clock.elapsed, format!("P{} sv={level} AĞAÇ DOLDU", player_id + 1));
        } else {
            let mut others = screen.offer.clone();
            others.remove(idx);
            log.note(clock.elapsed, format!("P{} sv={level} seçti: {}  |  bıraktı: {}", player_id + 1, names(&[choice], &inv), names(&others, &inv)));
        }

        match choice {
            Choice::NewWeapon(k) => inv.weapons.push(WeaponSlot { kind: k, level: 1, timer: 0.2, evolved: false, mark: crate::items::Mark::None, branch: 0 }),
            Choice::UpWeapon(i) => inv.weapons[i].level += 1,
            Choice::Branch(i, b) => {
                inv.weapons[i].level += 1;
                inv.weapons[i].branch = b;
            }
            Choice::NewPassive(k) => inv.passives.push((k, 1)),
            Choice::UpPassive(i) => inv.passives[i].1 += 1,
            Choice::Heal => hp.cur = (hp.cur + 30.0).min(hp.max),
        }

        // Statları yeniden hesapla; max can arttıysa farkı mevcut cana ekle
        let new_stats = inv.stats_at(&base.0, progress.get(player_id).level);
        let diff = new_stats.max_hp - hp.max;
        hp.max = new_stats.max_hp;
        if diff > 0.0 {
            hp.cur += diff;
        }
        *stats = new_stats;
    }

    let lv = progress.get_mut(player_id);
    lv.pending = lv.pending.saturating_sub(1);
    screen.queue.remove(0);
    refill_after_pick(&mut screen, &mut progress, &players, &banned, &mut rng, &mut next);
}

/// Bir oyuncu seçimini yaptıktan sonra: sıradaki oyuncu, ya da sıradaki seviye, ya da oyuna dönüş.
#[allow(clippy::type_complexity)]
fn refill_after_pick(
    screen: &mut Screen,
    progress: &mut Progress,
    players: &Query<(Entity, &Player, &mut Inventory, &mut Stats, &HeroBase, &mut PlayerState, &mut Health), Without<Downed>>,
    banned: &Banished,
    rng: &mut Rng,
    next: &mut NextState<GameState>,
) {
    if screen.queue.is_empty() {
        let waiting = players.iter().any(|(_, p, ..)| progress.get(p.id).pending > 0);
        if !waiting {
            next.set(GameState::Playing);
            return;
        }
    }
    refill_and_offer(screen, progress, players, banned, rng);
}

#[allow(clippy::type_complexity)]
fn draw(
    sel: Res<crate::stages::Selection>,
    mut commands: Commands,
    mut screen: ResMut<Screen>,
    server: Res<AssetServer>,
    progress: Res<Progress>,
    players: Query<(Entity, &Player, &Inventory, &Stats, &PlayerState), Without<Downed>>,
    old: Query<Entity, With<LevelUpUi>>,
) {
    if !screen.dirty {
        return;
    }
    screen.dirty = false;
    for e in &old {
        commands.entity(e).despawn();
    }
    let Some(&who) = screen.queue.first() else { return };
    let Ok((_, player, inv, stats, state)) = players.get(who) else { return };
    let multi = players.iter().count() > 1;
    let c = counts(stats, state);

    commands
        .spawn((
            LevelUpUi,
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                row_gap: Val::Px(12.0),
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.7)),
            GlobalZIndex(10),
        ))
        .with_children(|root| {
            let lv = progress.get(player.id);
            let level = (lv.level + 1).saturating_sub(lv.pending).max(1);
            root.spawn((Text(format!("{} {level}!", crate::lang::t("SEVİYE", "LEVEL"))), TextFont::from_font_size(40.0), TextColor(GOLD)));
            if multi {
                root.spawn((
                    Text(format!("{} {}", sel.name(player.id), crate::lang::t("SEÇİYOR", "IS CHOOSING"))),
                    TextFont::from_font_size(22.0),
                    TextColor(PLAYER_COLORS[player.id as usize % 3]),
                ));
            }
            if screen.banish_mode {
                root.spawn((
                    Text(crate::lang::t("YASAKLAMA: hangi eşya bu koşuda bir daha çıkmasın? (tekrar Yasakla: iptal)", "BANISH: which item should never appear again this run? (Banish again: cancel)").into()),
                    TextFont::from_font_size(16.0),
                    TextColor(Color::srgb(1.0, 0.5, 0.5)),
                ));
            }
            for (i, choice) in screen.offer.iter().enumerate() {
                let (title, desc, icon, new) = describe(*choice, inv);
                let focused = i == screen.focus;
                let bg = match (screen.banish_mode, focused) {
                    (true, true) => CARD_BAN_FOCUS,
                    (true, false) => CARD_BAN,
                    (false, true) => CARD_FOCUS,
                    (false, false) => CARD,
                };
                let border = if focused { GOLD } else if new { Color::srgb(0.7, 0.6, 0.25) } else { Color::srgb(0.3, 0.27, 0.38) };
                root.spawn((
                    OptionButton(i),
                    Interaction::default(),
                    Node {
                        width: Val::Px(640.0),
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        padding: UiRect::all(Val::Px(10.0)),
                        column_gap: Val::Px(14.0),
                        border: UiRect::all(Val::Px(3.0)),
                        border_radius: BorderRadius::all(Val::Px(crate::ui::RADIUS)),
                        ..default()
                    },
                    BackgroundColor(bg),
                    BorderColor::all(border),
                ))
                .with_children(|card| {
                    card.spawn((Art::load(icon, &server).ui(), Node { width: Val::Px(56.0), height: Val::Px(56.0), ..default() }));
                    card.spawn(Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(4.0), ..default() })
                        .with_children(|t| {
                            t.spawn(Node { flex_direction: FlexDirection::Row, column_gap: Val::Px(10.0), ..default() })
                                .with_children(|h| {
                                    h.spawn((Text(format!("[{}]  {}", i + 1, title)), TextFont::from_font_size(21.0), TextColor(Color::WHITE)));
                                    if new {
                                        h.spawn((Text(crate::lang::t("YENİ!", "NEW!").into()), TextFont::from_font_size(16.0), TextColor(GOLD)));
                                    }
                                    if matches!(choice, Choice::Branch(..)) {
                                        h.spawn((Text(crate::lang::t("DAL: öbürü kapanır", "PATH: locks the other").into()), TextFont::from_font_size(14.0), TextColor(Color::srgb(1.0, 0.55, 0.35))));
                                    }
                                });
                            t.spawn((Text(desc), TextFont::from_font_size(15.0), TextColor(GREY)));
                            for (line, color) in evo_lines(*choice, inv) {
                                t.spawn((Text(line), TextFont::from_font_size(13.0), TextColor(color)));
                            }
                            for (line, color) in choice_links(*choice, inv) {
                                t.spawn((Text(line), TextFont::from_font_size(13.0), TextColor(color)));
                            }
                        });
                });
            }
            // Solda Vampire Survivors'taki gibi stat paneli
            let pct = |v: f32| if v.abs() < 0.001 { "-".to_string() } else { format!("{:+.0}%", v * 100.0) };
            let rows: Vec<(&str, String)> = vec![
                (crate::lang::t("Maks. can", "Max HP"), format!("{:.0}", stats.max_hp)),
                (crate::lang::t("İyileşme", "Recovery"), if stats.recovery > 0.0 { format!("{:.1}", stats.recovery) } else { "-".into() }),
                (crate::lang::t("Zırh", "Armor"), if stats.armor > 0.0 { format!("+{:.0}", stats.armor) } else { "-".into() }),
                (crate::lang::t("Hareket hızı", "Move speed"), pct(stats.move_speed)),
                (crate::lang::t("Güç", "Might"), pct(stats.might)),
                (crate::lang::t("Alan", "Area"), pct(stats.area)),
                (crate::lang::t("Bekleme", "Cooldown"), pct(-stats.cooldown)),
                (crate::lang::t("Mermi hızı", "Proj. speed"), pct(stats.speed)),
                (crate::lang::t("Süre", "Duration"), pct(stats.duration)),
                (crate::lang::t("Miktar", "Amount"), if stats.amount > 0 { format!("+{}", stats.amount) } else { "-".into() }),
                (crate::lang::t("Mıknatıs", "Magnet"), pct(stats.magnet)),
                (crate::lang::t("Şans", "Luck"), pct(stats.luck)),
                (crate::lang::t("Gelişim", "Growth"), pct(stats.growth)),
                (crate::lang::t("Açgözlülük", "Greed"), pct(stats.greed)),
                (crate::lang::t("Lanet", "Curse"), pct(stats.curse)),
            ];
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(28.0),
                    top: Val::Percent(14.0),
                    width: Val::Px(250.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(3.0),
                    padding: UiRect::all(Val::Px(12.0)),
                    border: UiRect::all(Val::Px(2.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.08, 0.07, 0.12, 0.92)),
                BorderColor::all(Color::srgb(0.45, 0.38, 0.2)),
            ))
            .with_children(|panel| {
                panel.spawn((
                    Text(format!(
                        "{} {}/{}   {} {}/{}",
                        crate::lang::t("Silah", "Weapons"),
                        inv.weapons.len(),
                        crate::items::MAX_WEAPONS,
                        crate::lang::t("Pasif", "Passives"),
                        inv.passives.len(),
                        crate::items::MAX_PASSIVES
                    )),
                    TextFont::from_font_size(14.0),
                    TextColor(GOLD),
                ));
                for (label, value) in rows {
                    panel
                        .spawn(Node { flex_direction: FlexDirection::Row, justify_content: JustifyContent::SpaceBetween, ..default() })
                        .with_children(|r| {
                            r.spawn((Text(label.into()), TextFont::from_font_size(14.0), TextColor(GREY)));
                            r.spawn((Text(value), TextFont::from_font_size(14.0), TextColor(Color::WHITE)));
                        });
                }
            });
            draw_tree(root, inv, &server);
            let mut help = vec![crate::lang::t("Yukarı/aşağı + Onay, 1-4 ya da fare: seç", "Up/down + Confirm, 1-4 or mouse: choose").to_string()];
            if c.rerolls > 0 {
                help.push(format!("{} ({})", crate::lang::t("Yenile", "Reroll"), c.rerolls));
            }
            if c.skips > 0 {
                help.push(format!("{} ({})", crate::lang::t("Atla", "Skip"), c.skips));
            }
            if c.banishes > 0 {
                help.push(format!("{} ({})", crate::lang::t("Yasakla", "Banish"), c.banishes));
            }
            root.spawn((Text(help.join("     ")), TextFont::from_font_size(15.0), TextColor(GREY)));
            root.spawn((
                Text(crate::lang::t("Tuşlar Ayarlar > Kontroller'den değiştirilebilir (varsayılan: R yenile, X atla, B yasakla / kolda Y, X, RB)", "Keys can be changed in Settings > Controls (default: R reroll, X skip, B banish / pad Y, X, RB)").into()),
                TextFont::from_font_size(12.0),
                TextColor(Color::srgb(0.5, 0.5, 0.55)),
            ));
        });
}

/// Sağdaki yetenek ağacı: kahramanın dört dalı. Her dal bir silah + onu evrimleştiren yetenek.
fn draw_tree(root: &mut ChildSpawnerCommands, inv: &Inventory, server: &AssetServer) {
    let hero = &crate::heroes::HEROES[inv.hero];
    let dim = Color::srgb(0.45, 0.43, 0.52);
    let have = Color::srgb(0.55, 0.95, 0.6);
    root.spawn((
        Node {
            position_type: PositionType::Absolute,
            right: Val::Px(20.0),
            top: Val::Percent(10.0),
            width: Val::Px(270.0),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(6.0),
            padding: UiRect::all(Val::Px(10.0)),
            border: UiRect::all(Val::Px(2.0)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.08, 0.07, 0.12, 0.92)),
        BorderColor::all(Color::srgb(0.45, 0.38, 0.2)),
    ))
    .with_children(|panel| {
        panel.spawn((
            Text(format!("{} — {}", crate::lang::tx(hero.name), crate::lang::t("YETENEK AĞACI", "SKILL TREE"))),
            TextFont::from_font_size(15.0),
            TextColor(GOLD),
        ));
        for &w in hero.pool {
            let Some(evo) = crate::weapons::EVOLUTIONS.iter().find(|e| e.weapon == w) else { continue };
            let slot = inv.weapons.iter().find(|s| s.kind == w);
            let talent = inv.passives.iter().find(|(k, _)| *k == evo.passive).map(|(_, l)| *l);
            let done = slot.is_some_and(|s| s.evolved);
            panel
                .spawn((
                    Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(2.0), padding: UiRect::all(Val::Px(4.0)), border: UiRect::all(Val::Px(1.0)), ..default() },
                    BorderColor::all(if done { GOLD } else if slot.is_some() { have } else { Color::srgb(0.25, 0.23, 0.32) }),
                ))
                .with_children(|branch| {
                    let rows = [
                        (icons::weapon(w), format!("{}  {}/{}", w.name(), slot.map_or(0, |s| s.level), WEAPON_MAX_LEVEL), slot.is_some()),
                        (icons::passive(evo.passive), format!("+ {}  {}/{}", evo.passive.name(), talent.unwrap_or(0), evo.passive.max_level()), talent.is_some()),
                    ];
                    for (icon, text, owned) in rows {
                        branch
                            .spawn(Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: Val::Px(6.0), ..default() })
                            .with_children(|r| {
                                r.spawn((Art::load(icon, server).ui(), Node { width: Val::Px(20.0), height: Val::Px(20.0), ..default() }));
                                r.spawn((Text(text), TextFont::from_font_size(12.0), TextColor(if owned { have } else { dim })));
                            });
                    }
                    if let Some(s) = slot.filter(|s| s.branch > 0) {
                        let (name, _) = crate::branches::info(w, s.branch);
                        branch.spawn((Text(format!("> {name}")), TextFont::from_font_size(12.0), TextColor(Color::srgb(1.0, 0.55, 0.35))));
                    }
                    branch.spawn((Text(format!("= {}", crate::lang::tx(evo.name))), TextFont::from_font_size(12.0), TextColor(if done { GOLD } else { dim })));
                });
        }
        // Destek yetenekleri (evrime bağlı olmayanlar)
        let support: Vec<String> = hero
            .passives
            .iter()
            .filter(|p| !crate::weapons::EVOLUTIONS.iter().any(|e| e.passive == **p && hero.pool.contains(&e.weapon)))
            .map(|p| {
                let lvl = inv.passives.iter().find(|(k, _)| k == p).map_or(0, |(_, l)| *l);
                format!("{} {lvl}/{}", p.name(), p.max_level())
            })
            .collect();
        panel.spawn((
            Text(format!("{}: {}", crate::lang::t("Destek", "Support"), support.join(", "))),
            TextFont::from_font_size(12.0),
            TextColor(GREY),
        ));
    });
}
