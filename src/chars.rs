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
    /// Bossların özel hareketleri (`BossMove` sırasıyla)
    moves: [Option<&'static str>; 4],
}

const fn look(folder: &'static str, idle: &'static str, walk: &'static str, attack: &'static str, death: &'static str) -> Look {
    Look { folder, idle, walk, attack, death, moves: [None; 4] }
}

/// Konuk boss: 48 piksel boyunda Movix çizimi (`walk` ve `attack` gövdesine göre değişir)
const fn guest(folder: &'static str, walk: &'static str, attack: &'static str) -> Look {
    Look { folder, idle: "Idle_Loop_48_three_quarter", walk, attack, death: "Death01_48_three_quarter", moves: [Some("Hero_Cast_48_three_quarter"), Some("Roar_48_three_quarter"), Some("Ground_Slam_48_three_quarter"), Some("Roar_48_three_quarter")] }
}

const WALK48: &str = "Walk_Loop_48_three_quarter";
const RUN48: &str = "Run_Loop_48_three_quarter";
const HEAVY48: &str = "Heavy_Attack_48_three_quarter";
const STRIKE48: &str = "Sword_Attack_48_three_quarter";
const BITE48: &str = "Bite_48_three_quarter";

/// Özel saldırı animasyonları olan boss hareketleri
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BossMove {
    /// Uzaktan saldırı: ejderhanın ateş nefesi, örümceğin ağ atışı
    Shot = 0,
    Roar = 1,
    /// Yere vurma
    Slam = 2,
    /// Canı yarıya inince öfkelenme
    Enrage = 3,
}

const IDLE: &str = "Idle_Loop_32_three_quarter";
const WALK: &str = "Walk_Loop_32_three_quarter";
const SWORD: &str = "Sword_Attack_32_three_quarter";
const SPELL: &str = "Spell_Simple_Shoot_32_three_quarter";
const CAST: &str = "Hero_Cast_32_three_quarter";
const BOW: &str = "Bow_Shoot_32_three_quarter";
const BITE: &str = "Bite_32_three_quarter";
const DEATH: &str = "Death01_32_three_quarter";

