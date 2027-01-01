use std::collections::HashMap;

use iso_engine_core::assets::{InkBox, SpriteFrame};
use iso_engine_core::lighting::ShadeGrid;
use iso_engine_core::terrain::BasicMaterial;

use super::*;
use crate::blocks::BlockArt;

/// A land of a few columns; where there are none, it is not loaded.
#[derive(Default)]
pub struct Land {
    pub columns: HashMap<(i32, i32), TerrainColumn>,
    pub water: HashMap<(i32, i32), WaterCell>,
    pub shaded_stairs: bool,
}

impl Land {
    /// Sets the column at `(x, y)`.
    pub fn with(mut self, x: i32, y: i32, elevation: i32, surface: BasicMaterial) -> Self {
        let column = TerrainColumn::new(WorldCoord { x, y }, elevation, surface);
        self.columns.insert((x, y), column);
        self
    }

    /// Sets the nine columns around the origin.
    pub fn flat(surface: BasicMaterial) -> Self {
        (-1..=1)
            .flat_map(|x| (-1..=1).map(move |y| (x, y)))
            .fold(Self::default(), |land, (x, y)| land.with(x, y, 0, surface))
    }

    /// Water on the cell `(x, y)`, next to the shore or far from it.
    pub fn with_water(mut self, x: i32, y: i32, shore: f32) -> Self {
        let cell = WaterCell {
            level: -0.2,
            elevation: 0.0,
            shore: [shore; 4],
        };
        self.water.insert((x, y), cell);
        self.with(x, y, 0, BasicMaterial::Water)
    }

    /// The top block of the column at the origin.
    pub fn top(&self) -> BlockPlace<'_, Self> {
        let column = self.columns[&(0, 0)];
        BlockPlace {
            world: self,
            column,
            material: column.surface,
            on_top: true,
        }
    }
}

impl BlockWorld for Land {
    type Material = BasicMaterial;

    fn column_at(&self, cell: WorldCoord) -> Option<TerrainColumn> {
        self.columns.get(&(cell.x, cell.y)).copied()
    }

    fn water_at(&self, cell: WorldCoord) -> Option<WaterCell> {
        self.water.get(&(cell.x, cell.y)).copied()
    }

    fn shade_on_stairs(&self, _cell: WorldCoord) -> Option<Rc<ShadeLattice>> {
        let grid = ShadeGrid::even(1, 1, 0.5);
        self.shaded_stairs
            .then(|| Rc::new(ShadeLattice::faded(&grid, 1.0)))
    }
}

/// An artwork that is told from others by where it is in the atlas.
pub fn art(x: u32) -> BlockArt {
    BlockArt {
        frame: SpriteFrame {
            x,
            y: 0,
            width: 32,
            height: 32,
        },
        ink: InkBox {
            x: -0.5,
            y: -1.0,
            width: 1.0,
            height: 1.0,
        },
    }
}

/// A world that only knows its columns.
struct Bare;

impl BlockWorld for Bare {
    type Material = BasicMaterial;

    fn column_at(&self, _cell: WorldCoord) -> Option<TerrainColumn> {
        None
    }
}

#[test]
fn a_world_is_dry_and_unshaded_until_it_says_otherwise() {
    let cell = WorldCoord { x: 0, y: 0 };
    assert_eq!(Bare.column_at(cell), None);
    assert_eq!(Bare.water_at(cell), None);
    assert!(Bare.shade_on_stairs(cell).is_none());
}

#[test]
fn a_road_tells_which_sides_it_joins() {
    let road = Land::flat(BasicMaterial::Cover)
        .with(0, 0, 0, BasicMaterial::Road)
        .with(1, 0, 0, BasicMaterial::Road)
        .with(0, -1, 0, BasicMaterial::Road);
    let shape = RoadShape {
        sides: 0b1001,
        wide: false,
        narrow: 0,
    };
    assert_eq!(road.top().road(), shape);
}

#[test]
fn a_wide_road_tells_where_a_narrow_one_joins_it() {
    let road = Land::flat(BasicMaterial::Cover)
        .with(0, 0, 0, BasicMaterial::Road)
        .with(1, 0, 0, BasicMaterial::Road)
        .with(0, 1, 0, BasicMaterial::Road)
        .with(1, 1, 0, BasicMaterial::Road)
        .with(-1, 0, 0, BasicMaterial::Road);
    let shape = RoadShape {
        sides: 0b0111,
        wide: true,
        narrow: 0b0100,
    };
    assert_eq!(road.top().road(), shape);
}

#[test]
fn stairs_climb_away_from_the_road_below() {
    let stairs = Land::default().with(0, 0, 1, BasicMaterial::Stairs);
    assert_eq!(stairs.top().climbs(), None);
    let stairs = stairs.with(-1, 0, 0, BasicMaterial::Road);
    assert_eq!(stairs.top().climbs(), Some(WorldCoord { x: 1, y: 0 }));
}

#[test]
fn corners_only_touch_what_is_at_their_level() {
    let level = Land::flat(BasicMaterial::Cover).with(1, 0, 0, BasicMaterial::Shore);
    assert_eq!(level.top().corners_touching(BasicMaterial::Shore), 0b0011);
    let higher = Land::flat(BasicMaterial::Cover).with(1, 0, 1, BasicMaterial::Shore);
    assert_eq!(higher.top().corners_touching(BasicMaterial::Shore), 0);
    assert_eq!(level.top().cell(), WorldCoord { x: 0, y: 0 });
}
