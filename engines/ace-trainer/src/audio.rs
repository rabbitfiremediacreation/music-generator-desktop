//! The recordings a training accepts: WAV files of 1 to 600 seconds, which is what the app writes.
use crate::failure::Code;
use hound::{SampleFormat, WavReader};
use sha2::{Digest, Sha256};
use std::{fs::File, io, ops::RangeInclusive, path::Path};

const SECONDS: RangeInclusive<f64> = 1.0..=600.0;

pub struct Recording {
    /// The checksum of the file.
    pub sha256: String,
    /// Whole seconds, as the description of a song names them.
    pub seconds: u32,
}

/// Read a recording completely, so that a broken one is found before the training.
pub fn read(path: &Path) -> Result<Recording, Code> {
    let seconds = check(path).map_err(|error| {
        eprintln!("[ace-trainer] Recording: {error}");
        Code::AudioUnreadable
    })?;
    if seconds > *SECONDS.end() {
        return Err(Code::AudioTooLong);
    }
    if seconds < *SECONDS.start() {
        return Err(Code::AudioUnreadable);
    }
    Ok(Recording {
        sha256: checksum(path).map_err(|_| Code::AudioUnreadable)?,
        seconds: seconds as u32,
    })
}

/// The length in seconds, if every sample is readable and finite.
fn check(path: &Path) -> hound::Result<f64> {
    let mut reader = WavReader::open(path)?;
    let spec = reader.spec();
    let seconds = f64::from(reader.duration()) / f64::from(spec.sample_rate.max(1));
    if seconds > *SECONDS.end() {
        return Ok(seconds);
    }
    match spec.sample_format {
        SampleFormat::Float => {
            for sample in reader.samples::<f32>() {
                if !sample?.is_finite() {
                    return Err(hound::Error::FormatError("a sample is not finite"));
                }
            }
        }
        SampleFormat::Int => {
            for sample in reader.samples::<i32>() {
                sample?;
            }
        }
    }
    Ok(seconds)
}

fn checksum(path: &Path) -> io::Result<String> {
    let mut digest = Sha256::new();
    io::copy(&mut File::open(path)?, &mut digest)?;
    Ok(format!("{:x}", digest.finalize()))
}
