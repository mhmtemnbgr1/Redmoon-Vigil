//! Spatial hash grid: "şu noktanın yakınında hangi düşmanlar var?" sorusunu
//! tüm düşmanları gezmeden cevaplar (rapor bölüm 15).

use crate::enemy::Enemy;
use crate::GameSet;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;

pub const CELL: f32 = 64.0;
/// Sorgularda düşman yarıçapı için eklenen pay.
/// En iri düşman Kızıl Ejderha (52)
pub const MAX_ENEMY_RADIUS: f32 = 52.0;

#[derive(Clone, Copy)]
pub struct Entry {
    pub entity: Entity,
    pub pos: Vec2,
    pub radius: f32,
    pub damage: f32,
}

#[derive(Resource, Default)]
pub struct EnemyGrid {
    cells: HashMap<(i32, i32), Vec<Entry>>,
}

impl EnemyGrid {
    fn key(p: Vec2) -> (i32, i32) {
        ((p.x / CELL).floor() as i32, (p.y / CELL).floor() as i32)
    }

    pub fn insert(&mut self, e: Entry) {
        self.cells.entry(Self::key(e.pos)).or_default().push(e);
    }

    /// `center` etrafında `radius` (+ düşman payı) içindeki hücrelerdeki tüm kayıtlar.
    /// Kesin mesafe kontrolünü çağıran yapar.
    pub fn query(&self, center: Vec2, radius: f32, mut f: impl FnMut(&Entry)) {
        let r = Vec2::splat(radius + MAX_ENEMY_RADIUS);
        let (x0, y0) = Self::key(center - r);
        let (x1, y1) = Self::key(center + r);
        for x in x0..=x1 {
            for y in y0..=y1 {
                if let Some(v) = self.cells.get(&(x, y)) {
                    v.iter().for_each(&mut f);
                }
            }
        }
    }
}

pub struct SpatialPlugin;

impl Plugin for SpatialPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<EnemyGrid>()
            .add_systems(Update, rebuild_grid.in_set(GameSet::Spatial));
    }
}

pub fn rebuild_grid(mut grid: ResMut<EnemyGrid>, enemies: Query<(Entity, &Transform, &Enemy), Without<crate::bosses::Untouchable>>) {
    grid.cells.clear();
    for (entity, t, e) in &enemies {
        grid.insert(Entry {
            entity,
            pos: t.translation.truncate(),
            radius: e.radius,
            damage: e.damage,
        });
    }
}
