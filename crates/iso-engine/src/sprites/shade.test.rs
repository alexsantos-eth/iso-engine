use super::*;

#[test]
fn a_lattice_built_from_coverage_keeps_the_light_of_each_corner() {
    let lattice = ShadeLattice::from_coverage(1, 1, vec![0.0, 0.25, 0.5, 0.75]);

    assert_eq!((lattice.columns, lattice.rows), (1, 1));
    assert_eq!(lattice.light, vec![1.0, 0.75, 0.5, 0.25]);
}

#[test]
fn a_lattice_reads_the_light_between_its_corners() {
    let lattice = ShadeLattice::from_coverage(1, 1, vec![0.0, 0.25, 0.5, 0.75]);

    assert_eq!(lattice.light_in(0.0, 0.0), 1.0);
    assert_eq!(lattice.light_in(1.0, 0.0), 0.75);
    assert_eq!(lattice.light_in(0.0, 1.0), 0.5);
    assert_eq!(lattice.light_in(1.0, 1.0), 0.25);
    assert_eq!(lattice.light_in(0.5, 0.5), 0.625);
}

#[test]
fn a_band_is_cut_along_the_lattice_so_each_piece_stays_in_one_cell() {
    let triangle: Vec<Corner> = vec![
        ((0.0, 0.0), (0.0, 0.0)),
        ((100.0, 0.0), (1.0, 0.0)),
        ((100.0, 100.0), (1.0, 1.0)),
    ];
    let pieces = lattice_pieces(&triangle, 4, 4);
    assert!(pieces.len() > 4);
    for piece in &pieces {
        let (lo, hi) = piece.iter().fold((f64::MAX, f64::MIN), |(lo, hi), c| {
            (lo.min(c.1.0), hi.max(c.1.0))
        });
        assert!(hi - lo <= 0.25 + 1e-9);
    }
    let area = |piece: &Vec<Corner>| {
        (0..piece.len())
            .map(|i| {
                let (a, b) = (piece[i].0, piece[(i + 1) % piece.len()].0);
                a.0 * b.1 - b.0 * a.1
            })
            .sum::<f64>()
            .abs()
            / 2.0
    };
    let total: f64 = pieces.iter().map(area).sum();
    assert!((total - 5000.0).abs() < 1e-6, "{total}");
}
