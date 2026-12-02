//! Sonsuz zemin ve dekor (rapor bölüm 12).
//!
//! Zemin: bölümün kodla üretilen piksel sanatı dokusu (bkz. ground.rs), tek bir döşemeli
//! sprite olarak kamerayı izler. Doku kendini dikişsiz tekrar ettiği için sonsuz görünür.
//!
//! Dekor iki katmandır, ikisi de kamera etrafında sarılır:
//! - Büyük dekor (ağaç, çalı, mezar taşı, tabut): kümeler hâlinde (koru, mezar sırası), altında gölge.
//!   Kümelerin arasında açık alanlar kalır.
//! - Küçük dekor (ot öbeği, kemik, moloz): seyrek, çoğu kümelerin kenarında.
//!
//! Bölümün `props` listesi doluysa dekor Pixlender sayfalarıdır (`props.rs`): kahramanla aynı
//! ölçekte, pivotu taban ortasında; boşsa DawnLike hücreleri.

use crate::ground::{self, SCALE, SIZE};
use crate::rng::Rng;
use crate::props::{self, PROP_SCALE, PropInfo};
use crate::sprites::{Art, Cell};
use crate::stages::Selection;
use crate::{GameEntity, GameSet, GameState};
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy::ecs::system::EntityCommands;
use bevy::sprite::{Anchor, SpriteImageMode};

/// Büyük dekor ekranda 48 px (16 × 3), ağaçlar 64 px (16 × 4); küçük dekor 32 px
const PROP: f32 = 48.0;
const TREE: f32 = 64.0;
const SMALL: f32 = 32.0;
const DECOR_AREA: Vec2 = Vec2::new(2400.0, 1600.0);
/// Zemin döşemesinin bir karesi ekranda kaç piksel
const TILE_PX: f32 = SIZE as f32 * SCALE;

/// Kamerayı izleyen zemin
#[derive(Component)]
struct Ground;

/// İçinden geçilemeyen dekor: dibindeki daire (yarıçap, merkezin dekor merkezine göre y farkı)
#[derive(Component)]
pub struct Obstacle {
    r: f32,
    dy: f32,
}

/// Kamerayla sarılan dekor; `z` taban derinliği (aşağıdakiler öne çizilsin diye y'ye göre kayar)
#[derive(Component)]
struct Decor {
    z: f32,
}

pub struct WorldPlugin;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::Starting), spawn_world)
            .add_systems(PostUpdate, (follow_ground, wrap_decor).before(bevy::transform::TransformSystems::Propagate))
            .add_systems(Update, (split_loaded_bones, animate_props, fade_canopies.run_if(in_state(GameState::Playing))))
            .add_systems(
                Update,
                collide.after(GameSet::Movement).before(GameSet::Spatial).run_if(in_state(GameState::Playing)),
            );
    }
}

/// Dekor alanında rastgele bir nokta
fn anywhere(rng: &mut Rng) -> Vec2 {
    Vec2::new(rng.range(-0.5, 0.5) * DECOR_AREA.x, rng.range(-0.5, 0.5) * DECOR_AREA.y)
}

/// Aşağıda (önde) duran öne çizilsin
fn depth(base: f32, pos: Vec2) -> f32 {
    base - pos.y * 0.0001
}

