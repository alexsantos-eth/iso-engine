use std::sync::atomic::{AtomicU64, Ordering};

use serde_json::json;

use super::*;
use crate::terrain::{TerrainConfig, TerrainGenerator, TerrainMaterial, flat_chunk};
use crate::world::{PlacedChunk, PlacementTask, SavedEntity, parse_world_save};

const ORIGIN: ChunkCoord = ChunkCoord { cx: 0, cy: 0 };
const FAR: ChunkCoord = ChunkCoord { cx: 40, cy: 40 };

/// A tent of two columns, along `x`.
#[derive(Clone, Debug, PartialEq)]
struct Tent {
    at: WorldCoord,
    colour: u64,
}

impl WorldEntity for Tent {
    fn cell(&self) -> WorldCoord {
        self.at
    }

    fn covers(&self, cell: WorldCoord) -> bool {
        cell.y == self.at.y && (self.at.x..self.at.x + 2).contains(&cell.x)
    }
}

/// A camp: a tent every eight columns, and a road under each.
struct Camp {
    generator: TerrainGenerator,
    broken: bool,
}

/// Pitches the tents of one chunk, one per step.
struct Pitching {
    columns: Vec<TerrainColumn>,
    tents: Vec<Tent>,
    next: usize,
    broken: bool,
}

impl PlacementTask<Tent> for Pitching {
    fn step(&mut self) -> Option<PlacedChunk<Tent>> {
        assert!(!self.broken, "this camp cannot be pitched");
        let Some(column) = self.columns.get_mut(self.next) else {
            return Some(PlacedChunk {
                columns: std::mem::take(&mut self.columns),
                entities: std::mem::take(&mut self.tents),
            });
        };
        if column.surface != TerrainMaterial::Water {
            column.surface = TerrainMaterial::Path;
            self.tents.push(Tent {
                at: column.coord,
                colour: self.next as u64,
            });
        }
        self.next += 8;
        None
    }
}

impl WorldContent for Camp {
    type Material = TerrainMaterial;
    type Entity = Tent;
    type Task = Pitching;

    fn terrain(&self, grid: ChunkGrid, chunk: ChunkCoord) -> Vec<TerrainColumn> {
        self.generator.generate_chunk_with(grid, chunk)
    }

    fn place(&self, _: ChunkCoord, columns: Vec<TerrainColumn>) -> Pitching {
        Pitching {
            columns,
            tents: Vec::new(),
            next: 0,
            broken: self.broken,
        }
    }

    fn save_entity(&self, tent: &Tent) -> SavedEntity {
        SavedEntity {
            instance_id: format!("tent@{},{}", tent.at.x, tent.at.y),
            blueprint_id: "tent".to_owned(),
            x: tent.at.x,
            y: tent.at.y,
            elevation: 0,
            state: json!({ "colour": tent.colour }),
        }
    }

    fn restore_entity(&self, saved: &SavedEntity) -> Option<Tent> {
        (saved.blueprint_id == "tent").then(|| Tent {
            at: WorldCoord {
                x: saved.x,
                y: saved.y,
            },
            colour: saved.state["colour"].as_u64().unwrap_or(0),
        })
    }
}

fn camp() -> Camp {
    Camp {
        generator: TerrainGenerator::new(TerrainConfig::default()).expect("the defaults"),
        broken: false,
    }
}

fn manager_at(focus: ChunkCoord, ticks: usize) -> ChunkManager<Camp> {
    let mut manager = ChunkManager::new(camp());
    manager.set_focus(&[focus]);
    for _ in 0..ticks {
        manager.tick();
    }
    manager
}

/// A chunk made by hand, as an editor would.
fn plain() -> ChunkManager<Camp> {
    let mut manager = ChunkManager::new(camp());
    manager.load_columns(ORIGIN, flat_chunk(ORIGIN, 0, TerrainMaterial::Grass));
    manager
}

fn tent(x: i32, y: i32) -> Tent {
    Tent {
        at: WorldCoord { x, y },
        colour: 1,
    }
}

/// A clock that moves one millisecond each time it is read.
fn ticking_ms() -> f64 {
    static CLOCK: AtomicU64 = AtomicU64::new(0);
    CLOCK.fetch_add(1, Ordering::Relaxed) as f64
}

const BUDGET: PlacementBudget = PlacementBudget {
    now_ms: ticking_ms,
    ms_per_tick: 3.0,
};

