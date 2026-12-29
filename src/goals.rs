//! Görevler ve hatıralar: oyuncuyu yeniden denemeye çağıran hedefler.
//!
//! - Her görev altın verir; kahraman görevleri ayrıca o kahramanın geçmişinden bir hatıra açar.
//! - Koşu bitince (ölüm ya da zafer) değerlendirilir; bitiş ekranı "az kaldı" satırlarını buradan alır.
//! - Ana menüdeki Görevler ve Hatıralar ekranı ilerlemeyi ve açılan hatıraları gösterir.

use crate::input::{Action, Inputs};
use crate::items::Inventory;
use crate::menu::fmt_time;
use crate::save::SaveData;
use crate::stages::{STAGES, Selection};
use crate::ui::{EDGE, GOLD, PANEL, PANEL_FOCUS};
use crate::{GameState, RunClock};
use bevy::input::mouse::MouseWheel;
use bevy::prelude::*;

#[derive(Clone, Copy)]
pub enum Need {
    /// Tek koşuda bu kadar saniye hayatta kal
    Time(u32),
    /// Tek koşuda bu kadar düşman
    Kills(u32),
    /// Herhangi bir bölümün bossunu yen
    Victory,
    /// Tek koşuda bu kadar fener kır
    Lanterns(u32),
    /// İksir almadan bu kadar saniye
    Dry(u32),
    /// Bir silahı evrimleştir
    Evolve,
    /// Antlaşma kabul etmişken boss yen
    PactVictory,
    /// Son bölümü bitir
    LastStage,
}

