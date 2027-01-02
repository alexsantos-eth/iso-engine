use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};

use super::config::{SettlementConfig, SettlementError, ZoneRole};
use super::lot::Lot;
use super::settlement::Settlement;
use crate::grid::{WorldCoord, WorldRect};
use crate::paths::{level_widenings, pave_with};
use crate::terrain::{Material, RoadSurfaces, TerrainColumn, derive_seed};

/// The settlement of each site looked at, or `None` where there is none.
type Founded = HashMap<(i32, i32), Option<Arc<Settlement>>>;

/// Says how high the land is on a column, or `None` where nothing can be built.
type Land = dyn Fn(WorldCoord) -> Option<i32> + Send + Sync;

/// The seeds of what is decided about a settlement. Renaming one moves the settlements of every world.
#[derive(Clone, Copy, Debug)]
pub(super) struct Streams {
    pub(super) site: u64,
    pub(super) jitter_x: u64,
    pub(super) jitter_y: u64,
    pub(super) size: u64,
    pub(super) trim: u64,
    pub(super) front: u64,
    pub(super) deal: u64,
    pub(super) lots: u64,
    pub(super) shape: u64,
    pub(super) road: u64,
}

impl Streams {
    /// Those of the world of `seed`.
    fn new(seed: u64) -> Self {
        let stream = |name: &str| derive_seed(seed, &format!("settlements-{name}"));
        Self {
            site: stream("site"),
            jitter_x: stream("jitter-x"),
            jitter_y: stream("jitter-y"),
            size: stream("size"),
            trim: stream("trim"),
            front: stream("front"),
            deal: stream("deal"),
            lots: stream("lots"),
            shape: stream("shape"),
            road: stream("road"),
        }
    }
}

/// The settlements of a world, any part of it in any order. Its clones share what has been worked out.
#[derive(Clone)]
pub struct WorldSettlements {
    pub(super) config: Arc<SettlementConfig>,
    pub(super) streams: Streams,
    pub(super) land: Option<Arc<Land>>,
    start: Arc<OnceLock<Option<WorldCoord>>>,
    founded: Arc<Mutex<Founded>>,
}

impl std::fmt::Debug for WorldSettlements {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WorldSettlements")
            .field("config", &self.config)
            .field("has_land", &self.land.is_some())
            .finish_non_exhaustive()
    }
}

impl WorldSettlements {
    /// The settlements of the world of `seed`, on land that is all good to build on.
    pub fn new(seed: u64, config: SettlementConfig) -> Result<Self, SettlementError> {
        config.check()?;
        Ok(Self {
            config: Arc::new(config),
            streams: Streams::new(seed),
            land: None,
            start: Arc::default(),
            founded: Arc::default(),
        })
    }

    /// The same where `land` allows: it says how high a column is, or `None` where nothing can be built.
    pub fn on_land(
        mut self,
        land: impl Fn(WorldCoord) -> Option<i32> + Send + Sync + 'static,
    ) -> Self {
        self.land = Some(Arc::new(land));
        self.start = Arc::default();
        self.founded = Arc::default();
        self
    }

    /// Where they are and how they are laid.
    pub fn config(&self) -> &SettlementConfig {
        &self.config
    }

    /// The site of column `(x, y)`.
    fn site_of(&self, x: i32, y: i32) -> (i32, i32) {
        let spacing = self.config.spacing;
        (x.div_euclid(spacing), y.div_euclid(spacing))
    }

    /// The settlement on column `(x, y)`, if there is one.
    pub fn settlement_at(&self, x: i32, y: i32) -> Option<Arc<Settlement>> {
        self.settlement_reaching(x, y)
            .filter(|settlement| settlement.zone_at(x, y).is_some())
    }

    /// The zone of column `(x, y)`, or `None` out of every settlement.
    pub fn zone_at(&self, x: i32, y: i32) -> Option<usize> {
        self.settlement_reaching(x, y)?.zone_at(x, y)
    }

    /// The settlement of the site of `(x, y)`, unless the column is clearly out of it.
    fn settlement_reaching(&self, x: i32, y: i32) -> Option<Arc<Settlement>> {
        let (site_x, site_y) = self.site_of(x, y);
        let (origin, cols, rows) = self.frame_of_site(site_x, site_y)?;
        let layout = &self.config.layout;
        let reaches = |at: i32, from: i32, blocks: i32| {
            let margin = layout.margin();
            (from - layout.street - margin..from + blocks * layout.pitch() + margin).contains(&at)
        };
        (reaches(x, origin.x, cols) && reaches(y, origin.y, rows))
            .then(|| self.settlement_of_site(site_x, site_y))?
    }

    /// What `ask` says of each of `coords` and the settlement of its site, in the same order.
    fn over<T: Default>(
        &self,
        coords: &[WorldCoord],
        ask: impl Fn(&Settlement, WorldCoord) -> T,
    ) -> Vec<T> {
        let mut sites = Founded::new();
        let answers = coords.iter().map(|&coord| {
            let site = self.site_of(coord.x, coord.y);
            let found = sites
                .entry(site)
                .or_insert_with(|| self.settlement_of_site(site.0, site.1));
            found
                .as_ref()
                .map(|one| ask(one, coord))
                .unwrap_or_default()
        });
        answers.collect()
    }

