use std::collections::BTreeSet;

use super::*;

#[test]
fn every_line_is_said_before_any_is_repeated() {
    let tips = TipsConfig::DEFAULT;
    for count in 1..40 {
        let said: BTreeSet<usize> = (0..count)
            .map(|turn| tips.index(count, turn as f64 * tips.seconds + 0.1))
            .collect();
        assert_eq!(said.len(), count, "{count} lines");
    }
}

#[test]
fn a_line_stays_for_its_seconds() {
    let tips = TipsConfig {
        seconds: 2.0,
        stride: 1,
    };
    assert_eq!(tips.index(3, 1.9), 0);
    assert_eq!(tips.index(3, 2.0), 1);
    assert_eq!(tips.index(3, 6.0), 0);
    assert_eq!(tips.index(3, -5.0), 0);
    assert_eq!(tips.index(0, 9.0), 0);
}