/// Kahramanların görselleri (HEROES sırasıyla: Avcı, Büyücü, Şövalye, Rahip, Çağırıcı)
const HERO_LOOKS: [Look; 5] = [
    look("kahramanlar/avci", IDLE, WALK, BOW, DEATH),
    look("kahramanlar/buyucu", IDLE, WALK, CAST, DEATH),
    look("kahramanlar/sovalye", IDLE, WALK, SWORD, DEATH),
    look("kahramanlar/rahip", IDLE, WALK, CAST, DEATH),
    look("kahramanlar/cagirici", "Idle_Loop_32_three_quarter", "Walk_Loop_32_three_quarter", "Hero_Cast_32_three_quarter", "Death01_32_three_quarter"),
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
        VampireCount => look("dusmanlar/vampir_kontu", IDLE, WALK, SWORD, DEATH),
        Boar => look("dusmanlar/yaban_domuzu", IDLE, WALK, BITE, DEATH),
        Bloat => look("dusmanlar/siskin_ceset", IDLE, WALK, BITE, DEATH),
        Slime | Slimeling => look("dusmanlar/balcik", IDLE, WALK, SWORD, DEATH),
        Witch => look("dusmanlar/cadi", IDLE, WALK, CAST, DEATH),
        Shade => look("dusmanlar/golge", IDLE, WALK, SWORD, DEATH),
        Archer => look("dusmanlar/okcu", IDLE, WALK, BOW, DEATH),
        // Ölüleri çağırırken asasını kaldırır (Roar)
        Necromancer => Look { moves: [None, Some("Summon_32_three_quarter"), None, None], ..look("dusmanlar/nekromant", "Idle_Loop_32_three_quarter", "Walk_Loop_32_three_quarter", "Hero_Cast_32_three_quarter", "Death01_32_three_quarter") },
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
        // İri pikselli 2 boyutlu çizimler: tek satır, sola yürürken aynalanır
        Dragon => Look {
            moves: [Some("Shot_2d"), Some("Roar_2d"), Some("Slam_2d"), Some("Roar_2d")],
            ..look("bosslar/kizil_ejderha", "Idle_2d", "Walk_2d", "Attack_2d", "Death_2d")
        },
        SpiderQueen => Look {
            moves: [Some("Shot_2d"), Some("Roar_2d"), Some("Slam_2d"), Some("Roar_2d")],
            ..look("bosslar/orumcek_ana", "Idle_2d", "Walk_2d", "Attack_2d", "Death_2d")
        },
        StoneGolem => Look {
            moves: [
                Some("Hero_Cast_48_three_quarter"),
                Some("Roar_48_three_quarter"),
                Some("Ground_Slam_48_three_quarter"),
                Some("Roar_48_three_quarter"),
            ],
            ..look(
                "bosslar/tas_golem",
                "Idle_Loop_48_three_quarter",
                "Walk_Loop_48_three_quarter",
                "Heavy_Attack_48_three_quarter",
                "Death01_48_three_quarter",
            )
        },
        AncientRoot => guest("bosslar/kadim_kok", WALK48, HEAVY48),
        RavenQueen => guest("bosslar/kuzgun_kralice", WALK48, STRIKE48),
        MoonStag => guest("bosslar/ay_geyigi", RUN48, BITE48),
        HeadlessRider => guest("bosslar/bassiz_suvari", RUN48, BITE48),
        PatchworkGiant => guest("bosslar/dikisli_dev", WALK48, HEAVY48),
        WailQueen => guest("bosslar/agit_kralicesi", WALK48, STRIKE48),
        Minotaur => guest("bosslar/minotor", WALK48, HEAVY48),
        GazeTyrant => guest("bosslar/goz_tirani", WALK48, STRIKE48),
        LavaWorm => guest("bosslar/lav_solucani", WALK48, STRIKE48),
        MimicKing => guest("bosslar/mimik_kral", WALK48, STRIKE48),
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
    moves: [Option<Clip>; 4],
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum State {
    Idle = 0,
    Walk = 1,
    Attack = 2,
    Death = 3,
    /// Boss özel hareketi (hangisi olduğu `CharAnim::special`)
    Special = 4,
}

impl CharSet {
    fn load(l: &Look, server: &AssetServer, layouts: &mut Assets<TextureAtlasLayout>) -> Self {
        let mut clip = |name: &str| Clip::load(sheet(&format!("{}/{}", l.folder, name)), server, layouts);
        let clips = [clip(l.idle), clip(l.walk), clip(l.attack), clip(l.death)];
        Self { clips, moves: l.moves.map(|m| m.map(&mut clip)) }
    }

    fn clip(&self, s: State) -> &Clip {
        &self.clips[s as usize]
    }

    /// Bekleme animasyonunun sayfası
    pub fn idle(&self) -> &Clip {
        self.clip(State::Idle)
    }

    /// Ön (kameraya dönük) bekleme karesi: menülerde portre olarak kullanılır
    pub fn portrait(&self) -> (ImageNode, Vec2) {
        let c = self.clip(State::Idle);
        let size = Vec2::new(c.info.frame[0] as f32, c.info.frame[1] as f32);
        (c.ui(c.row_index(FRONT, 0)), size)
    }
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

/// Gizli sürpriz Ay Tilkisi'nin görselleri (bkz. `secret`): kaçarken koşar
pub fn moon_fox_set(server: &AssetServer, layouts: &mut Assets<TextureAtlasLayout>) -> CharSet {
    let l = look("dusmanlar/ay_tilkisi", "Idle_Loop_32_three_quarter", "Run_Loop_32_three_quarter", BITE, DEATH);
    CharSet::load(&l, server, layouts)
}

/// Çağırıcı'nın yaratıkları: ruh kurdu, kemik muhafız, ruh ayısı (bkz. summons.rs)
pub fn minion_sets(server: &AssetServer, layouts: &mut Assets<TextureAtlasLayout>) -> [CharSet; 3] {
    const RUN: &str = "Run_Loop_32_three_quarter";
    [
        ("yaratiklar/ruh_kurdu", RUN, BITE),
        ("yaratiklar/kemik_muhafiz", "Walk_Loop_32_three_quarter", "Sword_Attack_32_three_quarter"),
        ("yaratiklar/ruh_ayisi", RUN, "Ground_Slam_32_three_quarter"),
    ]
    .map(|(folder, walk, attack)| CharSet::load(&look(folder, "Idle_Loop_32_three_quarter", walk, attack, DEATH), server, layouts))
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
    /// `State::Special` iken oynayan boss hareketi
    special: BossMove,
    frame: u32,
    timer: f32,
    dir: u32,
    /// Ağır yürüyüş (boss)
    heavy: bool,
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
            special: BossMove::Shot,
            frame: 0,
            timer: 0.0,
            dir: 1,
            heavy: false,
            last: None,
            speed: 0.0,
        };
        let info = a.set.clip(State::Idle).info;
        a.frame = (phase * info.frames as f32) as u32 % info.frames;
        a
    }

    /// Nefes ışınının çıktığı ağız: iki boyutlu ejderha yalnız sağa / sola bakar
    pub fn dragon_mouth(&self) -> Vec2 {
        Vec2::new(if self.dir == 3 { -108.0 } else { 108.0 }, -16.0)
    }

    /// Başlangıç görseli
    pub fn sprite(&self) -> (Sprite, Anchor) {
        let c = self.clip();
        c.sprite(self.scale, c.row_index(self.dir, self.frame))
    }

    /// Şu anki durumun klibi
    fn clip(&self) -> &Clip {
        match self.state {
            State::Special => self.set.moves[self.special as usize].as_ref().unwrap_or_else(|| self.set.clip(State::Attack)),
            s => self.set.clip(s),
        }
    }
}

