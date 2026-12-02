//! Ejderhanın uyarılı, tam parçalarla döşenen Pixlender nefesi.
use crate::chars::CharAnim;
use crate::{GameEntity, enemy::Enemy};
use bevy::prelude::*;
use bevy::sprite::Anchor;
use serde::Deserialize;
use std::f32::consts::FRAC_PI_4;

const SHEET: &str = "efektler/nefes_16_three_quarter_3b";
const SCALE: f32 = 2.0;
pub const WARNING: f32 = 0.8;
pub const DURATION: f32 = 1.2;
const TICK: f32 = 0.4;
// Baş ve uç dahil hedef uzunluk; tam orta periyotlarından en yakını seçilir.
const TARGET_LENGTH: f32 = 650.0;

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
}

#[derive(Deserialize)]
struct Definition {
    frame_size: [u32; 2],
    pivot: [f32; 2],
    frames: u32,
    fps: f32,
    resolution: f32,
    beam: BeamInfo,
}

impl Definition {
    fn read() -> Self {
        let d: Self =
            serde_json::from_str(include_str!("../assets/chars/efektler/nefes_16_three_quarter_3b.json")).expect("nefes sheet JSON'u");
        assert_eq!(d.beam.mid_period_px, d.beam.part_size.mid[0]);
        assert_eq!(d.pivot[1], d.beam.joint_y as f32 + 1.0);
        d
    }

    /// x, parçanın sol kenarıdır; ağız pivotu x=0'dadır. Ortalar asla kırpılmaz.
    fn parts(&self) -> Vec<Part> {
        let ends = (self.beam.part_size.head[0] + self.beam.part_size.tail[0]) as f32 * SCALE;
        let n = ((TARGET_LENGTH - ends) / (self.beam.mid_period_px as f32 * SCALE)).round().max(0.0) as usize;
        let mut parts = Vec::with_capacity(n + 2);
        let mut x = -self.pivot[0] * SCALE;
        for row in std::iter::once(0).chain(std::iter::repeat_n(1, n)).chain(std::iter::once(2)) {
            let [w, h] = match row {
                0 => self.beam.part_size.head,
                1 => self.beam.part_size.mid,
                _ => self.beam.part_size.tail,
            };
            parts.push(Part {
                row,
                x,
                size: Vec2::new(w as f32, h as f32),
            });
            x += w as f32 * SCALE;
        }
        parts
    }
}

