use super::*;

const STYLE: SilhouetteStyle = SilhouetteStyle::DEFAULT;

#[test]
fn the_shadow_only_adds_what_the_baked_one_lacks() {
    assert_eq!(SilhouetteStyle::default(), STYLE);
    assert_eq!(STYLE.alpha_over(0.4, 0.0), 0.4);
    assert_eq!(STYLE.alpha_over(0.4, 0.4), 0.0);
    assert_eq!(STYLE.alpha_over(0.4, 0.9), 0.0);
    let over = STYLE.alpha_over(0.4, 0.2);
    assert!((1.0 - (1.0 - 0.2) * (1.0 - over) - 0.4).abs() < 1e-6);
    assert!(STYLE.alpha_over(1.0, 1.0).is_finite());
}

#[test]
fn its_edge_is_softened_by_copies_around_it() {
    let (copies, share) = STYLE.copies(100.0);
    assert_eq!((copies.len(), share), (5, 0.25));
    assert!(copies.iter().all(|(x, y)| x.hypot(*y) <= 1.2 + 1e-9));
    let sharp = SilhouetteStyle {
        soften: 0.0,
        ..STYLE
    };
    assert_eq!(sharp.copies(100.0), (vec![(0.0, 0.0)], 1.0));
}
