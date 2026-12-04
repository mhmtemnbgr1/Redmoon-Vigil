//! Kahraman ve düşmanların 8 yönlü, animasyonlu görselleri (Pixlender paketi, `assets/chars`).
//!
//! Her karakterin bekleme, yürüme, saldırı ve ölüm animasyonu vardır. Yön, karakterin bu
//! karedeki hareketinden seçilir; duruyorsa son baktığı yönde kalır. Saldırı animasyonu
//! `PlayAttack` eklenince bir kez oynar. Düşen oyuncu ölüm animasyonunun son karesinde yatar.
//! Ölen düşman yerinde kısa süre ölüm animasyonunu oynayıp söner (`spawn_corpse`).

use crate::enemy::EnemyKind;
use crate::player::Downed;
use crate::sheets::{SheetInfo, sheet};
use crate::sprites::Clip;
use crate::{GameEntity, GameSet, GameState};
use bevy::prelude::*;
use bevy::sprite::Anchor;

/// Bir karakterin animasyon dosyaları (`assets/chars/<folder>/<ad>`)
struct Look {
    folder: &'static str,
    idle: &'static str,
    walk: &'static str,
    attack: &'static str,
    death: &'static str,
}

const fn look(folder: &'static str, idle: &'static str, walk: &'static str, attack: &'static str, death: &'static str) -> Look {
    Look { folder, idle, walk, attack, death }
}

const IDLE: &str = "Idle_Loop_32_three_quarter";
const WALK: &str = "Walk_Loop_32_three_quarter";
const SWORD: &str = "Sword_Attack_32_three_quarter";
const SPELL: &str = "Spell_Simple_Shoot_32_three_quarter";
const CAST: &str = "Hero_Cast_32_three_quarter";
const BOW: &str = "Bow_Shoot_32_three_quarter";
const DEATH: &str = "Death01_32_three_quarter";

/// Kahramanların görselleri (HEROES sırasıyla: Avcı, Büyücü, Şövalye, Rahip)
const HERO_LOOKS: [Look; 4] = [
    look("kahramanlar/avci", IDLE, WALK, BOW, DEATH),
    look("kahramanlar/buyucu", IDLE, WALK, CAST, DEATH),
    look("kahramanlar/sovalye", IDLE, WALK, SWORD, DEATH),
    look("kahramanlar/rahip", IDLE, WALK, CAST, DEATH),
];

fn enemy_look(kind: EnemyKind) -> Look {
    use EnemyKind::*;
    match kind {
        Bat => look(
            "dusmanlar/yarasa",
            "Bat_Fly_Loop_32_three_quarter",
            "Bat_Fly_Loop_32_three_quarter",
            "Bat_Attack_32_three_quarter",
            "Bat_Death_32_three_quarter",
        ),
        Zombie => look(
            "dusmanlar/zombi",
            "Zombie_Idle_Loop_32_three_quarter",
            "Zombie_Walk_Fwd_Loop_32_three_quarter",
            "Zombie_Scratch_32_three_quarter",
            DEATH,
        ),
        Skeleton => look("dusmanlar/iskelet", IDLE, WALK, SWORD, DEATH),
        Wolf => look(
            "dusmanlar/kurt",
            "Wolf_Idle_Loop_24_three_quarter",
            "Wolf_Walk_Loop_24_three_quarter",
            "Wolf_Attack_24_three_quarter",
            "Wolf_Death_24_three_quarter",
        ),
        Ghost => look("dusmanlar/hayalet", IDLE, WALK, SPELL, "Ghost_Fade_32_three_quarter"),
        Imp => look("dusmanlar/imp", IDLE, WALK, SWORD, DEATH),
        Spider => look(
            "dusmanlar/orumcek",
            "Spider_Idle_Loop_20_three_quarter",
            "Spider_Walk_Loop_20_three_quarter",
            "Spider_Attack_20_three_quarter",
            "Spider_Death_20_three_quarter",
        ),
        Brute => look("dusmanlar/ogre", IDLE, WALK, SWORD, DEATH),
        Wraith => look("dusmanlar/ruh_bicen", IDLE, WALK, SWORD, DEATH),
        Archer => look("dusmanlar/okcu", IDLE, WALK, BOW, DEATH),
        Necromancer => look("dusmanlar/nekromant", IDLE, WALK, SPELL, DEATH),
        FireImp => look("dusmanlar/ates_iblisi", IDLE, WALK, SPELL, DEATH),
        Werewolf => look("dusmanlar/kurt_adam", IDLE, WALK, "Claw_Pounce_32_three_quarter", DEATH),
        Demon => look("dusmanlar/iblis", IDLE, WALK, "Demon_Cleave_32_three_quarter", DEATH),
        VampireLord => look(
            "bosslar/vampir_lordu",
            "Idle_Loop_40_three_quarter",
            "Walk_Loop_40_three_quarter",
            "Spell_Simple_Shoot_40_three_quarter",
            "Death01_40_three_quarter",
        ),
        Lich => look("bosslar/lic_kral", IDLE, WALK, SPELL, DEATH),
        Dragon => look(
            "bosslar/kizil_ejderha",
            "Dragon_Idle_Loop_36_three_quarter",
            "Dragon_Walk_Loop_36_three_quarter",
            "Dragon_Attack_36_three_quarter",
            "Dragon_Death_36_three_quarter",
        ),
        OrcWarlord => look("bosslar/ork_agasi", IDLE, WALK, SWORD, DEATH),
        BoneKing => look("bosslar/kemik_kral", IDLE, WALK, SPELL, DEATH),
        DemonLord => look("bosslar/iblis_lordu", IDLE, WALK, SPELL, DEATH),
    }
}

