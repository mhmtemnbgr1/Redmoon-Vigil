//! Harita sınırı: oynanabilir alan ortada geniş bir dikdörtgen, ötesi karanlık ve geçilmez.
//! Oyuncu dışarı çıkamaz; düşman, ganimet ve olaylar içeride doğar.

use bevy::prelude::*;

/// Alanın yarı boyu: yaklaşık 3×3 ekran
pub const MAP_HALF: Vec2 = Vec2::new(1600.0, 1200.0);
/// Kamera sınırın en fazla bu kadar ötesini gösterir
pub const CAMERA_PEEK: f32 = 160.0;

/// Noktayı alanın içine çeker (kenardan `margin` kadar içeri)
pub fn clamp(p: Vec2, margin: f32) -> Vec2 {
    let half = MAP_HALF - Vec2::splat(margin);
    p.clamp(-half, half)
}

/// `center`dan `offset` ötede bir doğma noktası. Sınır dışına düşen eksen ters çevrilir:
/// kenardaki oyuncunun üstüne değil, öbür yanda aynı uzaklıkta doğar.
pub fn spawn_near(center: Vec2, offset: Vec2) -> Vec2 {
    let mut o = offset;
    if (center.x + o.x).abs() > MAP_HALF.x {
        o.x = -o.x;
    }
    if (center.y + o.y).abs() > MAP_HALF.y {
        o.y = -o.y;
    }
    clamp(center + o, 0.0)
}

/// Kamera ortası: kenara yaklaşınca durur, dışarıda büyük boşluk görünmez
pub fn camera(target: Vec2, view_half: Vec2) -> Vec2 {
    let lim = (MAP_HALF + Vec2::splat(CAMERA_PEEK) - view_half).max(Vec2::ZERO);
    target.clamp(-lim, lim)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kenardaki_oyuncunun_dusmani_iceride_ve_uzakta_dogar() {
        let player = clamp(Vec2::new(5000.0, -5000.0), 0.0);
        assert_eq!(player, Vec2::new(MAP_HALF.x, -MAP_HALF.y));
        for i in 0..16 {
            let offset = Vec2::from_angle(i as f32 * 0.4) * 600.0;
            let at = spawn_near(player, offset);
            assert!(at.x.abs() <= MAP_HALF.x && at.y.abs() <= MAP_HALF.y);
            assert!((at.distance(player) - 600.0).abs() < 1.0, "{at:?}");
        }
    }
}
