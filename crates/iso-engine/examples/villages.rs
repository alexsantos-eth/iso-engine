//! Villages on the hills, with their streets and the roads from each to the next.
//!
//! Run it with `cargo run --example villages`. Move with WASD or the arrow keys and zoom with the wheel. Space makes another
//! world, and R takes away the roads between villages. Set `ISO_ENGINE_SHOT=shot.png` to save the thirtieth frame and quit.

use iso_engine::camera::CAMERA_FOLLOW_HALF_LIFE_MS;
use iso_engine::macroquad::prelude as mq;
use iso_engine::prelude::*;
use iso_engine::settlements::{Lot, Picks, SettlementConfig, WorldSettlements, ZoneRole};
use iso_engine::terrain::RoadSurfaces;
use iso_engine::world::{PlacedAtOnce, SavedEntity};

mod land;
use land::{LIMITS, TILE, darker, draw_column, quad};

/// What the villages of this game are made of: the engine only says where there is room for it.
#[derive(Clone, Copy)]
struct Kind {
    size: (i32, i32),
    /// How high its walls and its roof are, in blocks.
    walls: f64,
    roof: f64,
    color: (u8, u8, u8),
}

const fn kind(size: (i32, i32), walls: f64, roof: f64, color: (u8, u8, u8)) -> Kind {
    Kind {
        size,
        walls,
        roof,
        color,
    }
}

const KINDS: [Kind; 5] = [
    kind((1, 1), 1.0, 1.0, (190, 84, 66)),
    kind((2, 1), 1.2, 1.0, (104, 118, 150)),
    kind((2, 2), 2.2, 2.0, (150, 62, 74)),
    kind((1, 1), 0.9, 0.5, (224, 168, 76)),
    kind((1, 1), 0.3, 2.2, (70, 128, 72)),
];
const COTTAGE: usize = 0;
const HOUSE: usize = 1;
const HALL: usize = 2;
const SHOP: usize = 3;
const TREE: usize = 4;

/// What can be built on a lot of each part of a village, and how often.
fn choices(role: ZoneRole) -> &'static [(usize, f64)] {
    match role {
        ZoneRole::Center => &[(HALL, 1.0), (SHOP, 2.0)],
        ZoneRole::Residential => &[(HOUSE, 3.0), (COTTAGE, 2.0)],
        _ => &[(TREE, 1.0)],
    }
}

struct Building {
    cell: WorldCoord,
    elevation: i32,
    kind: usize,
}

impl WorldEntity for Building {
    fn cell(&self) -> WorldCoord {
        self.cell
    }
}

/// Hills with villages on them.
struct Country {
    land: TerrainGenerator,
    villages: WorldSettlements,
    seed: u64,
}

impl Country {
    fn new(seed: u64, joined: bool) -> Self {
        let land = TerrainGenerator::new(TerrainConfig {
            seed,
            ..TerrainConfig::default()
        })
        .expect("a valid landscape");
        // Every village has a shop on a lot of its own. The rest is as the engine has it.
        let mut config = SettlementConfig {
            musts: vec![SHOP],
            ..SettlementConfig::default()
        };
        config.roads.joined = joined;
        let ground = land.clone();
        let villages = WorldSettlements::new(seed, config)
            .expect("a valid configuration")
            .on_land(move |at| {
                let column = ground.column_at(at);
                let is_good = matches!(column.surface, BasicMaterial::Cover | BasicMaterial::Bare);
                is_good.then_some(column.elevation)
            });
        Self {
            land,
            villages,
            seed,
        }
    }

    /// The first thing that fits on `lot` and stands level, if any does.
    fn build(&self, lot: &Lot) -> Option<Building> {
        let role = self.villages.config().zones[lot.zone].role;
        let picks = Picks::new(self.seed, lot.anchor, choices(role).iter().copied());
        picks.after(lot.must).find_map(|kind| {
            let (wide, deep) = KINDS[kind].size;
            let cell = lot.back((wide, deep))?;
            let elevation = self.land.height_at(cell);
            let mut cells = (0..wide).flat_map(|dx| (0..deep).map(move |dy| (dx, dy)));
            let is_level = cells.all(|(dx, dy)| {
                let (x, y) = (cell.x + dx, cell.y + dy);
                self.land.height_at(WorldCoord { x, y }) == elevation
            });
            is_level.then_some(Building {
                cell,
                elevation,
                kind,
            })
        })
    }
}