/// Sayfası küçük çözünürlükte çizilmiş (geniş gövdeli) düşmanlar fazla iri görünmesin
pub fn enemy_scale(kind: EnemyKind) -> f32 {
    match kind {
        EnemyKind::Spider => 0.6,
        EnemyKind::Wolf => 0.8,
        _ => 1.0,
    }
}

/// Bir karakterin yüklenmiş animasyonları
#[derive(Clone)]
pub struct CharSet {
    clips: [Clip; 4],
    /// Klibin her yönünde, ayak bandının ortanca eni (kaynak PNG pikseli).
    foot_widths: [[f32; 8]; 4],
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum State {
    Idle = 0,
    Walk = 1,
    Attack = 2,
    Death = 3,
}

impl CharSet {
    fn load(l: &Look, server: &AssetServer, layouts: &mut Assets<TextureAtlasLayout>) -> Self {
        let mut clip =
            |name: &str| Clip::load(sheet(&format!("{}/{}", l.folder, name)), server, layouts);
        let clips = [clip(l.idle), clip(l.walk), clip(l.attack), clip(l.death)];
        let mut measured = std::collections::HashMap::new();
        let foot_widths = std::array::from_fn(|i| {
            *measured
                .entry(clips[i].info.key)
                .or_insert_with(|| load_foot_widths(clips[i].info))
        });
        Self { clips, foot_widths }
    }

    fn clip(&self, s: State) -> &Clip {
        &self.clips[s as usize]
    }

    /// Ön (kameraya dönük) bekleme karesi: menülerde portre olarak kullanılır
    pub fn portrait(&self) -> (ImageNode, Vec2) {
        let c = self.clip(State::Idle);
        let size = Vec2::new(c.info.frame[0] as f32, c.info.frame[1] as f32);
        (c.ui(c.row_index(FRONT, 0)), size)
    }
}

/// Yüklemede bir kez ölçülür; kare güncellemesi PNG okumaz veya piksel taramaz.
fn load_foot_widths(info: &SheetInfo) -> [f32; 8] {
    let path = std::path::Path::new(&crate::asset_root()).join(format!("chars/{}.png", info.key));
    let png = std::fs::read(path).expect("Karakter PNG'si okunamadı");
    let image = Image::from_buffer(
        &png,
        bevy::image::ImageType::Extension("png"),
        bevy::image::CompressedImageFormats::NONE,
        true,
        bevy::image::ImageSampler::nearest(),
        bevy::asset::RenderAssetUsages::default(),
    )
    .expect("Karakter PNG'si çözülemedi");
    measure_foot_widths(&image, info)
}

fn measure_foot_widths(image: &Image, info: &SheetInfo) -> [f32; 8] {
    let [w, h] = info.frame;
    assert_eq!(image.size(), UVec2::new(w * info.frames, h * info.dirs));
    std::array::from_fn(|dir| {
        let mut widths = Vec::new();
        for frame in 0..info.frames {
            let opaque = |x, y| {
                image
                    .get_color_at(frame * w + x, dir as u32 % info.dirs * h + y)
                    .unwrap()
                    .alpha()
                    >= 240.0 / 255.0
            };
            let rows: Vec<_> = (0..h).filter(|&y| (0..w).any(|x| opaque(x, y))).collect();
            let (Some(&top), Some(&bottom)) = (rows.first(), rows.last()) else {
                continue;
            };
            // Saydam klip payını at; figürün alt %20'sindeki opak sütunların açıklığını al.
            let band = ((bottom - top + 1) as f32 * 0.2).round().max(1.0) as u32;
            let columns: Vec<_> = (0..w)
                .filter(|&x| (bottom + 1 - band..=bottom).any(|y| opaque(x, y)))
                .collect();
            if let (Some(&left), Some(&right)) = (columns.first(), columns.last()) {
                widths.push(right - left + 1);
            }
        }
        assert!(!widths.is_empty(), "Ayak bandı boş: {} / {dir}", info.key);
        widths.sort_unstable();
        // Ortanca, tek karelik silah ucu/poz sapmasının gölgeyi şişirmesini önler.
        (widths[(widths.len() - 1) / 2] + widths[widths.len() / 2]) as f32 * 0.5
    })
}

/// Kahramanların görselleri (düşmanlarınki `enemy::EnemyArt`'ta)
#[derive(Resource)]
pub struct CharArt {
    heroes: Vec<CharSet>,
}

impl CharArt {
    pub fn hero(&self, i: usize) -> &CharSet {
        &self.heroes[i.min(self.heroes.len() - 1)]
    }
}

/// Bir düşman türünün görsellerini yükler
pub fn enemy_set(kind: EnemyKind, server: &AssetServer, layouts: &mut Assets<TextureAtlasLayout>) -> CharSet {
    CharSet::load(&enemy_look(kind), server, layouts)
}

/// Yön satırları
const FRONT: u32 = 2;

/// Karakterin animasyon durumu
#[derive(Component)]
pub struct CharAnim {
    set: CharSet,
    /// Ekran pikseli / sayfa pikseli
    scale: f32,
    state: State,
    frame: u32,
    timer: f32,
    dir: u32,
    last: Option<Vec2>,
    /// Hareket hızı (px/sn, yumuşatılmış): yürüme animasyonunun hızı buna bağlı
    speed: f32,
}

impl CharAnim {
    /// `height` karakterin ekrandaki yaklaşık boyu (piksel); `phase` 0..1 başlangıç kayması
    pub fn new(set: &CharSet, height: f32, phase: f32) -> Self {
        let res = set.clip(State::Idle).info.res;
        let mut a = Self {
            set: set.clone(),
            scale: height / res,
            state: State::Idle,
            frame: 0,
            timer: 0.0,
            dir: 1,
            last: None,
            speed: 0.0,
        };
        let info = a.set.clip(State::Idle).info;
        a.frame = (phase * info.frames as f32) as u32 % info.frames;
        a
    }

