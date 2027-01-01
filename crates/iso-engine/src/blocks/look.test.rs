use iso_engine_core::terrain::BasicMaterial;

use super::*;
use crate::blocks::place::tests::{Land, art};

/// Draws every block with the same artwork.
struct Same;

impl BlockLook for Same {
    type Material = BasicMaterial;

    fn pick<W: BlockWorld<Material = BasicMaterial>>(
        &self,
        _place: &BlockPlace<'_, W>,
    ) -> Option<BlockPick<BasicMaterial>> {
        Some(art(1).into())
    }
}

#[test]
fn a_look_only_has_to_pick_artwork() {
    let land = Land::flat(BasicMaterial::Cover);
    let pick = Same.pick(&land.top()).expect("it draws everything");
    assert_eq!((pick.art, pick.blend, pick.patch), (art(1), None, None));
    let cell = WorldCoord { x: 3, y: 4 };
    assert_eq!(Same.tint(BasicMaterial::Cover, cell), WHITE);
    assert_eq!(Same.reach(), (1.0, 1.0));
}
