//! Kahraman özel gücü: öldürdükçe dolan bir çubuk, dolunca ayrı tuşla (E / LT) kullanılır.
//!
//! - Avcı: **Ok Yağmuru**. Yakındaki kalabalığın üstüne ok yağar.
//! - Büyücü: **Zaman Büyüsü**. Düşmanlar, mermileri ve uyarı alanları ağır çekime girer.
//! - Şövalye: **Kalkan Hamlesi**. Baktığı yöne dokunulmaz hâlde yarıp geçer.
//! - Rahip: **Büyük Şifa**. Herkes iyileşir, çevresindekiler geri itilir, düşen arkadaş erken döner.
//!
//! Botlar (denge ölçümü ve ekran görüntüsü) etrafları kalabalıkken kendiliğinden kullanır.

use crate::combat::DamageMsg;
use crate::events::Blessings;
use crate::glow::Glow;
use crate::holy::Hero;
use crate::hud::ShowBanner;
use crate::input::{Action, Bindings, Device, Inputs};
use crate::juice::Juice;
use crate::pickups::Progress;
use crate::player::{Downed, Health, Player, PlayerState, Stats};
use crate::rng::Rng;
use crate::scoreboard::RunStats;
use crate::sfx::{PlaySfx, Sfx};
use crate::spatial::EnemyGrid;
use crate::{GameEntity, GameSet, GameState};
use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

/// Dolum için gereken öldürme = TABAN + SEVİYE × oyuncu seviyesi (geç oyunda güç spam olmasın)
const NEED_BASE: f32 = 120.0;
const NEED_PER_LEVEL: f32 = 16.0;
/// Hiç öldürmeden de dolar (boss dövüşünde kullanılabilsin): tam dolum saniyesi
const PASSIVE_SECONDS: f32 = 180.0;

const RAIN_TIME: f32 = 2.4;
const RAIN_TICK: f32 = 0.2;
const RAIN_RADIUS: f32 = 200.0;
const SLOW_TIME: f32 = 6.0;
const CHARGE_TIME: f32 = 0.5;
const CHARGE_SPEED: f32 = 900.0;
const CHARGE_RADIUS: f32 = 70.0;
const HEAL_SHARE: f32 = 0.4;
const HEAL_RADIUS: f32 = 230.0;

const BAR_WIDTH: f32 = 34.0;
/// Halka görselinin parlak kenarı yarıçapın 0,86'sında: verilen yarıçapta görünmesi için sprite boyu
const fn ring(radius: f32) -> f32 {
    radius * 2.0 / 0.86
}
const GOLD: Color = Color::srgb(1.0, 0.82, 0.25);

/// Kahramanın özel gücünün adı ve kısa açıklaması (seçim ekranı)
pub fn describe(hero: usize) -> (&'static str, &'static str) {
    use crate::lang::t;
    match hero {
        0 => (t("Ok Yağmuru", "Arrow Rain"), t("kalabalığın üstüne ok yağdırır", "rains arrows on the crowd")),
        1 => (t("Zaman Büyüsü", "Time Spell"), t("düşmanları 6 sn ağır çekime alır", "slows enemies for 6s")),
        2 => (t("Kalkan Hamlesi", "Shield Charge"), t("kalabalığı yarıp geçer", "charges through the crowd")),
        _ => (t("Büyük Şifa", "Great Heal"), t("herkesi iyileştirir, düşmanı iter", "heals everyone, pushes enemies back")),
    }
}

#[derive(Component, Default)]
pub struct Special {
    /// 0..1
    charge: f32,
    /// Etkinin kalan süresi
    active: f32,
    tick: f32,
    /// Ok yağmurunun merkezi ya da hamlenin yönü
    aim: Vec2,
    /// Hamlede bir kez vurulanlar
    hit: Vec<Entity>,
    last_kills: u32,
    announced: bool,
    /// Güçten gelen dokunulmazlık: hasar kızarıklığı yerine altın renk
    shield: f32,
}

#[derive(Component)]
struct Bar(Entity);

/// Dolunca ayağın altında yanan halka
#[derive(Component)]
struct ReadyRing(Entity);

/// Düşen ok
#[derive(Component)]
struct Arrow {
    land: f32,
    life: f32,
}

