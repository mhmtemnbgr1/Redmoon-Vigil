//! Arayüzün ortak görünümü: renkler, menü arka planı, piksel yazı boyutu ve yazı gölgesi.

use bevy::{prelude::*, text::FontSmoothing, window::PrimaryWindow};

/// Yazı tipinde bir harf yüksekliği birimi (em) kaç yazı pikseli
const FONT_EM_PX: f32 = 10.0;

pub const GOLD: Color = Color::srgb(1.0, 0.85, 0.3);
/// Panel ve seçenek zemini (arka plan hafifçe seçilsin diye saydam)
pub const PANEL: Color = Color::srgba(0.09, 0.06, 0.12, 0.90);
pub const PANEL_FOCUS: Color = Color::srgba(0.36, 0.11, 0.17, 0.95);
pub const PANEL_LOCKED: Color = Color::srgba(0.06, 0.05, 0.08, 0.88);
/// Seçili olmayan panelin çerçevesi
pub const EDGE: Color = Color::srgb(0.36, 0.24, 0.32);
/// Köşe yuvarlaklığı: piksel çizimle uyumlu olsun diye köşeler keskin
pub const RADIUS: f32 = 0.0;

/// Tam ekran menülerin arkası: kızıl ay altında ölü orman (Movix'ten, bkz. assets/ui).
/// Menünün kök düğümüne `BackgroundColor` yerine verilir.
pub fn backdrop(server: &AssetServer) -> ImageNode {
    ImageNode {
        image: server.load("ui/gece.png"),
        // Yazılar öne çıksın diye biraz karartılmış
        color: Color::srgb(0.78, 0.74, 0.80),
        ..default()
    }
}

pub struct UiThemePlugin;

impl Plugin for UiThemePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PostUpdate, (pixel_texts, shadow_texts));
    }
}

/// Piksel yazı tipi ancak bir yazı pikseli tam sayıda ekran pikseline denk gelince keskin
/// durur. İstenen boyut buna yuvarlanır (en az 2 kat, küçük yazılar da okunsun diye).
fn pixel_texts(
    mut texts: Query<(&mut TextFont, Option<&mut Transform>, Has<Text2d>), Added<TextFont>>,
    windows: Query<&Window, With<PrimaryWindow>>,
) {
    let scale = windows.single().map_or(1.0, |w| w.scale_factor());
    for (mut font, transform, world) in &mut texts {
        let FontSize::Px(size) = font.font_size else {
            continue;
        };
        // Dünyadaki yazılar (hasar sayıları) kameranın yakınlaştırmasıyla da büyür
        let zoom = if world { crate::CAMERA_ZOOM } else { 1.0 };
        let wanted = size * scale / zoom / FONT_EM_PX;
        let mut k = wanted.round().max(2.0);
        font.font_smoothing = FontSmoothing::None;
        // %100 ölçekli küçük pencerede 2 kat, küçük yazıları kutulardan taşırır:
        // ara boy kullanılır ve yumuşatılarak çizilir
        if scale < 1.2 && wanted < 1.75 {
            k = 1.5;
            font.font_smoothing = FontSmoothing::AntiAliased;
        }
        font.font_size = FontSize::Px(k * FONT_EM_PX / scale);
        if let (true, Some(mut t)) = (world, transform) {
            t.scale = Vec3::new(zoom, zoom, 1.0);
        }
    }
}

/// Her arayüz yazısına koyu gölge: savaş alanının üstünde de okunur.
fn shadow_texts(mut commands: Commands, texts: Query<Entity, (Added<Text>, Without<TextShadow>)>) {
    for e in &texts {
        commands.entity(e).try_insert(TextShadow { offset: Vec2::splat(2.0), color: Color::srgba(0.0, 0.0, 0.0, 0.9) });
    }
}
