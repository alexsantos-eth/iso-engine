use super::super::WorldSettlements;
use super::*;

/// Nine whole square blocks on every site, with a few lots each and nothing in front of the streets.
pub(in crate::settlements) fn fixture() -> SettlementConfig {
    SettlementConfig {
        spacing: 60,
        chance: 1.0,
        layout: SettlementLayout {
            blocks: (3, 3),
            edge: 2,
            exit: 4,
            trim: 0.0,
            front_park: 0.0,
            lots: (1, 2),
            inner_lots: false,
            shapes: ShapeShares::default(),
            ..SettlementLayout::DEFAULT
        },
        zones: ZoneRole::NEEDED.map(Zone::new).to_vec(),
        ..SettlementConfig::default()
    }
}

pub(in crate::settlements) fn world_of(config: SettlementConfig) -> WorldSettlements {
    WorldSettlements::new(99, config).expect("the fixture is valid")
}

pub(in crate::settlements) fn world_with(
    change: impl FnOnce(&mut SettlementConfig),
) -> WorldSettlements {
    world_of(with(change))
}

/// The fixture with something changed.
pub(in crate::settlements) fn with(change: impl FnOnce(&mut SettlementConfig)) -> SettlementConfig {
    let mut config = fixture();
    change(&mut config);
    config
}

#[test]
fn the_defaults_make_settlements() {
    let config = SettlementConfig::default();
    assert_eq!(config.check(), Ok(()));
    assert_eq!(config.layout, SettlementLayout::default());
    assert_eq!(config.roads, RoadNetwork::default());
    assert_eq!(config.zone_of(ZoneRole::Verge), Some(5));
    assert_eq!(fixture().zone_of(ZoneRole::Verge), None);
}

#[test]
fn a_configuration_that_makes_none_says_why() {
    let error = |change: fn(&mut SettlementConfig)| with(change).check().expect_err("it is wrong");
    let wrong = [
        error(|config| config.chance = 0.0),
        error(|config| config.chance = f64::NAN),
        error(|config| config.layout.block = 2),
        error(|config| config.layout.blocks = (4, 3)),
        error(|config| config.layout.trim = 1.5),
        error(|config| config.layout.lot = 0),
        error(|config| config.layout.lots = (1, 60)),
        error(|config| {
            config.layout.shapes = ShapeShares {
                notch: 0.6,
                merge: 0.6,
                ..ShapeShares::default()
            }
        }),
        error(|config| config.roads.inset = -1),
        error(|config| config.spacing = 20),
        error(|config| config.zones[1].share = -1.0),
        error(|config| config.zones.truncate(4)),
        error(|config| config.zones.push(Zone::new(ZoneRole::Edge))),
    ];
    assert_eq!(wrong[0], SettlementError::InvalidChance { found: 0.0 });
    assert!(matches!(wrong[1], SettlementError::InvalidChance { .. }));
    assert!(
        wrong[2..8]
            .iter()
            .all(|one| *one == SettlementError::InvalidLayout)
    );
    assert_eq!(
        wrong[8..],
        [
            SettlementError::InvalidRoads,
            SettlementError::TooLarge {
                spacing: 20,
                extent: 27
            },
            SettlementError::InvalidShare { zone: 1 },
            SettlementError::MissingRole {
                role: ZoneRole::Street
            },
            SettlementError::DuplicateRole {
                role: ZoneRole::Edge
            },
        ]
    );
    let texts: std::collections::HashSet<_> = wrong.iter().map(ToString::to_string).collect();
    assert_eq!(texts.len(), 8, "each of them in its own words");
}

#[test]
fn several_zones_can_share_the_homes_and_the_parks() {
    let config = with(|config| {
        config.zones.push(Zone::new(ZoneRole::Residential));
        config.zones.push(Zone::new(ZoneRole::Park));
    });
    assert_eq!(config.check(), Ok(()));
}

#[test]
fn a_block_has_lots_inside_only_when_asked() {
    let rim = fixture().layout;
    assert_eq!(rim.slots(), [(0, 0), (0, 2), (2, 0)]);
    let inner = SettlementLayout {
        inner_lots: true,
        ..rim
    };
    assert_eq!(inner.slots().len(), 4);
    let small = SettlementLayout { lot: 1, ..inner };
    assert_eq!(small.slots().len(), 25);
}