    /// Nefes pozu ilk saldırı karesinde tutulur. Sekiz yönün ağız pikseli,
    /// karakterin pivot/ölçek sözleşmesiyle dünya konumuna çevrilir.
    pub fn dragon_mouth(&self, dir: Vec2) -> Vec2 {
        let row = (-(dir.to_angle() / std::f32::consts::FRAC_PI_4).round() as i32).rem_euclid(8) as usize;
        let mouths = [[61.0, 19.0], [56.0, 27.0], [38.0, 33.0], [20.0, 27.0],
            [15.0, 19.0], [26.0, 18.0], [38.0, 18.0], [50.0, 18.0]];
        let info = self.set.clip(State::Attack).info;
        let [x, y] = mouths[row];
        Vec2::new(x - info.pivot[0], info.pivot[1] - info.res * 0.5 - y) * self.scale
    }

    fn shadow_texels(&self) -> UVec2 {
        let feet = self.set.foot_widths[self.state as usize][self.dir as usize % 8];
        // Hedef 1,2 kat; dar ayaklarda tam sanat pikseline yuvarlama oranı sınırlayabilir.
        let width = (feet * self.scale / crate::ground::SHADOW_SCALE * 1.2)
            .round()
            .max(3.0) as u32;
        // En küçük gölgede de tepenin iki yanında birer basamak bulunur.
        let height = (width as f32 / 3.0).round().max(3.0) as u32;
        UVec2::new(width, height)
    }

    /// Pivotun bir sanat pikseli altında; botun önünde zemin teması görünür kalır.
    fn shadow_y(&self) -> f32 {
        -self.set.clip(self.state).info.res * self.scale * 0.5 - crate::ground::SHADOW_SCALE
    }

    /// Ayak gölgesinin alt kenarı, karakter merkezine göre dünya pikseli.
    pub fn shadow_bottom(&self) -> f32 {
        self.shadow_y() - self.shadow_texels().y as f32 * crate::ground::SHADOW_SCALE * 0.5
    }

    /// Başlangıç görseli
    pub fn sprite(&self) -> (Sprite, Anchor) {
        let c = self.set.clip(self.state);
        c.sprite(self.scale, c.row_index(self.dir, self.frame))
    }
}

/// Eklenince saldırı animasyonu bir kez oynar; karakter verilen yöne döner
#[derive(Component)]
pub struct PlayAttack(pub Vec2);

/// Ölen düşmanın yerinde kalan, ölüm animasyonunu oynayıp sönen görsel
#[derive(Component)]
pub struct Corpse {
    fade: f32,
}

/// Aynı anda en fazla bu kadar ceset (kalabalıkta performans)
pub const MAX_CORPSES: usize = 40;
/// Tek seferlik animasyonlar en fazla bu kadar sürer (uzun klipler hızlandırılır)
const ATTACK_MAX: f32 = 0.6;
const DEATH_MAX: f32 = 0.9;
const CORPSE_FADE: f32 = 0.5;

pub struct CharsPlugin;

#[derive(Resource, Default)]
struct ShadowArt(std::collections::HashMap<UVec2, Handle<Image>>);

#[derive(Component)]
struct CharacterShadow;

impl Plugin for CharsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, load).add_systems(
            Update,
            (start_attacks, animate, corpses, add_shadows, sync_shadows)
                .chain()
                .after(GameSet::Movement)
                .before(GameSet::Spatial)
                .run_if(in_state(GameState::Playing)),
        );
    }
}