#[test]
fn one_chunk_is_discovered_and_shown_per_tick_nearest_first() {
    let mut manager = ChunkManager::new(camp());
    manager.set_focus(&[ORIGIN]);
    assert_eq!(manager.tick(), [ORIGIN]);
    assert_eq!(manager.terrain().visible_chunks(), [ORIGIN]);
    let mut found = vec![ORIGIN];
    for _ in 1..25 {
        let new = manager.tick();
        assert_eq!(new.len(), 1);
        found.extend(new);
    }
    assert!(found.is_sorted_by_key(|chunk| chunk.cx.abs().max(chunk.cy.abs())));
    assert!(manager.tick().is_empty(), "the world around is complete");
    assert_eq!(manager.terrain().discovered_count(), 25);
    assert_eq!(
        manager.terrain().visible_count(),
        9,
        "only the needed ones are shown"
    );
}

#[test]
fn a_game_sets_its_radii_its_pace_and_its_chunks() {
    let config = StreamConfig {
        grid: ChunkGrid::new(16).expect("sixteen columns"),
        radii: ChunkRadii {
            load: 1,
            prefetch: 1,
            keep: 1,
        },
        discovered_per_tick: 4,
        shown_per_tick: 2,
        hidden_per_tick: 3,
    };
    let mut manager = ChunkManager::with_config(camp(), config);
    assert_eq!(
        (manager.radii(), manager.grid()),
        (config.radii, config.grid)
    );
    manager.set_focus(&[ORIGIN]);
    assert_eq!(manager.tick().len(), 4);
    assert_eq!(manager.terrain().visible_count(), 2);
    for _ in 0..5 {
        manager.tick();
    }
    assert_eq!(manager.terrain().discovered_count(), 9);
    let chunk = manager.terrain().chunk(ORIGIN).expect("discovered");
    assert_eq!(chunk.len(), 256);

    manager.set_focus(&[FAR]);
    manager.tick();
    assert_eq!(manager.terrain().visible_count(), 9 + 2 - 3);
}

#[test]
fn chunks_out_of_reach_are_hidden_and_stay_in_memory() {
    let mut manager = manager_at(ORIGIN, 1);
    manager.set_focus(&[FAR]);
    manager.tick();
    assert!(!manager.terrain().is_visible(ORIGIN));
    assert!(manager.terrain().is_discovered(ORIGIN));
    assert_eq!(manager.focus(), [FAR]);
}

#[test]
fn placing_entities_may_change_the_terrain() {
    let mut manager = manager_at(ORIGIN, 1);
    manager.settle();
    let tents = manager.entities(ORIGIN).expect("placed");
    assert!(!tents.is_empty());
    for tent in tents {
        let column = manager.column_at(tent.at).expect("discovered");
        assert_eq!(column.surface, TerrainMaterial::Path);
    }
}

#[test]
fn a_budget_gives_the_same_world_some_ticks_later() {
    let mut threaded = manager_at(ORIGIN, 25);
    let mut budgeted = ChunkManager::new(camp());
    budgeted.set_placement_budget(Some(BUDGET));
    budgeted.set_focus(&[ORIGIN]);
    budgeted.tick();
    budgeted.tick();
    assert!(
        budgeted.entities(ORIGIN).is_none(),
        "a chunk takes more than one tick"
    );
    for _ in 0..3000 {
        budgeted.tick();
    }
    assert!(budgeted.entities(ORIGIN).is_some());
    assert_eq!(threaded.save_all(), budgeted.save_all());
}

#[test]
fn without_a_budget_steps_that_are_left_run_in_the_next_tick() {
    let mut manager = ChunkManager::new(camp());
    manager.set_placement_budget(Some(BUDGET));
    manager.set_focus(&[ORIGIN]);
    manager.tick();
    manager.set_placement_budget(None);
    manager.tick();
    assert!(manager.entities(ORIGIN).is_some());
}

#[test]
fn a_placement_that_panics_leaves_its_chunk_bare() {
    let mut manager = ChunkManager::new(camp());
    manager.content_mut().broken = true;
    manager.set_focus(&[ORIGIN]);
    manager.tick();
    manager.settle();
    assert!(manager.content().broken);
    assert_eq!(manager.failed_chunks(), [ORIGIN]);
    assert!(manager.entities(ORIGIN).is_none());
    assert!(manager.terrain().is_discovered(ORIGIN));
}

#[test]
fn a_late_placement_does_not_undo_what_was_put_there() {
    let mut manager = ChunkManager::new(camp());
    manager.set_placement_budget(Some(BUDGET));
    manager.set_focus(&[ORIGIN]);
    manager.tick();
    assert!(manager.set_entities(ORIGIN, vec![tent(3, 3)]));
    manager.settle();
    assert_eq!(manager.entities(ORIGIN), Some([tent(3, 3)].as_slice()));
}

