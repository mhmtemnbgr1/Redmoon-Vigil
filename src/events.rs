//! Koşu ortası olaylar: sunaklar.
//!
//! Her ~75 saniyede bir oyuncuların yakınında bir sunak belirir (haritada ışıkla işaretli).
//! Üstünde 2 saniye durulunca etkinleşir ve rastgele biri olur:
//! - Güç Sunağı: 30 sn boyunca bütün hasar +%50
//! - Hız Sunağı: 30 sn boyunca +%40 hareket hızı, iki kat mıknatıs
//! - Kan Sunağı: herkes canının %30'unu verir, her oyuncunun bir silahı +1 seviye
//! - Hazine Sunağı: sandık düşer
//! - Lanet Sunağı: 45 sn boyunca düşmanlar iki kat kalabalık; atlatılırsa iki sandık

use crate::glow::Glow;
use crate::hud::ShowBanner;
use crate::items::Inventory;
use crate::pickups::{Loot, LootMsg};
use crate::player::{Downed, Health, Player, centroid};
use crate::props::SUNAK;
use crate::rng::Rng;
use crate::sfx::{PlaySfx, Sfx};
use crate::weapons::WEAPON_MAX_LEVEL;
use crate::{GameEntity, GameSet, GameState};
use bevy::prelude::*;

/// Koşu boyunca etkin olan sunak etkileri
#[derive(Resource, Default)]
pub struct Blessings {
    pub might: f32,
    pub haste: f32,
    pub surge: f32,
    /// Kızıl Ay'ın kalan süresi (bkz. moon.rs)
    pub moon: f32,
    /// Zaman Büyüsü'nün kalan süresi (bkz. special.rs)
    pub slow: f32,
    shrine_timer: f32,
}

impl Blessings {
    /// Oyuncu hasarı çarpanı
    pub fn damage_mult(&self) -> f32 {
        if self.might > 0.0 { 1.5 } else { 1.0 }
    }
    pub fn speed_mult(&self) -> f32 {
        if self.haste > 0.0 { 1.4 } else { 1.0 }
    }
    pub fn magnet_mult(&self) -> f32 {
        if self.haste > 0.0 { 2.0 } else { 1.0 }
    }
    /// Lanet dalgası sürerken düşman kalabalığı çarpanı
    pub fn crowd_mult(&self) -> f32 {
        let moon = if self.moon > 0.0 { 1.2 } else { 1.0 };
        if self.surge > 0.0 { 2.0 * moon } else { moon }
    }
    /// Zaman Büyüsü: düşman tarafındaki her şeyin (yürüme, mermi, saldırı) saat hızı
    pub fn time_mult(&self) -> f32 {
        if self.slow > 0.0 { 0.3 } else { 1.0 }
    }
    /// Kızıl Ay'da düşmanlar hızlanır
    pub fn enemy_speed_mult(&self) -> f32 {
        if self.moon > 0.0 { 1.15 } else { 1.0 }
    }
    /// Kızıl Ay'da temas hasarı artar
    pub fn enemy_damage_mult(&self) -> f32 {
        if self.moon > 0.0 { 1.15 } else { 1.0 }
    }

    /// HUD'da gösterilecek kısa durum
    pub fn status(&self) -> String {
        let mut v = Vec::new();
        if self.slow > 0.0 {
            v.push(format!("{} {:.0}", crate::lang::t("ZAMAN", "TIME"), self.slow));
        }
        if self.moon > 0.0 {
            v.push(format!("{} {:.0}", crate::lang::t("KIZIL AY", "RED MOON"), self.moon));
        }
        if self.might > 0.0 {
            v.push(format!("{} {:.0}", crate::lang::t("GÜÇ", "MIGHT"), self.might));
        }
        if self.haste > 0.0 {
            v.push(format!("{} {:.0}", crate::lang::t("HIZ", "HASTE"), self.haste));
        }
        if self.surge > 0.0 {
            v.push(format!("{} {:.0}", crate::lang::t("LANET DALGASI", "CURSE WAVE"), self.surge));
        }
        v.join("   ")
    }
}

#[derive(Component)]
struct Shrine {
    charge: f32,
}

/// Sunağın dolma ışığı
#[derive(Component)]
struct ShrineGlow;