impl CharAnim {
    /// Bu hareketin `frame` karesine kadar geçen süre ve toplam süresi (görseli yoksa None)
    pub fn move_times(&self, m: BossMove, frame: usize) -> Option<(f32, f32)> {
        let d = self.set.moves[m as usize].as_ref()?.info.durations;
        let total: f32 = d.iter().sum();
        let speed = (total / SPECIAL_MAX).max(1.0);
        Some((d.iter().take(frame).sum::<f32>() / speed, total / speed))
    }
}

/// Eklenince saldırı animasyonu bir kez oynar; karakter verilen yöne döner
#[derive(Component)]
pub struct PlayAttack(pub Vec2);

/// Eklenince boss özel hareketi bir kez oynar; o hareketin görseli yoksa bir şey olmaz
#[derive(Component)]
pub struct PlayMove(pub BossMove, pub Vec2);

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
const SPECIAL_MAX: f32 = 1.3;
const CORPSE_FADE: f32 = 0.5;
const BOSS_CORPSE_FADE: f32 = 2.0;

pub struct CharsPlugin;

impl Plugin for CharsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, load).add_systems(
            Update,
            (start_attacks, start_moves, animate, corpses)
                .chain()
                .after(GameSet::Movement)
                .before(GameSet::Spatial)
                .run_if(in_state(GameState::Playing)),
        );
    }
}

fn load(mut commands: Commands, server: Res<AssetServer>, mut layouts: ResMut<Assets<TextureAtlasLayout>>) {
    let heroes = HERO_LOOKS.iter().map(|l| CharSet::load(l, &server, &mut layouts)).collect();
    commands.insert_resource(CharArt { heroes });
}

