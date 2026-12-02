//! Sonsuz zemin ve dekor (rapor bölüm 12).
//!
//! Zemin: bölümün Pixlender karolarından hazırlanan dokusu (bkz. ground.rs), tek bir döşemeli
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
/// Büyük dokunun dünya birimi cinsinden tekrar aralığı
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
            .add_systems(Update, (animate_props, fade_canopies.run_if(in_state(GameState::Playing))))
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
    let scatter: Vec<Piece> = if stage.small_props.is_empty() {
        stage.scatter.iter().map(|c| Piece::tile(*c, &server, false, false)).collect()
    } else {
        weighted(stage.small_props).map(|n| Piece::prop(n, &server, &mut layouts)).collect()
    };
    let layout = arrange(&props, &scatter, stage.decor_count, stage.scatter_count, &mut rng);
    for spot in layout {
        let piece = if spot.small { &scatter[spot.index] } else { &props[spot.index] };
        let z = if spot.small { -6.0 } else { -5.0 };
        let mut e = commands.spawn((
            Decor { z }, GameEntity, Transform::from_translation(spot.pos.extend(depth(z, spot.pos))),
        ));
        if spot.small {
            piece.insert_scatter(&mut e, stage.decor_tint, &mut rng);
        } else {
            piece.insert(&mut e, stage.decor_tint, rng.f32() < 0.5);
            let (w, dy) = piece.shadow();
            e.with_children(|c| {
                c.spawn((
                    Sprite { image: shadow.clone(), custom_size: Some(Vec2::new(w, w * 0.34)), ..default() },
                    Transform::from_xyz(0.0, dy, -0.6),
                ));
            });
        }
    }
}

/// (ad, ağırlık) listesini ağırlık kadar tekrarlanan adlara açar
fn weighted(list: &'static [(&'static str, u32)]) -> impl Iterator<Item = &'static str> {
    list.iter().flat_map(|(n, w)| std::iter::repeat_n(*n, *w as usize))
}

const DECOR_GAP: f32 = 4.0;
const PAIR_DISTANCE: f32 = 140.0;
const MAX_RUBBLE: usize = 6;
const MAX_DUNGEON_BONES: usize = 6;
const BONE_Y_MAX: f32 = 14.0;
const MAX_BONE_PARTS: usize = 3;
const BONE_GAP_MAX: f32 = DECOR_GAP + 5.0 * PROP_SCALE;

struct Spot {
    index: usize,
    small: bool,
    pos: Vec2,
    bounds: Rect,
    pair_limited: bool,
    rubble: bool,
    dungeon_bones: bool,
    bones: bool,
}

/// Sarılan alanın karşı kenarları da komşudur: kamera ilerlerken kutular çakışmaz.
fn wrapped_delta(a: Vec2, b: Vec2) -> Vec2 {
    let d = b - a;
    d - (d / DECOR_AREA).round() * DECOR_AREA
}

fn frame_gap(a: Rect, b: Rect) -> Vec2 {
    (wrapped_delta(a.center(), b.center()).abs() - (a.size() + b.size()) * 0.5).max(Vec2::ZERO)
}

fn near_pair(a: Vec2, b: Vec2) -> bool {
    wrapped_delta(a, b).length_squared() <= PAIR_DISTANCE * PAIR_DISTANCE
}

fn can_place(spot: &Spot, placed: &[Spot]) -> bool {
    if placed.iter().any(|p| frame_gap(spot.bounds, p.bounds).max_element() < DECOR_GAP) {
        return false;
    }
    // Kemik kümeleri iki eksende de ayrılır: yan yana kümeler uzun bir sıra oluşturmaz.
    if spot.bones && placed.iter().any(|p| p.bones && frame_gap(spot.bounds, p.bounds).min_element() < DECOR_GAP) {
        return false;
    }
    // Bütün sarılan alanda altı moloz: herhangi bir kamera kadrajında da en fazla altı.
    if spot.rubble && placed.iter().filter(|p| p.rubble).count() >= MAX_RUBBLE {
        return false;
    }
    if spot.dungeon_bones && placed.iter().filter(|p| p.dungeon_bones).count() >= MAX_DUNGEON_BONES {
        return false;
    }
    if spot.pair_limited {
        let neighbors: Vec<_> = placed.iter().filter(|p| p.pair_limited && near_pair(spot.pos, p.pos)).collect();
        if neighbors.len() > 1 {
            return false;
        }
        if let Some(neighbor) = neighbors.first() {
            // Üçüncü parçanın bir çiftin ucuna eklenmesini de engeller (zincir yok).
            if placed.iter().any(|p| p.pair_limited && !std::ptr::eq(p, *neighbor) && near_pair(p.pos, neighbor.pos)) {
                return false;
            }
        }
    }
    true
}