const FIRST_SHRINE: f32 = 60.0;
const SHRINE_EVERY: f32 = 75.0;
const SHRINE_RADIUS: f32 = 70.0;
const CHARGE_TIME: f32 = 2.0;
const SHRINE_FAR: f32 = 1600.0;
/// Sunağın bir animasyon karesinin süresi (sn)
const SHRINE_FRAME: f32 = 0.16;

pub struct EventsPlugin;

impl Plugin for EventsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Blessings>()
            .add_systems(OnEnter(GameState::Starting), |mut b: ResMut<Blessings>| {
                *b = Blessings { shrine_timer: FIRST_SHRINE, ..default() };
            })
            .add_systems(Update, (tick, spawn_shrine, charge_shrines).chain().in_set(GameSet::Pickup))
            .add_systems(Update, animate_shrines);
    }
}

/// Kristal süzülür, meşaleler titrer
fn animate_shrines(clock: Res<crate::RunClock>, mut shrines: Query<&mut Sprite, With<Shrine>>) {
    for mut sprite in &mut shrines {
        sprite.rect = Some(SUNAK.frame((clock.elapsed / SHRINE_FRAME) as u32 % SUNAK.frames));
    }
}

/// Etkilerin süresi; lanet dalgası atlatılınca ödül
fn tick(
    time: Res<Time>,
    mut b: ResMut<Blessings>,
    party: Query<&Transform, (With<Player>, Without<Downed>)>,
    mut drops: MessageWriter<LootMsg>,
    mut banner: MessageWriter<ShowBanner>,
) {
    let dt = time.delta_secs();
    b.might = (b.might - dt).max(0.0);
    b.haste = (b.haste - dt).max(0.0);
    if b.surge > 0.0 {
        b.surge -= dt;
        if b.surge <= 0.0 {
            b.surge = 0.0;
            if let Some(c) = centroid(party.iter().map(|t| t.translation.truncate())) {
                drops.write(LootMsg { pos: c + Vec2::new(-50.0, 60.0), kind: Loot::Chest });
                drops.write(LootMsg { pos: c + Vec2::new(50.0, 60.0), kind: Loot::Chest });
            }
            banner.write(ShowBanner(crate::lang::t("DALGA ATLATILDI! İki sandık", "WAVE SURVIVED! Two chests").into(), Color::srgb(1.0, 0.85, 0.3)));
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn spawn_shrine(
    mut commands: Commands,
    time: Res<Time>,
    mut b: ResMut<Blessings>,
    server: Res<AssetServer>,
    glow: Res<Glow>,
    mut rng: ResMut<Rng>,
    party: Query<&Transform, (With<Player>, Without<Downed>)>,
    shrines: Query<(Entity, &Transform), With<Shrine>>,
    mut banner: MessageWriter<ShowBanner>,
    mut sfx: MessageWriter<PlaySfx>,
) {
    let Some(center) = centroid(party.iter().map(|t| t.translation.truncate())) else { return };
    // Çok uzakta kalan sunak kaybolur
    for (e, t) in &shrines {
        if t.translation.truncate().distance(center) > SHRINE_FAR {
            commands.entity(e).despawn();
        }
    }
    b.shrine_timer -= time.delta_secs();
    if b.shrine_timer > 0.0 || !shrines.is_empty() {
        return;
    }
    b.shrine_timer = SHRINE_EVERY;
    let pos = crate::bounds::clamp(crate::bounds::spawn_near(center, rng.unit_vec() * rng.range(320.0, 520.0)), 120.0);
    let (sprite, anchor) = SUNAK.sprite(&server);
    // Haritadaki nesneler gibi karakterlerin altında; aşağıda olan öne çizilir
    let at = pos.extend(-4.8 - pos.y * 0.0001);
    commands
        .spawn((Shrine { charge: 0.0 }, GameEntity, sprite, anchor, Transform::from_translation(at)))
        .with_children(|c| {
            if let Some((shade, shade_anchor)) = SUNAK.shadow(&server) {
                c.spawn((shade, shade_anchor, Transform::from_xyz(0.0, 0.0, -0.6)));
            }
            c.spawn((
                ShrineGlow,
                Sprite { image: glow.halo.clone(), color: Color::srgba(0.75, 0.6, 1.0, 0.35), custom_size: Some(Vec2::splat(SHRINE_RADIUS * 2.0)), ..default() },
                Transform::from_xyz(0.0, 0.0, -0.5),
            ));
        });
    info!("SUNAK belirdi {:?}", pos);
    sfx.write(PlaySfx(Sfx::Shrine));
    banner.write(ShowBanner(crate::lang::t("Yakında bir sunak belirdi", "A shrine appeared nearby").into(), Color::srgb(0.8, 0.7, 1.0)));
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn charge_shrines(
    mut commands: Commands,
    time: Res<Time>,
    clock: Res<crate::RunClock>,
    mut b: ResMut<Blessings>,
    mut rng: ResMut<Rng>,
    mut shrines: Query<(Entity, &mut Shrine, &Transform, &Children)>,
    mut glows: Query<&mut Sprite, With<ShrineGlow>>,
    mut players: Query<(&Transform, &mut Health, &mut Inventory), (With<Player>, Without<Downed>, Without<Shrine>)>,
    mut drops: MessageWriter<LootMsg>,
    mut banner: MessageWriter<ShowBanner>,
    mut puffs: MessageWriter<crate::vfx::SpawnPuff>,
    mut sfx: MessageWriter<PlaySfx>,
) {
    let dt = time.delta_secs();
    for (e, mut s, t, children) in &mut shrines {
        let pos = t.translation.truncate();
        let inside = players.iter().any(|(pt, ..)| pt.translation.truncate().distance_squared(pos) < SHRINE_RADIUS * SHRINE_RADIUS);
        s.charge = if inside { s.charge + dt } else { (s.charge - dt * 0.5).max(0.0) };
        let k = (s.charge / CHARGE_TIME).min(1.0);
        for c in children.iter() {
            if let Ok(mut g) = glows.get_mut(c) {
                let pulse = (clock.elapsed * 3.0).sin() * 0.05;
                g.color = Color::srgba(0.75 + k * 0.25, 0.6 + k * 0.3, 1.0 - k * 0.5, 0.3 + k * 0.5 + pulse);
            }
        }
        if s.charge < CHARGE_TIME {
            continue;
        }
        commands.entity(e).despawn();
        puffs.write(crate::vfx::SpawnPuff { pos: pos + Vec2::new(0.0, 24.0), size: 80.0 });
        sfx.write(PlaySfx(Sfx::Blessing));
        let (text, color) = match rng.index(5) {
            0 => {
                b.might = 30.0;
                (crate::lang::t("GÜÇ SUNAĞI: 30 sn +%50 hasar", "SHRINE OF MIGHT: +50% damage for 30s"), Color::srgb(1.0, 0.5, 0.35))
            }
            1 => {
                b.haste = 30.0;
                (crate::lang::t("HIZ SUNAĞI: 30 sn +%40 hız, 2 kat mıknatıs", "SHRINE OF HASTE: +40% speed, double magnet for 30s"), Color::srgb(0.5, 0.9, 1.0))
            }
            2 => {
                for (_, mut hp, mut inv) in &mut players {
                    hp.cur = (hp.cur * 0.7).max(1.0);
                    let up: Vec<usize> = (0..inv.weapons.len()).filter(|i| inv.weapons[*i].level < WEAPON_MAX_LEVEL).collect();
                    if !up.is_empty() {
                        let i = up[rng.index(up.len())];
                        inv.weapons[i].level += 1;
                    }
                }
                (crate::lang::t("KAN SUNAĞI: canın %30'u karşılığı silahına +1 seviye", "BLOOD SHRINE: 30% of your HP for +1 weapon level"), Color::srgb(0.9, 0.2, 0.25))
            }
            3 => {
                drops.write(LootMsg { pos: pos + Vec2::new(0.0, -40.0), kind: Loot::Chest });
                (crate::lang::t("HAZİNE SUNAĞI: bir sandık!", "TREASURE SHRINE: a chest!"), Color::srgb(1.0, 0.85, 0.3))
            }
            _ => {
                b.surge = 45.0;
                (crate::lang::t("LANET SUNAĞI: 45 sn hayatta kal, iki sandık kazan!", "CURSED SHRINE: survive 45s to win two chests!"), Color::srgb(0.72, 0.35, 1.0))
            }
        };
        info!("SUNAK etkinlesti: {text}");
        banner.write(ShowBanner(text.into(), color));
    }
}
