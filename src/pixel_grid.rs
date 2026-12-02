//! Fizik konumunu değiştirmeden, yalnız çizim dönüşümünü kamera ızgarasına oturtur.
use bevy::prelude::*;
use bevy::sprite::Anchor;

pub fn snap(pos: Vec2, zoom: f32) -> Vec2 {
    let step = zoom * 0.5; // Tek oyuncu: 1/3, ortak oyun: 1/2 dünya birimi.
    (pos / step).round() * step
}

// Önceki karenin yuvarlanmış GlobalTransform'u tekrar kullanılmaz. Böylece duran
// çocuklar da kamera/ebeveyn hareketinde kaymaz, fizik ve çarpışma kesintisiz kalır.
fn world_transform(
    entity: Entity,
    locals: &Query<(&Transform, Option<&ChildOf>)>,
) -> GlobalTransform {
    let (local, parent) = locals.get(entity).unwrap();
    match parent {
        Some(parent) => world_transform(parent.parent(), locals).mul_transform(*local),
        None => GlobalTransform::from(*local),
    }
}

pub fn snap_sprites(
    cameras: Query<&Projection, With<Camera2d>>,
    locals: Query<(&Transform, Option<&ChildOf>)>,
    mut sprites: Query<(
        Entity,
        &Sprite,
        Option<&Anchor>,
        Option<&crate::beam::BeamVisual>,
        &mut GlobalTransform,
    )>,
) {
    let Ok(Projection::Orthographic(camera)) = cameras.single() else {
        return;
    };
    for (entity, sprite, anchor, beam_part, mut global) in &mut sprites {
        let original = world_transform(entity, &locals);
        let reference = if beam_part.is_some() {
            // Nefesin döndürülmüş parçaları ayrı ayrı kaydırılmaz: bütün birleşimler
            // tek kökün aynı yuvarlama farkını alır, arada dikiş/açıklık oluşmaz.
            let (_, parent) = locals.get(entity).unwrap();
            world_transform(parent.unwrap().parent(), &locals)
                .translation()
                .truncate()
        } else {
            // Tek sayılı kare ve merkez dışı pivotta da çerçevenin köşesi otursun.
            let corner = (Vec2::splat(-0.5) - anchor.copied().unwrap_or(Anchor::CENTER).0)
                * sprite
                    .custom_size
                    .or_else(|| sprite.rect.map(|r| r.size()))
                    .unwrap_or(Vec2::ZERO);
            original.transform_point(corner.extend(0.0)).truncate()
        };
        let delta = snap(reference, camera.scale) - reference;
        *global = GlobalTransform::from_translation(delta.extend(0.0)) * original;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kamera_ve_cizim_ayni_izgaraya_yuvarlanir() {
        for (zoom, step) in [(crate::CAMERA_ZOOM, 1.0 / 3.0), (1.0, 0.5)] {
            for i in -100..100 {
                let p = Vec2::new(i as f32 * 0.071, i as f32 * -0.193);
                let rounded = snap(p, zoom);
                assert!(
                    (rounded / step - (rounded / step).round())
                        .abs()
                        .max_element()
                        < 0.00001
                );
                assert!((rounded - p).abs().max_element() <= step * 0.501);
                assert!((snap(rounded, zoom) - rounded).length() < 0.00001);
            }
        }
    }

    #[test]
    fn cizim_cocuk_pivotunu_oturtur_fizige_dokunmaz_ve_birikmez() {
        let mut app = App::new();
        app.add_systems(Update, snap_sprites);
        app.world_mut().spawn((
            Camera2d,
            Projection::Orthographic(OrthographicProjection {
                scale: crate::CAMERA_ZOOM,
                ..OrthographicProjection::default_2d()
            }),
        ));
        let parent = app
            .world_mut()
            .spawn(Transform::from_xyz(0.19, -0.21, 0.0))
            .id();
        let local = Transform::from_xyz(0.27, 0.38, 2.0);
        let anchor = Anchor(Vec2::new(-0.1, 0.3));
        let size = Vec2::new(50.0, 52.0);
        let child = app
            .world_mut()
            .spawn((
                ChildOf(parent),
                local,
                GlobalTransform::default(),
                anchor,
                Sprite {
                    custom_size: Some(size),
                    ..default()
                },
            ))
            .id();
        for _ in 0..3 {
            app.update();
            assert_eq!(*app.world().get::<Transform>(child).unwrap(), local);
            let global = app.world().get::<GlobalTransform>(child).unwrap();
            let corner =
                global.transform_point(((Vec2::splat(-0.5) - anchor.0) * size).extend(0.0));
            assert!(
                (snap(corner.truncate(), crate::CAMERA_ZOOM) - corner.truncate()).length()
                    < 0.00001
            );
            assert_eq!(global.translation().z, 2.0);
        }
    }
}
