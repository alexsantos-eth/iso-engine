/// The part of a settlement a zone covers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ZoneRole {
    /// The block in the middle, with a street all around it.
    Center,
    /// A block of buildings, on lots beside its streets.
    Residential,
    /// A block that stays open, with small lots all over it.
    Park,
    /// The band around the settlement, and the blocks it lost.
    Edge,
    /// The streets, and the roads out of the settlement.
    Street,
    /// The cells of a block right in front of a street, where something high would hide who walks there. Optional.
    Verge,
}

impl ZoneRole {
    /// The roles every settlement needs.
    pub const NEEDED: [Self; 5] = [
        Self::Center,
        Self::Residential,
        Self::Park,
        Self::Edge,
        Self::Street,
    ];

    /// Whether blocks are dealt to it, so several zones can share it.
    pub const fn is_dealt(self) -> bool {
        matches!(self, Self::Residential | Self::Park)
    }

    /// Whether it is part of a block that stands.
    pub const fn is_block(self) -> bool {
        !matches!(self, Self::Edge | Self::Street)
    }
}

/// A kind of place in a settlement. The game knows each by its place in [`SettlementConfig::zones`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Zone {
    /// What it covers.
    pub role: ZoneRole,
    /// How many blocks it gets, next to the others that are dealt.
    pub share: f64,
    /// Whether all the lots of a block try the same building first, as in a row of equal ones.
    pub uniform: bool,
}

impl Zone {
    /// A zone that plays `role`, with a share of one.
    pub const fn new(role: ZoneRole) -> Self {
        Self {
            role,
            share: 1.0,
            uniform: false,
        }
    }
}

/// The share of the blocks that are not plain squares, each from 0 to 1 and at most 1 together.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ShapeShares {
    /// Blocks that lose a corner to the street.
    pub notch: f64,
    /// Blocks that lose a side to the street.
    pub shrink: f64,
    /// Blocks joined with a neighbour over the street between them.
    pub merge: f64,
    /// Blocks cut in two by an alley.
    pub split: f64,
}

impl ShapeShares {
    /// Nearly six blocks in ten are not squares.
    pub const DEFAULT: Self = Self {
        notch: 0.2,
        shrink: 0.1,
        merge: 0.15,
        split: 0.12,
    };

    /// All of them together.
    fn total(self) -> f64 {
        self.notch + self.shrink + self.merge + self.split
    }
}

/// How the blocks and streets of a settlement are laid, in columns.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SettlementLayout {
    /// The fewest and the most blocks to a side.
    pub blocks: (i32, i32),
    /// Side of a block.
    pub block: i32,
    /// Width of a street.
    pub street: i32,
    /// Width of the band around the settlement.
    pub edge: i32,
    /// How far its roads run out of it.
    pub exit: i32,
    /// Share of its corner blocks that are missing.
    pub trim: f64,
    /// Share of the blocks nearest to the viewer that are parks, which hide nothing.
    pub front_park: f64,
    /// Side of a lot, except in a park, where it is one column.
    pub lot: i32,
    /// The fewest and the most lots of a block, as long as they fit.
    pub lots: (u32, u32),
    /// Whether residential blocks also have lots away from the street.
    pub inner_lots: bool,
    /// How many blocks are not squares.
    pub shapes: ShapeShares,
}

impl SettlementLayout {
    /// From nine to twenty-five small blocks, with a lane between them.
    pub const DEFAULT: Self = Self {
        blocks: (3, 5),
        block: 5,
        street: 1,
        edge: 3,
        exit: 6,
        trim: 0.35,
        front_park: 0.5,
        lot: 2,
        lots: (2, 4),
        inner_lots: true,
        shapes: ShapeShares::DEFAULT,
    };

    /// Columns from one block to the next.
    pub const fn pitch(&self) -> i32 {
        self.block + self.street
    }

    /// Columns the settlement takes past its outer streets.
    pub const fn margin(&self) -> i32 {
        if self.edge > self.exit {
            self.edge
        } else {
            self.exit
        }
    }

    /// Columns to a side of the largest settlement, with its margins.
    pub const fn max_extent(&self) -> i32 {
        self.blocks.1 * self.pitch() + self.street + 2 * self.margin()
    }

    /// The lots that fit in a square block, by their corner in it, from the nearest to the viewer on.
    pub fn slots(&self) -> Vec<(i32, i32)> {
        let steps = || (0..=self.block - self.lot).step_by(self.lot.max(1) as usize);
        let mut slots: Vec<(i32, i32)> = steps()
            .flat_map(|x| steps().map(move |y| (x, y)))
            .filter(|&(x, y)| self.inner_lots || x == 0 || y == 0)
            .collect();
        slots.sort_by_key(|&(x, y)| (x + y, x));
        slots
    }

    /// Whether settlements can be laid like this.
    fn is_valid(&self) -> bool {
        let share = |value: f64| (0.0..=1.0).contains(&value);
        let shapes = self.shapes;
        let shares = [
            self.trim,
            self.front_park,
            shapes.notch,
            shapes.shrink,
            shapes.merge,
            shapes.split,
            shapes.total(),
        ];
        (1..=64).contains(&self.blocks.0)
            && (self.blocks.0..=64).contains(&self.blocks.1)
            && (3..=64).contains(&self.block)
            && (1..=8).contains(&self.street)
            && (0..=64).contains(&self.edge)
            && (0..=64).contains(&self.exit)
            && (1..=self.block).contains(&self.lot)
            && shares.into_iter().all(share)
            && self.lots.0 <= self.lots.1
            && self.lots.1 as usize <= self.slots().len()
    }
}