#[test]
fn unloading_a_chunk_gives_back_all_it_had() {
    let mut manager = manager_at(ORIGIN, 1);
    manager.settle_chunk(ORIGIN);
    let terrain = manager.terrain().chunk(ORIGIN).map(<[_]>::to_vec);
    let tents = manager.entities(ORIGIN).map(<[_]>::to_vec);
    manager.set_focus(&[FAR]);
    let saved = manager.unload_chunk(ORIGIN).expect("discovered");
    assert!(manager.terrain().chunk(ORIGIN).is_none());
    assert!(manager.entities(ORIGIN).is_none());
    assert!(manager.unload_chunk(ORIGIN).is_none());

    let save = crate::world::SaveFormat::DEFAULT.save(vec![saved], json!({}), json!({}));
    let value = serde_json::to_value(&save).expect("plain data");
    let save = parse_world_save(&value).expect("just written");
    assert_eq!(manager.load_from_save(&save), LoadReport::default());
    assert_eq!(manager.terrain().chunk(ORIGIN), terrain.as_deref());
    assert_eq!(manager.entities(ORIGIN), tents.as_deref());
}

#[test]
fn unloading_waits_for_the_entities() {
    let mut manager = ChunkManager::new(camp());
    manager.set_placement_budget(Some(BUDGET));
    manager.set_focus(&[ORIGIN]);
    manager.tick();
    let saved = manager.unload_chunk(ORIGIN).expect("discovered");
    assert!(!saved.entities.is_empty());
}

#[test]
fn only_far_chunks_are_offered_for_unloading_the_farthest_first() {
    let mut manager = manager_at(ORIGIN, 25);
    assert!(manager.unload_candidates().is_empty());
    for focus in [
        ChunkCoord { cx: 5, cy: 0 },
        ChunkCoord { cx: -4, cy: 6 },
        FAR,
    ] {
        manager.set_focus(&[focus]);
        let far = manager.unload_candidates();
        assert!(!far.is_empty());
        assert_eq!(manager.next_unload_candidate(), far.first().copied());
    }
}

#[test]
fn a_save_says_what_could_not_be_taken() {
    let mut saved = plain().save_chunk(ORIGIN).expect("loaded");
    saved.entities.push(SavedEntity {
        instance_id: "ghost@0,0".to_owned(),
        blueprint_id: "ghost".to_owned(),
        x: 0,
        y: 0,
        elevation: 0,
        state: json!({}),
    });
    let mut damaged = saved.clone();
    damaged.cx = 1;
    damaged.columns[0].blocks.clear();
    let save = crate::world::SaveFormat::DEFAULT.save(vec![saved, damaged], json!({}), json!({}));

    let mut manager = ChunkManager::new(camp());
    let report = manager.load_from_save(&save);
    assert_eq!(report.unknown_blueprints, ["ghost"]);
    assert_eq!(report.damaged_chunks, [ChunkCoord { cx: 1, cy: 0 }]);
    assert_eq!(manager.entities(ORIGIN), Some([].as_slice()));
    assert_eq!(manager.terrain().discovered_count(), 1);
}

#[test]
fn chunks_are_saved_row_by_row() {
    let saved = manager_at(ORIGIN, 9).save_all();
    assert_eq!(saved.len(), 9);
    assert!(saved.is_sorted_by_key(|chunk| (chunk.cy, chunk.cx)));
}

#[test]
fn an_entity_is_put_on_its_chunk_and_taken_from_any_of_its_cells() {
    let mut manager = plain();
    assert!(manager.put_entity(tent(5, 6)));
    assert!(!manager.put_entity(tent(900, 6)), "nobody has been there");
    assert!(!manager.set_entities(FAR, Vec::new()));
    let cell = WorldCoord { x: 6, y: 6 };
    assert_eq!(manager.remove_entity_at(cell), Some(tent(5, 6)));
    assert_eq!(manager.remove_entity_at(cell), None);
    assert_eq!(manager.remove_entity_at(WorldCoord { x: 900, y: 6 }), None);
}

#[test]
fn edits_count_in_the_revision_and_streaming_does_not() {
    let mut manager = manager_at(ORIGIN, 3);
    manager.settle();
    assert_eq!(manager.revision(), 0);
    let at = WorldCoord { x: 1, y: 1 };
    let edited = manager.edit_column(at, 2, TerrainMaterial::Grass);
    assert_eq!((edited, manager.revision()), (Ok(()), 1));
    assert!(manager.put_entity(tent(1, 1)));
    assert!(manager.set_entities(ORIGIN, Vec::new()));
    assert_eq!(manager.revision(), 3);
}

#[test]
fn bare_terrain_needs_only_a_generator() {
    let mut manager = ChunkManager::new(camp().generator);
    manager.set_focus(&[ORIGIN]);
    manager.tick();
    manager.settle();
    assert_eq!(manager.entities(ORIGIN).map(<[_]>::len), Some(0));
}