fn spawn_world(
    mut commands: Commands,
    server: Res<AssetServer>,
    sel: Res<Selection>,
    mut images: ResMut<Assets<Image>>,
    mut rng: ResMut<Rng>,
    mut clear: ResMut<ClearColor>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    let stage = sel.stage();
    clear.0 = stage.ground_tint;

    // ----- Zemin: ekranı rahatça kaplayan tek döşemeli sprite -----
    let texture = images.add(ground::make(&stage.ground_style));
    commands.spawn((
        Ground,
        GameEntity,
        Sprite {
            image: texture,
            custom_size: Some(Vec2::new(TILE_PX * 10.0, TILE_PX * 7.0)),
            image_mode: SpriteImageMode::Tiled { tile_x: true, tile_y: true, stretch_value: SCALE },
            ..default()
        },
        Transform::from_xyz(0.0, 0.0, -10.0),
    ));
    let shadow = images.add(ground::shadow());

    // ----- Büyük dekor: kümeler -----
    let props: Vec<Piece> = if stage.props.is_empty() {
        stage.decor.iter().map(|c| Piece::tile(*c, &server, c.sheet.starts_with("Objects/Tree"), true)).collect()
    } else {
        weighted(stage.props).map(|n| Piece::prop(n, &server, &mut layouts)).collect()
    };
    let mut centers: Vec<Vec2> = Vec::new();
    let mut placed = 0;
    while placed < stage.decor_count && !props.is_empty() {
        let center = anywhere(&mut rng);
        // Kümeler birbirine çok yakın olmasın: arada açık alan kalsın
        if centers.iter().any(|c| c.distance_squared(center) < 260.0 * 260.0) && rng.f32() < 0.8 {
            continue;
        }
        centers.push(center);
        // Bir küme çoğunlukla aynı türden birkaç parçadır (koru, mezar sırası)
        let main = rng.index(props.len());
        let n = 3 + rng.index(6);
        let spread = 40.0 + n as f32 * 16.0;
        let mut here: Vec<(Vec2, f32)> = Vec::new();
        for _ in 0..n {
            let pos = center + rng.unit_vec() * rng.range(0.0, spread);
            let pick = if rng.f32() < 0.75 { main } else { rng.index(props.len()) };
            let piece = &props[pick];
            // Üst üste binmesin (geniş dekor daha çok yer ister); oyuncunun başladığı yere de dekor koyma
            let gap = piece.gap();
            if pos.length() < 150.0 || here.iter().any(|(p, g)| p.distance(pos) < gap.max(*g)) {
                continue;
            }
            here.push((pos, gap));
            let flip = rng.f32() < 0.5;
            let mut e = commands.spawn((
                Decor { z: -5.0 },
                GameEntity,
                Transform::from_translation(pos.extend(depth(-5.0, pos))),
            ));
            piece.insert(&mut e, stage.decor_tint, flip);
            let (w, dy) = piece.shadow();
            e.with_children(|c| {
                // Zemine oturtan gölge
                c.spawn((
                    Sprite { image: shadow.clone(), custom_size: Some(Vec2::new(w, w * 0.34)), ..default() },
                    Transform::from_xyz(0.0, dy, -0.6),
                ));
            });
            placed += 1;
        }
    }

    // ----- Küçük dekor: seyrek, çoğu kümelerin kenarında -----
    let scatter: Vec<Piece> = if stage.small_props.is_empty() {
        stage.scatter.iter().map(|c| Piece::tile(*c, &server, false, false)).collect()
    } else {
        weighted(stage.small_props).map(|n| Piece::prop(n, &server, &mut layouts)).collect()
    };
    for _ in 0..stage.scatter_count {
        if scatter.is_empty() {
            break;
        }
        let pos = if !centers.is_empty() && rng.f32() < 0.75 {
            centers[rng.index(centers.len())] + rng.unit_vec() * rng.range(70.0, 200.0)
        } else {
            anywhere(&mut rng)
        };
        if pos.length() < 100.0 {
            continue;
        }
        let mut e = commands.spawn((Decor { z: -6.0 }, GameEntity, Transform::from_translation(pos.extend(-6.0))));
        scatter[rng.index(scatter.len())].insert_scatter(&mut e, stage.decor_tint, &mut rng);
    }
}

/// (ad, ağırlık) listesini ağırlık kadar tekrarlanan adlara açar
fn weighted(list: &'static [(&'static str, u32)]) -> impl Iterator<Item = &'static str> {
    list.iter().flat_map(|(n, w)| std::iter::repeat_n(*n, *w as usize))
}

/// Yerleştirilecek bir dekor türü: DawnLike hücresi ya da Pixlender sayfası
enum Piece {
    /// DawnLike 16 px hücresi; `size` ekrandaki kare boyu, `obstacle` içinden geçilmez mi
    Tile { art: Art, size: f32, tree: bool, obstacle: bool },
    /// Pixlender dekoru: kahramanla aynı ölçekte, pivotu taban ortası
    Prop { image: Handle<Image>, layout: Option<Handle<TextureAtlasLayout>>, info: &'static PropInfo },
}

impl Piece {
    fn tile(cell: Cell, server: &AssetServer, tree: bool, big: bool) -> Self {
        let size = if tree { TREE } else if big { PROP } else { SMALL };
        Self::Tile { art: Art::load(cell, server), size, tree, obstacle: big }
    }

