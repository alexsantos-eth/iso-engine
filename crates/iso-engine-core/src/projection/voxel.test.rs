use super::*;

#[test]
fn a_voxel_is_drawn_as_the_three_faces_of_a_block() {
    let faces = voxel_faces(0.5, 280.0, 140.0, 160.0);
    let (w, t, v) = (0.5 * 280.0 / 2.0, 0.5 * 140.0 / 2.0, 0.5 * 160.0);
    assert_eq!(
        faces.top[0],
        (0.0, -v - t),
        "the top's far corner is a block's body above"
    );
    assert_eq!(
        faces.top[1],
        (w, -v),
        "and its sides are half a tile across"
    );
    assert_eq!(
        faces.left[2],
        (0.0, t),
        "the left face reaches down to the near corner"
    );
    assert_eq!(
        faces.right[2],
        (w, 0.0),
        "and the right one to the cell's east corner"
    );
    assert_eq!(faces.left[1], faces.right[0]);
    assert_eq!(faces.left[2], faces.right[3]);
    assert_eq!(faces.top[2], faces.left[1]);

    let bigger = voxel_faces(1.0, 280.0, 140.0, 160.0);
    assert_eq!(
        bigger.top[1].0,
        faces.top[1].0 * 2.0,
        "size scales the whole voxel"
    );
}
