use super::*;

#[test]
fn a_cell_is_plain_data() {
    let cell = WaterCell {
        level: -0.2,
        elevation: 0.0,
        shore: [0.0, 1.0, 1.4, 1.0],
    };
    assert_eq!(cell, cell.clone());
}