/// Önce büyük, sonra küçük dekor; bütün kümeler tek kutu listesine karşı sınanır.
fn arrange(props: &[Piece], scatter: &[Piece], big_count: usize, small_count: usize, rng: &mut Rng) -> Vec<Spot> {
    let mut placed = Vec::new();
    let mut centers: Vec<Vec2> = Vec::new();
    let mut big = 0;
    for _ in 0..big_count * 100 {
        if big >= big_count || props.is_empty() { break; }
        let center = anywhere(rng);
        if centers.iter().any(|c| wrapped_delta(*c, center).length_squared() < 260.0 * 260.0) && rng.f32() < 0.8 {
            continue;
        }
        centers.push(center);
        let main = rng.index(props.len());
        let n = if props[main].pair_limited() { 1 + rng.index(2) } else { 3 + rng.index(6) };
        for _ in 0..n {
            if big >= big_count { break; }
            let pos = center + rng.unit_vec() * rng.range(0.0, 40.0 + n as f32 * 16.0);
            let index = if rng.f32() < 0.75 { main } else { rng.index(props.len()) };
            let piece = &props[index];
            let pos = (pos / PROP_SCALE).round() * PROP_SCALE;
            let spot = Spot { index, small: false, pos, bounds: piece.bounds(pos), pair_limited: piece.pair_limited(), rubble: piece.rubble(), dungeon_bones: piece.dungeon_bones(), bones: piece.bones() };
            if pos.length() >= 150.0 && can_place(&spot, &placed) {
                placed.push(spot);
                big += 1;
            }
        }
    }
    let mut small = 0;
    for _ in 0..small_count * 100 {
        if small >= small_count || scatter.is_empty() { break; }
        let pos = if !centers.is_empty() && rng.f32() < 0.75 {
            centers[rng.index(centers.len())] + rng.unit_vec() * rng.range(70.0, 200.0)
        } else { anywhere(rng) };
        let pos = (pos / PROP_SCALE).round() * PROP_SCALE;
        let index = rng.index(scatter.len());
        let piece = &scatter[index];
        let spot = Spot { index, small: true, pos, bounds: piece.bounds(pos), pair_limited: piece.pair_limited(), rubble: piece.rubble(), dungeon_bones: piece.dungeon_bones(), bones: piece.bones() };
        if pos.length() >= 100.0 && can_place(&spot, &placed) {
            placed.push(spot);
            small += 1;
        }
    }
    placed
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

    /// Çerçeve ve ayak izi birleşimi; bölünmüş kemik grubunun tamamı önceden ayrılır.
    fn bounds(&self, pos: Vec2) -> Rect {
        let local = match self {
            Self::Tile { size, .. } => Rect::from_center_size(Vec2::ZERO, Vec2::splat(*size)),
            Self::Prop { info, .. } if self.bones() => Rect::from_center_size(
                Vec2::ZERO,
                // En çok üç parça, iki yatay boşluk, iki dikey adım ve merkez yuvarlaması.
                Vec2::new(info.frame[0] as f32 * PROP_SCALE * MAX_BONE_PARTS as f32
                        + (MAX_BONE_PARTS - 1) as f32 * BONE_GAP_MAX + PROP_SCALE,
                    info.frame[1] as f32 * PROP_SCALE
                        + (MAX_BONE_PARTS - 1) as f32 * BONE_Y_MAX + PROP_SCALE),
            ),
            Self::Prop { info, .. } => {
                let [w, h] = info.frame.map(|v| v as f32);
                // Aynalanabilen küçük dekorun her iki pivot yönünü de kapsar.
                let x = info.pivot[0].max(w - info.pivot[0]).max(info.footprint);
                Rect::from_corners(
                    Vec2::new(-x, (info.pivot[1] - h).min(-info.footprint)) * PROP_SCALE,
                    Vec2::new(x, info.pivot[1].max(info.footprint)) * PROP_SCALE)
            }
        };
        Rect::from_corners(local.min + pos, local.max + pos)
    }

    fn bones(&self) -> bool {
        matches!(self, Self::Prop { info, .. } if matches!(info.name, "kemikler" | "kemikler_zindan"))
    }

    fn dungeon_bones(&self) -> bool {
        matches!(self, Self::Prop { info, .. } if info.name == "kemikler_zindan")
    }

    fn pair_limited(&self) -> bool {
        matches!(self, Self::Prop { info, .. } if info.name.starts_with("kafes") || info.name.starts_with("tabut"))
    }

    fn rubble(&self) -> bool {
        matches!(self, Self::Prop { info, .. } if info.name == "moloz")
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
            if let Some(cut) = info.bone_split() {
                bone_parts(e, image.clone(), info.frame, cut, tint, rng);
                return;
            }
        }
        self.insert(e, tint, rng.f32() < 0.5);
    }
}

