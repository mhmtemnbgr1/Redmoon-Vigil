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
    cameras: Query<(Entity, &Projection, &Camera), With<Camera2d>>,
    locals: Query<(&Transform, Option<&ChildOf>)>,
    mut sprites: Query<(
        Entity,
        &Sprite,
        Option<&Anchor>,
        Option<&crate::beam::BeamVisual>,
        &mut GlobalTransform,
    )>,
) {
    let Ok((camera_entity, Projection::Orthographic(projection), camera)) = cameras.single() else {
        return;
    };
    let camera_pos = world_transform(camera_entity, &locals).translation().truncate();
    let pixel_step = camera.to_logical(UVec2::ONE).unwrap_or(Vec2::ONE) * projection.scale;
    let viewport = camera.physical_viewport_size().unwrap_or_default().as_vec2();
    let pixel_origin = camera_pos - viewport * 0.5 * pixel_step;
    for (entity, sprite, anchor, beam_part, mut global) in &mut sprites {
        let mut original = world_transform(entity, &locals);
        if beam_part.is_some_and(|beam| beam.is_art()) {
            // Çeyrek dönüşün kayan nokta artıkları texel sınırını ekran pikselinin
            // ortasından geçirebilir. Nefes yalnız eksenlere paralel çizilir.
            let mut matrix = original.to_matrix();
            matrix.x_axis = matrix.x_axis.round();
            matrix.y_axis = matrix.y_axis.round();
            original = GlobalTransform::from(matrix);
        }
        let delta = if let Some(beam) = beam_part {
            let (_, parent) = locals.get(entity).unwrap();
            let root = world_transform(parent.unwrap().parent(), &locals);
            let mut matrix = root.to_matrix();
            matrix.x_axis = matrix.x_axis.round();
            matrix.y_axis = matrix.y_axis.round();
            let reference = matrix.transform_point3(beam.grid_origin().extend(0.0)).truncate();
            let step = crate::ground::SCALE;
            let root_pos = root.translation();
            if beam.is_art() {
                let grid = reference.extend(root_pos.z);
                let offset = ((original.translation() - grid) / step).round() * step;
                let mut exact = original.to_matrix();
                exact.w_axis = (grid + offset).extend(1.0);
                original = GlobalTransform::from(exact);
            }
            // Dünya sanat ızgarası kameranın yarım ekran pikseli kaymasını
            // gidermez. Ortak köşeyi görünümün TAM piksel sınırına taşı:
            // aksi halde sınırdaki fragment UV=max ile saydam dolguyu örnekler.
            // Tek sayılı viewport ve HiDPI için fiziksel ekran pikselleri kullanılır.
            pixel_origin + ((reference - pixel_origin) / pixel_step).round() * pixel_step - reference
        } else {
            // Tek sayılı kare ve merkez dışı pivotta da çerçevenin köşesi otursun.
            let corner = (Vec2::splat(-0.5) - anchor.copied().unwrap_or(Anchor::CENTER).0)
                * sprite
                    .custom_size
                    .or_else(|| sprite.rect.map(|r| r.size()))
                    .unwrap_or(Vec2::ZERO);
            let reference = original.transform_point(corner.extend(0.0)).truncate();
            snap(reference, projection.scale) - reference
        };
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
