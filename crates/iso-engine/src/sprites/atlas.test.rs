use super::*;

fn test_frame() -> SpriteFrame {
    SpriteFrame {
        x: 0,
        y: 0,
        width: 8,
        height: 8,
    }
}

#[test]
fn each_frame_gets_the_mask_of_its_own_pixels() {
    let (width, height) = (4u32, 2u32);
    let mut rgba = vec![0u8; (width * height * 4) as usize];
    for pixel in [0usize, 1, 4, 5] {
        rgba[pixel * 4 + 3] = 255;
    }
    let frame = |x| SpriteFrame {
        x,
        y: 0,
        width: 2,
        height: 2,
    };

    let masks = cover_masks(
        [("solid", frame(0)), ("empty", frame(2))].into_iter(),
        width,
        height,
        &rgba,
    );

    assert!(masks["solid"].solid_at(0.5, 0.5));
    assert!(!masks["empty"].solid_at(0.5, 0.5));
}

#[test]
fn a_frame_outside_the_image_or_an_image_cut_short_gets_no_mask() {
    let rgba = vec![255u8; 4 * 2 * 4];
    let outside = SpriteFrame {
        x: 3,
        y: 0,
        width: 2,
        height: 2,
    };

    assert!(cover_masks([("outside", outside)].into_iter(), 4, 2, &rgba).is_empty());
    assert!(cover_masks([("whole", test_frame())].into_iter(), 64, 64, &rgba).is_empty());
}