#[cfg(test)]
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

fn bone_layout(frame: [u32; 2], cut: (f32, f32), rng: &mut Rng) -> Vec<(Rect, Vec2)> {
    let [w, h] = frame.map(|v| v as f32);
    let rects = [Rect::new(0.0, 0.0, cut.0, h), Rect::new(cut.1, 0.0, w, h)];
    let n = 1 + rng.index(MAX_BONE_PARTS);
    let first = rng.index(2);
    let order = if rng.f32() < 0.5 { -1.0 } else { 1.0 };
    let mut parts = vec![(rects[first], Vec2::ZERO)];
    let mut previous_step = Vec2::ZERO;
    for i in 1..n {
        let rect = rects[(first + i) % 2];
        let (previous, pos) = parts[i - 1];
        // Gerçek parça genişlikleri arasında en az 4 birim, değişken boşluk.
        let dx = (previous.width() + rect.width()) * 0.5 * PROP_SCALE
            + DECOR_GAP + rng.index(5) as f32 * PROP_SCALE;
        let dx = (dx / PROP_SCALE).ceil() * PROP_SCALE * order;
        let dy = (6.0 + rng.index(5) as f32 * PROP_SCALE) * if rng.f32() < 0.5 { -1.0 } else { 1.0 };
        let mut step = Vec2::new(dx, dy);
        // Üç parça neredeyse aynı doğruya düşerse son dikey adımı ters çevir.
        if i == 2 && previous_step.perp_dot(step).abs() < dx.abs() * 6.0 {
            step.y = -step.y;
        }
        parts.push((rect, pos + step));
        previous_step = step;
    }
    let min = parts.iter().map(|(_, p)| *p).fold(Vec2::INFINITY, Vec2::min);
    let max = parts.iter().map(|(_, p)| *p).fold(Vec2::NEG_INFINITY, Vec2::max);
    let center = ((min + max) * 0.5 / PROP_SCALE).round() * PROP_SCALE;
    for (_, pos) in &mut parts {
        *pos -= center;
    }
    parts
}

