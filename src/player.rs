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
/// Hasar aldıktan sonraki dokunulmazlık süresi.
const IFRAMES: f32 = 0.5;
/// Aynı anda birkaç düşman değiyorsa en sert vuruş tam, diğerleri bu payla sayılır. Hepsi toplanınca
/// beş imp dolu canı iki saniyede bitiriyor, ölüm nereden geldiği anlaşılmadan oluyordu
const PILE_ON: f32 = 0.3;
/// Vampir Dişi en fazla saniyede `lifesteal` × bu kadar can verir
const LEECH_PER_SEC: f32 = 2.0;

/// Oyuncu numarasına göre renk (can barı ve etiket)
pub const PLAYER_COLORS: [Color; 3] =
    // Kırmızı düşman tehlikesine, yeşil zehre ayrılmıştır: oyuncular altın, mavi, beyaz
    [Color::srgb(1.0, 0.8, 0.2), Color::srgb(0.3, 0.7, 1.0), Color::srgb(0.95, 0.95, 1.0)];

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
    /// Temas ve yanan alandan yeni yara almama süresi. Mermiler bundan etkilenmez: yalnız atılma
    /// ve kalkan (`invuln`) mermiden korur
    pub hit_cd: f32,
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
    /// Bu saniye Vampir Dişi ile daha ne kadar can alınabilir
    pub leech: f32,
    /// Mana Kalkanı yeniden hazır olana kadar kalan süre
    pub ward_timer: f32,
}

impl Default for PlayerState {
    fn default() -> Self {
        Self {
            facing: Vec2::X,
            invuln: 0.0,
            hit_cd: 0.0,
            revivals_used: 0,
            rerolls_used: 0,
            skips_used: 0,
            banishes_used: 0,
            aura_timer: 0.0,
            slow: 0.0,
            aura_pulse: 0.0,
            orbit_angle: 0.0,
            orbit_spawned: 0,
            leech: 0.0,
            ward_timer: 0.0,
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
    /// Kritik vuruş ihtimali (kritik 2 kat vurur)
    pub crit: f32,
    /// Mana Kalkanı'nın yenilenme süresi (0 = yok)
    pub ward: f32,
    /// Değen düşmana verilen hasar
    pub thorns: f32,
    /// İnanç seviyesi: şifa alanı ve kutsal su
    pub faith: f32,
    /// Çağrılan yaratıkların hasar artışı
    pub summon: f32,
    /// İksirden alınan canın çarpanı (antlaşma sıfırlayabilir)
    pub potion: f32,
}

impl Default for Stats {
    fn default() -> Self {
        Self {
            potion: 1.0,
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
            crit: 0.0,
            ward: 0.0,
            thorns: 0.0,
            faith: 0.0,
            summon: 0.0,
        }
    }
}

/// Seçilen kahramanın temel statları + güçlendirmeler (pasifler bunun üstüne eklenir).
#[derive(Component, Clone, Default)]
pub struct HeroBase(pub Stats);

/// Ortak oyunda oyuncunun başının üstündeki "P1" etiketi
#[derive(Component)]
struct NameTag(Entity);

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::Starting), spawn_players)
            .init_resource::<View>()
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

/// Kameranın gördüğü dünya dikdörtgeni. Kamera yokken (testler) her yer görünür sayılır
#[derive(Resource)]
pub struct View {
    pub center: Vec2,
    pub half: Vec2,
}

/// Düşmanın "ekranda" sayılması için kenardan bu kadar içeride olması gerekir
const VIEW_MARGIN: f32 = 30.0;
/// Kenarda yarısı görünen düşman da vurulabilsin
const SHOW_MARGIN: f32 = 12.0;

impl Default for View {
    fn default() -> Self {
        Self { center: Vec2::ZERO, half: Vec2::INFINITY }
    }
}

impl View {
    pub fn sees(&self, pos: Vec2) -> bool {
        let d = (pos - self.center).abs();
        d.x < self.half.x - VIEW_MARGIN && d.y < self.half.y - VIEW_MARGIN
    }

    /// Gövdesinin bir kısmı bile ekrandaysa: oyuncunun silahları yalnız bunlara işler
    pub fn shows(&self, pos: Vec2) -> bool {
        let d = (pos - self.center).abs();
        d.x < self.half.x + SHOW_MARGIN && d.y < self.half.y + SHOW_MARGIN
    }
}

/// Oyuncu sayısına göre kamera yakınlaştırması (kalabalıkta biraz uzaklaşır)
fn zoom_for(players: usize) -> f32 {
    match players {
        0 | 1 => 0.7,
        2 => 0.85,
        _ => 0.95,
    }
}

