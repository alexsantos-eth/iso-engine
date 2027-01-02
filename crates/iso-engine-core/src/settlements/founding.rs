use super::config::ZoneRole;
use super::lot::Lot;
use super::settlement::{BlockShape, Settlement};
use super::world::WorldSettlements;
use crate::grid::{WorldCoord, WorldRect};
use crate::terrain::noise::lattice_at;

impl WorldSettlements {
    /// Where the settlement of a site begins and how many blocks it has to a side, if there is one.
    pub(super) fn frame_of_site(&self, site_x: i32, site_y: i32) -> Option<(WorldCoord, i32, i32)> {
        let key = (i64::from(site_x), i64::from(site_y));
        if lattice_at(self.streams.site, key.0, key.1) >= self.config.chance {
            return None;
        }
        let layout = self.config.layout;
        let count = |offset: i64| {
            let choices = layout.blocks.1 - layout.blocks.0 + 1;
            layout.blocks.0
                + ((lattice_at(self.streams.size, key.0 * 2 + offset, key.1) * f64::from(choices))
                    .floor() as i32)
                    .min(choices - 1)
        };
        let span = (self.config.spacing - layout.max_extent()).max(1);
        let jitter = |stream: u64| {
            ((lattice_at(stream, key.0, key.1) * f64::from(span)).floor() as i32).min(span - 1)
        };
        let lead = layout.margin() + layout.street;
        let origin = WorldCoord {
            x: site_x * self.config.spacing + lead + jitter(self.streams.jitter_x),
            y: site_y * self.config.spacing + lead + jitter(self.streams.jitter_y),
        };
        Some((origin, count(0), count(1)))
    }

    /// Lays the settlement of a site, if there is one.
    pub(super) fn found(&self, site_x: i32, site_y: i32) -> Option<Settlement> {
        let (origin, cols, rows) = self.frame_of_site(site_x, site_y)?;
        let layout = self.config.layout;
        let mut settlement = Settlement {
            center: WorldCoord {
                x: origin.x + (cols * layout.pitch() - layout.street) / 2,
                y: origin.y + (rows * layout.pitch() - layout.street) / 2,
            },
            origin,
            cols,
            rows,
            layout,
            blocks: Vec::with_capacity((cols * rows) as usize),
            shapes: vec![BlockShape::Square; (cols * rows) as usize],
            lots: Vec::new(),
            exits: [0; 4],
            edge: self.config.zone_of(ZoneRole::Edge)?,
            street: self.config.zone_of(ZoneRole::Street)?,
            verge: self.config.zone_of(ZoneRole::Verge),
        };
        for j in 0..rows {
            for i in 0..cols {
                let zone = self
                    .deal_block(&settlement, i, j)
                    .filter(|_| self.has_land(settlement.block_rect(i, j)));
                settlement.blocks.push(zone);
            }
        }
        settlement.block_zone(cols / 2, rows / 2)?;
        self.shape_blocks(&mut settlement);
        for j in 0..rows {
            for i in 0..cols {
                self.lay_lots(&mut settlement, i, j);
            }
        }
        self.grant_musts(&mut settlement);
        let (ci, cj) = (cols / 2, rows / 2);
        settlement.exits = [cj, cj + 1, ci, ci + 1];
        Some(settlement)
    }

    /// Keeps a level lot for each of the musts: the nearest to the middle of those left beside the homes.
    fn grant_musts(&self, settlement: &mut Settlement) {
        let middle = settlement.center;
        for must in &self.config.musts {
            let far = |lot: &Lot| {
                let (dx, dy) = (lot.anchor.x - middle.x, lot.anchor.y - middle.y);
                (dx * dx + dy * dy, lot.anchor.x, lot.anchor.y)
            };
            let free = settlement
                .lots
                .iter_mut()
                .filter(|lot| lot.must.is_none())
                .filter(|lot| self.config.zones[lot.zone].role == ZoneRole::Residential)
                .filter(|lot| self.is_level(lot))
                .min_by_key(|lot| far(lot));
            if let Some(lot) = free {
                lot.must = Some(*must);
            }
        }
    }

