//! Hikaye: oyunun ilk açılışında gösterilen giriş sahneleri, bölüm giriş yazıları ve
//! boss yenilince gelen bölüm sonu yazıları.
//!
//! Giriş 5 sahnedir; metin harf harf yazılır. Onay: metni tamamla / sonraki sahne,
//! Geri: hikayeyi atla. Ana menüdeki "Hikaye" ile tekrar izlenebilir.

use crate::enemy::EnemyKind;
use crate::heroes::HEROES;
use crate::input::{Action, Inputs};
use crate::save::SaveData;
use crate::sprites::{Art, Cell};
use crate::stages::{STAGES, Selection};
use crate::{GameEntity, GameState};
use bevy::prelude::*;

const GOLD: Color = Color::srgb(1.0, 0.85, 0.3);
const GREY: Color = Color::srgb(0.6, 0.6, 0.65);
/// Hikaye boyunca çalan gerilim müziği (CC0, bkz. CREDITS.md)
pub const STORY_MUSIC: &str = "audio/music/dark_forest_theme.mp3";
/// Saniyede yazılan harf
const TYPE_SPEED: f32 = 45.0;

/// Sahnede kimler görünür
#[derive(Clone, Copy)]
enum Cast {
    /// Kızıl ay ve uyanan Vampir Lordu
    Moon,
    /// Bir bölümün okçusu + eliti
    Stage(usize),
    /// Bir bölümün bossu + uzaktan saldıranı
    Boss(usize),
    /// Dört kahraman
    Heroes,
}

struct Scene {
    title: &'static str,
    text: &'static str,
    title_en: &'static str,
    text_en: &'static str,
    cast: Cast,
    /// Arka plan rengi (sahnenin havası)
    bg: Color,
}

impl Scene {
    fn heading(&self) -> &'static str {
        crate::lang::t(self.title, self.title_en)
    }

    fn body(&self) -> &'static str {
        crate::lang::t(self.text, self.text_en)
    }
}

const SCENES: [Scene; 5] = [
    Scene {
        title: "Karanlık Çöküyor",
        title_en: "Darkness Falls",
        text_en: "The Vampire Lord, sealed away a hundred years ago, has awakened.\nA red moon rose over the forest, and one by one the villages fell silent.",
        text: "Yüz yıl önce mühürlenen Vampir Lordu uyandı.\nOrmanın üzerine kızıl bir ay doğdu ve köyler birer birer sessizliğe gömüldü.",
        cast: Cast::Moon,
        bg: Color::srgb(0.10, 0.02, 0.04),
    },
    Scene {
        title: "Lanetli Orman",
        title_en: "The Cursed Forest",
        text_en: "The trees now swallow travelers whole.\nEven the bandits have bowed to the dark and turned their bows on the villagers.",
        text: "Ağaçlar artık yolcuları yutuyor.\nHaydutlar bile karanlığa biat edip yaylarını köylülere çevirdi.",
        cast: Cast::Stage(0),
        bg: Color::srgb(0.03, 0.08, 0.04),
    },
    Scene {
        title: "Mezarlık",
        title_en: "The Graveyard",
        text_en: "The dead will not rest.\nThe Lich raises an army of bone; necromancers carry the dead to him.",
        text: "Ölüler yerinde durmuyor.\nLich, kemiklerden bir ordu kuruyor; nekromantlar ona ölüleri taşıyor.",
        cast: Cast::Boss(1),
        bg: Color::srgb(0.05, 0.04, 0.10),
    },
    Scene {
        title: "Zindan",
        title_en: "The Dungeon",
        text_en: "The source of it all lies beneath the earth.\nThe dragon guards the heart of the curse.",
        text: "Bütün bunların kaynağı yerin altında.\nEjderha, lanetin kalbini bekliyor.",
        cast: Cast::Boss(2),
        bg: Color::srgb(0.10, 0.04, 0.02),
    },
    Scene {
        title: "Son Işık",
        title_en: "The Last Light",
        text_en: "A Hunter, a Mage, a Knight and a Priest gathered around the last light.\nThere is no running. They must survive until dawn.",
        text: "Bir Avcı, bir Büyücü, bir Şövalye ve bir Rahip son ışığın etrafında toplandı.\nKaçmak yok. Şafağa kadar hayatta kalmak zorundalar.",
        cast: Cast::Heroes,
        bg: Color::srgb(0.07, 0.06, 0.03),
    },
];