fn bone_parts(e: &mut EntityCommands, image: Handle<Image>, frame: [u32; 2], cut: (f32, f32), tint: Color, rng: &mut Rng) {
    e.insert(Visibility::Inherited);
    e.with_children(|c| {
        for (rect, offset) in bone_layout(frame, cut, rng) {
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
fn follow_ground(
    cam: Query<(&Transform, &Projection), With<Camera2d>>,
    mut ground: Query<(&mut Transform, &mut Sprite), (With<Ground>, Without<Camera2d>)>,
) {
    let Ok((c, Projection::Orthographic(projection))) = cam.single() else { return };
    // Çift sayıda tam doku: boyut değişse bile dünya hücrelerinin fazı korunur.
    // Kamera yarım tekrar kadar sıçrasa da görünür alan dokunun içinde kalır.
    let size = ((projection.area.size() + Vec2::splat(TILE_PX)) / (2.0 * TILE_PX)).ceil() * (2.0 * TILE_PX);
    for (mut t, mut sprite) in &mut ground {
        if sprite.custom_size != Some(size) { sprite.custom_size = Some(size); }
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

    fn fake_pieces(list: &[(&str, u32)]) -> Vec<Piece> {
        list.iter().flat_map(|(name, n)| std::iter::repeat_n(*name, *n as usize))
            .map(|name| Piece::Prop { image: default(), layout: None, info: props::prop(name) }).collect()
    }

    #[test]
    fn zemin_kamera_adiminda_ve_pencere_boyutunda_ayni_dunya_izgarasinda_kalir() {
        let mut app = App::new();
        app.add_systems(Update, follow_ground);
        let camera = app.world_mut().spawn((Camera2d, Transform::default(),
            Projection::Orthographic(OrthographicProjection::default_2d()),
        )).id();
        let ground = app.world_mut().spawn((Ground, Sprite::default(), Transform::default())).id();
        for size in [Vec2::new(960.0, 540.0), Vec2::new(4000.0, 1800.0)] {
            for x in [-4097.0, -1024.1, -0.1, 1023.9, 1024.1, 4097.0] {
                let center = Vec2::new(x, -x);
                app.world_mut().get_mut::<Transform>(camera).unwrap().translation = center.extend(1000.0);
                let mut projection = app.world_mut().get_mut::<Projection>(camera).unwrap();
                let Projection::Orthographic(projection) = &mut *projection else { unreachable!() };
                projection.area = Rect::from_center_size(Vec2::ZERO, size);
                app.update();
                let t = app.world().get::<Transform>(ground).unwrap();
                let extent = app.world().get::<Sprite>(ground).unwrap().custom_size.unwrap() * 0.5;
                let corner = t.translation.truncate() - extent;
                assert_eq!(corner / TILE_PX, (corner / TILE_PX).round());
                assert!((t.translation.truncate() - center).abs().cmple(extent - size * 0.5).all());
                assert_eq!((corner / (32.0 * ground::SCALE)).fract(), Vec2::ZERO);
            }
        }
    }

    #[test]
    fn guncel_acik_sandik_ve_kafes_kutulari_dort_birim_bosluk_birakir() {
        assert_eq!(PROP_SCALE, 2.0);
        assert_eq!(props::prop("sandik_acik").frame, [22, 19]);
        assert_eq!(props::prop("kafes_acik").frame, [21, 29]);
        for name in ["sandik_acik", "kafes_acik"] {
            let piece = &fake_pieces(&[(name, 1)])[0];
            let bounds = piece.bounds(Vec2::ZERO);
            let spot = |y| {
                let pos = Vec2::new(0.0, y);
                Spot { index: 0, small: false, pos, bounds: piece.bounds(pos),
                    pair_limited: false, rubble: false, dungeon_bones: false, bones: false }
            };
            assert!(!can_place(&spot(bounds.height() + 3.0), &[spot(0.0)]));
            assert!(can_place(&spot(bounds.height() + 4.0), &[spot(0.0)]));
        }
    }

    #[test]
    fn tum_bolumlerde_kumeler_ve_kucuk_dekor_dort_piksel_aralikla_sarilir() {
        for stage in crate::stages::STAGES {
            for seed in 0..16 {
                let props = fake_pieces(stage.props);
                let scatter = fake_pieces(stage.small_props);
                let layout = arrange(&props, &scatter, stage.decor_count, stage.scatter_count, &mut Rng::new(seed));
                assert_eq!(layout.iter().filter(|s| !s.small).count(), stage.decor_count, "{} / {seed}", stage.name);
                assert_eq!(layout.iter().filter(|s| s.small).count(), stage.scatter_count, "{} / {seed}", stage.name);
                assert!(layout.iter().filter(|s| s.rubble).count() <= 6);
                let bones = layout.iter().filter(|s| s.dungeon_bones).count();
                assert!(bones <= 6);
                if stage.small_props.iter().any(|(name, _)| *name == "kemikler_zindan") {
                    assert_eq!(bones, 6, "zindanda altı grup; bütün kamera konumlarında en çok altı");
                }
                for (i, a) in layout.iter().enumerate() {
                    for b in &layout[i + 1..] {
                        assert!(frame_gap(a.bounds, b.bounds).max_element() >= 4.0, "{} / {seed}", stage.name);
                    }
                    if a.pair_limited {
                        assert!(layout.iter().filter(|b| b.pair_limited && near_pair(a.pos, b.pos)).count() <= 2);
                    }
                }
            }
        }
    }

    #[test]
    fn sarilan_kenarlar_ve_ucuncu_kafes_de_aralik_denetimine_girer() {
        let piece = &fake_pieces(&[("kafes", 1)])[0];
        let spot = |x| {
            let pos = Vec2::new(x, 0.0);
            Spot { index: 0, small: false, pos, bounds: piece.bounds(pos), pair_limited: true, rubble: false, dungeon_bones: false, bones: false }
        };
        assert!(!can_place(&spot(1198.0), &[spot(-1198.0)]));
        let pair = [spot(0.0), spot(100.0)];
        assert!(!can_place(&spot(200.0), &pair));
        assert!(can_place(&spot(260.0), &pair));
        let a = Rect::new(0.0, 0.0, 20.0, 40.0);
        assert_eq!(frame_gap(a, Rect::new(24.0, 0.0, 44.0, 40.0)), Vec2::new(4.0, 0.0));
    }

    #[test]
    fn kemik_grubu_bir_uc_parca_dikey_kayma_ve_bosluga_sahiptir() {
        for name in ["kemikler", "kemikler_zindan"] {
            let piece = &fake_pieces(&[(name, 1)])[0];
            let Piece::Prop { info, .. } = piece else { unreachable!() };
            let source = std::fs::read(format!("{}/assets/dekor/{}.png", env!("CARGO_MANIFEST_DIR"), info.key)).unwrap();
            let image = Image::from_buffer(&source, bevy::image::ImageType::Extension("png"),
                bevy::image::CompressedImageFormats::NONE, true, bevy::image::ImageSampler::nearest(),
                bevy::asset::RenderAssetUsages::default()).unwrap();
            let cut = bone_cut(&image, info.frame).expect("güncel gölgeler kemiklerin saydam aralığını kapatmamalı");
            assert_eq!(Some(cut), info.bone_split(), "tarifin kesimi kaynak PNG ile aynı olmalı");
            let reserved = piece.bounds(Vec2::ZERO);
            let mut counts = [false; 3];
            let mut horizontal = Vec::new();
            let mut vertical = Vec::new();
            for seed in 0..1024 {
                let layout = bone_layout(info.frame, cut, &mut Rng::new(seed));
                counts[layout.len() - 1] = true;
                assert!(layout.iter().filter(|(r, _)| r.min.x == 0.0).count() <= 2);
                // Çerçeve değil, kaynak PNG'nin opak pikselleri arasında da boşluk ölç.
                let pixels: Vec<Vec<Vec2>> = layout.iter().enumerate().map(|(i, (rect, pos))| {
                    let mut pixels = Vec::new();
                    for y in 0..info.frame[1] {
                        for x in rect.min.x as u32..rect.max.x as u32 {
                            if image.get_color_at(x, y).unwrap().alpha() == 0.0 { continue; }
                            let mut local_x = x as f32 - rect.min.x + 0.5;
                            if i % 2 == 0 { local_x = rect.width() - local_x; }
                            pixels.push(*pos + Vec2::new(local_x - rect.width() * 0.5,
                                info.frame[1] as f32 * 0.5 - y as f32 - 0.5) * PROP_SCALE);
                        }
                    }
                    pixels
                }).collect();
                for (i, a) in pixels.iter().enumerate() {
                    for b in &pixels[i + 1..] {
                        for p in a { for q in b {
                            assert!((*p - *q).abs().max_element() >= 2.0 * PROP_SCALE,
                                "{name}/{seed}: opak pikseller arasında en az bir sanat pikseli");
                        }}
                    }
                }
                for (i, (frame, pos)) in layout.iter().enumerate() {
                    let a = Rect::from_center_size(*pos, frame.size() * PROP_SCALE);
                    assert!(reserved.contains(a.min) && reserved.contains(a.max));
                    for (other, offset) in &layout[i + 1..] {
                        let b = Rect::from_center_size(*offset, other.size() * PROP_SCALE);
                        assert!(frame_gap(a, b).max_element() >= 4.0);
                    }
                }
                for pair in layout.windows(2) {
                    let step = pair[1].1 - pair[0].1;
                    assert!((6.0..=14.0).contains(&step.y.abs()));
                    let gap = step.x.abs() - (pair[0].0.width() + pair[1].0.width()) * PROP_SCALE * 0.5;
                    assert!((4.0..=14.0).contains(&gap));
                    if !horizontal.contains(&step.x.abs()) { horizontal.push(step.x.abs()); }
                    if !vertical.contains(&step.y) { vertical.push(step.y); }
                }
                if layout.len() == 3 {
                    let a = layout[1].1 - layout[0].1;
                    let b = layout[2].1 - layout[1].1;
                    assert!(a.perp_dot(b).abs() >= b.x.abs() * 6.0, "{name} / {seed}: sıra oluştu");
                }
            }
            assert_eq!(counts, [true; 3]);
            assert!(horizontal.len() >= 4, "yatay aralık değişmeli");
            assert!(vertical.iter().any(|y| *y > 0.0) && vertical.iter().any(|y| *y < 0.0));
            assert!(vertical.len() >= 8, "dikey adımın hem yönü hem boyu değişmeli");
        }
    }

    #[test]
    fn kemik_kumeleri_iki_eksende_ayrilir_ve_ayni_satirda_uc_parcayi_gecmez() {
        for stage in &crate::stages::STAGES[1..] {
            let props = fake_pieces(stage.props);
            let scatter = fake_pieces(stage.small_props);
            let cuts: Vec<_> = scatter.iter().map(|piece| {
                if !piece.bones() { return None; }
                let Piece::Prop { info, .. } = piece else { unreachable!() };
                let source = std::fs::read(format!("{}/assets/dekor/{}.png", env!("CARGO_MANIFEST_DIR"), info.key)).unwrap();
                let image = Image::from_buffer(&source, bevy::image::ImageType::Extension("png"),
                    bevy::image::CompressedImageFormats::NONE, true, bevy::image::ImageSampler::nearest(),
                    bevy::asset::RenderAssetUsages::default()).unwrap();
                Some((info.frame, bone_cut(&image, info.frame).unwrap()))
            }).collect();
            for seed in 0..128 {
                let mut rng = Rng::new(seed);
                let layout = arrange(&props, &scatter, stage.decor_count, stage.scatter_count, &mut rng);
                assert_eq!(layout.iter().filter(|s| s.small).count(), stage.scatter_count);
                let groups: Vec<_> = layout.iter().filter(|s| s.bones).collect();
                assert!(!groups.is_empty());
                let mut parts = Vec::new();
                for (i, group) in groups.iter().enumerate() {
                    for other in &groups[i + 1..] {
                        assert!(frame_gap(group.bounds, other.bounds).min_element() >= DECOR_GAP,
                            "{} / {seed}: kümeler iki eksende ayrılmalı", stage.name);
                    }
                    let (frame, cut) = cuts[group.index].unwrap();
                    let pieces = bone_layout(frame, cut, &mut rng);
                    assert!(pieces.len() <= 3);
                    for (rect, offset) in pieces {
                        let pos = group.pos + offset;
                        let bounds = Rect::from_center_size(pos, rect.size() * PROP_SCALE);
                        assert!(group.bounds.contains(bounds.min) && group.bounds.contains(bounds.max));
                        parts.push(pos);
                    }
                }
                for pos in &parts {
                    assert!(parts.iter().filter(|other| wrapped_delta(*pos, **other).y.abs() <= 4.0).count() <= 3,
                        "{} / {seed}: aynı satırda üçten çok kemik", stage.name);
                }
            }
        }
    }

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
            assert!((32..=96).contains(&parts.len()));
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
    fn kemik_grubu_gorsel_yuklenmeden_tekil_parcalarla_kurulur() {
        for name in ["kemikler", "kemikler_zindan"] {
            let mut app = App::new();
            let piece = Piece::Prop { image: default(), layout: None, info: props::prop(name) };
            let id = {
                let mut commands = app.world_mut().commands();
                let mut e = commands.spawn(Transform::default());
                piece.insert_scatter(&mut e, Color::WHITE, &mut Rng::new(42));
                e.id()
            };
            app.world_mut().flush();
            assert!(app.world().get::<Sprite>(id).is_none(), "birleşik sayfa asla çizilmez");
            assert!((1..=3).contains(&app.world().get::<Children>(id).unwrap().len()));
        }
    }

}