pub struct Goal {
    pub name: [&'static str; 2],
    /// Yalnız bu kahramanla (HEROES sırası); None ise herkes
    pub hero: Option<usize>,
    pub need: Need,
    pub gold: u32,
    /// Açtığı hatıra: (başlık, metin)
    pub memory: Option<([&'static str; 2], [&'static str; 2])>,
}

pub const GOALS: &[Goal] = &[
    // ---------- Demir ----------
    Goal {
        name: ["İz Süren", "Tracker"],
        hero: Some(0),
        need: Need::Time(300),
        gold: 100,
        memory: Some((
            ["İlk Kuş", "The First Bird"],
            [
                "İlk yonttuğu kuş kuşa benzemiyordu. Elif onu yine de en öne koydu.\n\"Bunun kanadı kırık,\" dedi. \"Uçamaz, o yüzden hep bizimle kalır.\"",
                "The first bird he carved looked nothing like one. Elif still put it in front.\n\"Its wing is broken,\" she said. \"It can't fly, so it will always stay with us.\"",
            ],
        )),
    },
    Goal {
        name: ["Ok Yağmuru", "Rain of Arrows"],
        hero: Some(0),
        need: Need::Kills(1500),
        gold: 150,
        memory: Some((
            ["Akşam Çorbası", "Evening Soup"],
            [
                "O akşam Elif \"Geç kalma\" demişti. Demir kurdun izi tazeyken dönmek istemedi.\nKurdu o gece bulamadı. Çorbayı da hiç içemedi.",
                "That evening Elif said, \"Don't be late.\" The wolf's trail was fresh; he did not turn back.\nHe never found the wolf that night. He never ate the soup.",
            ],
        )),
    },
    Goal {
        name: ["Sekizinci Kuş", "The Eighth Bird"],
        hero: Some(0),
        need: Need::Victory,
        gold: 250,
        memory: Some((
            ["Avuçtaki Kuş", "The Bird in Her Hand"],
            [
                "Sekizinci kuşun altında, çakıyla kazınmış eğri harfler var.\nDemir onları ancak gün ışığında okuyabildi: \"Ağabeyime. Korkma.\"",
                "Under the eighth bird there are crooked letters scratched with a knife.\nOnly in daylight could Demir read them: \"For my brother. Don't be afraid.\"",
            ],
        )),
    },
    // ---------- Orhun ----------
    Goal {
        name: ["Uzun Gece", "The Long Night"],
        hero: Some(1),
        need: Need::Time(300),
        gold: 100,
        memory: Some((
            ["Ot Sepeti", "The Herb Basket"],
            [
                "Nevin her otun adını bilirdi, Orhun hiçbirini.\n\"Sen yıldızları ezberle,\" derdi Nevin. \"Yeri ben ezberlerim.\"",
                "Nevin knew the name of every herb; Orhun knew none.\n\"You learn the stars,\" she said. \"I'll learn the ground.\"",
            ],
        )),
    },
    Goal {
        name: ["Fırtına", "Tempest"],
        hero: Some(1),
        need: Need::Kills(2000),
        gold: 150,
        memory: Some((
            ["Üçüncü Öksürük", "The Third Cough"],
            [
                "Nevin öksürüğünü iki kış sakladı. Üçüncüsünde mendil kızardı.\nOrhun kitaplarına kapandı. Onun yanında otursa son kışı birlikte geçirirlerdi.",
                "Nevin hid her cough for two winters. In the third the cloth came away red.\nOrhun shut himself in with his books. Had he sat beside her, they would have shared that last winter.",
            ],
        )),
    },
    Goal {
        name: ["Mühürcü", "Sealbearer"],
        hero: Some(1),
        need: Need::Victory,
        gold: 250,
        memory: Some((
            ["Nevin'in Notu", "Nevin's Note"],
            [
                "Ot sepetinin dibinde bir kâğıt buldu:\n\"Deva arama Orhun. Gel, yanıma otur.\" Tarih, mührü kırdığı günden bir gün öncesiydi.",
                "At the bottom of the herb basket he found a slip of paper:\n\"Don't look for a cure, Orhun. Come and sit with me.\" It was dated the day before he broke the seal.",
            ],
        )),
    },
    // ---------- Aras ----------
    Goal {
        name: ["Nöbet", "On Watch"],
        hero: Some(2),
        need: Need::Time(300),
        gold: 100,
        memory: Some((
            ["Tahta Kılıç", "The Wooden Sword"],
            [
                "Kılıcı oğluyla birlikte yapmışlardı. Kabzaya iki çizik attılar: biri baba, biri oğul.\n\"Büyüyünce kapıyı ben tutacağım,\" demişti çocuk.",
                "They made the sword together and cut two notches in the grip: one for father, one for son.\n\"When I grow up I will hold the gate,\" the boy said.",
            ],
        )),
    },
    Goal {
        name: ["Sur Gibi", "Like a Wall"],
        hero: Some(2),
        need: Need::Kills(1500),
        gold: 150,
        memory: Some((
            ["Kapının Ardında", "Behind the Gate"],
            [
                "Annesi kapıya vurmadı. Yalnız bir kez seslendi:\n\"Doğru olanı yap oğlum.\" Aras o gece hangisinin doğru olduğunu bilemedi.",
                "His mother did not beat on the gate. She called only once:\n\"Do what is right, my son.\" That night Aras could not tell which that was.",
            ],
        )),
    },
    Goal {
        name: ["Açık Kapı", "The Open Gate"],
        hero: Some(2),
        need: Need::Victory,
        gold: 250,
        memory: Some((
            ["İki Çizik", "Two Notches"],
            [
                "Tahta kılıcın kabzasında üçüncü bir çizik var, küçük ve yeni.\nKim attı bilmiyor. Ama artık kapıyı açık bırakıyor: biri dönerse diye.",
                "There is a third notch on the wooden grip, small and new.\nHe does not know who cut it. But he leaves the gate open now, in case someone comes home.",
            ],
        )),
    },
    // ---------- Selim ----------
    Goal {
        name: ["Sabah Duası", "Morning Vigil"],
        hero: Some(3),
        need: Need::Time(300),
        gold: 100,
        memory: Some((
            ["Yoklama", "Roll Call"],
            [
                "Her gece yatmadan adlarını sayardı: Ada, Baran, Ceren, Deniz...\nOn yedincide hep bir kıkırdama olurdu. Küçük Yusuf sırasını beklemeyi sevmezdi.",
                "Every night he counted their names before sleep: Ada, Baran, Ceren, Deniz...\nThe seventeenth always came with a giggle. Little Yusuf hated waiting his turn.",
            ],
        )),
    },
    Goal {
        name: ["On Yedi Işık", "Seventeen Lights"],
        hero: Some(3),
        need: Need::Lanterns(17),
        gold: 200,
        memory: Some((
            ["On Yedi Mum", "Seventeen Candles"],
            [
                "Karanlıktan en çok Ceren korkardı. Selim ona bir söz vermişti:\n\"Mumun sönerse bir tane daha yakarım.\" Şimdi yol boyunca her ışığı onun için uyandırıyor.",
                "Ceren feared the dark the most. Selim had made her a promise:\n\"If your candle goes out, I will light another.\" Now he wakes every light along the road for her.",
            ],
        )),
    },
    Goal {
        name: ["Uyanık", "Awake"],
        hero: Some(3),
        need: Need::Victory,
        gold: 250,
        memory: Some((
            ["On Sekizinci", "The Eighteenth"],
            [
                "Yusuf bir keresinde sormuştu: \"Sen korkunca kim nöbet tutar?\"\nSelim cevap verememişti. On sekizinci mumu yakarken cevabı buldu: onlar.",
                "Yusuf once asked, \"Who keeps watch when you are afraid?\"\nSelim had no answer. Lighting the eighteenth candle, he found it: they do.",
            ],
        )),
    },
    // ---------- Herkes ----------
    Goal { name: ["Dönüşüm", "Transformation"], hero: None, need: Need::Evolve, gold: 200, memory: None },
    Goal { name: ["Aç Karnına", "Empty Flask"], hero: None, need: Need::Dry(480), gold: 250, memory: None },
    Goal { name: ["Ateşle Oyun", "Playing with Fire"], hero: None, need: Need::PactVictory, gold: 300, memory: None },
    Goal { name: ["Kızıl Avcı", "Red Reaper"], hero: None, need: Need::Kills(5000), gold: 400, memory: None },
    Goal { name: ["En Derine", "To the Bottom"], hero: None, need: Need::LastStage, gold: 500, memory: None },
    // ---------- Umay ----------
    // Kayıttaki görev bitleri sıraya bağlı: yeni görevler hep sona eklenir
    Goal {
        name: ["Sürünün Başı", "Head of the Pack"],
        hero: Some(4),
        need: Need::Time(300),
        gold: 100,
        memory: Some((
            ["Isırık İzi", "The Bite Mark"],
            [
                "Yavru onu ilk gün ısırdı. Umay elini çekmedi.\nİz hâlâ bileğinde duruyor. Karanlıkta yolunu kaybedince parmağıyla onu bulur.",
                "The cub bit her on the first day. Umay did not pull her hand away.\nThe mark is still on her wrist. When she loses her way in the dark, she finds it with a finger.",
            ],
        )),
    },
    Goal {
        name: ["Kalabalık Yalnızlık", "A Crowded Solitude"],
        hero: Some(4),
        need: Need::Kills(1500),
        gold: 150,
        memory: Some((
            ["Dağın Öbür Yanı", "The Far Side"],
            [
                "O gece uluma üç kez kesildi, üç kez yeniden başladı.\nDördüncüsünde Umay bekledi. Güneş doğana kadar bekledi.",
                "That night the howling stopped three times, and three times it began again.\nAfter the fourth, Umay waited. She waited until the sun came up.",
            ],
        )),
    },
    Goal {
        name: ["Bırakabilmek", "Letting Go"],
        hero: Some(4),
        need: Need::Victory,
        gold: 250,
        memory: Some((
            ["Ninenin Sözü", "Grandmother's Word"],
            [
                "\"Ruhlar bizi sevdikleri için gelir,\" demişti ninesi, \"gidemedikleri için değil.\"\nUmay o gece ipi çözdü. Boz yine de yanından yürüdü.",
                "\"Spirits come because they love us,\" her grandmother had said, \"not because they cannot leave.\"\nThat night Umay untied the cord. Boz walked beside her all the same.",
            ],
        )),
    },
];

/// Bir koşunun görevler için özeti
#[derive(Default)]
pub struct Facts {
    pub heroes: Vec<usize>,
    pub time: u32,
    pub kills: u32,
    pub lanterns: u32,
    pub potions: u32,
    pub victory: Option<usize>,
    pub evolved: bool,
    pub pacts: bool,
}

impl Goal {
    fn counts(&self, f: &Facts) -> bool {
        self.hero.is_none_or(|h| f.heroes.contains(&h))
    }

