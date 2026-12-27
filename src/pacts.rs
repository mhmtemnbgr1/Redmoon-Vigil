//! Kızıl Ay Antlaşmaları: 3:30 ve 6:30'da Kızıl Ay pazarlık teklif eder.
//! Her antlaşmanın güçlü bir armağanı ve ağır bir bedeli vardır; oyuncu birini seçer ya da reddeder.
//! Eskiden sandıktan rastgele çıkan lanetin yerini alır: artık her bedel oyuncunun kendi kararı.

use crate::input::{Action, Device, Frame, Inputs};
use crate::items::Inventory;
use crate::pickups::Progress;
use crate::player::{Downed, Health, HeroBase, PLAYER_COLORS, Player, Stats};
use crate::rng::Rng;
use crate::sfx::{PlaySfx, Sfx};
use crate::testmode::TestMode;
use crate::{GameState, RunClock};
use bevy::prelude::*;

/// Antlaşma teklif edilen anlar (saniye)
/// (3. ve 6. dakikanın sürüsü ve elitinden sonra: bedel tam baskının üstüne binmesin)
const TIMES: [f32; 2] = [210.0, 390.0];
/// Bir teklifte kaç antlaşma gösterilir
const OFFERED: usize = 3;
/// Açgözlü Ay: düşman hız çarpanı
const GREEDY_TIDE: f32 = 1.15;

#[derive(Clone, Copy)]
pub enum Pact {
    GlassHeart,
    BloodThirst,
    GreedyMoon,
    IronOath,
    Sleepless,
}

pub const ALL: [Pact; 5] = [Pact::GlassHeart, Pact::BloodThirst, Pact::GreedyMoon, Pact::IronOath, Pact::Sleepless];

impl Pact {
    pub fn bit(self) -> u8 {
        1 << self as u8
    }

    pub fn name(self) -> &'static str {
        let t = crate::lang::t;
        match self {
            Self::GlassHeart => t("Cam Yürek", "Glass Heart"),
            Self::BloodThirst => t("Kan Susuzluğu", "Blood Thirst"),
            Self::GreedyMoon => t("Açgözlü Ay", "Greedy Moon"),
            Self::IronOath => t("Demir Yemin", "Iron Oath"),
            Self::Sleepless => t("Uykusuz Nöbet", "Sleepless Vigil"),
        }
    }

    /// (armağan, bedel)
    pub fn terms(self) -> (&'static str, &'static str) {
        let t = crate::lang::t;
        match self {
            Self::GlassHeart => (t("+%60 hasar", "+60% damage"), t("Maksimum can %35 azalır", "Max HP drops by 35%")),
            Self::BloodThirst => (t("Can çalma iki katına çıkar (+0.4)", "Lifesteal doubles (+0.4)"), t("İksirler artık can vermez", "Potions no longer heal")),
            Self::GreedyMoon => (t("Toplanan altın iki katı", "Double gold"), t("Düşmanlar %15 hızlanır", "Enemies move 15% faster")),
            Self::IronOath => (t("+4 zırh", "+4 armor"), t("Hareket hızı %15 düşer", "Move speed drops 15%")),
            Self::Sleepless => (t("+%30 tecrübe", "+30% experience"), t("Can yenilenmesi durur", "No health regeneration")),
        }
    }
}

/// Kabul edilen antlaşmaları statlara işler (bkz. Inventory::stats_at)
pub fn apply(taken: u8, s: &mut Stats) {
    for p in ALL {
        if taken & p.bit() == 0 {
            continue;
        }
        match p {
            Pact::GlassHeart => {
                s.might += 0.6;
                s.max_hp *= 0.65;
            }
            Pact::BloodThirst => {
                s.lifesteal = s.lifesteal * 2.0 + 0.4;
                s.potion = 0.0;
            }
            Pact::GreedyMoon => s.greed += 1.0,
            Pact::IronOath => {
                s.armor += 4.0;
                s.move_speed -= 0.15;
            }
            Pact::Sleepless => s.growth += 0.3,
        }
    }
    // Yenilenmeyi en son sıfırla: hiçbir kaynak geri açamasın
    if taken & Pact::Sleepless.bit() != 0 {
        s.recovery = 0.0;
    }
}

