use super::*;

/// A ramp in stereo of `frames` instants.
fn ramp(frames: i16) -> Wav {
    Wav {
        channels: 2,
        rate: 48_000,
        samples: (0..frames * 2).map(|i| i * 10).collect(),
    }
}

#[test]
fn what_is_written_is_read_back() {
    let wav = ramp(100);
    let file = wav.to_bytes();
    assert_eq!(file.len(), HEADER + 400);
    assert_eq!(Wav::parse(&file), Some(wav));
}

#[test]
fn parts_of_a_file_it_does_not_know_are_skipped() {
    let mut file = ramp(4).to_bytes();
    let note = [b"LIST".as_slice(), &3u32.to_le_bytes(), b"abc\0"].concat();
    file.splice(12..12, note);
    assert_eq!(Wav::parse(&file), Some(ramp(4)));
}

#[test]
fn what_is_not_a_wav_of_sixteen_bits_is_refused() {
    let good = ramp(4).to_bytes();
    let with = |at: usize, byte: u8| {
        let mut file = good.clone();
        file[at] = byte;
        file
    };
    assert!(Wav::parse(b"nope").is_none() && Wav::parse(&[]).is_none());
    assert!(Wav::parse(&with(0, b'X')).is_none(), "another kind of file");
    assert!(Wav::parse(&with(34, 8)).is_none(), "eight bits");
    assert!(Wav::parse(&with(22, 0)).is_none(), "no channels");
    assert!(Wav::parse(&good[..36]).is_none(), "no samples");
}

#[test]
fn an_octave_up_halves_the_length() {
    let up = ramp(1000).raised(12);
    assert_eq!(up.samples.len(), 1000);
    assert_eq!(up.samples[2], ramp(1000).samples[4]);
    assert_eq!((up.channels, up.rate), (2, 48_000));
}

#[test]
fn no_rise_keeps_the_samples() {
    assert_eq!(ramp(100).raised(0), ramp(100));
}

#[test]
fn the_rate_doubles_every_octave() {
    assert!((rate_of(12) - 2.0).abs() < 1e-9);
    assert!((rate_of(-12) - 0.5).abs() < 1e-9);
}
