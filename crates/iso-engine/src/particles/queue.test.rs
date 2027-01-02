use super::*;

const KEY: DrawKey = DrawKey {
    depth: 0.0,
    layer: 3,
};

fn lights(count: usize) -> Vec<SpriteDraw> {
    let mut out = Vec::new();
    for _ in 0..count {
        push_glow(KEY, Vec::new(), tone(0xff8000, 0.5), &mut out);
    }
    out
}

#[test]
fn a_tone_is_read_from_its_hexadecimal() {
    assert_eq!(tone(0xff0033, 0.25), Color::new(1.0, 0.0, 0.2, 0.25));
}

#[test]
fn by_day_the_new_light_goes_into_the_scene() {
    let (mut scene, mut queued) = (Vec::new(), lights(5));
    light_by_day((&mut scene, &mut queued), 2, 0.3);
    assert_eq!((scene.len(), queued.len()), (0, 5));
    light_by_day((&mut scene, &mut queued), 2, 0.0);
    assert_eq!((scene.len(), queued.len()), (3, 2));
    light_by_day((&mut scene, &mut queued), 2, 0.0);
    assert_eq!((scene.len(), queued.len()), (3, 2));
}