/// Düşmanların hız çarpanı (Açgözlü Ay)
#[derive(Resource)]
pub struct Tide(pub f32);

impl Default for Tide {
    fn default() -> Self {
        Self(1.0)
    }
}

#[derive(Resource, Default)]
struct Screen {
    /// Bu koşuda yapılmış teklif sayısı
    offered: usize,
    /// Sırası gelen oyuncular (öndeki seçiyor)
    queue: Vec<Entity>,
    offer: Vec<Pact>,
    /// offer.len() = "reddet" kartı
    focus: usize,
    dirty: bool,
}

#[derive(Component)]
struct PactUi;

#[derive(Component)]
struct PactButton(usize);

pub struct PactsPlugin;

impl Plugin for PactsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Screen>()
            .init_resource::<Tide>()
            .add_systems(OnEnter(GameState::Starting), |mut s: ResMut<Screen>, mut tide: ResMut<Tide>| {
                *s = Screen::default();
                *tide = Tide::default();
            })
            .add_systems(Update, offer.run_if(in_state(GameState::Playing)))
            .add_systems(OnEnter(GameState::Pact), enter)
            .add_systems(OnExit(GameState::Pact), |mut c: Commands, ui: Query<Entity, With<PactUi>>| {
                for e in &ui {
                    c.entity(e).despawn();
                }
            })
            .add_systems(Update, (pick, draw).chain().run_if(in_state(GameState::Pact)));
    }
}

/// Vakti gelen teklif varsa ekranı açar. Aynı karede seviye atlanırsa o ekran öne geçer,
/// dönüşte bu yine dener: teklif ancak ekran açılınca yapılmış sayılır.
fn offer(clock: Res<RunClock>, screen: Res<Screen>, mut next: ResMut<NextState<GameState>>) {
    if TIMES.get(screen.offered).is_some_and(|t| clock.elapsed >= *t) {
        next.set(GameState::Pact);
    }
}

/// Henüz alınmamış antlaşmalardan rastgele üçü
fn roll(taken: u8, rng: &mut Rng) -> Vec<Pact> {
    let mut pool: Vec<Pact> = ALL.into_iter().filter(|p| taken & p.bit() == 0).collect();
    let mut out = Vec::new();
    while out.len() < OFFERED && !pool.is_empty() {
        out.push(pool.swap_remove(rng.index(pool.len())));
    }
    out
}

fn next_offer(screen: &mut Screen, players: &Query<(Entity, &Player, &mut Inventory, &mut Stats, &HeroBase, &mut Health), Without<Downed>>, rng: &mut Rng) {
    screen.offer.clear();
    screen.focus = 0;
    screen.dirty = true;
    if let Some(&who) = screen.queue.first() {
        if let Ok((_, _, inv, ..)) = players.get(who) {
            screen.offer = roll(inv.pacts, rng);
        }
    }
}