impl WorldContent for Country {
    type Material = BasicMaterial;
    type Entity = Building;
    type Task = PlacedAtOnce<Building>;

    fn terrain(&self, grid: ChunkGrid, chunk: ChunkCoord) -> Vec<TerrainColumn> {
        self.land.generate_chunk_with(grid, chunk)
    }

    fn place(&self, chunk: ChunkCoord, mut columns: Vec<TerrainColumn>) -> Self::Task {
        self.villages.pave(RoadSurfaces::DEFAULT, &mut columns);
        let lots = self.villages.lots_in(ChunkGrid::DEFAULT.rect(chunk));
        let buildings = lots.iter().filter_map(|lot| self.build(lot)).collect();
        PlacedAtOnce::new(columns, buildings)
    }

    fn save_entity(&self, building: &Building) -> SavedEntity {
        let WorldCoord { x, y } = building.cell;
        SavedEntity {
            instance_id: format!("{x},{y}"),
            blueprint_id: building.kind.to_string(),
            x,
            y,
            elevation: building.elevation,
            state: serde_json::Value::Null,
        }
    }

    fn restore_entity(&self, saved: &SavedEntity) -> Option<Building> {
        let (x, y) = (saved.x, saved.y);
        Some(Building {
            cell: WorldCoord { x, y },
            elevation: saved.elevation,
            kind: saved.blueprint_id.parse().ok()?,
        })
    }
}

/// Draws a building as walls with a roof over them, a little smaller than its cells.
fn draw_building(building: &Building, view: CameraTransform) {
    let Kind {
        size,
        walls,
        roof,
        color,
    } = KINDS[building.kind];
    let at = |x: f64, y: f64, up: f64| {
        let ground = GridPoint {
            x: f64::from(building.cell.x) + x,
            y: f64::from(building.cell.y) + y,
        };
        let at = project_block(ground, f64::from(building.elevation) + up, TILE);
        mq::vec2(
            (at.screen_x * view.scale + view.x) as f32,
            (at.screen_y * view.scale + view.y) as f32,
        )
    };
    let (low, wide, deep) = (-0.4, f64::from(size.0) - 0.6, f64::from(size.1) - 0.6);
    let (middle, top) = ((low + deep) / 2.0, walls + roof);
    let plaster = mq::Color::from_rgba(240, 228, 204, 255);
    let tiles = mq::Color::from_rgba(color.0, color.1, color.2, 255);
    let is_tree = building.kind == TREE;
    let wall = if is_tree { tiles } else { plaster };
    let side = [
        at(low, deep, 0.0),
        at(low, low, 0.0),
        at(low, low, walls),
        at(low, deep, walls),
    ];
    quad(side, darker(wall, 0.72));
    let front = [
        at(low, low, 0.0),
        at(wide, low, 0.0),
        at(wide, low, walls),
        at(low, low, walls),
    ];
    quad(front, darker(wall, 0.9));
    let ridge = if is_tree {
        let tip = at((low + wide) / 2.0, middle, top);
        [tip, tip]
    } else {
        [at(low, middle, top), at(wide, middle, top)]
    };
    let gable = if is_tree { tiles } else { plaster };
    mq::draw_triangle(side[3], side[2], ridge[0], darker(gable, 0.72));
    quad([front[3], front[2], ridge[1], ridge[0]], tiles);
}

/// Enough chunks around the camera to fill the view at its farthest zoom.
const STREAM: StreamConfig = StreamConfig {
    radii: ChunkRadii {
        load: 3,
        prefetch: 3,
        keep: 4,
    },
    discovered_per_tick: 4,
    shown_per_tick: 4,
    ..StreamConfig::DEFAULT
};

fn window() -> mq::Conf {
    mq::Conf {
        window_title: "iso-engine: villages".to_owned(),
        window_width: 1200,
        window_height: 760,
        ..Default::default()
    }
}

