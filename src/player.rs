//! Oyuncular (1-3 kişi, yerel ortak oyun).
//!
//! Her oyuncu kendi varlığında taşır: aygıt (klavye / kol), statlar, envanter, durum, can.
//! Tecrübe, seviye ve altın ortaktır (pickups.rs). Kamera yaşayan oyuncuların ortasını izler,
//! oyuncu sayısına göre uzaklaşır ve oyuncuların ekrandan çıkmasına izin vermez.

use crate::heroes::HEROES;
use crate::hud::ShowBanner;
use crate::input::{Bindings, Device, move_vector};
use crate::items::Inventory;
use crate::save::SaveData;
use crate::sfx::{PlaySfx, Sfx};
use crate::skills::apply_powerups;
use crate::spatial::EnemyGrid;
use crate::stages::Selection;
use crate::{GameEntity, GameSet, GameState};
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

pub const PLAYER_RADIUS: f32 = 14.0;
pub const BASE_SPEED: f32 = 170.0;
const PLAYER_SIZE: f32 = 48.0;
const HP_BAR_HEIGHT: f32 = 4.0;

pub(crate) fn hp_bar_y(anim: &crate::chars::CharAnim) -> f32 {
    anim.shadow_bottom() - 2.0 * crate::ground::SHADOW_SCALE - HP_BAR_HEIGHT * 0.5
}
/// Hasar aldıktan sonraki dokunulmazlık süresi.
const IFRAMES: f32 = 0.35;

/// Oyuncu numarasına göre renk (can barı ve etiket)
pub const PLAYER_COLORS: [Color; 3] =
    [Color::srgb(0.95, 0.25, 0.25), Color::srgb(0.3, 0.6, 1.0), Color::srgb(0.35, 0.9, 0.4)];

#[derive(Component)]
pub struct Player {
    /// 0, 1, 2
    pub id: u8,
    pub device: Device,
}

/// Canı biten (oyundan düşmüş) oyuncu
#[derive(Component)]
pub struct Downed;

#[derive(Component)]
pub struct Health {
    pub cur: f32,
    pub max: f32,
}

#[derive(Component)]
pub struct PlayerState {
    pub facing: Vec2,
    pub invuln: f32,
    /// Bu koşuda kullanılan diriliş hakları
    pub revivals_used: u32,
    /// Bu koşuda kullanılan seçenek yenileme / atlama / yasaklama hakları
    pub rerolls_used: u32,
    pub skips_used: u32,
    pub banishes_used: u32,
    /// Kutsal Hale silahının tik zamanlayıcısı ve vuruş parlaması (1 → 0 söner)
    pub aura_timer: f32,
    /// Yavaşlatılmışsa kalan süre (örümcek ağı, buz alanı)
    pub slow: f32,
    pub aura_pulse: f32,
    /// Dönen Baltalar silahı: açı ve oluşturulan balta sayısı
    pub orbit_angle: f32,
    pub orbit_spawned: u32,
}

impl Default for PlayerState {
    fn default() -> Self {
        Self {
            facing: Vec2::X,
            invuln: 0.0,
            revivals_used: 0,
            rerolls_used: 0,
            skips_used: 0,
            banishes_used: 0,
            aura_timer: 0.0,
            slow: 0.0,
            aura_pulse: 0.0,
            orbit_angle: 0.0,
            orbit_spawned: 0,
        }
    }
}

/// Oyuncu statları (rapor bölüm 3.1). Kahraman + güçlendirmeler + pasiflerden hesaplanır.
#[derive(Component, Clone)]
pub struct Stats {
    pub max_hp: f32,
    pub recovery: f32,
    pub armor: f32,
    pub move_speed: f32,
    pub might: f32,
    pub area: f32,
    pub cooldown: f32,
    pub amount: u32,
    pub speed: f32,
    pub duration: f32,
    pub magnet: f32,
    pub luck: f32,
    pub growth: f32,
    pub curse: f32,
    /// Altın kazancı çarpanı
    pub greed: f32,
    /// Ölünce dirilme hakkı
    pub revival: u32,
    /// Seviye atlama ekranında seçenekleri yenileme hakkı
    pub rerolls: u32,
    /// Seviye atlama seçimini atlama (tecrübe verir) hakkı
    pub skips: u32,
    /// Bir eşyayı koşu boyunca havuzdan çıkarma hakkı
    pub banishes: u32,
    /// Yenileme/atlama/yasaklama hakkının harcanmama şansı
    pub preserve: f32,
    /// Ek düşman sayısı
    pub charm: u32,
    /// Düşmanın zararsız doğma şansı
    pub defang: f32,
    /// Öldürme başına yenilenen can
    pub lifesteal: f32,
}