/// Bölüme girerken ekranda beliren kısa yazı (bölüm sırasıyla)
pub const STAGE_INTRO: [&str; 3] = [
    "Kızıl ayın altında orman nefes alıyor. Okçulara dikkat: uzaktan vururlar.",
    "Mezar taşları titriyor. Nekromantlar ölüleri uyandırmadan önce onları bul.",
    "Lanetin kalbi burada atıyor. Ateş iblisleri yolu kapatıyor; ejderha bekliyor.",
];

pub const STAGE_INTRO_EN: [&str; 3] = [
    "The forest breathes under the red moon. Beware the archers: they strike from afar.",
    "The gravestones tremble. Find the necromancers before they wake the dead.",
    "The heart of the curse beats here. Fire imps bar the way; the dragon awaits.",
];

pub const STAGE_OUTRO_EN: [&str; 3] = [
    "The Vampire Lord has turned to ash, but the red moon still hangs in the sky. The curse runs deeper...",
    "The Lich's staff is broken and the dead return to the earth. A roar rises from below...",
    "The dragon has fallen and the heart of the curse is silent. The red moon fades, and after the long night, dawn breaks.",
];

/// Seçili dilde bölüm giriş yazısı
pub fn stage_intro(i: usize) -> &'static str {
    let list = if crate::lang::en() { &STAGE_INTRO_EN } else { &STAGE_INTRO };
    list.get(i).copied().unwrap_or("")
}

/// Seçili dilde bölüm sonu yazısı
pub fn stage_outro(i: usize) -> &'static str {
    let list = if crate::lang::en() { &STAGE_OUTRO_EN } else { &STAGE_OUTRO };
    list.get(i).copied().unwrap_or("")
}

/// Bölüm bossu yenilince zafer ekranında görünen yazı
pub const STAGE_OUTRO: [&str; 3] = [
    "Vampir Lordu küle döndü, ama kızıl ay hâlâ gökyüzünde. Lanet daha derinden geliyor...",
    "Lich'in asası kırıldı ve ölüler toprağa döndü. Yerin altından bir kükreme yükseliyor...",
    "Ejderha düştü, lanetin kalbi sustu. Kızıl ay soluyor ve uzun gecenin ardından şafak sökün ediyor.",
];

#[derive(Resource, Default)]
struct Play {
    scene: usize,
    /// Yazılan harf sayısı (kesirli, zamanla artar)
    shown: f32,
}

#[derive(Component)]
struct StoryUi;

#[derive(Component)]
struct StoryText;

/// UI'da iki kare arasında gidip gelen figür
#[derive(Component)]
struct Figure {
    frames: [Handle<Image>; 2],
    timer: f32,
    frame: usize,
}

/// Bölüm girişinde beliren yazı (süre dolunca söner)
#[derive(Component)]
struct StageIntro(f32);

/// Bölüm yazısı sadece koşunun başında gösterilsin (duraklatmadan dönüşte değil)
#[derive(Resource, Default)]
struct IntroPending(bool);

pub struct StoryPlugin;

impl Plugin for StoryPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Play>()
            .init_resource::<IntroPending>()
            .add_systems(Startup, first_launch)
            .add_systems(
                OnEnter(GameState::Story),
                (
                    |mut p: ResMut<Play>, mut m: MessageWriter<crate::sfx::PlayMusic>| {
                        *p = Play::default();
                        m.write(crate::sfx::PlayMusic(Some(STORY_MUSIC)));
                    },
                    draw_scene,
                )
                    .chain(),
            )
            .add_systems(Update, (story_input, typewriter, animate_figures).chain().run_if(in_state(GameState::Story)))
            .add_systems(OnEnter(GameState::Starting), |mut p: ResMut<IntroPending>| p.0 = true)
            .add_systems(OnEnter(GameState::Playing), show_stage_intro)
            .add_systems(Update, fade_stage_intro.run_if(in_state(GameState::Playing)));
    }
}