struct Part {
    row: u32,
    x: f32,
    size: Vec2,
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
pub struct BeamVisual(Option<Part>);

pub fn direction(dir: Vec2) -> Vec2 {
    Vec2::from_angle((dir.to_angle() / FRAC_PI_4).round() * FRAC_PI_4)
}

pub fn spawn(commands: &mut Commands, art: &BeamArt, owner: Entity, dir: Vec2, damage: f32) {
    let dir = direction(dir);
    let def = &art.definition;
    let parts = def.parts();
    let end = parts.last().unwrap();
    let start = parts[0].x;
    let length = end.x + end.size.x * SCALE - start;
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
                half_width: def.resolution * SCALE * 0.5,
                damage: damage * 0.04,
                hit_tick: false,
            },
            Transform::default(),
            Visibility::Inherited,
        ))
        .with_children(|c| {
            // Aynı kök ve dönüş: uyarı, hasar dikdörtgeni ve görsel aynı eksende.
            c.spawn((
                BeamVisual(None),
                Sprite::from_color(Color::srgba(1.0, 0.25, 0.1, 0.25), Vec2::new(length, 4.0)),
                Transform::from_xyz(start + length * 0.5, 0.0, -0.1),
            ));
            for part in parts {
                c.spawn((
                    Sprite {
                        image: art.image.clone(),
                        rect: Some(part_rect(def, &part, 0)),
                        custom_size: Some(part.size * SCALE),
                        ..default()
                    },
                    // sprites/4 pivotu eksen pikselinin alt çizgisindedir (joint_y + 1).
                    Anchor(Vec2::new(-0.5, 0.5 - def.pivot[1] / part.size.y)),
                    Transform::from_xyz(part.x, 0.0, 0.0),
                    Visibility::Hidden,
                    BeamVisual(Some(part)),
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
        t.rotation = Quat::from_rotation_z(b.dir.to_angle());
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
        // Pencere/GPU gerekmeden gerçek ECS sisteminin uyarı, kare ve yaşam döngüsü.
        let mut app = App::new();
        app.add_plugins((bevy::app::TaskPoolPlugin::default(), bevy::asset::AssetPlugin::default()))
            .init_asset::<Image>()
            .init_asset::<TextureAtlasLayout>()
            .insert_resource(Time::<()>::default())
            .insert_resource(BeamArt {
                image: default(),
                definition: Definition::read(),
            })
            .add_systems(Update, tick);
        let set = crate::chars::enemy_set(
            crate::enemy::EnemyKind::Dragon,
            app.world().resource::<AssetServer>(),
            &mut Assets::default(),
        );
        let owner = app
            .world_mut()
            .spawn((
                CharAnim::new(&set, 160.0, 0.0),
                Transform::from_xyz(100.0, 200.0, 5.0),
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
            spawn(&mut world.commands(), &art, owner, Vec2::X, 50.0);
        });
        app.world_mut().flush();
        for step in 1..=16 {
            app.world_mut().resource_mut::<Time>().advance_by(Duration::from_secs_f32(0.1));
            app.update();
            let world = app.world_mut();
            let beam = world.query::<&DragonBeam>().single(world).unwrap();
            let active = beam.age >= WARNING;
            let expected = (((beam.age - WARNING).max(0.0) * 12.0).floor() as u32) % 6;
            let mut parts = 0;
            for (visual, sprite, visibility) in world.query::<(&BeamVisual, &Sprite, &Visibility)>().iter(world) {
                if let Some(part) = &visual.0 {
                    parts += 1;
                    assert_eq!(*visibility == Visibility::Inherited, active);
                    assert_eq!(sprite.rect.unwrap().min.x, expected as f32 * 37.0);
                    assert_eq!(sprite.custom_size, Some(part.size * 2.0));
                } else {
                    assert_eq!(*visibility == Visibility::Inherited, !active);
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

    #[test]
    fn nefes_sabit_menzilde_bas_sekiz_tam_orta_ve_uctan_kurulur() {
        let def = Definition::read();
        let parts = def.parts();
        assert_eq!(parts.len(), 10);
        assert_eq!(parts.iter().filter(|p| p.row == 1).count(), 8);
        assert_eq!(parts[0].row, 0);
        assert_eq!(parts[9].row, 2);
        assert_eq!(parts[0].x, -2.0);
        assert_eq!(parts[1].x, 40.0);
        assert_eq!(parts[8].x, 488.0);
        assert_eq!(parts[9].x, 552.0);
        for pair in parts.windows(2) {
            assert_eq!(pair[0].x + pair[0].size.x * SCALE, pair[1].x);
        }
        let end = &parts[9];
        assert_eq!(end.x + end.size.x * SCALE - parts[0].x, 628.0);
        assert!(parts.iter().filter(|p| p.row == 1).all(|p| p.size.x == 32.0));
        assert_eq!(def.beam.mid_period_px as f32 * SCALE, 64.0);
        assert!((628.0 - TARGET_LENGTH).abs() <= 32.0);
        // Her satır aynı kareyi seçer, orta yalnız sağdaki saydam hücre dolgusundan ayrılır.
        for frame in 0..6 {
            for part in &parts {
                let rect = part_rect(&def, part, frame);
                assert_eq!(rect.min.x, frame as f32 * 37.0);
                assert_eq!(rect.size(), part.size);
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
            length: 628.0,
            half_width: 16.0,
            damage: 2.0,
            hit_tick: false,
        };
        assert!(!beam.hit_tick);
        let origin = Vec2::new(50.0, -20.0);
        assert!(beam.contains(origin, origin + dir * 500.0 + dir.perp() * 15.0));
        assert!(!beam.contains(origin, origin + dir * 500.0 + dir.perp() * 17.0));
        assert!(!beam.contains(origin, origin - dir * 3.0));
        assert!(!beam.contains(origin, origin + dir * 627.0));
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