    /// (ulaşılan, hedef)
    pub fn progress(&self, f: &Facts) -> (u32, u32) {
        if !self.counts(f) {
            return (0, self.target());
        }
        let value = match self.need {
            Need::Time(_) => f.time,
            Need::Kills(_) => f.kills,
            Need::Lanterns(_) => f.lanterns,
            Need::Dry(_) => {
                if f.potions == 0 {
                    f.time
                } else {
                    0
                }
            }
            Need::Victory => f.victory.is_some() as u32,
            Need::Evolve => f.evolved as u32,
            Need::PactVictory => (f.victory.is_some() && f.pacts) as u32,
            Need::LastStage => (f.victory == Some(STAGES.len() - 1)) as u32,
        };
        (value.min(self.target()), self.target())
    }

    fn target(&self) -> u32 {
        match self.need {
            Need::Time(n) | Need::Kills(n) | Need::Lanterns(n) | Need::Dry(n) => n,
            _ => 1,
        }
    }

    /// "5 dakika hayatta kal (Demir ile)"
    pub fn text(&self) -> String {
        let en = crate::lang::en();
        let what = match self.need {
            Need::Time(s) => if en { format!("Survive {} minutes", s / 60) } else { format!("{} dakika hayatta kal", s / 60) },
            Need::Kills(n) => if en { format!("Slay {n} foes in one run") } else { format!("Tek koşuda {n} düşman yen") },
            Need::Victory => crate::lang::t("Bir bölümün bossunu yen", "Defeat a stage boss").into(),
            Need::Lanterns(n) => if en { format!("Break {n} lanterns in one run") } else { format!("Tek koşuda {n} fener kır") },
            Need::Dry(s) => if en { format!("Survive {} minutes without a potion", s / 60) } else { format!("İksir almadan {} dakika dayan", s / 60) },
            Need::Evolve => crate::lang::t("Bir silahı evrimleştir", "Evolve a weapon").into(),
            Need::PactVictory => crate::lang::t("Antlaşma kabul et ve boss'u yen", "Take a pact and defeat a boss").into(),
            Need::LastStage => crate::lang::t("Son bölümü bitir", "Clear the last stage").into(),
        };
        match self.hero {
            Some(h) => {
                let name = crate::tales::tale(h).name;
                if en { format!("{what} as {name}") } else { format!("{what} ({name} ile)") }
            }
            None => what,
        }
    }
}

/// Koşuyu değerlendirir: yeni tamamlanan görevleri kayda işler, altınını verir.
pub fn complete(save: &mut SaveData, facts: &Facts) -> Vec<&'static Goal> {
    let mut done = Vec::new();
    for (i, goal) in GOALS.iter().enumerate() {
        let (value, target) = goal.progress(facts);
        if save.goals & (1 << i) == 0 && value >= target {
            save.goals |= 1 << i;
            save.gold += goal.gold;
            done.push(goal);
        }
    }
    done
}