    fn prop(name: &str, server: &AssetServer, layouts: &mut Assets<TextureAtlasLayout>) -> Self {
        let info = props::prop(name);
        let layout = (info.frames > 1).then(|| {
            layouts.add(TextureAtlasLayout::from_grid(UVec2::from(info.frame), info.frames, 1, None, None))
        });
        Self::Prop { image: server.load(format!("dekor/{}.png", info.key)), layout, info }
    }

    /// Kümede komşusuna en az bu kadar uzak dursun (ekran pikseli)
    fn gap(&self) -> f32 {
        match self {
            Self::Tile { .. } => 34.0,
            Self::Prop { info, .. } => (info.frame[0] as f32 * PROP_SCALE * 0.7).max(18.0),
        }
    }

    /// Gölgenin genişliği ve dekor noktasına göre y'si
    fn shadow(&self) -> (f32, f32) {
        match self {
            Self::Tile { size, .. } => (size * 0.8, -size * 0.42),
            Self::Prop { info, .. } => {
                // Zemine oturtsun: gövdenin iki yanından ve önünden taşsın (ağaçta tacın altı)
                let w = info.frame[0] as f32 * PROP_SCALE * 0.7;
                (w.max(18.0), -w * 0.06)
            }
        }
    }

    fn insert(&self, e: &mut EntityCommands, tint: Color, flip: bool) {
        // Işık soldan gelir: yalnızca ışıksız küçük parçalar aynalanabilir.
        let flip = flip && match self {
            Self::Tile { obstacle, .. } => !obstacle,
            Self::Prop { info, .. } => matches!(info.name, "ot" | "uzun_ot" | "kemikler" | "kemikler_zindan"),
        };
        match self {
            Self::Tile { art, size, tree, obstacle } => {
                e.insert(Sprite { color: tint, flip_x: flip, ..art.sprite(*size) });
                if *obstacle {
                    // Ağacın gövdesi, mezar taşının dibi: küçük bir daire
                    let (r, dy) = if *tree { (0.2, -0.3) } else { (0.28, -0.18) };
                    e.insert(Obstacle { r: size * r, dy: size * dy });
                }
            }
            Self::Prop { image, layout, info } => {
                let (fw, fh) = (info.frame[0] as f32, info.frame[1] as f32);
                // Aynalanınca pivot da aynalanır
                let px = if flip { fw - info.pivot[0] } else { info.pivot[0] };
                e.insert((
                    Sprite {
                        image: image.clone(),
                        texture_atlas: layout.as_ref().map(|l| TextureAtlas { layout: l.clone(), index: 0 }),
                        custom_size: Some(Vec2::new(fw, fh) * PROP_SCALE),
                        color: tint,
                        flip_x: flip,
                        ..default()
                    },
                    Anchor(Vec2::new(px / fw - 0.5, 0.5 - info.pivot[1] / fh)),
                ));
                if info.footprint > 0.0 {
                    e.insert(Obstacle { r: info.footprint * PROP_SCALE, dy: 0.0 });
                }
                if info.frames > 1 {
                    e.insert(PropAnim { info, timer: 0.0, frame: 0 });
                }
                // Kahramandan uzun dekor (ağaç): arkasına geçen karakteri örtmesin
                let above = info.pivot[1] * PROP_SCALE;
                if above > CANOPY_MIN_HEIGHT {
                    e.insert(Canopy {
                        left: -px * PROP_SCALE,
                        right: (fw - px) * PROP_SCALE,
                        top: above,
                        tint,
                    });
                }
            }
        }
    }