    /// Whether all of `lot` can be built on and is as high.
    fn is_level(&self, lot: &Lot) -> bool {
        let Some(land) = &self.land else {
            return true;
        };
        let mut heights = lot.cells().map(|cell| land(cell));
        let first = heights.next().flatten();
        first.is_some() && heights.all(|height| height == first)
    }

    /// Whether the corners and the middle of `rect` can be built on.
    fn has_land(&self, rect: WorldRect) -> bool {
        let Some(land) = &self.land else {
            return true;
        };
        let middle = ((rect.min_x + rect.max_x) / 2, (rect.min_y + rect.max_y) / 2);
        [
            (rect.min_x, rect.min_y),
            (rect.max_x, rect.min_y),
            (rect.min_x, rect.max_y),
            (rect.max_x, rect.max_y),
            middle,
        ]
        .into_iter()
        .all(|(x, y)| land(WorldCoord { x, y }).is_some())
    }

    /// The zone of block `(i, j)`, or `None` when the settlement loses it.
    fn deal_block(&self, settlement: &Settlement, i: i32, j: i32) -> Option<usize> {
        let (cols, rows) = (settlement.cols, settlement.rows);
        let rect = settlement.block_rect(i, j);
        let key = (i64::from(rect.min_x), i64::from(rect.min_y));
        if (i, j) == (cols / 2, rows / 2) {
            return self.config.zone_of(ZoneRole::Center);
        }
        let corner = (i == 0 || i == cols - 1) && (j == 0 || j == rows - 1);
        if corner
            && cols >= 3
            && rows >= 3
            && lattice_at(self.streams.trim, key.0, key.1) < self.config.layout.trim
        {
            return None;
        }
        let front = i == 0 || j == 0;
        let parks_only =
            front && lattice_at(self.streams.front, key.0, key.1) < self.config.layout.front_park;
        let candidates: Vec<(usize, f64)> = self
            .config
            .zones
            .iter()
            .enumerate()
            .filter(|(_, zone)| match zone.role {
                ZoneRole::Park => true,
                ZoneRole::Residential => !parks_only,
                _ => false,
            })
            .map(|(index, zone)| (index, zone.share))
            .collect();
        let total: f64 = candidates.iter().map(|(_, share)| share).sum();
        if total <= 0.0 {
            return candidates.first().map(|(index, _)| *index);
        }
        let mut roll = lattice_at(self.streams.deal, key.0, key.1) * total;
        for (index, share) in &candidates {
            if roll < *share {
                return Some(*index);
            }
            roll -= share;
        }
        candidates.last().map(|(index, _)| *index)
    }

    /// Takes some blocks out of the plain square, except the one in the middle.
    fn shape_blocks(&self, settlement: &mut Settlement) {
        let shares = settlement.layout.shapes;
        let (cols, rows) = (settlement.cols, settlement.rows);
        let centre = (cols / 2, rows / 2);
        let mut locked = vec![false; (cols * rows) as usize];
        let index = |i: i32, j: i32| (j * cols + i) as usize;
        for j in 0..rows {
            for i in 0..cols {
                if (i, j) == centre || locked[index(i, j)] || settlement.block_zone(i, j).is_none()
                {
                    continue;
                }
                let rect = settlement.block_rect(i, j);
                let key = (i64::from(rect.min_x), i64::from(rect.min_y));
                let roll = lattice_at(self.streams.shape, key.0, key.1);
                let pick = lattice_at(self.streams.shape, key.0 + 7, key.1 + 13);
                let shape = if roll < shares.notch {
                    BlockShape::Notched {
                        high_x: pick < 0.5,
                        high_y: (pick * 4.0).fract() < 0.5,
                    }
                } else if roll < shares.notch + shares.shrink {
                    BlockShape::Shrunk {
                        along_x: pick < 0.5,
                        high: (pick * 4.0).fract() < 0.5,
                    }
                } else if roll < shares.notch + shares.shrink + shares.merge {
                    let free = |ni: i32, nj: i32| {
                        ni < cols
                            && nj < rows
                            && (ni, nj) != centre
                            && !locked[index(ni, nj)]
                            && settlement.block_zone(ni, nj).is_some()
                    };
                    let order = if pick < 0.5 {
                        [
                            (BlockShape::MergedX, (i + 1, j)),
                            (BlockShape::MergedY, (i, j + 1)),
                        ]
                    } else {
                        [
                            (BlockShape::MergedY, (i, j + 1)),
                            (BlockShape::MergedX, (i + 1, j)),
                        ]
                    };
                    match order.into_iter().find(|(_, (ni, nj))| free(*ni, *nj)) {
                        Some((shape, (ni, nj))) => {
                            locked[index(ni, nj)] = true;
                            settlement.blocks[index(ni, nj)] = settlement.blocks[index(i, j)];
                            shape
                        }
                        None => BlockShape::Square,
                    }
                } else if roll < shares.notch + shares.shrink + shares.merge + shares.split {
                    BlockShape::Split {
                        along_x: pick < 0.5,
                    }
                } else {
                    BlockShape::Square
                };
                settlement.shapes[index(i, j)] = shape;
            }
        }
    }

