use super::*;
use crate::lighting::VolumeColumn;

fn volume(top: f64) -> ShadowVolume {
    let column = VolumeColumn {
        x: 0.0,
        y: 0.0,
        runs: [(0.0, top), (0.0, 0.0)],
        len: 1,
    };
    ShadowVolume::new(0.5, vec![column])
}

#[test]
fn a_volume_is_found_by_its_artwork_whatever_its_format() {
    let volumes = ShadowVolumes::new([
        ("/a/block.png".to_owned(), volume(1.0)),
        ("/b/block.png".to_owned(), volume(2.0)),
    ]);
    let index = volumes.index_of("/b/block.svg").expect("it is there");
    assert_eq!(volumes.get(index), Some(&volume(2.0)));
    assert_eq!(volumes.index_of("/c/block.png"), None);
    assert_eq!(volumes.get(2), None);
}

#[test]
fn a_file_is_read_or_says_why_not() {
    let mut empty = b"ASVL".to_vec();
    for value in [1u16, 4, 128, 85, 0, 0] {
        empty.extend_from_slice(&value.to_le_bytes());
    }
    let volumes = ShadowVolumes::read(&empty).expect("a file with no volumes");
    assert_eq!(volumes.index_of("/a/block.png"), None);
    assert!(ShadowVolumes::read(b"nothing").is_err());
}