fn enter(
    mut screen: ResMut<Screen>,
    players: Query<(Entity, &Player, &mut Inventory, &mut Stats, &HeroBase, &mut Health), Without<Downed>>,
    mut rng: ResMut<Rng>,
    mut sfx: MessageWriter<PlaySfx>,
) {
    sfx.write(PlaySfx(Sfx::LevelUp));
    screen.offered += 1;
    let mut list: Vec<(u8, Entity)> = players.iter().map(|(e, p, ..)| (p.id, e)).collect();
    list.sort();
    screen.queue = list.into_iter().map(|(_, e)| e).collect();
    next_offer(&mut screen, &players, &mut rng);
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn pick(
    inputs: Res<Inputs>,
    buttons: Query<(&Interaction, &PactButton), Changed<Interaction>>,
    mut players: Query<(Entity, &Player, &mut Inventory, &mut Stats, &HeroBase, &mut Health), Without<Downed>>,
    progress: Res<Progress>,
    mut screen: ResMut<Screen>,
    mut tide: ResMut<Tide>,
    mut rng: ResMut<Rng>,
    mut next: ResMut<NextState<GameState>>,
    test: Option<Res<TestMode>>,
    (mut log, clock): (ResMut<crate::playlog::PlayLog>, Res<RunClock>),
) {
    let Some(&who) = screen.queue.first() else {
        next.set(GameState::Playing);
        return;
    };
    let solo = players.iter().count() < 2;
    let Ok((_, player, ..)) = players.get(who) else {
        screen.queue.remove(0);
        next_offer(&mut screen, &players, &mut rng);
        return;
    };
    // Sadece sırası gelen oyuncunun aygıtı
    let f: Frame = if solo { inputs.any } else { inputs.device(player.device) };
    let keyboard_turn = solo || player.device == Device::Keyboard;

    // Antlaşmalar + reddet kartı
    let n = screen.offer.len() + 1;
    if f.just(Action::Up) {
        screen.focus = (screen.focus + n - 1) % n;
        screen.dirty = true;
    }
    if f.just(Action::Down) {
        screen.focus = (screen.focus + 1) % n;
        screen.dirty = true;
    }
    let mut chosen = if keyboard_turn { f.number.filter(|i| *i < n) } else { None };
    if f.just(Action::Confirm) {
        chosen = Some(screen.focus);
    }
    for (i, b) in &buttons {
        if *i == Interaction::Pressed {
            chosen = Some(b.0);
        }
    }
    // Test botu ilk antlaşmayı kabul eder (ölçümlerde bedeller de hesaba girsin);
    // VAMPIR_REFUSE=1 ile hep reddeder (antlaşmasız dengeyi ayrı ölçmek için)
    if test.is_some_and(|t| !t.hold_pact) {
        chosen = Some(if std::env::var_os("VAMPIR_REFUSE").is_some() { screen.offer.len() } else { 0 });
    }
    let Some(idx) = chosen else { return };
    let shown: Vec<&str> = screen.offer.iter().map(|p| p.name()).collect();
    let answer = screen.offer.get(idx).map_or("reddetti", |p| p.name());
    log.note(clock.elapsed, format!("P{} antlaşma: {answer}  |  teklif: {}", player.id + 1, shown.join(", ")));

    if let Some(&pact) = screen.offer.get(idx) {
        if let Ok((_, p, mut inv, mut stats, base, mut hp)) = players.get_mut(who) {
            inv.pacts |= pact.bit();
            let fresh = inv.stats_at(&base.0, progress.get(p.id).level);
            hp.max = fresh.max_hp;
            hp.cur = hp.cur.min(hp.max);
            *stats = fresh;
        }
        if matches!(pact, Pact::GreedyMoon) {
            tide.0 = GREEDY_TIDE;
        }
    }
    screen.queue.remove(0);
    if screen.queue.is_empty() {
        next.set(GameState::Playing);
    } else {
        next_offer(&mut screen, &players, &mut rng);
    }
}

fn draw(
    sel: Res<crate::stages::Selection>,
    mut commands: Commands,
    mut screen: ResMut<Screen>,
    players: Query<(&Player, &Stats)>,
    old: Query<Entity, With<PactUi>>,
) {
    if !screen.dirty {
        return;
    }
    screen.dirty = false;
    for e in &old {
        commands.entity(e).despawn();
    }
    let Some(&who) = screen.queue.first() else { return };
    let Ok((player, _)) = players.get(who) else { return };
    let multi = players.iter().count() > 1;
    let red = Color::srgb(1.0, 0.45, 0.4);
    let green = Color::srgb(0.55, 0.95, 0.6);

    commands
        .spawn((
            PactUi,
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
            BackgroundColor(Color::srgba(0.12, 0.0, 0.02, 0.82)),
            GlobalZIndex(10),
        ))
        .with_children(|root| {
            root.spawn((Text(crate::lang::t("KIZIL AY ANTLAŞMASI", "PACT OF THE RED MOON").into()), TextFont::from_font_size(40.0), TextColor(red)));
            root.spawn((
                Text(crate::lang::t("Ay bir pazarlık sunuyor. Armağanı da bedeli de koşu sonuna kadar sürer.", "The moon offers a bargain. Gift and price both last until the run ends.").into()),
                TextFont::from_font_size(16.0),
                TextColor(Color::srgb(0.85, 0.75, 0.75)),
            ));
            if multi {
                root.spawn((
                    Text(format!("{} {}", sel.name(player.id), crate::lang::t("SEÇİYOR", "IS CHOOSING"))),
                    TextFont::from_font_size(22.0),
                    TextColor(PLAYER_COLORS[player.id as usize % 3]),
                ));
            }
            for i in 0..=screen.offer.len() {
                let focused = i == screen.focus;
                root.spawn((
                    PactButton(i),
                    Interaction::default(),
                    Node {
                        width: Val::Px(560.0),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(4.0),
                        padding: UiRect::all(Val::Px(12.0)),
                        border: UiRect::all(Val::Px(3.0)),
                        ..default()
                    },
                    BackgroundColor(if focused { Color::srgb(0.36, 0.1, 0.14) } else { Color::srgb(0.18, 0.07, 0.11) }),
                    BorderColor::all(if focused { Color::srgb(1.0, 0.85, 0.3) } else { Color::srgb(0.42, 0.18, 0.22) }),
                ))
                .with_children(|card| {
                    let title = match screen.offer.get(i) {
                        Some(p) => p.name(),
                        None => crate::lang::t("Reddet", "Refuse"),
                    };
                    card.spawn((Text(format!("[{}]  {title}", i + 1)), TextFont::from_font_size(21.0), TextColor(Color::WHITE)));
                    match screen.offer.get(i) {
                        Some(p) => {
                            let (gift, price) = p.terms();
                            card.spawn((Text(format!("{}: {gift}", crate::lang::t("Armağan", "Gift"))), TextFont::from_font_size(15.0), TextColor(green)));
                            card.spawn((Text(format!("{}: {price}", crate::lang::t("Bedel", "Price"))), TextFont::from_font_size(15.0), TextColor(red)));
                        }
                        None => {
                            card.spawn((
                                Text(crate::lang::t("Olduğun gibi kal: ne armağan ne bedel", "Stay as you are: no gift, no price").into()),
                                TextFont::from_font_size(15.0),
                                TextColor(Color::srgb(0.7, 0.7, 0.75)),
                            ));
                        }
                    }
                });
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_pact_has_a_price() {
        let mut plain = Stats::default();
        plain.recovery = 1.0;
        for p in ALL {
            let mut s = plain.clone();
            apply(p.bit(), &mut s);
            let gain = s.might > plain.might || s.lifesteal > plain.lifesteal || s.greed > plain.greed || s.armor > plain.armor || s.growth > plain.growth;
            let price = s.max_hp < plain.max_hp || s.potion < plain.potion || s.move_speed < plain.move_speed || s.recovery < plain.recovery || matches!(p, Pact::GreedyMoon);
            assert!(gain && price, "{}", p.name());
        }
    }

    #[test]
    fn taken_pacts_are_not_offered_again() {
        let mut rng = Rng::new(7);
        let taken = Pact::GlassHeart.bit() | Pact::IronOath.bit();
        for _ in 0..20 {
            let offer = roll(taken, &mut rng);
            assert_eq!(offer.len(), OFFERED);
            assert!(offer.iter().all(|p| taken & p.bit() == 0));
        }
    }
}