/// Büyüyüp sönen halka (şifa dalgası, ok yağmuru hedefi)
#[derive(Component)]
struct Wave {
    life: f32,
    max: f32,
    from: f32,
    to: f32,
    color: Color,
}

#[derive(Component)]
struct SlowTint;

#[derive(Resource)]
struct ArrowArt(Handle<Image>);

pub struct SpecialPlugin;

impl Plugin for SpecialPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(|trigger: On<Add<Player>>, mut commands: Commands| {
            let owner = trigger.event().entity;
            commands.entity(owner).insert(Special::default());
            commands.spawn((
                Bar(owner),
                GameEntity,
                Sprite::from_color(GOLD, Vec2::new(BAR_WIDTH, 3.0)),
                Transform::from_xyz(0.0, 0.0, 12.0),
                Visibility::Hidden,
            ));
        })
        .add_systems(Startup, setup)
        .add_systems(Update, (charge, activate).chain().after(crate::player::player_move).in_set(GameSet::Movement))
        .add_systems(Update, (run, tint).chain().in_set(GameSet::Weapons))
        .add_systems(Update, (bars, rings, arrows, waves).run_if(in_state(GameState::Playing)))
        .add_systems(Update, slow_tint);
    }
}

/// Ucu aşağıda küçük bir ok
fn arrow_image() -> Image {
    const ROWS: [&str; 13] = [
        "w...w", ".w.w.", "..w..", "..s..", "..s..", "..s..", "..s..", "..s..", "..s..", "..s..", ".mmm.", ".mmm.",
        "..m..",
    ];
    let mut data = Vec::new();
    for row in ROWS {
        for c in row.chars() {
            data.extend_from_slice(&match c {
                'w' => [215, 60, 70, 255],
                's' => [190, 140, 90, 255],
                'm' => [225, 232, 240, 255],
                _ => [0, 0, 0, 0],
            });
        }
    }
    let mut image = Image::new(
        Extent3d { width: 5, height: 13, depth_or_array_layers: 1 },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::nearest();
    image
}

fn setup(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    commands.insert_resource(ArrowArt(images.add(arrow_image())));
    commands.spawn((
        SlowTint,
        Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() },
        BackgroundColor(Color::NONE),
        GlobalZIndex(-2),
        bevy::picking::Pickable::IGNORE,
    ));
}

