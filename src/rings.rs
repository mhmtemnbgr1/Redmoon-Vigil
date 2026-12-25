//! Oyuncunun çevresindeki alan halkaları: Rahip'in şifa alanı ve Kutsal Hale.
//!
//! İki sayfa da Movix ile piksel piksel çizildi (`assets/chars/efektler/`), kareleri yan yana
//! tek sıradır. Halkanın kenarı, etki alanının sınırına denk gelir.

use bevy::prelude::*;

/// Sekiz karelik bir halka sayfası
pub struct Ring {
    image: Handle<Image>,
    layout: Handle<TextureAtlasLayout>,
    /// Kare kenarı / halkanın çapı: sprite boyu yarıçaptan böyle bulunur
    margin: f32,
    frame_time: f32,
}

impl Ring {
    /// `clock` anındaki kare, dış kenarı `radius` yarıçapına oturacak boyda
    pub fn sprite(&self, radius: f32, clock: f32) -> Sprite {
        let index = (clock / self.frame_time) as usize % FRAMES;
        Sprite {
            image: self.image.clone(),
            texture_atlas: Some(TextureAtlas { layout: self.layout.clone(), index }),
            custom_size: Some(Vec2::splat(radius * 2.0 * self.margin)),
            color: Color::WHITE.with_alpha(crate::fx::alpha()),
            ..default()
        }
    }
}

const FRAMES: usize = 8;

#[derive(Resource)]
pub struct RingArt {
    pub heal: Ring,
    pub aura: Ring,
}

pub struct RingsPlugin;

impl Plugin for RingsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, load);
    }
}

fn load(mut commands: Commands, server: Res<AssetServer>, mut layouts: ResMut<Assets<TextureAtlasLayout>>) {
    let mut ring = |name: &str, size: u32, radius: f32, frame_time: f32| Ring {
        image: server.load(format!("chars/efektler/{name}.png")),
        layout: layouts.add(TextureAtlasLayout::from_grid(UVec2::splat(size), FRAMES as u32, 1, None, None)),
        margin: size as f32 * 0.5 / radius,
        frame_time,
    };
    commands.insert_resource(RingArt { heal: ring("sifa_cemberi", 120, 57.5, 0.13), aura: ring("altin_hale", 64, 30.5, 0.09) });
}
