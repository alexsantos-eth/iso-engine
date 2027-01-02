use super::*;
use crate::sprites::DrawKind;

const KEY: DrawKey = DrawKey {
    depth: 0.0,
    layer: 3,
};

fn tones(out: &[SpriteDraw]) -> Vec<Color> {
    out.iter()
        .map(|draw| match &draw.kind {
            DrawKind::Glow { colour, .. } => *colour,
            _ => panic!("not light"),
        })
        .collect()
}

#[test]
fn what_shines_has_a_halo_of_its_strength() {
    let style = ShineStyle::default();
    let tone = Color::new(1.0, 0.9, 0.5, 0.5);
    let mut out = Vec::new();
    style.push(KEY, ((5.0, 5.0), 3.0), tone, &mut out);
    assert_eq!(tones(&out), [Color::new(1.0, 0.62, 0.25, 0.2), tone]);
    out.clear();
    style.push_halo(KEY, ((5.0, 5.0), 3.0), 1.0, &mut out);
    assert_eq!(tones(&out), [style.halo_tone]);
}