/// İlk açılışta hikayeyi göster (test modunda değil).
fn first_launch(save: Res<SaveData>, mut next: ResMut<NextState<GameState>>) {
    if !save.story_seen && std::env::var_os("VAMPIR_TEST").is_none() {
        next.set(GameState::Story);
    }
}

fn finish(save: &mut SaveData, next: &mut NextState<GameState>) {
    if !save.story_seen {
        save.story_seen = true;
        save.store();
    }
    next.set(GameState::MainMenu);
}

#[allow(clippy::too_many_arguments)]
fn story_input(
    mut commands: Commands,
    inputs: Res<Inputs>,
    mouse: Res<ButtonInput<MouseButton>>,
    server: Res<AssetServer>,
    mut play: ResMut<Play>,
    mut save: ResMut<SaveData>,
    mut next: ResMut<NextState<GameState>>,
    old: Query<Entity, With<StoryUi>>,
) {
    if inputs.just(Action::Back) || inputs.just(Action::Pause) {
        finish(&mut save, &mut next);
        return;
    }
    if !(inputs.just(Action::Confirm) || mouse.just_pressed(MouseButton::Left)) {
        return;
    }
    let len = SCENES[play.scene].body().chars().count() as f32;
    if play.shown < len {
        // Önce metni tamamla
        play.shown = len;
        return;
    }
    if play.scene + 1 >= SCENES.len() {
        finish(&mut save, &mut next);
        return;
    }
    play.scene += 1;
    play.shown = 0.0;
    for e in &old {
        commands.entity(e).despawn();
    }
    spawn_scene(&mut commands, &server, play.scene);
}

fn draw_scene(mut commands: Commands, server: Res<AssetServer>, play: Res<Play>) {
    spawn_scene(&mut commands, &server, play.scene);
}

fn typewriter(time: Res<Time<Real>>, mut play: ResMut<Play>, mut q: Query<&mut Text, With<StoryText>>) {
    let scene = &SCENES[play.scene];
    let len = scene.body().chars().count() as f32;
    // Otomatik testte ekran görüntüsü tam metni göstersin
    let speed = if std::env::var_os("VAMPIR_TEST").is_some() { 10_000.0 } else { TYPE_SPEED };
    play.shown = (play.shown + time.delta_secs() * speed).min(len);
    let n = play.shown as usize;
    for mut t in &mut q {
        let s: String = scene.body().chars().take(n).collect();
        if t.0 != s {
            t.0 = s;
        }
    }
}

fn animate_figures(time: Res<Time<Real>>, mut q: Query<(&mut Figure, &mut ImageNode)>) {
    for (mut f, mut img) in &mut q {
        f.timer += time.delta_secs();
        if f.timer >= 0.35 {
            f.timer = 0.0;
            f.frame = 1 - f.frame;
            img.image = f.frames[f.frame].clone();
        }
    }
}

fn figure(p: &mut bevy::ecs::hierarchy::ChildSpawnerCommands, server: &AssetServer, cell: Cell, size: f32) {
    let art = Art::load(cell, server);
    p.spawn((
        Figure { frames: art.frames.clone(), timer: 0.0, frame: 0 },
        art.ui(),
        Node { width: Val::Px(size), height: Val::Px(size), ..default() },
    ));
}

fn cast_cells(cast: Cast) -> Vec<(Cell, f32)> {
    let e = |k: EnemyKind, s: f32| (k.cell(), s);
    match cast {
        Cast::Moon => vec![e(STAGES[0].boss, 192.0)],
        Cast::Stage(i) => vec![e(STAGES[i].ranged, 128.0), e(STAGES[i].elite, 160.0), e(STAGES[i].ranged, 128.0)],
        Cast::Boss(i) => vec![e(STAGES[i].ranged, 112.0), e(STAGES[i].boss, 192.0), e(STAGES[i].ranged, 112.0)],
        Cast::Heroes => HEROES.iter().map(|h| (h.cell, 128.0)).collect(),
    }
}