fn load(
    mut commands: Commands,
    server: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    let heroes = HERO_LOOKS
        .iter()
        .map(|l| CharSet::load(l, &server, &mut layouts))
        .collect();
    commands.insert_resource(CharArt { heroes });
    commands.insert_resource(ShadowArt::default());
}

/// Canlı karakterler boyutlarına göre gölge dokusunu paylaşır; çocuk yaşam döngüsünü izler.
fn add_shadows(mut commands: Commands, characters: Query<Entity, Added<CharAnim>>) {
    for entity in &characters {
        commands.entity(entity).with_child((
            CharacterShadow,
            Sprite::default(),
            Transform::default(),
            Visibility::Hidden,
        ));
    }
}

fn sync_shadows(
    mut art: ResMut<ShadowArt>,
    mut images: ResMut<Assets<Image>>,
    characters: Query<(&CharAnim, Has<Downed>)>,
    mut shadows: Query<(&ChildOf, &mut Sprite, &mut Transform, &mut Visibility), With<CharacterShadow>>,
) {
    for (parent, mut sprite, mut transform, mut visibility) in &mut shadows {
        let Ok((anim, downed)) = characters.get(parent.parent()) else { continue };
        *visibility = if downed || anim.state == State::Death {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
        let texels = anim.shadow_texels();
        sprite.image = art
            .0
            .entry(texels)
            .or_insert_with(|| images.add(crate::ground::foot_shadow(texels)))
            .clone();
        sprite.custom_size = Some(texels.as_vec2() * crate::ground::SHADOW_SCALE);
        transform.translation = Vec3::new(0.0, anim.shadow_y(), -0.5);
    }
}

/// Hareket yönünden sayfa satırı (y yukarı): sağ=0, ön-sağ=1, ön=2 ... arka-sağ=7
fn dir_row(v: Vec2, current: u32) -> u32 {
    // Vampire Survivors gibi yalnızca sağ / sol: karakter hep kameraya dönük kalır (önden sağ = 1,
    // önden sol = 3). Dikey yürürken son baktığı yön korunur.
    if v.x > v.length() * 0.2 {
        1
    } else if v.x < -v.length() * 0.2 {
        3
    } else {
        current
    }
}

/// Tek seferlik klibin hızı: toplam süresi `max`'ı geçmesin
fn rate_for(info: &SheetInfo, max: f32) -> f32 {
    let total: f32 = info.durations.iter().sum();
    (total / max).max(1.0)
}

fn start_attacks(mut commands: Commands, mut q: Query<(Entity, &PlayAttack, &mut CharAnim), Without<Downed>>) {
    for (e, p, mut a) in &mut q {
        commands.entity(e).remove::<PlayAttack>();
        if p.0 != Vec2::ZERO {
            a.dir = dir_row(p.0, a.dir);
        }
        if a.state != State::Death {
            a.state = State::Attack;
            a.frame = 0;
            a.timer = 0.0;
        }
    }
}

fn animate(time: Res<Time>, mut q: Query<(&mut CharAnim, &mut Sprite, &mut Anchor, &Transform, Has<Downed>, Option<&crate::beam::BreathPose>)>) {
    let dt = time.delta_secs();
    if dt <= 0.0 {
        return;
    }
    for (mut a, mut sprite, mut anchor, t, down, breath) in &mut q {
        let pos = t.translation.truncate();
        let delta = a.last.map_or(Vec2::ZERO, |l| pos - l);
        a.last = Some(pos);
        let moving = delta.length_squared() > 0.01;
        let speed = delta.length() / dt;
        a.speed += (speed - a.speed) * (dt * 8.0).min(1.0);
        // Saldırırken hedefe bakar; yoksa gittiği yöne
        if moving && !down && a.state != State::Attack {
            a.dir = dir_row(delta, a.dir);
        }

        // Duruma karar ver
        let want = if down {
            State::Death
        } else if a.state == State::Attack {
            State::Attack
        } else if a.speed > 8.0 {
            State::Walk
        } else {
            State::Idle
        };
        if want != a.state {
            // Yürüme ve bekleme arasında kare kaldığı yerden sürer (ikisi de 6 kare)
            if !matches!((a.state, want), (State::Idle, State::Walk) | (State::Walk, State::Idle)) {
                a.frame = 0;
                a.timer = 0.0;
            }
            a.state = want;
        }

        let info = a.set.clip(a.state).info;
        let rate = match a.state {
            State::Walk => (a.speed / 70.0).clamp(0.8, 2.0),
            State::Idle => 1.0,
            State::Attack => rate_for(info, ATTACK_MAX),
            State::Death => rate_for(info, DEATH_MAX),
        };
        a.timer += dt * rate;
        a.frame = a.frame.min(info.frames - 1);
        while a.timer >= info.durations[a.frame as usize] {
            a.timer -= info.durations[a.frame as usize];
            if a.frame + 1 < info.frames {
                a.frame += 1;
            } else if info.looping {
                a.frame = 0;
            } else if a.state == State::Attack {
                // Saldırı bitti: normale dön
                a.state = if a.speed > 8.0 { State::Walk } else { State::Idle };
                a.frame = 0;
                a.timer = 0.0;
                break;
            } else {
                // Ölüm: son karede kal
                a.timer = 0.0;
                break;
            }
        }

        if let Some(breath) = breath.filter(|_| !down) {
            a.state = State::Attack;
            a.frame = 0;
            a.timer = 0.0;
            a.dir = (-(breath.0.to_angle() / std::f32::consts::FRAC_PI_4).round() as i32).rem_euclid(8) as u32;
        }
        let c = a.set.clip(a.state);
        c.apply(&mut sprite, &mut anchor, a.scale, c.row_index(a.dir, a.frame));
        // 8 yönün hepsi ayrı çizildi: aynalama yok
        sprite.flip_x = false;
    }
}

/// Düşman ölünce yerinde ölüm animasyonu bırakır
pub fn spawn_corpse(commands: &mut Commands, anim: &CharAnim, t: &Transform, live: usize) {
    if live >= MAX_CORPSES {
        return;
    }
    let mut a = CharAnim {
        set: anim.set.clone(),
        scale: anim.scale,
        state: State::Death,
        frame: 0,
        timer: 0.0,
        dir: anim.dir,
        last: None,
        speed: 0.0,
    };
    a.last = Some(t.translation.truncate());
    let (sprite, anchor) = a.sprite();
    commands.spawn((
        Corpse { fade: CORPSE_FADE },
        Downed,
        GameEntity,
        sprite,
        anchor,
        a,
        // Canlıların altında kalsın
        Transform::from_translation(t.translation.truncate().extend(3.0)),
    ));
}

/// Ölen düşman cesetleri (sayı sınırı için)
pub type CorpseQuery<'w, 's> = Query<'w, 's, (), With<Corpse>>;

fn corpses(mut commands: Commands, time: Res<Time>, mut q: Query<(Entity, &CharAnim, &mut Corpse, &mut Sprite)>) {
    for (e, a, mut c, mut sprite) in &mut q {
        let info = a.set.clip(State::Death).info;
        if a.frame + 1 < info.frames {
            continue;
        }
        c.fade -= time.delta_secs();
        if c.fade <= 0.0 {
            commands.entity(e).despawn();
            continue;
        }
        sprite.color = Color::WHITE.with_alpha(c.fade / CORPSE_FADE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_set(look: &Look) -> CharSet {
        let clips = [look.idle, look.walk, look.attack, look.death].map(|name| Clip {
            image: default(),
            layout: default(),
            info: sheet(&format!("{}/{name}", look.folder)),
        });
        let foot_widths = std::array::from_fn(|i| load_foot_widths(clips[i].info));
        CharSet { clips, foot_widths }
    }

    struct Exposure {
        visible: f32,
        sides: Vec2,
        full_rows_below_pivot: u32,
        shift: f32,
    }

    fn exposure_samples() -> [(Look, f32); 3] {
        [
            (look("kahramanlar/avci", IDLE, WALK, BOW, DEATH), 48.0),
            (enemy_look(EnemyKind::Skeleton), 48.0),
            (enemy_look(EnemyKind::VampireLord), 128.0),
        ]
    }

    /// Gerçek sprite/anchor ve gölge sistemi; alanlar dünya koordinatında
    /// dikdörtgen kesişimleriyle ölçülür, yalnız texel merkezinden örneklenmez.
    fn idle_exposure(look: &Look, height: f32) -> Exposure {
        let mut app = App::new();
        app.init_resource::<Assets<Image>>()
            .insert_resource(ShadowArt::default())
            .add_systems(Update, (add_shadows, sync_shadows).chain());
        let anim = CharAnim::new(&test_set(look), height, 0.0);
        let info = anim.set.clip(State::Idle).info;
        let (sprite, anchor) = anim.sprite();
        let size = sprite.custom_size.unwrap();
        let scale = anim.scale;
        let index = sprite.texture_atlas.as_ref().unwrap().index as u32;
        assert_eq!(index, info.frames); // Ön-sağ, bekleme klibinin ilk karesi.
        app.world_mut()
            .spawn((anim, sprite, anchor, Transform::default()));
        app.update();
        let world = app.world_mut();
        let entity = world
            .query_filtered::<Entity, With<CharacterShadow>>()
            .single(world)
            .unwrap();
        let sprite = world.get::<Sprite>(entity).unwrap();
        let center = world
            .get::<Transform>(entity)
            .unwrap()
            .translation
            .truncate();
        let image = world
            .resource::<Assets<Image>>()
            .get(&sprite.image)
            .unwrap();
        let texel = sprite.custom_size.unwrap() / image.size().as_vec2();
        let png = std::fs::read(
            std::path::Path::new(&crate::asset_root()).join(format!("chars/{}.png", info.key)),
        )
        .unwrap();
        let source = Image::from_buffer(
            &png,
            bevy::image::ImageType::Extension("png"),
            bevy::image::CompressedImageFormats::NONE,
            true,
            bevy::image::ImageSampler::nearest(),
            default(),
        )
        .unwrap();
        let [w, h] = info.frame;
        let mut opaque = Vec::new();
        for y in 0..h {
            for x in 0..w {
                if source
                    .get_color_at(index % info.frames * w + x, index / info.frames * h + y)
                    .unwrap()
                    .alpha()
                    > 0.0
                {
                    let min = Vec2::new(
                        (-0.5 - anchor.0.x) * size.x + x as f32 * scale,
                        (0.5 - anchor.0.y) * size.y - (y + 1) as f32 * scale,
                    );
                    opaque.push(Rect::from_corners(min, min + Vec2::splat(scale)));
                }
            }
        }
        let overlap = |a: Rect, b: Rect| {
            let extent = (a.max.min(b.max) - a.min.max(b.min)).max(Vec2::ZERO);
            extent.x * extent.y
        };
        let origin = center - sprite.custom_size.unwrap() * 0.5;
        let pivot_y = -height * 0.5;
        let mut total = 0.0;
        let mut covered = 0.0;
        let mut full_rows_below_pivot = 0;
        let mut sides = Vec2::ZERO;
        for y in 0..image.height() {
            let row_min = origin + Vec2::new(0.0, (image.height() - y - 1) as f32 * texel.y);
            let mut row_covered = 0.0;
            for x in 0..image.width() {
                if image.get_color_at(x, y).unwrap().alpha() == 0.0 {
                    continue;
                }
                let min = row_min + Vec2::new(x as f32 * texel.x, 0.0);
                let rect = Rect::from_corners(min, min + texel);
                total += texel.x * texel.y;
                row_covered += opaque.iter().map(|&p| overlap(rect, p)).sum::<f32>();
            }
            covered += row_covered;
            if row_min.y + texel.y <= pivot_y && row_covered < 0.0001 {
                full_rows_below_pivot += 1;
            }
            // İki yan, elipsin en geniş satırında silüetin satır boyunca kapladığı
            // açıklığa göre ölçülür; alttaki boş satır yan payı olarak sayılmaz.
            if y == image.height() / 2 {
                let row_top = row_min.y + texel.y;
                let mut left = f32::INFINITY;
                let mut right = f32::NEG_INFINITY;
                for p in &opaque {
                    if p.min.y < row_top && p.max.y > row_min.y {
                        left = left.min(p.min.x);
                        right = right.max(p.max.x);
                    }
                }
                assert!(left.is_finite() && right.is_finite(), "Ayak satırı boş");
                sides = Vec2::new(
                    left - origin.x,
                    origin.x + sprite.custom_size.unwrap().x - right,
                ) / crate::ground::SHADOW_SCALE;
            }
        }
        Exposure {
            visible: (total - covered) / total,
            sides,
            full_rows_below_pivot,
            shift: (pivot_y - center.y) / crate::ground::SHADOW_SCALE,
        }
    }

    #[test]
    fn golge_bir_sanat_pikseli_asagida_ve_pivot_altinda_tam_gorunen_satir_birakir() {
        for (look, height) in exposure_samples() {
            let e = idle_exposure(&look, height);
            assert_eq!(e.shift, 1.0, "{}", look.folder);
            assert!(e.full_rows_below_pivot >= 1, "{}", look.folder);
        }
    }

    #[test]
    fn on_sag_ilk_bekleme_karesinde_golgenin_en_az_yuzde_kirki_gorunur() {
        for (look, height) in exposure_samples() {
            let e = idle_exposure(&look, height);
            println!(
                "{}: görünen %{:.4}, sol/sağ {:?}",
                look.folder,
                e.visible * 100.0,
                e.sides
            );
            assert!(e.visible >= 0.4, "{}: {}", look.folder, e.visible);
        }
    }

    #[test]
    fn elipsin_en_genis_satirinda_her_iki_yanda_bir_sanat_pikseli_gorunur() {
        for (look, height) in exposure_samples() {
            let e = idle_exposure(&look, height);
            assert!(
                e.sides.x >= 1.0 && e.sides.y >= 1.0,
                "{}: {:?}",
                look.folder,
                e.sides
            );
        }
    }

    #[test]
    fn ayak_olcumu_saydam_payi_ve_ust_govdeyi_dislar_ortanca_alir() {
        use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
        let info = SheetInfo {
            key: "deneme",
            frame: [40, 30],
            pivot: [20.0, 25.0],
            frames: 3,
            dirs: 1,
            durations: &[1.0; 3],
            looping: true,
            res: 20.0,
            effect: false,
        };
        let mut image = Image::new_fill(
            Extent3d {
                width: 120,
                height: 30,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            &[0, 0, 0, 0],
            TextureFormat::Rgba8UnormSrgb,
            bevy::asset::RenderAssetUsages::default(),
        );
        for frame in 0..3 {
            for y in 5..25 {
                // Üstte 30 px gövde/silah; alttaki dört satırda 8/8/20 px ayak.
                let width = if y < 21 {
                    30
                } else if frame == 2 {
                    20
                } else {
                    8
                };
                for x in 0..width {
                    image
                        .set_color_at(frame * 40 + 5 + x, y, Color::WHITE)
                        .unwrap();
                }
            }
        }
        assert_eq!(measure_foot_widths(&image, &info), [8.0; 8]);
    }

    #[test]
    fn canli_golgeler_ayak_eninin_bir_nokta_iki_katini_sanat_izgarasina_yuvarlar() {
        use EnemyKind::*;
        let enemies: Vec<_> = crate::enemy::ALL_KINDS
            .into_iter()
            .map(|kind| {
                let height = match kind {
                    Bat | Imp => 32.0,
                    FireImp => 40.0,
                    Brute => 64.0,
                    Werewolf | Demon => 80.0,
                    VampireLord | Lich | OrcWarlord | BoneKing => 128.0,
                    Dragon => 160.0,
                    DemonLord => 136.0,
                    _ => 48.0,
                } * enemy_scale(kind);
                (enemy_look(kind), height)
            })
            .collect();
        for (look, height) in HERO_LOOKS
            .iter()
            .map(|l| (l, 48.0))
            .chain(enemies.iter().map(|(l, h)| (l, *h)))
        {
            let mut anim = CharAnim::new(&test_set(look), height, 0.0);
            for state in [State::Idle, State::Walk, State::Attack] {
                anim.state = state;
                for dir in 0..8 {
                    anim.dir = dir;
                    let feet = anim.set.foot_widths[state as usize][dir as usize] * anim.scale
                        / crate::ground::SHADOW_SCALE;
                    let size = anim.shadow_texels();
                    let ratio = size.x as f32 / feet;
                    let lower = (feet * 1.1).ceil() as u32;
                    let upper = (feet * 1.3).floor() as u32;
                    if lower <= upper {
                        assert!(
                            (1.1..=1.3).contains(&ratio),
                            "{} / {state:?} / {dir}: {feet} → {} ({ratio})",
                            look.folder,
                            size.x
                        );
                    } else {
                        // Örn. 3 px ayakta [3,3–3,9] aralığında tam sanat pikseli yoktur.
                        assert!((size.x as f32 - feet * 1.2).abs() <= 0.5);
                        println!(
                            "Izgara sınırı: {} / {state:?} / {dir}: {feet:.2} → {} ({ratio:.3})",
                            look.folder, size.x
                        );
                    }
                    assert_eq!(size.y, (size.x as f32 / 3.0).round().max(3.0) as u32);
                    let image = crate::ground::foot_shadow(size);
                    assert_eq!(image.size(), size);
                    if state == State::Idle && dir == 1 {
                        let rows: Vec<_> = (0..size.y)
                            .map(|y| {
                                (0..size.x)
                                    .filter(|&x| image.get_color_at(x, y).unwrap().alpha() > 0.0)
                                    .count()
                            })
                            .collect();
                        println!("{}: {feet:.2} → {} / {rows:?}", look.folder, size.x);
                    }
                }
            }
        }
    }

    #[test]
    fn can_cubugu_golgenin_altinda_iki_sanat_pikseli_bosluk_birakir() {
        for look in &HERO_LOOKS {
            let mut anim = CharAnim::new(&test_set(look), 48.0, 0.0);
            for state in [State::Idle, State::Walk, State::Attack, State::Death] {
                anim.state = state;
                for dir in 0..8 {
                    anim.dir = dir;
                    let top = crate::player::hp_bar_y(&anim) + 2.0;
                    assert!(anim.shadow_bottom() - top >= 2.0 * crate::ground::SHADOW_SCALE);
                }
            }
        }
    }

    #[test]
    fn boss_golgesi_json_pivotunun_bir_sanat_pikseli_altinda_ve_tam_sayi_texel_olcegindedir() {
        use EnemyKind::*;
        for (kind, height) in [
            (VampireLord, 128.0),
            (Lich, 128.0),
            (Dragon, 160.0),
            (OrcWarlord, 128.0),
            (BoneKing, 128.0),
            (DemonLord, 136.0),
        ] {
            let look = enemy_look(kind);
            let mut app = App::new();
            app.init_resource::<Assets<Image>>()
                .insert_resource(ShadowArt::default())
                .add_systems(Update, (add_shadows, sync_shadows).chain());
            let anim = CharAnim::new(&test_set(&look), height, 0.0);
            let (sprite, anchor) = anim.sprite();
            let entity = app
                .world_mut()
                .spawn((anim, sprite, anchor, Transform::default()))
                .id();
            for state in [State::Idle, State::Walk, State::Attack, State::Death] {
                app.world_mut().get_mut::<CharAnim>(entity).unwrap().state = state;
                app.update();
                let world = app.world_mut();
                let shadow = world
                    .query_filtered::<Entity, With<CharacterShadow>>()
                    .single(world)
                    .unwrap();
                let anim = world.get::<CharAnim>(entity).unwrap();
                let clip = anim.set.clip(state);
                let json: serde_json::Value = serde_json::from_slice(
                    &std::fs::read(
                        std::path::Path::new(&crate::asset_root())
                            .join(format!("chars/{}.json", clip.info.key)),
                    )
                    .unwrap(),
                )
                .unwrap();
                let pivot: [f32; 2] = serde_json::from_value(json["pivot"].clone()).unwrap();
                assert_eq!(clip.info.pivot, pivot);
                assert_eq!(clip.info.res, json["resolution"].as_f64().unwrap() as f32);
                let frame: [u32; 2] = serde_json::from_value(json["frame_size"].clone()).unwrap();
                assert_eq!(clip.info.frame, frame);
                let sprite = world.get::<Sprite>(shadow).unwrap();
                let image = world
                    .resource::<Assets<Image>>()
                    .get(&sprite.image)
                    .unwrap();
                let size = sprite.custom_size.unwrap();
                assert_eq!(
                    size / image.size().as_vec2(),
                    Vec2::splat(crate::ground::SHADOW_SCALE)
                );
                let mut mass = 0.0;
                let mut moment = Vec2::ZERO;
                for y in 0..image.height() {
                    for x in 0..image.width() {
                        let alpha = image.get_color_at(x, y).unwrap().alpha();
                        mass += alpha;
                        moment += Vec2::new(x as f32 + 0.5, image.height() as f32 - y as f32 - 0.5)
                            * alpha;
                    }
                }
                let center = (moment / mass / image.size().as_vec2() - Vec2::splat(0.5)) * size
                    + world
                        .get::<Transform>(shadow)
                        .unwrap()
                        .translation
                        .truncate();
                let anchor = clip.anchor().0;
                let pivot_world = Vec2::new(
                    (pivot[0] / frame[0] as f32 - 0.5 - anchor.x) * frame[0] as f32,
                    (0.5 - pivot[1] / frame[1] as f32 - anchor.y) * frame[1] as f32,
                ) * anim.scale;
                assert!(
                    center.distance(pivot_world - Vec2::Y * crate::ground::SHADOW_SCALE)
                        <= crate::ground::SHADOW_SCALE,
                    "{}: {:?}",
                    clip.info.key,
                    center - pivot_world
                );
            }
        }
    }

    #[test]
    fn golge_butun_karakterlerde_ayakta_kalir_olumde_gizlenir_ve_silinir() {
        let looks = HERO_LOOKS.iter().map(|look| {
            (look.folder, look.idle, look.walk, look.attack, look.death)
        }).chain(crate::enemy::ALL_KINDS.into_iter().map(|kind| {
            let look = enemy_look(kind);
            (look.folder, look.idle, look.walk, look.attack, look.death)
        }));
        for (folder, idle, walk, attack, death) in looks {
            let set = test_set(&look(folder, idle, walk, attack, death));
            let mut app = App::new();
            app.init_resource::<Assets<Image>>()
                .insert_resource(ShadowArt::default())
                .add_systems(Update, (add_shadows, sync_shadows).chain());
            let anim = CharAnim::new(&set, 64.0, 0.0);
            let (sprite, anchor) = anim.sprite();
            let entity = app.world_mut().spawn((anim, sprite, anchor, Transform::default())).id();
            app.update();
            let shadow = app.world_mut().query_filtered::<Entity, With<CharacterShadow>>()
                .single(app.world()).unwrap();
            for state in [State::Idle, State::Walk, State::Attack, State::Death, State::Idle] {
                app.world_mut().get_mut::<CharAnim>(entity).unwrap().state = state;
                app.update();
                let world = app.world();
                let anim = world.get::<CharAnim>(entity).unwrap();
                let transform = world.get::<Transform>(shadow).unwrap();
                let size = world.get::<Sprite>(shadow).unwrap().custom_size.unwrap();
                assert_eq!(
                    *world.get::<Visibility>(shadow).unwrap() == Visibility::Hidden,
                    state == State::Death
                );
                assert_eq!(transform.translation, Vec3::new(0.0, -35.0, -0.5));
                assert_eq!(
                    size,
                    anim.shadow_texels().as_vec2() * crate::ground::SHADOW_SCALE
                );
                assert!(size.x > size.y && size.y > 0.0);
                assert_eq!(size % crate::ground::SHADOW_SCALE, Vec2::ZERO);
            }
            app.world_mut().entity_mut(entity).insert(Downed);
            app.update();
            assert_eq!(*app.world().get::<Visibility>(shadow).unwrap(), Visibility::Hidden);
            app.world_mut().entity_mut(entity).remove::<Downed>();
            app.update();
            assert_eq!(*app.world().get::<Visibility>(shadow).unwrap(), Visibility::Inherited);
            app.world_mut().despawn(entity);
            assert!(app.world().get_entity(shadow).is_err());
        }
    }
}