    /// Lays the lots of block `(i, j)`. In a park they are every other column, as on a chessboard.
    fn lay_lots(&self, settlement: &mut Settlement, i: i32, j: i32) {
        let Some(zone) = settlement.block_zone(i, j) else {
            return;
        };
        let layout = settlement.layout;
        if layout.lots.1 == 0 {
            return;
        }
        let rect = settlement.block_rect(i, j);
        let block = WorldCoord {
            x: rect.min_x,
            y: rect.min_y,
        };
        let mut cells: Vec<WorldCoord> = (rect.min_y..=rect.max_y)
            .flat_map(|y| (rect.min_x..=rect.max_x).map(move |x| WorldCoord { x, y }))
            .collect();
        match settlement.block_shape(i, j) {
            BlockShape::MergedX => cells.extend((rect.min_y..=rect.max_y).map(|y| WorldCoord {
                x: rect.max_x + 1,
                y,
            })),
            BlockShape::MergedY => cells.extend((rect.min_x..=rect.max_x).map(|x| WorldCoord {
                x,
                y: rect.max_y + 1,
            })),
            _ => {}
        }
        let street = Some(settlement.street);
        let role = self.config.zones[zone].role;
        let park = role == ZoneRole::Park;
        let inner = layout.inner_lots && role == ZoneRole::Residential;
        let beside_street = |cell: &WorldCoord| {
            [(1, 0), (-1, 0), (0, 1), (0, -1)]
                .into_iter()
                .any(|(dx, dy)| settlement.lane_at(cell.x + dx, cell.y + dy) == street)
        };
        let span = if park { 1 } else { layout.lot };
        let zone_all = |cell: &WorldCoord| {
            (0..span).all(|dy| {
                (0..span).all(|dx| settlement.zone_at(cell.x + dx, cell.y + dy) == Some(zone))
            })
        };
        let on_lattice = |cell: &WorldCoord| {
            if park {
                (cell.x + cell.y).rem_euclid(2) == 0
            } else {
                (cell.x - block.x).rem_euclid(layout.lot) == 0
                    && (cell.y - block.y).rem_euclid(layout.lot) == 0
            }
        };
        let touches_street = |cell: &WorldCoord| {
            (0..span).any(|dy| {
                (0..span).any(|dx| {
                    beside_street(&WorldCoord {
                        x: cell.x + dx,
                        y: cell.y + dy,
                    })
                })
            })
        };
        let mut slots: Vec<WorldCoord> = cells
            .into_iter()
            .filter(on_lattice)
            .filter(zone_all)
            .filter(|cell| park || inner || touches_street(cell))
            .collect();
        slots.sort_by_cached_key(|cell| {
            (
                !park && !touches_street(cell),
                lattice_at(
                    self.streams.lots,
                    i64::from(cell.x) * 3 + 1,
                    i64::from(cell.y),
                )
                .to_bits(),
            )
        });
        let choices = layout.lots.1 - layout.lots.0 + 1;
        let count = layout.lots.0
            + ((lattice_at(self.streams.lots, i64::from(block.x), i64::from(block.y))
                * f64::from(choices))
            .floor() as u32)
                .min(choices - 1);
        let count = if park {
            slots.len()
        } else {
            (count.max(1) as usize).min(slots.len())
        };
        for anchor in slots.into_iter().take(count) {
            settlement.lots.push(Lot {
                anchor,
                span,
                zone,
                block,
                must: None,
            });
        }
    }
}

#[cfg(test)]
#[path = "founding.test.rs"]
mod tests;