impl Default for SettlementLayout {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// The roads from each settlement to those around it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RoadNetwork {
    /// Whether there are any.
    pub joined: bool,
    /// Columns a crossing keeps from the edges of a site without a settlement.
    pub inset: i32,
    /// Columns a road goes straight on before it can turn.
    pub straight: i32,
}

impl RoadNetwork {
    /// Every settlement is joined to its neighbours.
    pub const DEFAULT: Self = Self {
        joined: true,
        inset: 10,
        straight: 2,
    };
}

impl Default for RoadNetwork {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// Where the settlements of a world are and how they are laid.
#[derive(Clone, Debug, PartialEq)]
pub struct SettlementConfig {
    /// Side of a site in columns. Each has one settlement at most.
    pub spacing: i32,
    /// Share of the sites with a settlement.
    pub chance: f64,
    /// Their blocks and streets.
    pub layout: SettlementLayout,
    /// The roads between them.
    pub roads: RoadNetwork,
    /// The kinds of place in them.
    pub zones: Vec<Zone>,
    /// What each of them has on a lot of its own, by the number the game gives to each building.
    pub musts: Vec<usize>,
    /// How many sites away from the origin a settlement to begin in is looked for.
    pub start_rings: i32,
    /// Columns from the end of the road to where the player begins.
    pub start_inward: i32,
}

impl Default for SettlementConfig {
    /// Nine sites in ten, with three blocks of buildings for each park and nothing high in front of a street.
    fn default() -> Self {
        let homes = Zone {
            share: 3.0,
            ..Zone::new(ZoneRole::Residential)
        };
        Self {
            spacing: 46,
            chance: 0.9,
            layout: SettlementLayout::DEFAULT,
            roads: RoadNetwork::DEFAULT,
            zones: vec![
                Zone::new(ZoneRole::Center),
                homes,
                Zone::new(ZoneRole::Park),
                Zone::new(ZoneRole::Edge),
                Zone::new(ZoneRole::Street),
                Zone::new(ZoneRole::Verge),
            ],
            musts: Vec::new(),
            start_rings: 6,
            start_inward: 4,
        }
    }
}

/// What keeps a configuration from making settlements.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SettlementError {
    /// The share of the sites is not in `(0, 1]`.
    InvalidChance {
        /// The share.
        found: f64,
    },
    /// A length or a share of the layout is out of range, or a block has no room for so many lots.
    InvalidLayout,
    /// A distance of the roads is negative.
    InvalidRoads,
    /// The largest settlement does not fit in a site.
    TooLarge {
        /// Side of a site.
        spacing: i32,
        /// Side of that settlement.
        extent: i32,
    },
    /// No zone plays a role that is needed.
    MissingRole {
        /// The role.
        role: ZoneRole,
    },
    /// Several zones play a role for only one.
    DuplicateRole {
        /// The role.
        role: ZoneRole,
    },
    /// The share of a zone is not a finite number from zero on.
    InvalidShare {
        /// The place of the zone in the list.
        zone: usize,
    },
}

impl std::fmt::Display for SettlementError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidChance { found } => {
                write!(
                    f,
                    "the chance of a settlement must be in (0, 1], not {found}"
                )
            }
            Self::InvalidLayout => write!(
                f,
                "the layout is out of range: blocks are 3 to 64 columns wide, streets 1 to 8, shares go from 0 to 1 and \
                 the lots have to fit in a block"
            ),
            Self::InvalidRoads => write!(f, "the distances of the roads cannot be negative"),
            Self::TooLarge { spacing, extent } => write!(
                f,
                "a settlement can take {extent} columns, which do not fit in a site of {spacing}"
            ),
            Self::MissingRole { role } => write!(f, "no zone is the {role:?} of a settlement"),
            Self::DuplicateRole { role } => {
                write!(f, "only one zone can be the {role:?} of a settlement")
            }
            Self::InvalidShare { zone } => write!(
                f,
                "the share of zone {zone} must be a finite number from zero on"
            ),
        }
    }
}

impl std::error::Error for SettlementError {}

impl SettlementConfig {
    /// Checks that it makes settlements.
    pub fn check(&self) -> Result<(), SettlementError> {
        if !(self.chance > 0.0 && self.chance <= 1.0) {
            return Err(SettlementError::InvalidChance { found: self.chance });
        }
        if !self.layout.is_valid() {
            return Err(SettlementError::InvalidLayout);
        }
        if self.roads.inset < 0 || self.roads.straight < 0 {
            return Err(SettlementError::InvalidRoads);
        }
        let (spacing, extent) = (self.spacing, self.layout.max_extent());
        if spacing <= extent {
            return Err(SettlementError::TooLarge { spacing, extent });
        }
        let is_share = |zone: &Zone| zone.share.is_finite() && zone.share >= 0.0;
        if let Some(zone) = self.zones.iter().position(|zone| !is_share(zone)) {
            return Err(SettlementError::InvalidShare { zone });
        }
        for role in ZoneRole::NEEDED.into_iter().chain([ZoneRole::Verge]) {
            match self.zones.iter().filter(|zone| zone.role == role).count() {
                0 if role != ZoneRole::Verge => return Err(SettlementError::MissingRole { role }),
                2.. if !role.is_dealt() => return Err(SettlementError::DuplicateRole { role }),
                _ => {}
            }
        }
        Ok(())
    }

    /// The place in the list of the first zone that plays `role`.
    pub fn zone_of(&self, role: ZoneRole) -> Option<usize> {
        self.zones.iter().position(|zone| zone.role == role)
    }
}

#[cfg(test)]
#[path = "config.test.rs"]
pub(in crate::settlements) mod tests;