fn charge(
    time: Res<Time>,
    mut run: ResMut<RunStats>,
    progress: Res<Progress>,
    bindings: Res<Bindings>,
    mut blessings: ResMut<Blessings>,
    mut q: Query<(&Player, &mut Special), Without<Downed>>,
    mut banner: MessageWriter<ShowBanner>,
    mut sfx: MessageWriter<PlaySfx>,
) {
    let dt = time.delta_secs();
    blessings.slow = (blessings.slow - dt).max(0.0);
    for (p, mut s) in &mut q {
        let kills = run.get(p.id).kills;
        let new = kills.saturating_sub(s.last_kills);
        s.last_kills = kills;
        // Güç sürerken kendi öldürdükleri çubuğu yeniden doldurmasın
        if s.active > 0.0 || s.charge >= 1.0 {
            continue;
        }
        let need = NEED_BASE + NEED_PER_LEVEL * progress.get(p.id).level as f32;
        s.charge = (s.charge + new as f32 / need + dt / PASSIVE_SECONDS).min(1.0);
        if s.charge >= 1.0 {
            sfx.write(PlaySfx(Sfx::Ready));
            // Koşuda ilk dolduğunda tuşu söyle
            if !s.announced && !matches!(p.device, Device::Bot(_)) {
                s.announced = true;
                let key = match p.device {
                    Device::Gamepad(_) => crate::input::pad_name(bindings.pad(Action::Special)),
                    _ => crate::input::key_name(bindings.key(Action::Special)),
                };
                banner.write(ShowBanner(
                    format!("P{} {}: {key}", p.id + 1, crate::lang::t("ÖZEL GÜÇ HAZIR", "SPECIAL READY")),
                    GOLD,
                ));
            }
        }
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn activate(
    mut commands: Commands,
    inputs: Res<Inputs>,
    grid: Res<EnemyGrid>,
    glow: Res<Glow>,
    mut blessings: ResMut<Blessings>,
    mut q: Query<(&Player, &Hero, &mut Special, &mut PlayerState, &Transform, &mut Health), Without<Downed>>,
    mut fallen: Query<&mut crate::respawn::Respawn>,
    mut dmg: MessageWriter<DamageMsg>,
    progress: Res<Progress>,
    stats: Query<&Stats>,
    mut sfx: MessageWriter<PlaySfx>,
    mut juice: MessageWriter<Juice>,
    clock: Res<crate::RunClock>,
) {
    // Büyük Şifa herkese işler: döngü bitince uygulanır
    let mut heal = false;
    for (p, hero, mut s, mut state, t, hp) in &mut q {
        if s.charge < 1.0 || s.active > 0.0 {
            continue;
        }
        let pos = t.translation.truncate();
        let want = match p.device {
            Device::Bot(_) => {
                let mut near = 0;
                grid.query(pos, 300.0, |_| near += 1);
                near >= 6 || (hero.0 == crate::holy::PRIEST && hp.cur < hp.max * 0.55)
            }
            dev => inputs.device(dev).just(Action::Special),
        };
        if !want {
            continue;
        }
        s.charge = 0.0;
        s.tick = 0.0;
        s.hit.clear();
        info!("OZEL P{} kahraman{} t{:.0}", p.id + 1, hero.0, clock.elapsed);
        match hero.0 {
            0 => {
                // Hedef: yakındaki düşmanların ortası
                let (mut sum, mut n) = (Vec2::ZERO, 0);
                grid.query(pos, 330.0, |o| {
                    sum += o.pos;
                    n += 1;
                });
                s.aim = if n > 0 { sum / n as f32 } else { pos + state.facing.normalize_or(Vec2::X) * 150.0 };
                s.active = RAIN_TIME;
                commands.spawn((
                    Wave { life: RAIN_TIME, max: RAIN_TIME, from: ring(RAIN_RADIUS), to: ring(RAIN_RADIUS), color: Color::srgba(1.0, 0.75, 0.3, 0.45) },
                    GameEntity,
                    Sprite { image: glow.halo.clone(), custom_size: Some(Vec2::splat(ring(RAIN_RADIUS))), ..default() },
                    Transform::from_translation(s.aim.extend(3.0)),
                ));
                sfx.write(PlaySfx(Sfx::Volley));
            }
            1 => {
                blessings.slow = SLOW_TIME;
                s.active = SLOW_TIME;
                commands.spawn((
                    Wave { life: 0.6, max: 0.6, from: 40.0, to: 700.0, color: Color::srgba(0.5, 0.75, 1.0, 0.8) },
                    GameEntity,
                    Sprite { image: glow.halo.clone(), custom_size: Some(Vec2::splat(80.0)), ..default() },
                    Transform::from_translation(pos.extend(9.0)),
                ));
                sfx.write(PlaySfx(Sfx::TimeSpell));
            }
            2 => {
                s.aim = state.facing.normalize_or(Vec2::X);
                s.active = CHARGE_TIME;
                state.invuln = state.invuln.max(CHARGE_TIME + 0.6);
                s.shield = CHARGE_TIME + 0.6;
                sfx.write(PlaySfx(Sfx::Charge));
                juice.write(Juice::BigBlast);
            }
            _ => {
                s.active = 0.6;
                heal = true;
                let might = stats.iter().next().map(|s| s.might).unwrap_or(0.0);
                let amount = (20.0 + 3.0 * progress.get(p.id).level as f32) * (1.0 + might);
                grid.query(pos, HEAL_RADIUS, |o| {
                    let knock = (o.pos - pos).normalize_or(Vec2::X) * 420.0;
                    dmg.write(DamageMsg { target: o.entity, amount, knock, by: p.id, weapon: None });
                });
                commands.spawn((
                    Wave { life: 0.7, max: 0.7, from: 60.0, to: ring(HEAL_RADIUS), color: Color::srgba(1.0, 0.9, 0.5, 0.95) },
                    GameEntity,
                    Sprite { image: glow.halo.clone(), custom_size: Some(Vec2::splat(120.0)), ..default() },
                    Transform::from_translation(pos.extend(9.0)),
                ));
                sfx.write(PlaySfx(Sfx::GreatHeal));
            }
        }
    }
    if heal {
        for (_, _, mut s, mut state, t, mut hp) in &mut q {
            s.shield = 1.5;
            hp.cur = (hp.cur + hp.max * HEAL_SHARE).min(hp.max);
            state.invuln = state.invuln.max(1.5);
            commands.spawn((
                Wave { life: 0.8, max: 0.8, from: 30.0, to: 90.0, color: Color::srgba(0.55, 1.0, 0.6, 0.9) },
                GameEntity,
                Sprite { image: glow.halo.clone(), custom_size: Some(Vec2::splat(60.0)), ..default() },
                Transform::from_translation(t.translation.truncate().extend(11.0)),
            ));
        }
        for mut r in &mut fallen {
            r.0 = r.0.min(3.0);
        }
    }
}

/// Süren etkiler: ok yağmuru vuruşları ve kalkan hamlesi
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn run(
    mut commands: Commands,
    time: Res<Time>,
    grid: Res<EnemyGrid>,
    glow: Res<Glow>,
    art: Res<ArrowArt>,
    progress: Res<Progress>,
    mut rng: ResMut<Rng>,
    mut q: Query<(&Player, &Hero, &mut Special, &Stats, &mut Transform), Without<Downed>>,
    mut dmg: MessageWriter<DamageMsg>,
) {
    let dt = time.delta_secs();
    for (p, hero, mut s, stats, mut t) in &mut q {
        if s.active <= 0.0 {
            continue;
        }
        s.active -= dt;
        let level = progress.get(p.id).level as f32;
        let might = 1.0 + stats.might;
        match hero.0 {
            0 => {
                for _ in 0..3 {
                    let off = rng.unit_vec() * rng.f32().sqrt() * RAIN_RADIUS;
                    let spot = s.aim + off;
                    commands.spawn((
                        Arrow { land: spot.y, life: 0.3 },
                        GameEntity,
                        Sprite { image: art.0.clone(), custom_size: Some(Vec2::new(10.0, 26.0)), ..default() },
                        Transform::from_translation((spot + Vec2::new(0.0, 190.0)).extend(9.7)),
                    ));
                }
                s.tick -= dt;
                if s.tick <= 0.0 {
                    s.tick = RAIN_TICK;
                    let (center, amount) = (s.aim, (7.0 + 0.9 * level) * might);
                    grid.query(center, RAIN_RADIUS, |o| {
                        if o.pos.distance_squared(center) < (RAIN_RADIUS + o.radius).powi(2) {
                            dmg.write(DamageMsg { target: o.entity, amount, knock: Vec2::ZERO, by: p.id, weapon: None });
                        }
                    });
                }
            }
            2 => {
                let dir = s.aim;
                t.translation += (dir * CHARGE_SPEED * dt).extend(0.0);
                let pos = t.translation.truncate();
                let amount = (60.0 + 8.0 * level) * might;
                let normal = Vec2::new(-dir.y, dir.x);
                let mut struck = Vec::new();
                grid.query(pos, CHARGE_RADIUS, |o| {
                    if o.pos.distance_squared(pos) < (CHARGE_RADIUS + o.radius).powi(2) && !s.hit.contains(&o.entity) {
                        struck.push((o.entity, o.pos));
                    }
                });
                for (e, epos) in struck {
                    s.hit.push(e);
                    let side = if (epos - pos).dot(normal) >= 0.0 { 1.0 } else { -1.0 };
                    dmg.write(DamageMsg { target: e, amount, knock: (normal * side + dir) * 420.0, by: p.id, weapon: None });
                }
                // Kalkan ışığı ve ardındaki iz
                commands.spawn((
                    Wave { life: 0.25, max: 0.25, from: CHARGE_RADIUS * 2.0, to: CHARGE_RADIUS * 1.2, color: Color::srgba(0.75, 0.88, 1.0, 0.55) },
                    GameEntity,
                    Sprite { image: glow.soft.clone(), custom_size: Some(Vec2::splat(CHARGE_RADIUS * 2.0)), ..default() },
                    Transform::from_translation((pos + dir * 18.0).extend(9.2)),
                ));
            }
            _ => {}
        }
    }
}

fn tint(time: Res<Time>, mut q: Query<(&mut Special, &mut Sprite), Without<Downed>>) {
    for (mut s, mut sprite) in &mut q {
        if s.shield > 0.0 {
            s.shield -= time.delta_secs();
            sprite.color = Color::srgb(1.0, 0.93, 0.6);
        }
    }
}

fn bars(
    time: Res<Time<Real>>,
    players: Query<(&Special, &Transform, Has<Downed>), With<Player>>,
    mut bars: Query<(&Bar, &mut Transform, &mut Sprite, &mut Visibility), Without<Player>>,
) {
    for (b, mut t, mut sprite, mut vis) in &mut bars {
        let Ok((s, pt, down)) = players.get(b.0) else { continue };
        if down {
            *vis = Visibility::Hidden;
            continue;
        }
        *vis = Visibility::Inherited;
        let full = s.charge >= 1.0;
        let ratio = s.charge.max(0.02);
        sprite.custom_size = Some(Vec2::new(BAR_WIDTH * ratio, if full { 4.0 } else { 2.0 }));
        sprite.color = if full && (time.elapsed_secs() * 6.0).sin() > 0.0 { Color::WHITE } else { GOLD };
        t.translation = (pt.translation.truncate() + Vec2::new(-BAR_WIDTH * 0.5 * (1.0 - ratio), -45.0)).extend(12.0);
    }
}

/// Güç hazırken ayağın altında nabız gibi atan altın halka
fn rings(
    mut commands: Commands,
    time: Res<Time>,
    glow: Res<Glow>,
    players: Query<(Entity, &Special, &Transform), (With<Player>, Without<Downed>)>,
    mut rings: Query<(Entity, &ReadyRing, &mut Transform, &mut Sprite), Without<Player>>,
) {
    let pulse = (time.elapsed_secs() * 5.0).sin();
    for (e, ring, ..) in &rings {
        if !players.get(ring.0).is_ok_and(|(_, s, _)| s.charge >= 1.0) {
            commands.entity(e).despawn();
        }
    }
    for (owner, s, pt) in &players {
        if s.charge < 1.0 {
            continue;
        }
        let at = (pt.translation.truncate() + Vec2::new(0.0, -20.0)).extend(3.5);
        match rings.iter_mut().find(|r| r.1.0 == owner) {
            Some((_, _, mut t, mut sprite)) => {
                t.translation = at;
                sprite.color = GOLD.with_alpha(0.55 + 0.25 * pulse);
            }
            None => {
                commands.spawn((
                    ReadyRing(owner),
                    GameEntity,
                    Sprite { image: glow.halo.clone(), color: GOLD.with_alpha(0.6), custom_size: Some(Vec2::splat(58.0)), ..default() },
                    Transform::from_translation(at),
                ));
            }
        }
    }
}

fn arrows(mut commands: Commands, time: Res<Time>, mut q: Query<(Entity, &mut Arrow, &mut Transform)>) {
    let dt = time.delta_secs();
    for (e, mut a, mut t) in &mut q {
        t.translation.y -= 760.0 * dt;
        if t.translation.y <= a.land {
            // Saplandı: kısa süre yerde kalır
            t.translation.y = a.land;
            a.life -= dt;
            if a.life <= 0.0 {
                commands.entity(e).despawn();
            }
        }
    }
}

fn waves(mut commands: Commands, time: Res<Time>, mut q: Query<(Entity, &mut Wave, &mut Sprite)>) {
    for (e, mut w, mut s) in &mut q {
        w.life -= time.delta_secs();
        if w.life <= 0.0 {
            commands.entity(e).despawn();
            continue;
        }
        let k = 1.0 - w.life / w.max;
        s.custom_size = Some(Vec2::splat(w.from + (w.to - w.from) * k));
        let base = w.color.alpha();
        s.color = w.color.with_alpha(base * (w.life / w.max * 3.0).min(1.0) * crate::fx::alpha().max(0.5));
    }
}

/// Zaman büyüsü sürerken ekran mavileşir
fn slow_tint(state: Res<State<GameState>>, b: Res<Blessings>, mut q: Query<&mut BackgroundColor, With<SlowTint>>) {
    let in_run = matches!(state.get(), GameState::Playing | GameState::LevelUp | GameState::Paused);
    let strength = if in_run { (b.slow / 0.5).min(1.0) } else { 0.0 };
    for mut c in &mut q {
        c.0 = Color::srgba(0.1, 0.25, 0.7, 0.16 * strength);
    }
}