fn spawn_scene(commands: &mut Commands, server: &AssetServer, index: usize) {
    let scene = &SCENES[index];
    commands
        .spawn((
            StoryUi,
            DespawnOnExit(GameState::Story),
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                row_gap: Val::Px(26.0),
                ..default()
            },
            BackgroundColor(scene.bg),
            GlobalZIndex(40),
        ))
        .with_children(|root| {
            // Sahne başlığı
            root.spawn((Text(scene.heading().to_uppercase()), TextFont::from_font_size(44.0), TextColor(GOLD)));

            // Figürler (ilk sahnede arkalarında kızıl ay)
            root.spawn(Node {
                height: Val::Px(240.0),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::FlexEnd,
                justify_content: JustifyContent::Center,
                column_gap: Val::Px(36.0),
                ..default()
            })
            .with_children(|row| {
                if matches!(scene.cast, Cast::Moon) {
                    row.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            width: Val::Px(220.0),
                            height: Val::Px(220.0),
                            top: Val::Px(-10.0),
                            border_radius: BorderRadius::MAX,
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.65, 0.08, 0.1)),
                    ));
                }
                for (cell, size) in cast_cells(scene.cast) {
                    figure(row, server, cell, size);
                }
            });

            // Harf harf yazılan metin
            root.spawn(Node { width: Val::Px(900.0), min_height: Val::Px(90.0), justify_content: JustifyContent::Center, ..default() })
                .with_children(|c| {
                    c.spawn((
                        StoryText,
                        Text::default(),
                        TextFont::from_font_size(24.0),
                        TextColor(Color::WHITE),
                        TextLayout::justify(Justify::Center),
                    ));
                });

            // Sahne noktaları: dolu = izlenen
            root.spawn(Node { flex_direction: FlexDirection::Row, column_gap: Val::Px(10.0), ..default() })
                .with_children(|dots| {
                    for i in 0..SCENES.len() {
                        dots.spawn((
                            Node { width: Val::Px(12.0), height: Val::Px(12.0), ..default() },
                            BackgroundColor(if i <= index { GOLD } else { Color::srgb(0.25, 0.22, 0.3) }),
                        ));
                    }
                });
            root.spawn((
                Text(crate::lang::t("Onay: devam   •   Geri: hikayeyi atla", "Confirm: continue   •   Back: skip story").into()),
                TextFont::from_font_size(15.0),
                TextColor(GREY),
            ));
        });
}

// ---------- Bölüm girişi ----------

/// Bölüm yazısının arkasındaki koyu şeridin opaklığı
const INTRO_BG: f32 = 0.55;

fn show_stage_intro(mut commands: Commands, mut pending: ResMut<IntroPending>, sel: Res<Selection>) {
    if !pending.0 {
        return;
    }
    pending.0 = false;
    let i = sel.stage;
    let text = stage_intro(i);
    if text.is_empty() {
        return;
    }
    commands
        .spawn((
            StageIntro(6.0),
            GameEntity,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Percent(16.0),
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(8.0),
                padding: UiRect::axes(Val::Px(0.0), Val::Px(12.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, INTRO_BG)),
            GlobalZIndex(4),
        ))
        .with_children(|c| {
            c.spawn((Text(crate::lang::tx(STAGES[i].name).to_uppercase()), TextFont::from_font_size(36.0), TextColor(GOLD)));
            c.spawn((Text(text.into()), TextFont::from_font_size(18.0), TextColor(Color::WHITE)));
        });
}

fn fade_stage_intro(
    mut commands: Commands,
    time: Res<Time>,
    mut q: Query<(Entity, &mut StageIntro, &Children, &mut BackgroundColor)>,
    mut texts: Query<&mut TextColor>,
) {
    for (e, mut intro, children, mut bg) in &mut q {
        intro.0 -= time.delta_secs();
        let a = intro.0.clamp(0.0, 1.0);
        bg.0.set_alpha(a * INTRO_BG);
        for c in children.iter() {
            if let Ok(mut col) = texts.get_mut(c) {
                col.0.set_alpha(a);
            }
        }
        if intro.0 <= 0.0 {
            commands.entity(e).despawn();
        }
    }
}