/// Tamamlanmaya en yakın görev: (görev, ulaşılan, hedef)
fn closest(done: u32, facts: &Facts) -> Option<(&'static Goal, u32, u32)> {
    GOALS
        .iter()
        .enumerate()
        .filter(|(i, g)| done & (1 << i) == 0 && g.counts(facts))
        .map(|(_, g)| {
            let (v, t) = g.progress(facts);
            (g, v, t)
        })
        .filter(|(_, v, t)| *t > 1 && *v > 0)
        .max_by(|a, b| (a.1 as f32 / a.2 as f32).total_cmp(&(b.1 as f32 / b.2 as f32)))
}

/// Bitiş ekranında gösterilecek satırlar: (metin, punto, renk)
#[derive(Resource, Default)]
pub struct Report(pub Vec<(String, f32, Color)>);

/// Koşu biterken (kayıttaki en iyi süre güncellenmeden önce) görevleri ve "az kaldı" satırlarını hazırlar.
#[allow(clippy::too_many_arguments)]
pub fn judge(
    state: Res<State<GameState>>,
    clock: Res<RunClock>,
    sel: Res<Selection>,
    kills: Res<crate::combat::KillCount>,
    run: Res<crate::scoreboard::RunStats>,
    endless: Res<crate::enemy::Endless>,
    inventories: Query<&Inventory>,
    mut save: ResMut<SaveData>,
    mut report: ResMut<Report>,
) {
    let won = *state.get() == GameState::Victory;
    let facts = Facts {
        heroes: sel.party.iter().map(|s| s.hero).collect(),
        time: clock.elapsed as u32,
        kills: kills.0,
        lanterns: run.0.iter().map(|p| p.lanterns).sum(),
        potions: run.0.iter().map(|p| p.potions).sum(),
        victory: won.then_some(sel.stage),
        evolved: inventories.iter().any(|i| i.weapons.iter().any(|w| w.evolved)),
        pacts: inventories.iter().any(|i| i.pacts != 0),
    };
    report.0.clear();

    // "Az kaldı": boss'a ve rekora ne kadar vardı
    if !won {
        let mut near = Vec::new();
        let boss = sel.stage().boss_minute as f32 * 60.0;
        if !endless.cleared && clock.elapsed < boss {
            let left = fmt_time(boss - clock.elapsed);
            near.push(if crate::lang::en() { format!("The boss was {left} away") } else { format!("Boss'a {left} kalmıştı") });
        }
        let best = save.best.get(sel.stage).copied().unwrap_or(0.0);
        if best > 0.0 {
            if clock.elapsed > best {
                near.push(if crate::lang::en() { format!("NEW RECORD! (was {})", fmt_time(best)) } else { format!("YENİ REKOR! (önceki {})", fmt_time(best)) });
            } else {
                let gap = (best - clock.elapsed).ceil() as u32;
                let gap = if gap < 90 { format!("{gap} {}", crate::lang::t("saniye", "seconds")) } else { fmt_time(gap as f32) };
                near.push(if crate::lang::en() { format!("{gap} short of your record {}", fmt_time(best)) } else { format!("Rekoruna {gap} kalmıştı ({})", fmt_time(best)) });
            }
        }
        if !near.is_empty() {
            report.0.push((near.join("   •   "), 22.0, Color::srgb(1.0, 0.65, 0.35)));
        }
    }

    let green = Color::srgb(0.6, 1.0, 0.6);
    for goal in complete(&mut save, &facts) {
        let name = crate::tales::pick(goal.name);
        let mut line = format!("{} {name}  +{} {}", crate::lang::t("GÖREV TAMAM:", "GOAL DONE:"), goal.gold, crate::lang::t("altın", "gold"));
        if let Some((title, _)) = goal.memory {
            line += &format!("   •   {} {}", crate::lang::t("YENİ HATIRA:", "NEW MEMORY:"), crate::tales::pick(title));
        }
        report.0.push((line, 17.0, green));
    }
    // Ekran taşmasın
    report.0.truncate(4);

    if !won {
        if let Some((goal, value, target)) = closest(save.goals, &facts) {
            let shown = if matches!(goal.need, Need::Time(_) | Need::Dry(_)) {
                format!("{} / {}", fmt_time(value as f32), fmt_time(target as f32))
            } else {
                format!("{value} / {target}")
            };
            report.0.push((
                format!("{} {} — {}: {shown}", crate::lang::t("Sıradaki görev:", "Next goal:"), crate::tales::pick(goal.name), goal.text()),
                16.0,
                Color::srgb(0.85, 0.8, 1.0),
            ));
        }
    }
}

