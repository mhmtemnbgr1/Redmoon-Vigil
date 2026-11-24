//! Görsel efektler: düşman ölünce "puf + yıldız" animasyonu (Free VFX Asset Pack, CC0).

use crate::{GameEntity, GameState};
use bevy::prelude::*;

const PUFF_DIR: &str = "vendor/vfx_free_pack/Effect_PuffAndStars/30fps/Frames/Effect_PuffAndStars_1";
/// Pakette 40 kare var; daha kısa ve hafif olsun diye iki karede bir alıyoruz.
const PUFF_FRAMES: usize = 20;
const FRAME_TIME: f32 = 1.0 / 30.0;
/// Aynı anda en fazla bu kadar efekt (performans)
const MAX_EFFECTS: usize = 80;

#[derive(Message)]
pub struct SpawnPuff {
    pub pos: Vec2,
    pub size: f32,
}

#[derive(Resource)]
struct PuffFrames(Vec<Handle<Image>>);

#[derive(Component)]
struct Puff {
    timer: f32,
    frame: usize,
}

pub struct VfxPlugin;

impl Plugin for VfxPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<SpawnPuff>()
            .add_systems(Startup, load)
            .add_systems(Update, (spawn, animate).chain().run_if(in_state(GameState::Playing)));
    }
}

fn load(mut commands: Commands, server: Res<AssetServer>) {
    let frames = (0..PUFF_FRAMES)
        .map(|i| server.load(format!("{PUFF_DIR}/Effect_PuffAndStars_1_{:03}.png", i * 2)))
        .collect();
    commands.insert_resource(PuffFrames(frames));
}

fn spawn(
    mut commands: Commands,
    frames: Res<PuffFrames>,
    mut reader: MessageReader<SpawnPuff>,
    existing: Query<(), With<Puff>>,
) {
    let mut count = existing.iter().count();
    for msg in reader.read() {
        if count >= MAX_EFFECTS {
            continue;
        }
        count += 1;
        commands.spawn((
            Puff { timer: 0.0, frame: 0 },
            GameEntity,
            Sprite {
                image: frames.0[0].clone(),
                custom_size: Some(Vec2::new(msg.size, msg.size * 109.0 / 120.0)),
                ..default()
            },
            Transform::from_translation(msg.pos.extend(7.0)),
        ));
    }
}

fn animate(
    mut commands: Commands,
    time: Res<Time>,
    frames: Res<PuffFrames>,
    mut q: Query<(Entity, &mut Puff, &mut Sprite)>,
) {
    for (e, mut p, mut sprite) in &mut q {
        p.timer += time.delta_secs();
        while p.timer >= FRAME_TIME {
            p.timer -= FRAME_TIME;
            p.frame += 1;
        }
        if p.frame >= frames.0.len() {
            commands.entity(e).despawn();
        } else {
            sprite.image = frames.0[p.frame].clone();
        }
    }
}