    fn insert_scatter(&self, e: &mut EntityCommands, tint: Color, rng: &mut Rng) {
        if let Self::Prop { image, info, .. } = self {
            if matches!(info.name, "kemikler" | "kemikler_zindan") {
                // Yükleme eşzamansız: görsel gelene kadar bütünü çiz, sonra alfa sütunlarını tara.
                self.insert(e, tint, rng.f32() < 0.5);
                e.insert(PendingBones { image: image.clone(), info, tint, seed: rng.next_u64() });
                return;
            }
        }
        self.insert(e, tint, rng.f32() < 0.5);
    }
}

/// Kaynak PNG geldikten sonra ilk karedeki iç saydam sütun aralığı aranır.
#[derive(Component)]
struct PendingBones {
    image: Handle<Image>,
    info: &'static PropInfo,
    tint: Color,
    seed: u64,
}

fn bone_cut(image: &Image, frame: [u32; 2]) -> Option<(f32, f32)> {
    let [w, h] = frame;
    let columns: Option<Vec<bool>> = (0..w).map(|x| {
        let mut solid = false;
        for y in 0..h {
            solid |= image.get_color_at(x, y).ok()?.alpha() > 0.0;
        }
        Some(solid)
    }).collect();
    let columns = columns?;
    let first = columns.iter().position(|v| *v)?;
    let last = columns.iter().rposition(|v| *v)?;
    let mut gaps = Vec::new();
    let mut x = first + 1;
    while x < last {
        if columns[x] {
            x += 1;
            continue;
        }
        let start = x;
        while x < last && !columns[x] {
            x += 1;
        }
        gaps.push((start, x));
    }
    gaps.into_iter().max_by_key(|(a, b)| b - a).map(|(a, b)| (a as f32, b as f32))
}

fn split_loaded_bones(mut commands: Commands, images: Res<Assets<Image>>, pending: Query<(Entity, &PendingBones)>) {
    for (entity, b) in &pending {
        let Some(image) = images.get(&b.image) else { continue };
        let mut e = commands.entity(entity);
        e.remove::<PendingBones>();
        // İç saydam sütun yoksa (veya CPU verisi okunamıyorsa) bütün sprite korunur.
        if let Some(cut) = bone_cut(image, b.info.frame) {
            e.remove::<(Sprite, Anchor)>();
            bone_parts(&mut e, b.image.clone(), b.info.frame, cut, b.tint, &mut Rng::new(b.seed));
        }
    }
}

fn bone_parts(e: &mut EntityCommands, image: Handle<Image>, frame: [u32; 2], cut: (f32, f32), tint: Color, rng: &mut Rng) {
    let [w, h] = frame.map(|v| v as f32);
    let (left_end, right_start) = cut;
    let order = if rng.f32() < 0.5 { -1.0 } else { 1.0 };
    e.insert(Visibility::Inherited);
    e.with_children(|c| {
        for (i, rect) in [Rect::new(0.0, 0.0, left_end, h), Rect::new(right_start, 0.0, w, h)].into_iter().enumerate() {
            let side = if i == 0 { order } else { -order };
            let offset = Vec2::new(side * rng.range(7.0, 15.0).round(), rng.range(-4.0, 4.0).round()) * PROP_SCALE;
            c.spawn((
                Sprite { image: image.clone(), rect: Some(rect), custom_size: Some(rect.size() * PROP_SCALE),
                    color: tint, flip_x: rng.f32() < 0.5, ..default() },
                Transform::from_translation(offset.extend(0.0)),
            ));
        }
    });
}

/// Bu boydan (ekran pikseli, tabandan yukarı) uzun dekor tacının arkasındakini gösterir
const CANOPY_MIN_HEIGHT: f32 = 60.0;
/// Arkasında karakter varken tacın saydamlığı
const CANOPY_ALPHA: f32 = 0.5;

/// Uzun dekorun kapladığı alan, taban noktasına göre (ekran pikseli)
#[derive(Component)]
struct Canopy {
    left: f32,
    right: f32,
    top: f32,
    tint: Color,
}

/// Bir karakter tacın arkasındaysa (ayağı tabanın üstünde, sprite'ın içinde) dekor yarı saydam olur.
/// Ayak tabandan biraz yukarıda başlar: gövdenin hemen arkasında duran zaten görünür.
fn fade_canopies(
    movers: Query<&Transform, Or<(With<crate::player::Player>, With<crate::enemy::Enemy>)>>,
    mut trees: Query<(&Canopy, &Transform, &mut Sprite), Without<crate::player::Player>>,
) {
    let feet: Vec<Vec2> = movers.iter().map(|t| t.translation.truncate()).collect();
    for (c, t, mut sprite) in &mut trees {
        let base = t.translation.truncate();
        let hidden = feet.iter().any(|f| {
            let d = *f - base;
            d.x > c.left && d.x < c.right && d.y > c.top * 0.12 && d.y < c.top * 0.95
        });
        let want = if hidden { c.tint.with_alpha(CANOPY_ALPHA) } else { c.tint };
        if sprite.color != want {
            sprite.color = want;
        }
    }
}

/// Çok kareli dekorun (şamdan alevi) kare sayacı
#[derive(Component)]
struct PropAnim {
    info: &'static PropInfo,
    timer: f32,
    frame: usize,
}

fn animate_props(time: Res<Time>, mut q: Query<(&mut PropAnim, &mut Sprite)>) {
    for (mut a, mut sprite) in &mut q {
        a.timer += time.delta_secs();
        let d = a.info.durations[a.frame].max(0.01);
        if a.timer >= d {
            a.timer -= d;
            let last = a.info.frames as usize - 1;
            // Döngü değilse son karede kalır
            a.frame = if a.frame < last { a.frame + 1 } else if a.info.looping { 0 } else { last };
            if let Some(at) = sprite.texture_atlas.as_mut() {
                at.index = a.frame;
            }
        }
    }
}

/// Zemin kamerayı döşeme adımlarıyla izler: doku hep aynı dünya konumunda kalır
fn follow_ground(cam: Query<&Transform, With<Camera2d>>, mut ground: Query<&mut Transform, (With<Ground>, Without<Camera2d>)>) {
    let Ok(c) = cam.single() else { return };
    for mut t in &mut ground {
        t.translation.x = (c.translation.x / TILE_PX).round() * TILE_PX;
        t.translation.y = (c.translation.y / TILE_PX).round() * TILE_PX;
    }
}

fn wrap_decor(cam: Query<&Transform, With<Camera2d>>, mut decor: Query<(&Decor, &mut Transform), Without<Camera2d>>) {
    let Ok(c) = cam.single() else { return };
    let center = c.translation.truncate();
    for (d, mut t) in &mut decor {
        let off = t.translation.truncate() - center;
        let mut moved = false;
        if off.x > DECOR_AREA.x * 0.5 {
            t.translation.x -= DECOR_AREA.x;
            moved = true;
        } else if off.x < -DECOR_AREA.x * 0.5 {
            t.translation.x += DECOR_AREA.x;
            moved = true;
        }
        if off.y > DECOR_AREA.y * 0.5 {
            t.translation.y -= DECOR_AREA.y;
            moved = true;
        } else if off.y < -DECOR_AREA.y * 0.5 {
            t.translation.y += DECOR_AREA.y;
            moved = true;
        }
        if moved && d.z == -5.0 {
            t.translation.z = depth(d.z, t.translation.truncate());
        }
    }
}

/// Yürüyen düşmanları engellerin dışına iter (uçanlar ve şamdanlar hariç). Oyuncu engellere takılmaz:
/// akış kesilmesin, ağaçlar yalnızca düşman sürüsünü böler.
#[allow(clippy::type_complexity)]
fn collide(
    obstacles: Query<(&Obstacle, &Transform)>,
    mut movers: Query<
        (&mut Transform, &crate::enemy::Enemy),
        (
            Without<Obstacle>,
            Without<crate::enemy::Flying>,
            Without<crate::brazier::Brazier>,
        ),
    >,
) {
    const CELL: f32 = 128.0;
    let key = |p: Vec2| ((p.x / CELL).floor() as i32, (p.y / CELL).floor() as i32);
    let mut grid: HashMap<(i32, i32), Vec<(Vec2, f32)>> = HashMap::default();
    for (o, t) in &obstacles {
        let c = t.translation.truncate() + Vec2::new(0.0, o.dy);
        grid.entry(key(c)).or_default().push((c, o.r));
    }
    if grid.is_empty() {
        return;
    }
    for (mut t, enemy) in &mut movers {
        let r = enemy.radius * 0.7;
        let mut p = t.translation.truncate();
        let (cx, cy) = key(p);
        for dx in -1..=1 {
            for dy in -1..=1 {
                let Some(list) = grid.get(&(cx + dx, cy + dy)) else { continue };
                for &(c, or) in list {
                    let d = p - c;
                    let min = r + or;
                    if d.length_squared() < min * min {
                        p = c + d.normalize_or(Vec2::Y) * min;
                    }
                }
            }
        }
        t.translation.x = p.x;
        t.translation.y = p.y;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn isikli_dekor_aynalama_istegini_yoksayar() {
        let mut world = World::new();
        for name in ["mese", "kayin", "yasli_agac", "olu_agac", "kaya", "yosunlu_kaya", "mezar_kaya", "fici", "tabut", "moloz"] {
            let piece = Piece::Prop { image: default(), layout: None, info: props::prop(name) };
            let id = {
                let mut commands = world.commands();
                let mut e = commands.spawn_empty();
                piece.insert(&mut e, Color::WHITE, true);
                e.id()
            };
            world.flush();
            assert!(!world.get::<Sprite>(id).unwrap().flip_x, "{name} aynalanmamalı");
        }
    }

    #[test]
    fn kemik_parcalari_bagimsiz_kayar_ve_sira_degisir() {
        for name in ["kemikler", "kemikler_zindan"] {
            let mut world = World::new();
            let mut rng = Rng::new(42);
            let info = props::prop(name);
            let image = Image::from_buffer(
                match name {
                    "kemikler" => include_bytes!("../assets/dekor/kemikler_12_three_quarter.png"),
                    _ => include_bytes!("../assets/dekor/kemikler_zindan_11_three_quarter.png"),
                },
                bevy::image::ImageType::Extension("png"),
                bevy::image::CompressedImageFormats::NONE,
                true,
                bevy::image::ImageSampler::nearest(),
                bevy::asset::RenderAssetUsages::default(),
            ).unwrap();
            let cut = bone_cut(&image, info.frame).expect("iki kemik arasında saydam sütun olmalı");
            // Kaynakta iç boşluk yoksa kesinlikle kesilmemeli.
            let mut solid = image.clone();
            for y in 0..info.frame[1] {
                for x in 0..info.frame[0] {
                    solid.set_color_at(x, y, Color::WHITE).unwrap();
                }
            }
            assert_eq!(bone_cut(&solid, info.frame), None);
            for _ in 0..32 {
                let mut commands = world.commands();
                let mut e = commands.spawn(Transform::default());
                bone_parts(&mut e, default(), info.frame, cut, Color::WHITE, &mut rng);
            }
            world.flush();
            let parts: Vec<_> = world.query::<(&Sprite, &Transform)>().iter(&world).collect();
            assert_eq!(parts.len(), 64);
            for (_, t) in &parts {
                assert_eq!(t.rotation, Quat::IDENTITY);
                assert_eq!((t.translation.x / PROP_SCALE).fract(), 0.0);
                assert_eq!((t.translation.y / PROP_SCALE).fract(), 0.0);
            }
            // Sol kaynak parça (kafatası) her iki tarafta da görülebilmeli.
            let skulls: Vec<_> = parts.iter().filter(|(s, _)| s.rect.unwrap().min.x == 0.0).collect();
            assert!(skulls.iter().any(|(_, t)| t.translation.x < 0.0));
            assert!(skulls.iter().any(|(_, t)| t.translation.x > 0.0));
            assert!(parts.iter().any(|(s, _)| s.flip_x));
            assert!(parts.iter().any(|(s, _)| !s.flip_x));
        }
    }

    #[test]
    fn kemik_gorseli_yuklenene_kadar_butun_kalir_sonra_kesilir() {
        let mut app = App::new();
        app.init_resource::<Assets<Image>>().add_systems(Update, split_loaded_bones);
        let handle = app.world().resource::<Assets<Image>>().reserve_handle();
        let piece = Piece::Prop { image: handle.clone(), layout: None, info: props::prop("kemikler") };
        let id = {
            let mut commands = app.world_mut().commands();
            let mut e = commands.spawn(Transform::default());
            piece.insert_scatter(&mut e, Color::WHITE, &mut Rng::new(42));
            e.id()
        };
        app.world_mut().flush();
        app.update();
        assert!(app.world().get::<PendingBones>(id).is_some());
        assert!(app.world().get::<Sprite>(id).is_some());
        let image = Image::from_buffer(include_bytes!("../assets/dekor/kemikler_12_three_quarter.png"),
            bevy::image::ImageType::Extension("png"), bevy::image::CompressedImageFormats::NONE,
            true, bevy::image::ImageSampler::nearest(), bevy::asset::RenderAssetUsages::default()).unwrap();
        app.world_mut().resource_mut::<Assets<Image>>().insert(handle.id(), image).unwrap();
        app.update();
        assert!(app.world().get::<PendingBones>(id).is_none());
        assert!(app.world().get::<Sprite>(id).is_none());
        assert_eq!(app.world().get::<Children>(id).unwrap().len(), 2);
    }

}
