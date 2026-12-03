//! Ejderhanın uyarılı, tam parçalarla döşenen Pixlender nefesi.
use crate::chars::CharAnim;
use crate::rng::Rng;
use crate::{GameEntity, enemy::Enemy};
use bevy::prelude::*;
use bevy::sprite::Anchor;
use serde::Deserialize;
use std::{collections::HashMap, f32::consts::FRAC_PI_4};

const SHEET: &str = "efektler/nefes_16_three_quarter_3b";
const SCALE: f32 = 2.0;
pub const WARNING: f32 = 0.8;
pub const DURATION: f32 = 1.2;
const TICK: f32 = 0.4;
// Baş ve uç dahil hedef uzunluk; tam orta periyotlarından en yakını seçilir.
const TARGET_LENGTH: f32 = 650.0;
// Oynanış kalınlığı sanatın hücre yüksekliğinden bağımsızdır.
const HALF_WIDTH: f32 = 16.0;

#[derive(Deserialize)]
struct PartSizes {
    head: [u32; 2],
    mid: [u32; 2],
    tail: [u32; 2],
}

#[derive(Deserialize)]
struct BeamInfo {
    part_size: PartSizes,
    joint_y: u32,
    mid_period_px: u32,
    mid_variants: Option<MidVariants>,
    diagonal: Option<Diagonal>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum MidVariants {
    Rows { count: usize, rows: Vec<u32> },
    Single(u32),
}

/// Çapraz kutular ve başlangıçlar görüntü koordinatındadır (y aşağı).
#[derive(Deserialize)]
struct Diagonal {
    direction: String,
    parts: Vec<String>,
    part_size: HashMap<String, [u32; 2]>,
    rows: DiagonalRows,
    start: HashMap<String, [f32; 2]>,
    step: DiagonalSteps,
    mid_period_px: u32,
    mid_length_px: f32,
    mid_variants: Option<MidVariants>,
}

#[derive(Deserialize)]
struct DiagonalRows {
    head: u32,
    mid: u32,
    tail: u32,
}

#[derive(Deserialize)]
struct DiagonalSteps {
    head: [f32; 2],
    mid: [f32; 2],
}

fn mid_rows(variants: &Option<MidVariants>, head: u32, mid: u32, tail: u32) -> Vec<u32> {
    match variants {
        None | Some(MidVariants::Single(1)) => vec![mid],
        Some(MidVariants::Rows { count, rows }) => {
            assert_eq!(*count, rows.len());
            assert_eq!(rows.first(), Some(&mid));
            assert!(
                rows.iter()
                    .enumerate()
                    .all(|(i, r)| *r != head && *r != tail && !rows[..i].contains(r))
            );
            rows.clone()
        }
        _ => panic!("tek orta varyantı 1 olmalı"),
    }
}

fn choose_mids(rows: &[u32], n: usize, rng: &mut Rng) -> Vec<u32> {
    let mut mids = Vec::with_capacity(n);
    for _ in 0..n {
        let recent = &mids[mids.len().saturating_sub(rows.len().saturating_sub(1).min(2))..];
        let eligible: Vec<_> = rows.iter().copied().filter(|r| !recent.contains(r)).collect();
        mids.push(eligible[rng.index(eligible.len())]);
    }
    mids
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Facing {
    Level,
    Diagonal { flip_x: bool, flip_y: bool },
}

impl Facing {
    fn select(dir: Vec2, has_diagonal: bool) -> Self {
        let dir = direction(dir);
        if has_diagonal && dir.x != 0.0 && dir.y != 0.0 {
            Self::Diagonal {
                flip_x: dir.x < 0.0,
                flip_y: dir.y > 0.0,
            }
        } else {
            Self::Level
        }
    }

    fn rotation(self, dir: Vec2) -> Quat {
        match self {
            Self::Level => Quat::from_rotation_z(dir.to_angle()),
            Self::Diagonal { .. } => Quat::IDENTITY,
        }
    }
}

#[derive(Deserialize)]
struct Definition {
    frame_size: [u32; 2],
    pivot: [f32; 2],
    frames: u32,
    fps: f32,
    beam: BeamInfo,
}

impl Definition {
    fn read() -> Self {
        let d: Self =
            serde_json::from_str(include_str!("../assets/chars/efektler/nefes_16_three_quarter_3b.json")).expect("nefes sheet JSON'u");
        assert_eq!(d.beam.mid_period_px, d.beam.part_size.mid[0]);
        assert_eq!(d.pivot[1], d.beam.joint_y as f32 + 1.0);
        if let Some(diag) = &d.beam.diagonal {
            assert_eq!(diag.direction, "down_right");
            assert_eq!(diag.step.mid, [diag.mid_period_px as f32; 2]);
        }
        d
    }

    /// x, parçanın sol kenarıdır; ağız pivotu x=0'dadır. Ortalar asla kırpılmaz.
    fn parts(&self, rng: &mut Rng) -> Vec<Part> {
        let ends = (self.beam.part_size.head[0] + self.beam.part_size.tail[0]) as f32 * SCALE;
        let n = ((TARGET_LENGTH - ends) / (self.beam.mid_period_px as f32 * SCALE)).round().max(0.0) as usize;
        let mut parts = Vec::with_capacity(n + 2);
        let mut x = -self.pivot[0] * SCALE;
        let rows = mid_rows(&self.beam.mid_variants, 0, 1, 2);
        let mids = choose_mids(&rows, n, rng);
        for row in std::iter::once(0).chain(mids).chain(std::iter::once(2)) {
            let [w, h] = match row {
                0 => self.beam.part_size.head,
                2 => self.beam.part_size.tail,
                _ => self.beam.part_size.mid,
            };
            parts.push(Part {
                row,
                position: Vec2::new(x, 0.0),
                size: Vec2::new(w as f32, h as f32),
                anchor: Vec2::new(-0.5, 0.5 - self.pivot[1] / h as f32),
                flip_x: false,
                flip_y: false,
            });
            x += w as f32 * SCALE;
        }
        parts
    }

    fn layout(&self, facing: Facing, rng: &mut Rng) -> (Vec<Part>, f32, f32) {
        if let Facing::Diagonal { flip_x, flip_y } = facing {
            let diag = self.beam.diagonal.as_ref().unwrap();
            let name = |row: u32| &diag.parts[(row - diag.rows.head) as usize];
            let tail_size = Vec2::from(diag.part_size[name(diag.rows.tail)].map(|v| v as f32));
            let tail_start = Vec2::from(diag.start[name(diag.rows.tail)]) + Vec2::splat(0.5);
            let tail_length = (tail_size - tail_start).dot(Vec2::ONE.normalize());
            let head_length = Vec2::from(diag.step.head).length();
            let n = ((TARGET_LENGTH / SCALE - head_length - tail_length) / diag.mid_length_px)
                .round()
                .max(0.0) as usize;
            let rows = mid_rows(&diag.mid_variants, diag.rows.head, diag.rows.mid, diag.rows.tail);
            let mids = choose_mids(&rows, n, rng);
            let signs = Vec2::new(if flip_x { -1.0 } else { 1.0 }, if flip_y { -1.0 } else { 1.0 });
            let world_step = |step: [f32; 2]| {
                let image = Vec2::from(step) * signs;
                Vec2::new(image.x, -image.y) * SCALE
            };
            let mut point = Vec2::ZERO;
            let mut parts = Vec::with_capacity(n + 2);
            for row in std::iter::once(diag.rows.head).chain(mids).chain(std::iter::once(diag.rows.tail)) {
                let size = Vec2::from(diag.part_size[name(row)].map(|v| v as f32));
                let mut start = Vec2::from(diag.start[name(row)]);
                if flip_x {
                    start.x = size.x - 1.0 - start.x;
                }
                if flip_y {
                    start.y = size.y - 1.0 - start.y;
                }
                // Anchor başlangıç pikselinin merkezidir; ayna kendi parça kutusundadır.
                let center = (start + Vec2::splat(0.5)) / size;
                parts.push(Part {
                    row,
                    position: point,
                    size,
                    anchor: Vec2::new(center.x - 0.5, 0.5 - center.y),
                    flip_x,
                    flip_y,
                });
                point += world_step(if row == diag.rows.head { diag.step.head } else { diag.step.mid });
            }
            let length = (head_length + n as f32 * Vec2::from(diag.step.mid).length() + tail_length) * SCALE;
            (parts, 0.0, length)
        } else {
            let parts = self.parts(rng);
            let end = parts.last().unwrap();
            let start = parts[0].position.x;
            let length = end.position.x + end.size.x * SCALE - start;
            (parts, start, length)
        }
    }
}

struct Part {
    row: u32,
    position: Vec2,
    size: Vec2,
    anchor: Vec2,
    flip_x: bool,
    flip_y: bool,
}

impl Part {
    fn top_left(&self) -> Vec2 {
        // Bölme ile hesaplanmış Anchor yerine tam dünya pikselindeki köşe.
        (self.position + Vec2::new(-0.5 - self.anchor.x, 0.5 - self.anchor.y) * self.size * SCALE).round()
    }
}

#[derive(Resource)]
pub struct BeamArt {
    image: Handle<Image>,
    definition: Definition,
}

pub fn load(mut commands: Commands, server: Res<AssetServer>) {
    // Oyunun ImagePlugin::default_nearest() örnekleyicisi burada da geçerli.
    commands.insert_resource(BeamArt {
        image: server.load(format!("chars/{SHEET}.png")),
        definition: Definition::read(),
    });
}

/// Nefes boyunca ejderha ilk saldırı karesinde, ışının sekiz yönünden birine bakar.
#[derive(Component)]
pub struct BreathPose(pub Vec2);

#[derive(Component)]
pub struct DragonBeam {
    owner: Entity,
    dir: Vec2,
    age: f32,
    next_tick: f32,
    start: f32,
    length: f32,
    half_width: f32,
    pub damage: f32,
    pub hit_tick: bool,
}

impl DragonBeam {
    fn advance(&mut self, dt: f32) {
        self.age += dt;
        let elapsed = self.age - WARNING;
        self.hit_tick = (0.0..DURATION).contains(&elapsed) && elapsed >= self.next_tick;
        if self.hit_tick {
            // Uzun bir kare geçmişteki hasarı tek kareye yığmaz.
            self.next_tick = ((elapsed / TICK).floor() + 1.0) * TICK;
        }
    }

    pub fn contains(&self, origin: Vec2, pos: Vec2) -> bool {
        let delta = pos - origin;
        let along = delta.dot(self.dir);
        let across = delta.perp_dot(self.dir).abs();
        (self.start..=self.start + self.length).contains(&along) && across <= self.half_width
    }
}

#[derive(Component)]
pub struct BeamVisual(Option<Part>, Vec2);

impl BeamVisual {
    /// Bütün parçaların köşeleri bu ortak sanat pikseli ızgarasını kullanır.
    pub fn grid_origin(&self) -> Vec2 { self.1 }
    pub fn is_art(&self) -> bool { self.0.is_some() }
}

pub fn direction(dir: Vec2) -> Vec2 {
    let octant = (dir.to_angle() / FRAC_PI_4).round() as i32;
    let [x, y] = [
        [1.0, 0.0],
        [1.0, 1.0],
        [0.0, 1.0],
        [-1.0, 1.0],
        [-1.0, 0.0],
        [-1.0, -1.0],
        [0.0, -1.0],
        [1.0, -1.0],
    ][octant.rem_euclid(8) as usize];
    Vec2::new(x, y).normalize()
}

pub fn spawn(commands: &mut Commands, art: &BeamArt, owner: Entity, dir: Vec2, damage: f32, rng: &mut Rng) {
    let dir = direction(dir);
    let def = &art.definition;
    let facing = Facing::select(dir, def.beam.diagonal.is_some());
    let (parts, start, length) = def.layout(facing, rng);
    let first = &parts[0];
    let grid_origin = first.top_left();
    commands.entity(owner).insert(BreathPose(dir));
    commands
        .spawn((
            GameEntity,
            DragonBeam {
                owner,
                dir,
                age: 0.0,
                next_tick: 0.0,
                start,
                length,
                half_width: HALF_WIDTH,
                damage: damage * 0.04,
                hit_tick: false,
            },
            Transform::default(),
            Visibility::Inherited,
        ))
        .with_children(|c| {
            // Çapraz sanat dönmez; yalnız uyarı dikdörtgenini hasar eksenine çevir.
            let warning_rotation = if facing == Facing::Level {
                Quat::IDENTITY
            } else {
                Quat::from_rotation_z(dir.to_angle())
            };
            c.spawn((
                BeamVisual(None, grid_origin),
                Sprite::from_color(Color::srgba(1.0, 0.25, 0.1, 0.25), Vec2::new(length, 4.0)),
                Transform::from_translation((warning_rotation * Vec3::new(start + length * 0.5, 0.0, 0.0)) + Vec3::new(0.0, 0.0, -0.1))
                    .with_rotation(warning_rotation),
            ));
            for part in parts {
                c.spawn((
                    Sprite {
                        image: art.image.clone(),
                        rect: Some(part_rect(def, &part, 0)),
                        custom_size: Some(part.size * SCALE),
                        flip_x: part.flip_x,
                        flip_y: part.flip_y,
                        ..default()
                    },
                    Anchor::TOP_LEFT,
                    Transform::from_translation(part.top_left().extend(0.0)),
                    Visibility::Hidden,
                    BeamVisual(Some(part), grid_origin),
                ));
            }
        });
}

fn part_rect(def: &Definition, part: &Part, frame: u32) -> Rect {
    let x = frame as f32 * def.frame_size[0] as f32;
    let y = part.row as f32 * def.frame_size[1] as f32;
    Rect::from_corners(Vec2::new(x, y), Vec2::new(x, y) + part.size)
}

pub fn tick(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<BeamArt>,
    owners: Query<(&Transform, &Enemy, &CharAnim), Without<DragonBeam>>,
    mut beams: Query<(Entity, &mut DragonBeam, &mut Transform, &Children)>,
    mut visuals: Query<(&BeamVisual, &mut Sprite, &mut Visibility)>,
) {
    for (entity, mut b, mut t, children) in &mut beams {
        b.advance(time.delta_secs());
        let owner = owners.get(b.owner).ok().filter(|(_, e, _)| e.hp > 0.0);
        if b.age >= WARNING + DURATION || owner.is_none() {
            if let Ok(mut e) = commands.get_entity(b.owner) {
                e.remove::<BreathPose>();
            }
            commands.entity(entity).despawn();
            continue;
        }
        let (owner_t, _, anim) = owner.unwrap();
        t.translation = (owner_t.translation.truncate() + anim.dragon_mouth(b.dir)).extend(8.5);
        t.rotation = Facing::select(b.dir, art.definition.beam.diagonal.is_some()).rotation(b.dir);
        let elapsed = b.age - WARNING;
        let active = elapsed >= 0.0;
        let frame = ((elapsed.max(0.0) * art.definition.fps).floor() as u32) % art.definition.frames;
        for child in children.iter() {
            if let Ok((visual, mut sprite, mut visibility)) = visuals.get_mut(child) {
                if let Some(part) = &visual.0 {
                    *visibility = if active { Visibility::Inherited } else { Visibility::Hidden };
                    sprite.rect = Some(part_rect(&art.definition, part, frame));
                } else {
                    *visibility = if active { Visibility::Hidden } else { Visibility::Inherited };
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::asset::AssetApp;
    use std::time::Duration;

    #[test]
    fn nefes_gorselleri_birlikte_acilir_ayni_karede_kalir_ve_sahibi_olunce_silinir() {
        for dir in [
            Vec2::X,
            Vec2::Y,
            Vec2::NEG_X,
            Vec2::NEG_Y,
            Vec2::new(1.0, -1.0),
            Vec2::new(-1.0, -1.0),
            Vec2::new(1.0, 1.0),
            Vec2::new(-1.0, 1.0),
        ] {
            // Pencere/GPU gerekmeden gerçek ECS sisteminin uyarı, kare ve yaşam döngüsü.
            let facing = Facing::select(dir, true);
            let mut app = App::new();
            app.add_plugins((bevy::app::TaskPoolPlugin::default(), bevy::asset::AssetPlugin::default()))
                .init_asset::<Image>()
                .init_asset::<TextureAtlasLayout>()
                .insert_resource(Time::<()>::default())
                .insert_resource(BeamArt {
                    image: default(),
                    definition: Definition::read(),
                })
                .add_systems(Update, tick)
                .add_systems(PostUpdate, crate::pixel_grid::snap_sprites);
            app.world_mut().spawn((
                Camera2d,
                Projection::Orthographic(OrthographicProjection {
                    scale: crate::CAMERA_ZOOM,
                    ..OrthographicProjection::default_2d()
                }),
            ));
            let set = crate::chars::enemy_set(
                crate::enemy::EnemyKind::Dragon,
                app.world().resource::<AssetServer>(),
                &mut Assets::default(),
            );
            let owner = app
                .world_mut()
                .spawn((
                    CharAnim::new(&set, 160.0, 0.0),
                    Transform::from_xyz(100.19, 200.21, 5.0),
                    Enemy {
                        hp: 9000.0,
                        damage: 50.0,
                        speed: 60.0,
                        radius: 52.0,
                        xp: 500,
                        kb_resist: 1.0,
                        base_color: Color::WHITE,
                    },
                ))
                .id();
            app.world_mut().resource_scope(|world, art: Mut<BeamArt>| {
                spawn(&mut world.commands(), &art, owner, dir, 50.0, &mut Rng::new(42));
            });
            app.world_mut().flush();
            let original_rows: Vec<_> = app
                .world_mut()
                .query::<&BeamVisual>()
                .iter(app.world())
                .filter_map(|v| v.0.as_ref().map(|p| p.row))
                .collect();
            for step in 1..=16 {
                app.world_mut().resource_mut::<Time>().advance_by(Duration::from_secs_f32(0.1));
                app.update();
                let world = app.world_mut();
                let root = *world.query_filtered::<&Transform, With<DragonBeam>>().single(world).unwrap();
                let beam = world.query::<&DragonBeam>().single(world).unwrap();
                assert_eq!(beam.half_width, 16.0);
                assert!((beam.dir - direction(dir)).length() < 0.00001);
                assert_eq!(root.rotation, facing.rotation(direction(dir)));
                let origin = root.translation.truncate();
                let inside = origin + direction(dir) * (beam.start + beam.length * 0.5);
                assert!(beam.contains(origin, inside));
                assert!(!beam.contains(origin, inside + direction(dir).perp() * 17.0));
                let active = beam.age >= WARNING;
                let expected = (((beam.age - WARNING).max(0.0) * 12.0).floor() as u32) % 6;
                let mut parts = 0;
                for (visual, sprite, visibility, local, global) in world
                    .query::<(&BeamVisual, &Sprite, &Visibility, &Transform, &GlobalTransform)>()
                    .iter(world)
                {
                    if let Some(part) = &visual.0 {
                        parts += 1;
                        assert_eq!(*visibility == Visibility::Inherited, active);
                        assert_eq!(sprite.rect.unwrap().min.x, expected as f32 * 40.0);
                        assert_eq!(sprite.rect.unwrap().min.y, part.row as f32 * 40.0);
                        assert_eq!(part.row, original_rows[parts - 1], "varyant yaşam boyunca sabit");
                        assert_eq!(sprite.custom_size, Some(part.size * 2.0));
                        assert_eq!((sprite.flip_x, sprite.flip_y), (part.flip_x, part.flip_y));
                        assert_eq!(local.rotation, Quat::IDENTITY);
                        let reference = origin + (root.rotation * visual.grid_origin().extend(0.0)).truncate();
                        let snapped_reference = (reference / crate::CAMERA_ZOOM).round() * crate::CAMERA_ZOOM;
                        let corner = global.translation();
                        let cells = (corner.truncate() - snapped_reference) / SCALE;
                        assert!((cells - cells.round()).abs().max_element() < 0.0001,
                            "{dir:?}: bütün parça köşeleri ortak sanat ızgarasında");
                        for axis in [Vec3::X, Vec3::Y] {
                            let step = global.affine().transform_vector3(axis * SCALE) / crate::CAMERA_ZOOM;
                            assert!((step.length() - 3.0).abs() < 0.00001, "texel tam üç ekran pikseli");
                            assert_eq!(step.truncate().min_element().abs().min(step.truncate().max_element().abs()), 0.0);
                        }
                        for x in 0..=part.size.x as u32 {
                            for y in 0..=part.size.y as u32 {
                                let edge = global.transform_point(Vec3::new(x as f32, -(y as f32), 0.0) * SCALE);
                                let screen = edge.truncate() / crate::CAMERA_ZOOM;
                                assert!((screen - screen.round()).abs().max_element() < 0.001,
                                    "texel sınırları tam ekran pikselinde");
                            }
                        }
                        let snapped_origin = origin + snapped_reference - reference;
                        let expected_pos = snapped_origin + (root.rotation * part.top_left().extend(0.0)).truncate();
                        assert!((global.translation().truncate() - expected_pos).length() < 0.0001);
                    } else {
                        assert_eq!(*visibility == Visibility::Inherited, !active);
                        let global_dir = global.affine().transform_vector3(Vec3::X);
                        assert!((global_dir - direction(dir).extend(0.0)).length() < 0.00001,
                            "uyarı dikdörtgeni yönünü ve birim ölçeğini korur");
                        let warning_dir = root.rotation * local.rotation * Vec3::X;
                        assert!((warning_dir.truncate() - direction(dir)).length() < 0.00001);
                    }
                }
                assert_eq!(parts, 10, "adım {step}");
            }
            app.world_mut().despawn(owner);
            app.update();
            let world = app.world_mut();
            assert_eq!(world.query::<&DragonBeam>().iter(world).count(), 0);
            assert_eq!(world.query::<&BeamVisual>().iter(world).count(), 0);
        }
    }

    #[test]
    fn yatay_ve_dikey_parca_kutulari_ekran_pikselinde_bosluksuz_ve_ortusmesiz_birlesir() {
        for dir in [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y] {
            for (zoom, dpi) in [(crate::CAMERA_ZOOM, 1.0), (1.0, 1.0), (crate::CAMERA_ZOOM, 2.0), (1.0, 2.0)] {
                for viewport in [UVec2::new(1280, 720), UVec2::new(1279, 719)] {
                    let mut app = App::new();
                    app.add_systems(Update, crate::pixel_grid::snap_sprites);
                    let pixel_step = zoom / dpi;
                    let camera_pos = Vec2::new(pixel_step * 0.5, -pixel_step * 1.5);
                    app.world_mut().spawn((
                        Camera2d,
                        Camera {
                            viewport: Some(bevy::camera::Viewport {
                                physical_size: viewport,
                                ..default()
                            }),
                            computed: bevy::camera::ComputedCameraValues {
                                target_info: Some(bevy::camera::RenderTargetInfo {
                                    physical_size: viewport,
                                    scale_factor: dpi,
                                }),
                                ..default()
                            },
                            ..default()
                        },
                        Projection::Orthographic(OrthographicProjection {
                            scale: zoom,
                            ..OrthographicProjection::default_2d()
                        }),
                        Transform::from_translation(camera_pos.extend(0.0)),
                    ));
                    let def = Definition::read();
                    let parts = def.parts(&mut Rng::new(42));
                    let grid_origin = parts[0].top_left();
                    let root = app.world_mut().spawn(
                        Transform::from_xyz(100.19, -200.21, 8.5)
                            .with_rotation(Facing::Level.rotation(dir)),
                    ).id();
                    let mut entities = Vec::new();
                    for part in parts {
                        entities.push(app.world_mut().spawn((
                            ChildOf(root),
                            Sprite { custom_size: Some(part.size * SCALE), ..default() },
                            Anchor::TOP_LEFT,
                            Transform::from_translation(part.top_left().extend(0.0)),
                            BeamVisual(Some(part), grid_origin),
                        )).id());
                    }
                    for _ in 0..3 {
                        app.update();
                        let mut previous: Option<(f32, Vec2)> = None;
                        for &entity in &entities {
                            let world = app.world();
                            let global = world.get::<GlobalTransform>(entity).unwrap();
                            let part = world.get::<BeamVisual>(entity).unwrap().0.as_ref().unwrap();
                            let mut along = Vec2::new(f32::INFINITY, f32::NEG_INFINITY);
                            let mut across = along;
                            for corner in [Vec2::ZERO, Vec2::X, Vec2::NEG_Y, Vec2::new(1.0, -1.0)] {
                                let point = global.transform_point((corner * part.size * SCALE).extend(0.0));
                                let pixel = (point.truncate() - camera_pos) / pixel_step + viewport.as_vec2() * 0.5;
                                assert!((pixel - pixel.round()).abs().max_element() < 0.001,
                                    "{dir:?}, {zoom}, {viewport:?}: köşe piksel sınırında olmalı: {pixel:?}");
                                let pixel = pixel.round();
                                let a = pixel.dot(dir);
                                let b = pixel.dot(dir.perp());
                                along = Vec2::new(along.x.min(a), along.y.max(a));
                                across = Vec2::new(across.x.min(b), across.y.max(b));
                            }
                            // Piksel kutuları yarı açık aralıklardır: farkın işareti
                            // boşluğu/örtüşmeyi, sıfır ise tam ortak kenarı gösterir.
                            if let Some((end, cross)) = previous {
                                assert_eq!(along.x - end, 0.0, "boşluk ve örtüşme 0");
                                assert_eq!(across, cross);
                            }
                            previous = Some((along.y, across));
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn nefes_sabit_menzilde_bas_sekiz_tam_orta_ve_uctan_kurulur() {
        let def = Definition::read();
        let parts = def.parts(&mut Rng::new(42));
        assert_eq!(parts.len(), 10);
        assert_eq!(parts[1..9].len(), 8);
        assert_eq!(parts[0].row, 0);
        assert_eq!(parts[9].row, 2);
        assert_eq!(parts[0].position.x, -2.0);
        assert_eq!(parts[1].position.x, 40.0);
        assert_eq!(parts[8].position.x, 488.0);
        assert_eq!(parts[9].position.x, 552.0);
        for pair in parts.windows(2) {
            assert_eq!(pair[0].position.x + pair[0].size.x * SCALE, pair[1].position.x);
        }
        let end = &parts[9];
        assert_eq!(end.position.x + end.size.x * SCALE - parts[0].position.x, 620.0);
        assert!(parts[1..9].iter().all(|p| p.size == Vec2::from(def.beam.part_size.mid.map(|v| v as f32))));
        assert_eq!(def.beam.mid_period_px as f32 * SCALE, 64.0);
        assert!((620.0 - TARGET_LENGTH).abs() <= 32.0);
        // Her satır aynı kareyi seçer, orta yalnız sağdaki saydam hücre dolgusundan ayrılır.
        for frame in 0..6 {
            for part in &parts {
                let rect = part_rect(&def, part, frame);
                assert_eq!(rect.min.x, frame as f32 * 40.0);
                assert_eq!(rect.size(), part.size);
            }
        }
    }

    #[test]
    fn orta_varyantlari_son_iki_ortayi_tekrarlamaz_iki_varyant_sirayla_gelir() {
        for count in 2..=4 {
            let mut def = Definition::read();
            let rows = [1, 3, 4, 5][..count].to_vec();
            def.beam.mid_variants = Some(MidVariants::Rows { count, rows: rows.clone() });
            let mut seen = Vec::new();
            let mut sequences = Vec::new();
            let mut rng = Rng::new(42);
            for _ in 0..128 {
                let parts = def.parts(&mut rng);
                let mids: Vec<_> = parts[1..parts.len() - 1].iter().map(|p| p.row).collect();
                for (i, row) in mids.iter().enumerate() {
                    assert!(rows.contains(row));
                    assert!(!mids[i.saturating_sub((count - 1).min(2))..i].contains(row));
                    if !seen.contains(row) {
                        seen.push(*row);
                    }
                }
                sequences.push(mids);
            }
            assert_eq!(seen.len(), count);
            assert!(sequences.windows(2).any(|s| s[0] != s[1]));
        }
    }

    #[test]
    fn eski_json_ve_tek_varyant_ayni_tam_ortalarla_dizilir() {
        let mut json: serde_json::Value =
            serde_json::from_str(include_str!("../assets/chars/efektler/nefes_16_three_quarter_3b.json")).unwrap();
        json["beam"].as_object_mut().unwrap().remove("diagonal");
        // Önceki sheet'in ölçüleri; alanı olmayan ve count=1 olan JSON'lar.
        json["frame_size"] = serde_json::json!([37, 44]);
        json["pivot"] = serde_json::json!([1, 24]);
        json["beam"]["joint_y"] = 23.into();
        json["beam"]["part_size"] = serde_json::json!({"head": [21,44], "mid": [32,44], "tail": [37,44]});
        for variant in [None, Some(serde_json::json!(1)), Some(serde_json::json!({"count":1,"rows":[1]}))] {
            json["beam"].as_object_mut().unwrap().remove("mid_variants");
            if let Some(variant) = variant {
                json["beam"]["mid_variants"] = variant;
            }
            let def: Definition = serde_json::from_value(json.clone()).unwrap();
            for seed in 0..16 {
                let facing = Facing::select(Vec2::ONE, def.beam.diagonal.is_some());
                assert_eq!(facing, Facing::Level);
                let (parts, _, _) = def.layout(facing, &mut Rng::new(seed));
                assert_eq!(parts.iter().map(|p| p.row).collect::<Vec<_>>(), [0, 1, 1, 1, 1, 1, 1, 1, 1, 2]);
                assert_eq!(parts[9].position.x, 552.0);
                assert_eq!(parts[9].position.x + parts[9].size.x * SCALE - parts[0].position.x, 628.0);
                assert!(parts.iter().all(|p| p.size.y == 44.0));
            }
        }
    }

    #[test]
    fn sekiz_yon_sinirlarinda_satir_ayna_ve_kayipsiz_donus_secilir() {
        for octant in 0..8 {
            for offset in [-22.4_f32, 0.0, 22.4] {
                let input = Vec2::from_angle((octant as f32 * 45.0 + offset).to_radians());
                let dir = direction(input);
                let facing = Facing::select(input, true);
                if octant % 2 == 0 {
                    assert_eq!(facing, Facing::Level);
                    let angle = facing.rotation(dir).to_euler(EulerRot::XYZ).2;
                    assert!((angle / (2.0 * FRAC_PI_4) - (angle / (2.0 * FRAC_PI_4)).round()).abs() < 0.00001);
                } else {
                    assert_eq!(
                        facing,
                        Facing::Diagonal {
                            flip_x: octant == 3 || octant == 5,
                            flip_y: octant == 1 || octant == 3
                        }
                    );
                    assert_eq!(facing.rotation(dir), Quat::IDENTITY);
                }
                assert!((dir - Vec2::from_angle(octant as f32 * FRAC_PI_4)).length() < 0.00001);
                // Eski sheet çapraz dahil eskisi gibi kökten döner.
                assert_eq!(Facing::select(input, false), Facing::Level);
                assert!((Facing::Level.rotation(dir) * Vec3::X - dir.extend(0.0)).length() < 0.00001);
            }
            for offset in [-22.6_f32, 22.6] {
                let dir = Vec2::from_angle((octant as f32 * 45.0 + offset).to_radians());
                assert_eq!(matches!(Facing::select(dir, true), Facing::Diagonal { .. }), octant % 2 == 0);
            }
        }
    }

    #[test]
    fn capraz_baslangic_pikseli_ve_adimlar_dort_aynada_birlesir() {
        let def = Definition::read();
        for flip_x in [false, true] {
            for flip_y in [false, true] {
                let facing = Facing::Diagonal { flip_x, flip_y };
                let (parts, start, length) = def.layout(facing, &mut Rng::new(42));
                assert_eq!(start, 0.0);
                assert_eq!(parts[0].row, 6);
                assert_eq!(parts.last().unwrap().row, 8);
                assert_eq!(parts[0].position, Vec2::ZERO, "ağız başın start pikselinin merkezi");
                let sx = if flip_x { -1.0 } else { 1.0 };
                let sy = if flip_y { 1.0 } else { -1.0 }; // Görüntünün y'si dünyanın tersidir.
                for (i, part) in parts.iter().enumerate() {
                    assert_eq!((part.flip_x, part.flip_y), (flip_x, flip_y));
                    let [mut x, mut y] = if i == 0 { [3.0, 3.0] } else { [9.0, 8.0] };
                    if flip_x {
                        x = part.size.x - 1.0 - x;
                    }
                    if flip_y {
                        y = part.size.y - 1.0 - y;
                    }
                    let top_left = part.position + Vec2::new(-0.5 - part.anchor.x, 0.5 - part.anchor.y) * part.size * SCALE;
                    let anchor_center = top_left + Vec2::new(x + 0.5, -y - 0.5) * SCALE;
                    assert!((anchor_center - part.position).length() < 0.00001);
                    assert!((top_left - top_left.round()).length() < 0.00001, "2× kutu tam dünya pikselinde");
                    if let Some(next) = parts.get(i + 1) {
                        let step = if i == 0 { 14.0 } else { 23.0 };
                        assert_eq!(next.position, anchor_center + Vec2::new(sx, sy) * step * SCALE);
                    }
                    for frame in 0..def.frames {
                        let rect = part_rect(&def, part, frame);
                        assert_eq!(rect.min, Vec2::new(frame as f32 * 40.0, part.row as f32 * 40.0));
                        assert_eq!(rect.size(), part.size);
                    }
                }
                let (_, _, level_length) = def.layout(Facing::Level, &mut Rng::new(42));
                let period = def.beam.diagonal.as_ref().unwrap().mid_length_px * SCALE;
                assert!((length - level_length).abs() <= period, "menzil farkı en çok bir orta");
                assert!((length - TARGET_LENGTH).abs() <= period * 0.5);
                assert_eq!(parts.len(), def.parts(&mut Rng::new(42)).len());
            }
        }
    }

    #[test]
    fn capraz_orta_varyantlari_da_son_ikiyi_tekrarlamaz() {
        for count in 1..=4 {
            let mut def = Definition::read();
            let rows = [7, 9, 10, 11][..count].to_vec();
            def.beam.diagonal.as_mut().unwrap().mid_variants = Some(MidVariants::Rows { count, rows: rows.clone() });
            let mut rng = Rng::new(42);
            for _ in 0..32 {
                let (parts, _, _) = def.layout(
                    Facing::Diagonal {
                        flip_x: false,
                        flip_y: false,
                    },
                    &mut rng,
                );
                let mids: Vec<_> = parts[1..parts.len() - 1].iter().map(|p| p.row).collect();
                for (i, row) in mids.iter().enumerate() {
                    assert!(rows.contains(row));
                    assert!(!mids[i.saturating_sub((count - 1).min(2))..i].contains(row));
                }
            }
        }
    }

    #[test]
    fn nefes_hasari_uyaridan_sonra_uc_tick_ve_donmus_dikdortgenle_sinirlidir() {
        let dir = direction(Vec2::new(0.7, 0.8));
        let mut beam = DragonBeam {
            owner: Entity::PLACEHOLDER,
            dir,
            age: 0.0,
            next_tick: 0.0,
            start: -2.0,
            length: 620.0,
            half_width: 16.0,
            damage: 2.0,
            hit_tick: false,
        };
        assert!(!beam.hit_tick);
        let origin = Vec2::new(50.0, -20.0);
        assert!(beam.contains(origin, origin + dir * 500.0 + dir.perp() * 15.0));
        assert!(!beam.contains(origin, origin + dir * 500.0 + dir.perp() * 17.0));
        assert!(!beam.contains(origin, origin - dir * 3.0));
        assert!(!beam.contains(origin, origin + dir * 619.0));
        let mut hits = Vec::new();
        for _ in 0..250 {
            beam.advance(0.01);
            if beam.hit_tick {
                assert!(beam.age >= WARNING && beam.age < WARNING + DURATION);
                hits.push(beam.age);
            }
        }
        assert_eq!(hits.len(), 3);
        for (actual, expected) in hits.iter().zip([0.8, 1.2, 1.6]) {
            assert!((actual - expected).abs() < 0.011);
        }
        assert_eq!(hits.len() as f32 * beam.damage, 6.0);
    }
}
