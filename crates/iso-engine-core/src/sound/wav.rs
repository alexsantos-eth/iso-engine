/// The bytes before the samples of a file this module writes.
const HEADER: usize = 44;
/// Bytes of a sample.
const SAMPLE: usize = 2;

/// A sound of 16 bits, as a WAV file holds it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Wav {
    /// How many channels it has: 1 for mono, 2 for stereo.
    pub channels: u16,
    /// Samples of each channel in a second.
    pub rate: u32,
    /// The samples, those of all the channels together for each instant.
    pub samples: Vec<i16>,
}

/// The two bytes at `at` of `bytes`, as a number.
fn short(bytes: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(bytes.get(at..at + 2)?.try_into().ok()?))
}

/// The four bytes at `at` of `bytes`, as a number.
fn long(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?))
}

/// How many times faster a sound plays when it is `semitones` higher.
pub fn rate_of(semitones: i32) -> f64 {
    2f64.powf(f64::from(semitones) / 12.0)
}

impl Wav {
    /// Reads a file; `None` if it is not a WAV of 16 bits.
    pub fn parse(file: &[u8]) -> Option<Self> {
        if file.get(..4)? != b"RIFF" || file.get(8..12)? != b"WAVE" {
            return None;
        }
        let (mut format, mut data) = (None, None);
        let mut at = 12;
        while at + 8 <= file.len() {
            let size = long(file, at + 4)? as usize;
            let body = &file[at + 8..(at + 8).saturating_add(size).min(file.len())];
            match &file[at..at + 4] {
                b"fmt " => format = Some((short(body, 2)?, long(body, 4)?, short(body, 14)?)),
                b"data" => data = Some(body),
                _ => {}
            }
            at = (at + 8).saturating_add(size).saturating_add(size & 1);
        }
        let (channels, rate, bits) = format?;
        if bits != 16 || channels == 0 || rate == 0 {
            return None;
        }
        let pairs = data?.as_chunks::<SAMPLE>().0;
        Some(Self {
            channels,
            rate,
            samples: pairs.iter().map(|pair| i16::from_le_bytes(*pair)).collect(),
        })
    }

    /// The sound as a file.
    pub fn to_bytes(&self) -> Vec<u8> {
        let length = (self.samples.len() * SAMPLE) as u32;
        let frame = self.channels * SAMPLE as u16;
        let mut file = Vec::with_capacity(HEADER + length as usize);
        file.extend_from_slice(b"RIFF");
        file.extend_from_slice(&(HEADER as u32 - 8 + length).to_le_bytes());
        file.extend_from_slice(b"WAVEfmt ");
        file.extend_from_slice(&16u32.to_le_bytes());
        file.extend_from_slice(&1u16.to_le_bytes());
        file.extend_from_slice(&self.channels.to_le_bytes());
        file.extend_from_slice(&self.rate.to_le_bytes());
        file.extend_from_slice(&(self.rate * u32::from(frame)).to_le_bytes());
        file.extend_from_slice(&frame.to_le_bytes());
        file.extend_from_slice(&16u16.to_le_bytes());
        file.extend_from_slice(b"data");
        file.extend_from_slice(&length.to_le_bytes());
        for sample in &self.samples {
            file.extend_from_slice(&sample.to_le_bytes());
        }
        file
    }

    /// The same sound `semitones` higher: faster and shorter, as a tape would play it.
    pub fn raised(&self, semitones: i32) -> Self {
        let channels = usize::from(self.channels);
        let step = rate_of(semitones);
        let frames = self.samples.len() / channels;
        let length = (frames as f64 / step).floor() as usize;
        let mut samples = Vec::with_capacity(length * channels);
        for frame in 0..length {
            let position = frame as f64 * step;
            let (at, share) = (position.floor() as usize, position.fract());
            for channel in 0..channels {
                let from = f64::from(self.samples[at * channels + channel]);
                let to = self
                    .samples
                    .get((at + 1) * channels + channel)
                    .map_or(from, |next| f64::from(*next));
                samples.push((from + (to - from) * share).round() as i16);
            }
        }
        Self { samples, ..*self }
    }
}

#[cfg(test)]
#[path = "wav.test.rs"]
mod tests;
