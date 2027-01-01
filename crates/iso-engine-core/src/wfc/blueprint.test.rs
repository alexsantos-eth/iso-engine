use super::*;

#[test]
fn a_simple_blueprint_has_one_rule_for_every_cell() {
    let hut = SimpleBlueprint {
        id: "hut".to_owned(),
        footprint: Footprint::default(),
        surfaces: vec![BasicMaterial::Cover, BasicMaterial::Bare],
    };
    assert_eq!((hut.id(), hut.footprint().size()), ("hut", (1, 1)));
    assert!(hut.stands_on(BasicMaterial::Bare, 0, 0));
    assert!(!hut.stands_on(BasicMaterial::Water, 0, 0));
    assert!(hut.grows());
}