// ---------- Sistemler ----------

fn spawn_players(mut commands: Commands, chars: Res<crate::chars::CharArt>, sel: Res<Selection>, save: Res<SaveData>, glow: Res<crate::glow::Glow>) {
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
                branch: 0,
            });
        }
        let mut base = hero.base_stats();
        // Kalıcı güçlendirmeler (dükkândan alınanlar)
        apply_powerups(&save, &mut base);
        let stats = inv.stats_at(&base, 1);
        let anim = crate::chars::CharAnim::new(chars.hero(slot.hero), PLAYER_SIZE, i as f32 * 0.3);
        let (sprite, anchor) = anim.sprite();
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
        // Ayağının altında kendi renginde halka: kalabalıkta karakterini hemen bul
        commands.entity(player).with_child((
            Sprite { image: glow.marker.clone(), color: PLAYER_COLORS[i % 3], custom_size: Some(Vec2::new(66.0, 33.0)), ..default() },
            Transform::from_xyz(0.0, -20.0, -0.2),
        ));
        if n > 1 {
            commands.spawn((
                NameTag(player),
                GameEntity,
                Text2d(sel.name(i as u8)),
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
    mut q: Query<(&Player, &Stats, &mut PlayerState, &mut Transform, &mut Sprite), Without<Downed>>,
    blessings: Res<crate::events::Blessings>,
) {
    for (p, stats, mut state, mut t, mut sprite) in &mut q {
        let dir = move_vector(p.device, &keys, &pads, &bindings);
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
        sprite.color = if state.invuln > 0.0 || state.hit_cd > 0.0 {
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
    players: Query<&Transform, (With<Player>, Without<Downed>)>,
    mut cam: Query<(&mut Transform, &mut Projection), (With<Camera2d>, Without<Player>)>,
    mut view: ResMut<View>,
) {
    let Ok((mut c, mut proj)) = cam.single_mut() else { return };
    let n = players.iter().count();
    if let Some(p) = centroid(players.iter().map(|t| t.translation.truncate())) {
        // Harita kenarında kamera durur
        let half = match &*proj {
            Projection::Orthographic(o) if o.area.width() > 0.0 => o.area.half_size(),
            _ => Vec2::ZERO,
        };
        let p = crate::bounds::camera(p, half);
        c.translation.x = p.x;
        c.translation.y = p.y;
    }
    if let Projection::Orthographic(o) = &mut *proj {
        // Pencere boyutu daha hesaplanmadıysa alan sıfırdır: o karede kısıtlama uygulanmaz
        if o.area.width() > 0.0 {
            *view = View { center: c.translation.truncate(), half: o.area.half_size() };
        }
        let target = zoom_for(n);
        if (o.scale - target).abs() > 0.001 {
            o.scale += (target - o.scale) * 0.05;
        }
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
    (clock, sel): (Res<crate::RunClock>, Res<crate::stages::Selection>),
    mut next: ResMut<NextState<GameState>>,
    mut sfx: MessageWriter<PlaySfx>,
    mut banner: MessageWriter<ShowBanner>,
    mut juice: MessageWriter<crate::juice::Juice>,
    blessings: Res<crate::events::Blessings>,
    mut dmg: MessageWriter<crate::combat::DamageMsg>,
) {
    let alive_before = q.iter().count();
    let mut downed = 0;
    for (e, p, stats, mut state, t, mut hp, mut vis) in &mut q {
        state.invuln -= time.delta_secs();
        state.hit_cd -= time.delta_secs();
        if state.invuln > 0.0 {
            continue;
        }
        let guarded = state.hit_cd > 0.0;
        let pos = t.translation.truncate();
        let (mut total, mut hardest) = (0.0f32, 0.0f32);
        // Ölçüm için: temas, mermi ve alan hasarı ayrı ayrı
        let mut by = [0.0f32; 3];
        let mut touching = Vec::new();
        grid.query(pos, PLAYER_RADIUS, |en| {
            if !guarded && en.pos.distance_squared(pos) < (en.radius + PLAYER_RADIUS).powi(2) {
                total += en.damage;
                hardest = hardest.max(en.damage);
                touching.push((en.entity, en.pos));
            }
        });
        total = (hardest + (total - hardest) * PILE_ON) * blessings.enemy_damage_mult();
        by[0] = total;
        // Düşman mermileri
        for (be, bt, bolt) in &bolts {
            if bt.translation.truncate().distance_squared(pos) < (PLAYER_RADIUS + 7.0).powi(2) {
                total += bolt.damage;
                state.slow = state.slow.max(bolt.slow);
                commands.entity(be).despawn();
            }
        }
        by[1] = total - by[0];
        // Patlayan / yanan alanlar
        for (ht, h) in &hazards {
            if !guarded && h.active() && ht.translation.truncate().distance_squared(pos) < (h.radius + PLAYER_RADIUS * 0.5).powi(2) {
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
        by[2] = total - by[0] - by[1];
        // Diken Zırh: değenler de yara alır
        if stats.thorns > 0.0 {
            for (target, at) in touching {
                let knock = (at - pos).normalize_or_zero() * 90.0;
                dmg.write(crate::combat::DamageMsg { target, amount: stats.thorns * (1.0 + stats.might), knock, by: p.id, weapon: None });
            }
        }
        // Mana Kalkanı hazırsa darbeyi yutar
        if stats.ward > 0.0 && state.ward_timer <= 0.0 {
            state.ward_timer = stats.ward;
            state.invuln = 0.8;
            sfx.write(PlaySfx(Sfx::Orbit));
            continue;
        }
        // Zırh bir darbenin en fazla yarısını keser: küçük vuruşlar bire inmesin
        let hit = (total - stats.armor).max(total * 0.5).max(1.0);
        let real = hit.min(hp.cur.max(0.0));
        run.get(p.id).taken += real;
        for (sum, part) in run.get(p.id).taken_by.iter_mut().zip(by) {
            *sum += real * part / total;
        }
        hp.cur -= hit;
        state.hit_cd = IFRAMES;
        sfx.write(PlaySfx(Sfx::Hurt));
        juice.write(crate::juice::Juice::Hurt);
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
            let who = if alive_before > 1 { format!("{} ", sel.name(p.id)) } else { String::new() };
            banner.write(ShowBanner(format!("{who}{}", crate::lang::t("DİRİLDİ!", "REVIVED!")), Color::srgb(0.6, 1.0, 0.7)));
        } else {
            hp.cur = 0.0;
            commands.entity(e).insert(Downed);
            run.get(p.id).downed_at = Some(clock.elapsed);
            info!("DUSTU P{} t{:.0} son vurus temas={:.0} mermi={:.0} alan={:.0}", p.id + 1, clock.elapsed, by[0], by[1], by[2]);
            buzz.write(crate::rumble::RumbleMsg::to(p.id, crate::rumble::Buzz::Down));
            let _ = &mut vis;
            downed += 1;
            if alive_before > 1 {
                // Ortak oyunda arkadaşı hayatta kalırsa 45 sn sonra geri döner (bkz. respawn.rs)
                commands.entity(e).insert(crate::respawn::Respawn(crate::respawn::RESPAWN_TIME));
                banner.write(ShowBanner(
                    format!("{} {}", sel.name(p.id), crate::lang::t("DÜŞTÜ! 45 sn dayan, geri dönecek", "IS DOWN! Hold on 45s, they will return")),
                    Color::srgb(1.0, 0.4, 0.4),
                ));
            }
        }
    }
    if downed >= alive_before && alive_before > 0 {
        next.set(GameState::GameOver);
    }
}

fn regen(time: Res<Time>, mut q: Query<(&Stats, &mut PlayerState, &mut Health), (With<Player>, Without<Downed>)>) {
    for (stats, mut state, mut hp) in &mut q {
        state.ward_timer -= time.delta_secs();
        // Vampir Dişi'nin saniyelik sınırı dolar
        let cap = stats.lifesteal * LEECH_PER_SEC;
        state.leech = (state.leech + cap * time.delta_secs()).min(cap);
        hp.max = stats.max_hp;
        hp.cur = (hp.cur + stats.recovery * time.delta_secs()).min(hp.max);
    }
}

#[allow(clippy::type_complexity)]
fn update_bars(
    sel: Res<crate::stages::Selection>,
    progress: Res<crate::pickups::Progress>,
    players: Query<(&Player, &Transform, &Health, Has<Downed>)>,
    mut tags: Query<(&NameTag, &mut Transform, &mut Visibility, &mut Text2d), Without<Player>>,
) {
    for (tag, mut t, mut vis, mut text) in &mut tags {
        let Ok((player, p, _, down)) = players.get(tag.0) else { continue };
        // "Ali Sv 5": kimin hangi seviyede olduğu bir bakışta görünsün
        let label = format!("{} {} {}", sel.name(player.id), crate::lang::t("Sv", "Lv"), progress.get(player.id).level);
        if text.0 != label {
            text.0 = label;
        }
        *vis = if down { Visibility::Hidden } else { Visibility::Inherited };
        t.translation.x = p.translation.x;
        t.translation.y = p.translation.y + 34.0;
    }
}