/// Hareket yönünden sayfa satırı. Vampire Survivors gibi yalnızca sağ / sol: karakter hep
/// kameraya dönük kalır (önden sağ = 1, önden sol = 3). Dikey yürürken son baktığı yön korunur.
fn dir_row(v: Vec2, current: u32) -> u32 {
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

fn start_moves(mut commands: Commands, mut q: Query<(Entity, &PlayMove, &mut CharAnim)>) {
    for (e, p, mut a) in &mut q {
        commands.entity(e).remove::<PlayMove>();
        if a.state == State::Death || a.set.moves[p.0 as usize].is_none() {
            continue;
        }
        if p.1 != Vec2::ZERO {
            a.dir = dir_row(p.1, a.dir);
        }
        a.special = p.0;
        a.state = State::Special;
        a.frame = 0;
        a.timer = 0.0;
    }
}

#[allow(clippy::type_complexity)]
fn animate(time: Res<Time>, mut q: Query<(&mut CharAnim, &mut Sprite, &mut Anchor, &Transform, Has<Downed>, Has<crate::enemy::Boss>, Option<&crate::beam::BreathPose>)>) {
    let dt = time.delta_secs();
    if dt <= 0.0 {
        return;
    }
    for (mut a, mut sprite, mut anchor, t, down, boss, breath) in &mut q {
        if boss {
            a.heavy = true;
        }
        let pos = t.translation.truncate();
        let delta = a.last.map_or(Vec2::ZERO, |l| pos - l);
        a.last = Some(pos);
        let moving = delta.length_squared() > 0.01;
        let speed = delta.length() / dt;
        a.speed += (speed - a.speed) * (dt * 8.0).min(1.0);
        // Saldırırken hedefe bakar; yoksa gittiği yöne
        if moving && !down && !matches!(a.state, State::Attack | State::Special) {
            a.dir = dir_row(delta, a.dir);
        }

        // Duruma karar ver
        let want = if down {
            State::Death
        } else if matches!(a.state, State::Attack | State::Special) {
            a.state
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

        let info = a.clip().info;
        let rate = match a.state {
            // Ağır bosslar ayak kaydırmasın diye daha yavaş adım atar
            State::Walk if a.heavy => (a.speed / 75.0).clamp(0.6, 1.8),
            State::Walk => (a.speed / 70.0).clamp(0.8, 2.0),
            State::Idle => 1.0,
            State::Attack => rate_for(info, ATTACK_MAX),
            State::Death => rate_for(info, DEATH_MAX),
            State::Special => rate_for(info, SPECIAL_MAX),
        };
        a.timer += dt * rate;
        a.frame = a.frame.min(info.frames - 1);
        while a.timer >= info.durations[a.frame as usize] {
            a.timer -= info.durations[a.frame as usize];
            if a.frame + 1 < info.frames {
                a.frame += 1;
            } else if info.looping {
                a.frame = 0;
            } else if matches!(a.state, State::Attack | State::Special) {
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

        // Nefes boyunca ejderha ağzı açık atış karesinde bekler
        if let Some(breath) = breath.filter(|_| !down && a.state != State::Death) {
            a.dir = dir_row(breath.0, a.dir);
            a.special = BossMove::Shot;
            a.state = State::Special;
            a.frame = 2;
            a.timer = 0.0;
        }
        let c = a.clip();
        c.apply(&mut sprite, &mut anchor, a.scale, c.row_index(a.dir, a.frame));
        // 8 yönlü sayfada her yön ayrı çizili; tek satırlı 2 boyutlu boss sağa bakar, sola aynalanır
        sprite.flip_x = c.info.dirs == 1 && a.dir == 3;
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
        special: anim.special,
        frame: 0,
        timer: 0.0,
        dir: anim.dir,
        heavy: anim.heavy,
        last: None,
        speed: 0.0,
    };
    a.last = Some(t.translation.truncate());
    let (sprite, anchor) = a.sprite();
    commands.spawn((
        // Boss cesedi yerde biraz daha kalır
        Corpse { fade: if anim.heavy { BOSS_CORPSE_FADE } else { CORPSE_FADE } },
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
        sprite.color = Color::WHITE.with_alpha((c.fade / CORPSE_FADE).min(1.0));
    }
}
