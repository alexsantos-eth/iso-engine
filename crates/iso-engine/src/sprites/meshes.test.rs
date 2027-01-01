use super::*;

const SQUARE: [(f64, f64); 4] = [(0.0, 0.0), (10.0, 0.0), (10.0, 20.0), (0.0, 20.0)];

#[test]
fn a_point_of_a_quad_follows_its_sides() {
    assert_eq!(inside_quad(&SQUARE, 0.0, 0.0), (0.0, 0.0));
    assert_eq!(inside_quad(&SQUARE, 1.0, 1.0), (10.0, 20.0));
    assert_eq!(inside_quad(&SQUARE, 0.5, 0.25), (5.0, 5.0));
}

#[test]
fn a_lattice_has_two_triangles_for_each_quad() {
    let mut mesh = Mesh {
        vertices: Vec::new(),
        indices: Vec::new(),
        texture: None,
    };
    index_lattice(&mut mesh, 3, 2);
    assert_eq!(mesh.indices.len(), 3 * 2 * 6);
    assert_eq!(mesh.indices[..6], [0, 1, 5, 0, 5, 4]);
    assert_eq!(mesh.indices.iter().max(), Some(&11));
}