#[iso_engine::macroquad::main(window)]
async fn main() {
    let shot = std::env::var("ISO_ENGINE_SHOT").ok();
    let (mut seed, mut joined) = (5, true);
    let mut world = ChunkManager::with_config(Country::new(seed, joined), STREAM);
    let begin = |world: &ChunkManager<Country>| {
        let start = world.content().villages.start();
        start.map_or(GridPoint { x: 0.0, y: 0.0 }, |at| GridPoint {
            x: f64::from(at.x),
            y: f64::from(at.y),
        })
    };
    let mut target = begin(&world);
    let mut camera = Camera {
        x: target.x,
        y: target.y,
        zoom: 0.5,
    };
    let mut frame = 0;

    loop {
        let elapsed_ms = f64::from(mq::get_frame_time()) * 1000.0;
        let held = |a, b| f64::from(u8::from(mq::is_key_down(a) || mq::is_key_down(b)));
        let right =
            held(mq::KeyCode::D, mq::KeyCode::Right) - held(mq::KeyCode::A, mq::KeyCode::Left);
        let up = held(mq::KeyCode::W, mq::KeyCode::Up) - held(mq::KeyCode::S, mq::KeyCode::Down);
        target.x += (up + right) * elapsed_ms * 0.02;
        target.y += (up - right) * elapsed_ms * 0.02;
        camera.zoom += f64::from(mq::mouse_wheel().1).clamp(-1.0, 1.0) * 0.1;
        let (another, roads) = (
            mq::is_key_pressed(mq::KeyCode::Space),
            mq::is_key_pressed(mq::KeyCode::R),
        );
        if another || roads {
            seed += u64::from(another);
            joined ^= roads;
            world = ChunkManager::with_config(Country::new(seed, joined), STREAM);
        }
        if another {
            target = begin(&world);
            (camera.x, camera.y) = (target.x, target.y);
        }
        camera = follow_camera(
            camera,
            target,
            elapsed_ms,
            LIMITS,
            CAMERA_FOLLOW_HALF_LIFE_MS,
        );

        let screen = ScreenSize {
            width: f64::from(mq::screen_width()),
            height: f64::from(mq::screen_height()),
        };
        let view = camera_transform(camera, screen, TILE);
        world.set_focus(&[to_chunk_coord(WorldCoord {
            x: camera.x.round() as i32,
            y: camera.y.round() as i32,
        })]);
        world.tick();
        if let Some(far) = world.next_unload_candidate() {
            let _ = world.unload_chunk(far);
        }

        let shown: Vec<ChunkCoord> = visible_chunks(camera, screen, TILE, 0.05)
            .into_iter()
            .filter(|&chunk| world.terrain().is_visible(chunk))
            .collect();
        let columns = shown.iter().filter_map(|&one| world.terrain().chunk(one));
        let mut columns: Vec<TerrainColumn> = columns.flatten().copied().collect();
        columns.sort_by_key(|column| std::cmp::Reverse(column.coord.x + column.coord.y));
        let mut buildings: Vec<&Building> = shown
            .iter()
            .filter_map(|&chunk| world.entities(chunk))
            .flatten()
            .collect();
        buildings.sort_by_key(|one| one.cell.x + one.cell.y);

        mq::clear_background(mq::Color::from_rgba(37, 52, 70, 255));
        for column in columns {
            let WorldCoord { x, y } = column.coord;
            let is_behind = |one: &&Building| one.cell.x + one.cell.y > x + y;
            while let Some(building) = buildings.pop_if(|one| is_behind(one)) {
                draw_building(building, view);
            }
            let land = &world.content().land;
            let drop_to = |x, y| column.elevation - land.height_at(WorldCoord { x, y });
            draw_column(
                column,
                view,
                mq::WHITE,
                [drop_to(x - 1, y), drop_to(x, y - 1)],
            );
        }
        for building in buildings.into_iter().rev() {
            draw_building(building, view);
        }
        let text = format!("seed {seed}   {} fps", mq::get_fps());
        mq::draw_text(text, 16.0, 28.0, 24.0, mq::WHITE);

        frame += 1;
        if frame == 30
            && let Some(path) = &shot
        {
            mq::get_screen_data().export_png(path);
            return;
        }
        mq::next_frame().await;
    }
}