impl Default for Stats {
    fn default() -> Self {
        Self {
            max_hp: 100.0,
            recovery: 0.0,
            armor: 0.0,
            move_speed: 0.0,
            might: 0.0,
            area: 0.0,
            cooldown: 0.0,
            amount: 0,
            speed: 0.0,
            duration: 0.0,
            magnet: 0.0,
            luck: 0.0,
            growth: 0.0,
            curse: 0.0,
            greed: 0.0,
            revival: 0,
            rerolls: 0,
            skips: 0,
            banishes: 0,
            preserve: 0.0,
            charm: 0,
            defang: 0.0,
            lifesteal: 0.0,
        }
    }
}

/// Seçilen kahramanın temel statları + güçlendirmeler (pasifler bunun üstüne eklenir).
#[derive(Component, Clone, Default)]
pub struct HeroBase(pub Stats);

/// Oyuncunun can barı (sahibini izler)
#[derive(Component)]
struct HpBar {
    owner: Entity,
    fill: bool,
}

/// Ortak oyunda oyuncunun başının üstündeki "P1" etiketi
#[derive(Component)]
struct NameTag(Entity);

/// Ortak oyunda oyuncunun altındaki tecrübe çubuğu
#[derive(Component)]
struct XpBar {
    owner: Entity,
    id: u8,
    fill: bool,
}

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::Starting), spawn_players)
            .add_systems(Update, (player_move, leash, camera_follow).chain().in_set(GameSet::Movement))
            .add_systems(Update, (contact_damage, regen).in_set(GameSet::Collision))
            .add_systems(Update, update_bars.after(GameSet::Pickup));
    }
}

// ---------- Yardımcılar (diğer modüller de kullanır) ----------

/// Yaşayan oyuncuların ortası
pub fn centroid(points: impl IntoIterator<Item = Vec2>) -> Option<Vec2> {
    let (sum, n) = points.into_iter().fold((Vec2::ZERO, 0.0), |(s, n), p| (s + p, n + 1.0));
    (n > 0.0).then(|| sum / n)
}

/// En yakın oyuncu (varlık, konum)
pub fn nearest(points: &[(Entity, Vec2)], pos: Vec2) -> Option<(Entity, Vec2)> {
    points.iter().copied().min_by(|a, b| a.1.distance_squared(pos).total_cmp(&b.1.distance_squared(pos)))
}

/// Oyuncu sayısına göre kamera yakınlaştırması (kalabalıkta biraz uzaklaşır)
fn zoom_for(players: usize) -> f32 {
    match players {
        0 | 1 => crate::CAMERA_ZOOM,
        _ => 1.0,
    }
}

// ---------- Sistemler ----------