// ---------- Görevler ve Hatıralar ekranı ----------

#[derive(Resource, Default)]
struct Cursor(usize);

#[derive(Component)]
struct GoalRow(usize);

#[derive(Component)]
struct DetailText(u8);

pub struct GoalsPlugin;

impl Plugin for GoalsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Cursor>()
            .init_resource::<Report>()
            .add_systems(OnEnter(GameState::Goals), open)
            .add_systems(Update, browse.run_if(in_state(GameState::Goals)));
    }
}

fn open(mut commands: Commands, mut cursor: ResMut<Cursor>, save: Res<SaveData>, server: Res<AssetServer>) {
    cursor.0 = 0;
    let count = GOALS.iter().enumerate().filter(|(i, _)| save.goals & (1 << i) != 0).count();
    commands
        .spawn((
            DespawnOnExit(GameState::Goals),
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                row_gap: Val::Px(10.0),
                ..default()
            },
            crate::ui::backdrop(&server),
            GlobalZIndex(10),
        ))
        .with_children(|root| {
            root.spawn((Text(crate::lang::t("GÖREVLER VE HATIRALAR", "GOALS AND MEMORIES").into()), TextFont::from_font_size(40.0), TextColor(GOLD)));
            root.spawn((Text(format!("{count} / {}", GOALS.len())), TextFont::from_font_size(18.0), TextColor(Color::srgb(0.76, 0.73, 0.8))));
            root.spawn(Node { flex_direction: FlexDirection::Row, column_gap: Val::Px(18.0), ..default() }).with_children(|row| {
                row.spawn(Node { width: Val::Px(470.0), flex_direction: FlexDirection::Column, row_gap: Val::Px(2.0), ..default() })
                    .with_children(|list| {
                        for (i, goal) in GOALS.iter().enumerate() {
                            let done = save.goals & (1 << i) != 0;
                            let who = goal.hero.map_or(crate::lang::t("Herkes", "Anyone"), |h| crate::tales::tale(h).name);
                            list.spawn((
                                GoalRow(i),
                                Interaction::default(),
                                Node { padding: UiRect::axes(Val::Px(8.0), Val::Px(1.0)), border: UiRect::all(Val::Px(1.0)), ..default() },
                                BackgroundColor(PANEL),
                                BorderColor::all(EDGE),
                            ))
                            .with_children(|r| {
                                r.spawn((
                                    Text(format!("[{}]  {who}: {}", if done { "X" } else { " " }, crate::tales::pick(goal.name))),
                                    TextFont::from_font_size(15.0),
                                    TextColor(if done { Color::srgb(0.6, 1.0, 0.6) } else { Color::WHITE }),
                                ));
                            });
                        }
                    });
                row.spawn((
                    Node {
                        width: Val::Px(520.0),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(12.0),
                        padding: UiRect::all(Val::Px(16.0)),
                        border: UiRect::all(Val::Px(2.0)),
                        ..default()
                    },
                    BackgroundColor(PANEL),
                    BorderColor::all(EDGE),
                ))
                .with_children(|panel| {
                    // 0: görev adı, 1: koşul ve ödül, 2: hatıra başlığı, 3: hatıra metni
                    for (part, size, color) in [
                        (0u8, 24.0, GOLD),
                        (1, 16.0, Color::srgb(0.85, 0.82, 0.9)),
                        (2, 20.0, Color::srgb(1.0, 0.75, 0.55)),
                        (3, 15.0, Color::WHITE),
                    ] {
                        panel.spawn((DetailText(part), Text(String::new()), TextFont::from_font_size(size), TextColor(color)));
                    }
                });
            });
            root.spawn((
                Text(crate::lang::t("Yukarı/aşağı (basılı tut: kaydır) ya da fare: görev seç    Geri (Esc / B): ana menü", "Up/down (hold to scroll) or mouse: pick a goal    Back (Esc / B): main menu").into()),
                TextFont::from_font_size(14.0),
                TextColor(Color::srgb(0.76, 0.73, 0.8)),
            ));
        });
}