    /// The zone of each of `coords`, in the same order.
    pub fn zones_over(&self, coords: &[WorldCoord]) -> Vec<Option<usize>> {
        self.over(coords, |settlement, at| settlement.zone_at(at.x, at.y))
    }

    /// Whether the zone of each of `coords` plays a role that `is_it` takes.
    fn roles_over(&self, coords: &[WorldCoord], is_it: impl Fn(ZoneRole) -> bool) -> Vec<bool> {
        let zones = self.zones_over(coords).into_iter();
        zones
            .map(|zone| zone.is_some_and(|zone| is_it(self.config.zones[zone].role)))
            .collect()
    }

    /// Whether each of `coords` is a street or a road out of a settlement.
    pub fn streets_over(&self, coords: &[WorldCoord]) -> Vec<bool> {
        self.roles_over(coords, |role| role == ZoneRole::Street)
    }

    /// Whether each of `coords` is in a block that stands.
    pub fn blocks_over(&self, coords: &[WorldCoord]) -> Vec<bool> {
        self.roles_over(coords, ZoneRole::is_block)
    }

    /// Whether the main road of a settlement takes each of `coords` to be two columns wide.
    pub fn widenings_over(&self, coords: &[WorldCoord]) -> Vec<bool> {
        self.over(coords, |settlement, at| settlement.is_widening(at.x, at.y))
    }

    /// Whether each of `columns` is paved: streets, and the roads where `can_cross` lets them through.
    pub fn paving_over<M: Material>(
        &self,
        columns: &[TerrainColumn<M>],
        can_cross: impl Fn(&TerrainColumn<M>) -> bool,
    ) -> Vec<bool> {
        let coords: Vec<_> = columns.iter().map(|column| column.coord).collect();
        let mut paved = self.streets_over(&coords);
        let roads = self.roads_over(&coords);
        for ((paved, road), column) in paved.iter_mut().zip(roads).zip(columns) {
            *paved |= road && can_cross(column);
        }
        let wider = level_widenings(columns, &paved, &self.widenings_over(&coords));
        paved
            .iter_mut()
            .zip(wider)
            .for_each(|(one, wide)| *one |= wide);
        paved
    }

    /// Lays the streets and roads on `columns` with their stairs, and returns how many columns took one.
    pub fn pave<M: Material>(
        &self,
        surfaces: RoadSurfaces<M>,
        columns: &mut [TerrainColumn<M>],
    ) -> usize {
        let paved = self.paving_over(columns, |_| true);
        pave_with(surfaces, columns, &paved)
    }

    /// The settlements of the sites that `area` touches.
    pub fn settlements_in(&self, area: WorldRect) -> Vec<Arc<Settlement>> {
        let (from, to) = (
            self.site_of(area.min_x, area.min_y),
            self.site_of(area.max_x, area.max_y),
        );
        (from.1..=to.1)
            .flat_map(|y| (from.0..=to.0).map(move |x| (x, y)))
            .filter_map(|(x, y)| self.settlement_of_site(x, y))
            .collect()
    }

    /// The lots whose corner is in `area`. A lot can go on into the next chunk.
    pub fn lots_in(&self, area: WorldRect) -> Vec<Lot> {
        let is_in = |at: WorldCoord| {
            (area.min_x..=area.max_x).contains(&at.x) && (area.min_y..=area.max_y).contains(&at.y)
        };
        let mut lots = Vec::new();
        for settlement in self.settlements_in(area) {
            lots.extend(settlement.lots().iter().filter(|lot| is_in(lot.anchor)));
        }
        lots
    }

    /// Where a player begins: on a road into the nearest settlement with all it must have, if it is around.
    pub fn start(&self) -> Option<WorldCoord> {
        *self.start.get_or_init(|| {
            (0..=self.config.start_rings).find_map(|ring| {
                let sites = (-ring..=ring).flat_map(|x| (-ring..=ring).map(move |y| (x, y)));
                sites
                    .filter(|(x, y)| x.abs().max(y.abs()) == ring)
                    .filter_map(|(x, y)| self.settlement_of_site(x, y))
                    .filter(|settlement| settlement.has_musts(&self.config.musts))
                    .flat_map(|settlement| self.starts_of(&settlement))
                    .min_by_key(|at| {
                        let far = i64::from(at.x).pow(2) + i64::from(at.y).pow(2);
                        (far, at.x, at.y)
                    })
            })
        })
    }

    /// The places to begin in `settlement`, one on each of its roads.
    fn starts_of(&self, settlement: &Settlement) -> [WorldCoord; 4] {
        let inward = self.config.start_inward;
        settlement.gates().map(|gate| WorldCoord {
            x: gate.at.x + gate.toward.x * inward,
            y: gate.at.y + gate.toward.y * inward,
        })
    }

    /// The settlement of site `(site_x, site_y)`, if there is one.
    pub fn settlement_of_site(&self, site_x: i32, site_y: i32) -> Option<Arc<Settlement>> {
        let site = (site_x, site_y);
        let known = self.founded_sites().get(&site).cloned();
        known.unwrap_or_else(|| {
            let founded = self.found(site_x, site_y).map(Arc::new);
            self.founded_sites().entry(site).or_insert(founded).clone()
        })
    }

    /// The sites worked out so far, held only to look one up or to add one.
    fn founded_sites(&self) -> MutexGuard<'_, Founded> {
        self.founded.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
#[path = "world.test.rs"]
mod tests;
