use super::*;
use crate::actors::{NoMoves, Walker, WalkerConfig};
use std::collections::HashMap;

/// An actor that climbs ledges and wades, with every other value as it comes.
pub(crate) const C: WalkerConfig = WalkerConfig {
    body: crate::actors::BodyConfig {
        climbs_ledges: true,
        wades: true,
        ..crate::actors::BodyConfig::DEFAULT
    },
    ..WalkerConfig::DEFAULT
};

/// A small map written by hand.
pub(crate) struct CellGround {
    pub(crate) columns: HashMap<WorldCoord, TerrainColumn>,
    pub(crate) obstacles: HashMap<WorldCoord, Vec<Obstacle>>,
    /// The grip of every column.
    pub(crate) grip: f64,
}

impl CellGround {
    pub(crate) fn new() -> Self {
        Self {
            columns: HashMap::new(),
            obstacles: HashMap::new(),
            grip: 1.0,
        }
    }
}

impl Ground for CellGround {
    fn column_at(&self, x: i32, y: i32) -> Option<TerrainColumn> {
        self.columns.get(&WorldCoord { x, y }).copied()
    }

    fn obstacles_at(&self, x: i32, y: i32) -> Vec<Obstacle> {
        self.obstacles
            .get(&WorldCoord { x, y })
            .cloned()
            .unwrap_or_default()
    }

    fn grip_on(&self, _: &TerrainColumn) -> f64 {
        self.grip
    }
}

/// A map from rows of digits, each the level of its column, with `~` for water.
pub(crate) fn ground_from(rows: &[&str]) -> CellGround {
    let mut ground = CellGround::new();
    for (y, row) in rows.iter().enumerate() {
        for (x, ch) in row.chars().enumerate() {
            let elevation = ch.to_digit(10).map(|d| d as i32).unwrap_or(0);
            let walkable = ch != '~';
            let surface = if ch == '~' {
                BasicMaterial::Water
            } else {
                BasicMaterial::Cover
            };
            ground.columns.insert(
                WorldCoord {
                    x: x as i32,
                    y: y as i32,
                },
                TerrainColumn {
                    coord: WorldCoord {
                        x: x as i32,
                        y: y as i32,
                    },
                    elevation,
                    surface,
                    walkable,
                },
            );
        }
    }
    ground
}

/// Something one block tall on the ground that blocks a square of `side`.
pub(crate) fn obstacle(side: f64) -> Obstacle {
    Obstacle {
        walkable: false,
        height: Some(1.0),
        elevation: Some(0.0),
        side: Some(side),
        centre: None,
    }
}

/// Runs `ticks` ticks without special moves.
pub(crate) fn step(walker: &mut Walker, ground: &mut CellGround, ticks: u32) {
    C.step(walker, ground, &mut NoMoves, ticks);
}

#[test]
fn a_ground_point_belongs_to_the_nearest_column() {
    let at = GridPoint { x: 2.4, y: -0.6 };
    assert_eq!(column_of(at), WorldCoord { x: 2, y: -1 });
}

#[test]
fn an_obstacle_fills_its_column_until_told_otherwise() {
    assert_eq!(Obstacle::WALL.blocked_side(), 1.0);
    assert_eq!(Obstacle::WALL.centre_on(3, 4), GridPoint { x: 3.0, y: 4.0 });
    let moved = Obstacle {
        walkable: true,
        centre: Some(GridPoint { x: 0.5, y: 0.25 }),
        ..Obstacle::WALL
    };
    assert_eq!(moved.blocked_side(), 0.0);
    assert_eq!(moved.centre_on(3, 4), GridPoint { x: 0.5, y: 0.25 });
}

#[test]
fn a_point_knows_its_level_and_its_liquid() {
    let ground = ground_from(&["2~"]);
    let at = |x: f64| GridPoint { x, y: 0.0 };
    assert_eq!(elevation_at(&ground, at(0.2)), 2.0);
    assert_eq!(elevation_at(&ground, at(9.0)), 0.0);
    assert_eq!(liquid_at(&ground, at(0.0)), None);
    assert_eq!(liquid_at(&ground, at(1.0)), Some(0.0));
    assert!(dry_at(&ground, at(1.0)).is_none() && dry_at(&ground, at(0.0)).is_some());
    assert_eq!(stairs_up(&ground, WorldCoord { x: 0, y: 0 }), None);
}