fn spawn_players(mut commands: Commands, chars: Res<crate::chars::CharArt>, sel: Res<Selection>, save: Res<SaveData>) {
    let n = sel.party.len();
    for (i, slot) in sel.party.iter().enumerate() {
        let hero = &HEROES[slot.hero.min(HEROES.len() - 1)];
        let mut inv = Inventory::starting(hero.weapon, slot.hero.min(HEROES.len() - 1));
        // Rahip: hale yalnızca yakına vurur, kutsal su uzaktaki kalabalığa yetişir
        if slot.hero == crate::holy::PRIEST {
            inv.weapons.push(crate::items::WeaponSlot {
                kind: crate::weapons::WeaponKind::HolyWater,
                level: 1,
                timer: 0.8,
                evolved: false,
                mark: crate::items::Mark::None,
            });
        }
        let mut base = hero.base_stats();
        // Kalıcı güçlendirmeler (dükkândan alınanlar)
        apply_powerups(&save, &mut base);
        let stats = inv.stats_at(&base, 1);
        let anim = crate::chars::CharAnim::new(chars.hero(slot.hero), PLAYER_SIZE, i as f32 * 0.3);
        let (sprite, anchor) = anim.sprite();
        let bar_y = hp_bar_y(&anim);
        // Oyuncular yan yana başlasın
        let x = (i as f32 - (n as f32 - 1.0) * 0.5) * 60.0;

        let player = commands
            .spawn((
                Player { id: i as u8, device: slot.device },
                crate::holy::Hero(slot.hero.min(HEROES.len() - 1)),
                GameEntity,
                Health { cur: stats.max_hp, max: stats.max_hp },
                PlayerState::default(),
                HeroBase(base),
                stats,
                inv,
                sprite,
                anchor,
                anim,
                Transform::from_xyz(x, 0.0, 10.0),
            ))
            .id();
        commands.spawn((
            HpBar { owner: player, fill: false },
            GameEntity,
            Sprite::from_color(Color::srgb(0.15, 0.0, 0.0), Vec2::new(34.0, HP_BAR_HEIGHT)),
            Transform::from_xyz(x, bar_y, 11.0),
        ));
        commands.spawn((
            HpBar { owner: player, fill: true },
            GameEntity,
            Sprite::from_color(PLAYER_COLORS[i % 3], Vec2::new(34.0, HP_BAR_HEIGHT)),
            Transform::from_xyz(x, bar_y, 12.0),
        ));
        if n > 1 {
            for fill in [false, true] {
                commands.spawn((
                    XpBar { owner: player, id: i as u8, fill },
                    GameEntity,
                    Sprite::from_color(
                        if fill {
                            Color::srgb(0.3, 0.6, 1.0)
                        } else {
                            Color::srgb(0.05, 0.08, 0.2)
                        },
                        Vec2::new(34.0, 3.0),
                    ),
                    Transform::from_xyz(x, bar_y - 5.0, if fill { 12.0 } else { 11.0 }),
                ));
            }
            commands.spawn((
                NameTag(player),
                GameEntity,
                Text2d(format!("P{}", i + 1)),
                TextFont::from_font_size(14.0),
                TextColor(PLAYER_COLORS[i % 3]),
                Transform::from_xyz(x, 34.0, 12.0),
            ));
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn player_move(
    keys: Res<ButtonInput<KeyCode>>,
    pads: Query<(Entity, &Gamepad)>,
    bindings: Res<Bindings>,
    time: Res<Time>,
    clock: Res<crate::RunClock>,
    mut q: Query<(&Player, &Stats, &mut PlayerState, &mut Transform, &mut Sprite), Without<Downed>>,
    blessings: Res<crate::events::Blessings>,
) {
    for (p, stats, mut state, mut t, mut sprite) in &mut q {
        let dir = match p.device {
            Device::Bot(n) => crate::testmode::auto_direction(&clock, n),
            d => move_vector(d, &keys, &pads, &bindings),
        };
        if dir != Vec2::ZERO {
            state.facing = dir.normalize_or(state.facing);
            if dir.x.abs() > 0.1 {
                sprite.flip_x = dir.x < 0.0;
            }
        }
        let slowed = state.slow > 0.0;
        state.slow = (state.slow - time.delta_secs()).max(0.0);
        let speed = BASE_SPEED * (1.0 + stats.move_speed) * if slowed { 0.55 } else { 1.0 } * blessings.speed_mult();
        t.translation += (dir * speed * time.delta_secs()).extend(0.0);

        // Hasar alınca kısa süre kırmızı, yavaşlatılmışken mavimsi
        sprite.color = if state.invuln > 0.0 {
            Color::srgb(1.0, 0.35, 0.35)
        } else if slowed {
            Color::srgb(0.6, 0.8, 1.0)
        } else {
            Color::WHITE
        };
    }
}

/// Ortak oyunda oyuncular ekranın dışına çıkamaz (kamera hepsini göstermeli).
fn leash(
    windows: Query<&Window, With<PrimaryWindow>>,
    mut players: Query<&mut Transform, (With<Player>, Without<Downed>)>,
) {
    let n = players.iter().count();
    if n < 2 {
        return;
    }
    let Some(c) = centroid(players.iter().map(|t| t.translation.truncate())) else { return };
    let size = windows.single().map(|w| Vec2::new(w.width(), w.height())).unwrap_or(Vec2::new(1280.0, 720.0));
    let half = (size * zoom_for(n) * 0.5 - Vec2::splat(50.0)).max(Vec2::splat(100.0));
    for mut t in &mut players {
        let p = t.translation.truncate();
        let clamped = p.clamp(c - half, c + half);
        t.translation.x = clamped.x;
        t.translation.y = clamped.y;
    }
}

fn camera_follow(
    players: Query<(&Transform, Has<Downed>), With<Player>>,
    mut cam: Query<(&mut Transform, &mut Projection), (With<Camera2d>, Without<Player>)>,
) {
    let Ok((mut c, mut proj)) = cam.single_mut() else { return };
    let n = players.iter().count();
    if let Some(p) = centroid(players.iter().filter(|(_, down)| !down).map(|(t, _)| t.translation.truncate())) {
        let p = crate::pixel_grid::snap(p, zoom_for(n));
        c.translation.x = p.x;
        c.translation.y = p.y;
    }
    if let Projection::Orthographic(o) = &mut *proj {
        o.scale = zoom_for(n);
    }
}

/// Oyuncuya değen tüm düşmanların hasarı toplanır, zırh düşülür.
#[allow(clippy::too_many_arguments)]
fn contact_damage(
    mut commands: Commands,
    time: Res<Time>,
    grid: Res<EnemyGrid>,
    mut q: Query<(Entity, &Player, &Stats, &mut PlayerState, &Transform, &mut Health, &mut Visibility), Without<Downed>>,
    bolts: Query<(Entity, &Transform, &crate::enemy::EnemyBolt), Without<Player>>,
    hazards: Query<(&Transform, &crate::abilities::EnemyHazard), Without<Player>>,
    beams: Query<(&Transform, &crate::beam::DragonBeam), Without<Player>>,
    mut run: ResMut<crate::scoreboard::RunStats>,
    mut buzz: MessageWriter<crate::rumble::RumbleMsg>,
    clock: Res<crate::RunClock>,
    mut next: ResMut<NextState<GameState>>,
    mut sfx: MessageWriter<PlaySfx>,
    mut banner: MessageWriter<ShowBanner>,
) {
    let alive_before = q.iter().count();
    let mut downed = 0;
    for (e, p, stats, mut state, t, mut hp, mut vis) in &mut q {
        state.invuln -= time.delta_secs();
        if state.invuln > 0.0 {
            continue;
        }
        let pos = t.translation.truncate();
        let mut total = 0.0;
        grid.query(pos, PLAYER_RADIUS, |en| {
            if en.pos.distance_squared(pos) < (en.radius + PLAYER_RADIUS).powi(2) {
                total += en.damage;
            }
        });
        // Düşman mermileri
        for (be, bt, bolt) in &bolts {
            if bt.translation.truncate().distance_squared(pos) < bolt.hit_radius.powi(2) {
                total += bolt.damage;
                state.slow = state.slow.max(bolt.slow);
                commands.entity(be).despawn();
            }
        }
        // Patlayan / yanan alanlar
        for (ht, h) in &hazards {
            if h.active() && ht.translation.truncate().distance_squared(pos) < (h.radius + PLAYER_RADIUS * 0.5).powi(2) {
                total += h.damage;
                state.slow = state.slow.max(h.slow);
            }
        }
        // Nefes yalnız ortak tick anında, eksen boyunca 32 px kalın dikdörtgende vurur.
        for (bt, beam) in &beams {
            if beam.hit_tick && beam.contains(bt.translation.truncate(), pos) {
                total += beam.damage;
            }
        }
        if total <= 0.0 {
            continue;
        }
        let hit = (total - stats.armor).max(1.0);
        run.get(p.id).taken += hit.min(hp.cur.max(0.0));
        hp.cur -= hit;
        state.invuln = IFRAMES;
        sfx.write(PlaySfx(Sfx::Hurt));
        if hp.cur > 0.0 {
            buzz.write(crate::rumble::RumbleMsg::to(p.id, crate::rumble::Buzz::Hurt));
            continue;
        }
        if stats.revival > state.revivals_used {
            buzz.write(crate::rumble::RumbleMsg::to(p.id, crate::rumble::Buzz::Revive));
            // Diriliş: yarım canla geri dön, kısa süre dokunulmaz ol
            state.revivals_used += 1;
            hp.cur = hp.max * 0.5;
            state.invuln = 2.5;
            let who = if alive_before > 1 { format!("P{} ", p.id + 1) } else { String::new() };
            banner.write(ShowBanner(format!("{who}{}", crate::lang::t("DİRİLDİ!", "REVIVED!")), Color::srgb(0.6, 1.0, 0.7)));
        } else {
            hp.cur = 0.0;
            commands.entity(e).insert(Downed);
            run.get(p.id).downed_at = Some(clock.elapsed);
            buzz.write(crate::rumble::RumbleMsg::to(p.id, crate::rumble::Buzz::Down));
            let _ = &mut vis;
            downed += 1;
            if alive_before > 1 {
                // Ortak oyunda arkadaşı hayatta kalırsa 30 sn sonra geri döner (bkz. respawn.rs)
                commands.entity(e).insert(crate::respawn::Respawn(crate::respawn::RESPAWN_TIME));
                banner.write(ShowBanner(
                    format!("P{} {}", p.id + 1, crate::lang::t("DÜŞTÜ! 30 sn dayan, geri dönecek", "IS DOWN! Hold on 30s, they will return")),
                    Color::srgb(1.0, 0.4, 0.4),
                ));
            }
        }
    }
    if downed >= alive_before && alive_before > 0 {
        next.set(GameState::GameOver);
    }
}

fn regen(time: Res<Time>, mut q: Query<(&Stats, &mut Health), (With<Player>, Without<Downed>)>) {
    for (stats, mut hp) in &mut q {
        hp.max = stats.max_hp;
        hp.cur = (hp.cur + stats.recovery * time.delta_secs()).min(hp.max);
    }
}

#[allow(clippy::type_complexity)]
fn update_bars(
    progress: Res<crate::pickups::Progress>,
    players: Query<(&Transform, &Health, Has<Downed>, &crate::chars::CharAnim), With<Player>>,
    mut bars: Query<
        (&HpBar, &mut Transform, &mut Sprite, &mut Visibility),
        (Without<Player>, Without<XpBar>),
    >,
    mut xp_bars: Query<
        (&XpBar, &mut Transform, &mut Sprite, &mut Visibility),
        (Without<Player>, Without<HpBar>),
    >,
    mut tags: Query<
        (&NameTag, &mut Transform, &mut Visibility, &mut Text2d),
        (Without<Player>, Without<HpBar>, Without<XpBar>),
    >,
) {
    for (bar, mut t, mut s, mut vis) in &mut xp_bars {
        let Ok((p, _, down, anim)) = players.get(bar.owner) else {
            continue;
        };
        *vis = if down {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
        let lv = progress.get(bar.id);
        let ratio = (lv.xp as f32 / lv.next.max(1) as f32).clamp(0.0, 1.0);
        t.translation.x = p.translation.x;
        t.translation.y = p.translation.y + hp_bar_y(anim) - 5.0;
        if bar.fill {
            s.custom_size = Some(Vec2::new(34.0 * ratio, 3.0));
            t.translation.x -= 17.0 * (1.0 - ratio);
        }
    }
    for (bar, mut t, mut s, mut vis) in &mut bars {
        let Ok((p, hp, down, anim)) = players.get(bar.owner) else {
            continue;
        };
        *vis = if down {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
        let ratio = (hp.cur / hp.max).clamp(0.0, 1.0);
        t.translation.x = p.translation.x;
        t.translation.y = p.translation.y + hp_bar_y(anim);
        if bar.fill {
            s.custom_size = Some(Vec2::new(34.0 * ratio, HP_BAR_HEIGHT));
            t.translation.x -= 17.0 * (1.0 - ratio);
        }
    }
    for (tag, mut t, mut vis, mut text) in &mut tags {
        let Ok((p, _, down, _)) = players.get(tag.0) else {
            continue;
        };
        // "P2 Sv 5": kimin hangi seviyede olduğu bir bakışta görünsün
        if let Some(id) = text.0.chars().nth(1).and_then(|c| c.to_digit(10)) {
            let label = format!("P{} {} {}", id, crate::lang::t("Sv", "Lv"), progress.get(id as u8 - 1).level);
            if text.0 != label {
                text.0 = label;
            }
        }
        *vis = if down { Visibility::Hidden } else { Visibility::Inherited };
        t.translation.x = p.translation.x;
        t.translation.y = p.translation.y + 34.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mermi_oyuncu_merkezinden_tanimli_esikte_hasar_ve_yavaslatma_verir() {
        use bevy::ecs::system::RunSystemOnce;
        for radius in [21.0, 24.0] {
            for distance in [20.9, 21.0, 23.9, 24.0, 26.0] {
                let mut app = App::new();
                app.init_resource::<Time>()
                    .init_resource::<EnemyGrid>()
                    .init_resource::<crate::scoreboard::RunStats>()
                    .init_resource::<crate::RunClock>()
                    .init_resource::<NextState<GameState>>()
                    .add_message::<crate::rumble::RumbleMsg>()
                    .add_message::<PlaySfx>()
                    .add_message::<ShowBanner>();
                let world = app.world_mut();
                let player = world.spawn((
                    Player { id: 0, device: Device::Bot(0) }, Stats::default(),
                    PlayerState::default(), Transform::default(),
                    Health { cur: 100.0, max: 100.0 }, Visibility::default(),
                )).id();
                let bolt = world.spawn((
                    crate::enemy::EnemyBolt { hit_radius: radius, vel: Vec2::ZERO, damage: 10.0,
                        life: 4.0, pulse: false, slow: 1.5, pool: None },
                    Transform::from_xyz(distance, 0.0, 0.0),
                )).id();
                world.run_system_once(contact_damage).unwrap();
                let hit = distance < radius;
                assert_eq!(world.get::<Health>(player).unwrap().cur, if hit { 90.0 } else { 100.0 });
                assert_eq!(world.get::<PlayerState>(player).unwrap().slow, if hit { 1.5 } else { 0.0 });
                assert_eq!(world.get::<crate::enemy::EnemyBolt>(bolt).is_none(), hit);
            }
        }
    }

    #[test]
    fn kamera_oyuncu_sayisina_gore_aninda_tam_olcege_ve_izgaraya_gecer() {
        for n in 1..=3 {
            let mut app = App::new();
            app.add_systems(Update, camera_follow);
            let camera = app.world_mut().spawn((Camera2d, Transform::default(),
                Projection::Orthographic(OrthographicProjection { scale: 0.7, ..OrthographicProjection::default_2d() }),
            )).id();
            for i in 0..n {
                app.world_mut().spawn((Player { id: i as u8, device: Device::Bot(i as u8) },
                    Transform::from_xyz(10.19 + i as f32, -5.27, 10.0)));
            }
            app.update();
            let zoom = if n == 1 { 2.0 / 3.0 } else { 1.0 };
            let Projection::Orthographic(projection) = app.world().get::<Projection>(camera).unwrap() else { panic!("kamera") };
            assert_eq!(projection.scale, zoom);
            let pos = app.world().get::<Transform>(camera).unwrap().translation.truncate();
            assert_eq!(pos, crate::pixel_grid::snap(Vec2::new(10.19 + (n - 1) as f32 * 0.5, -5.27), zoom));
        }
    }
}