fn browse(
    inputs: Res<Inputs>,
    save: Res<SaveData>,
    mut cursor: ResMut<Cursor>,
    mut wheel: MessageReader<MouseWheel>,
    mut sfx: MessageWriter<crate::sfx::PlaySfx>,
    hovered: Query<(&Interaction, &GoalRow), Changed<Interaction>>,
    mut rows: Query<(&GoalRow, &mut BackgroundColor, &mut BorderColor)>,
    mut texts: Query<(&DetailText, &mut Text)>,
    mut next: ResMut<NextState<GameState>>,
) {
    if inputs.just(Action::Back) || inputs.just(Action::Pause) {
        next.set(GameState::MainMenu);
        return;
    }
    let n = GOALS.len();
    let before = cursor.0;
    cursor.0 = inputs.walk(cursor.0, n);
    for w in wheel.read() {
        if w.y != 0.0 {
            cursor.0 = if w.y > 0.0 { cursor.0.saturating_sub(1) } else { (cursor.0 + 1).min(n - 1) };
        }
    }
    // Tek basışın sesi menu_sounds'tan gelir; burada yalnız akış ve tekerlek
    if cursor.0 != before && !inputs.just(Action::Up) && !inputs.just(Action::Down) {
        sfx.write(crate::sfx::PlaySfx(crate::sfx::Sfx::UiMove));
    }
    // Yalnız fare yeni bir satıra gelince: duran fare tuşlarla gezinmeyi geri çekmesin
    for (i, row) in &hovered {
        if *i != Interaction::None {
            cursor.0 = row.0;
        }
    }
    for (row, mut bg, mut border) in &mut rows {
        let focused = row.0 == cursor.0;
        bg.0 = if focused { PANEL_FOCUS } else { PANEL };
        *border = BorderColor::all(if focused { GOLD } else { EDGE });
    }
    let goal = &GOALS[cursor.0];
    let done = save.goals & (1 << cursor.0) != 0;
    let reward = format!(
        "{}\n{} {} {}{}",
        goal.text(),
        crate::lang::t("Ödül:", "Reward:"),
        goal.gold,
        crate::lang::t("altın", "gold"),
        if goal.memory.is_some() { crate::lang::t(" + bir hatıra", " + a memory") } else { "" }
    );
    let reward = match goal.hero {
        Some(h) if !save.hero_unlocked(h) => {
            let how = crate::heroes::HEROES[h].unlock.text().replace('\n', " ");
            format!("{reward}\n{} {how}", crate::lang::t("Kahraman kilitli:", "Hero locked:"))
        }
        _ => reward,
    };
    let (title, body) = match goal.memory {
        Some((title, body)) if done => (crate::tales::pick(title).to_string(), crate::tales::pick(body).to_string()),
        Some(_) => ("???".to_string(), crate::lang::t("Bu hatıra henüz karanlıkta. Görevi tamamla.", "This memory is still in the dark. Complete the goal.").to_string()),
        None => (String::new(), String::new()),
    };
    for (part, mut text) in &mut texts {
        let new = match part.0 {
            0 => crate::tales::pick(goal.name).to_string(),
            1 => reward.clone(),
            2 => title.clone(),
            _ => body.clone(),
        };
        if text.0 != new {
            text.0 = new;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn goals_fit_the_save_mask_and_complete_once() {
        assert!(GOALS.len() <= 32);
        for hero in 0..crate::heroes::HEROES.len() {
            assert_eq!(GOALS.iter().filter(|g| g.hero == Some(hero) && g.memory.is_some()).count(), 3);
        }
        let mut save = SaveData::default();
        let facts = Facts { heroes: vec![3], time: 320, lanterns: 17, ..default() };
        let first = complete(&mut save, &facts);
        assert_eq!(first.len(), 2);
        assert_eq!(save.gold, 300);
        assert!(complete(&mut save, &facts).is_empty());
    }

    #[test]
    fn a_potion_breaks_the_dry_run() {
        let goal = GOALS.iter().find(|g| matches!(g.need, Need::Dry(_))).unwrap();
        let mut facts = Facts { heroes: vec![0], time: 500, ..default() };
        assert_eq!(goal.progress(&facts), (480, 480));
        facts.potions = 1;
        assert_eq!(goal.progress(&facts).0, 0);
    }
}
